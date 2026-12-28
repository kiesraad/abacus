use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use axum_extra::response::Attachment;
use chrono::Local;
use eml_nl::io::EMLWrite;
use pdf_gen::zip::zip_single_file;
use serde::{Deserialize, Serialize};
use sqlx::{Connection, SqliteConnection, SqlitePool};
use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::{
    APIError, AppState, ErrorResponse, SqlitePoolExt,
    api::{
        data_entry::delete_data_entry_for_polling_station,
        investigation::delete_investigation_for_polling_station,
        middleware::authentication::{RouteAuthorization, error::AuthenticationError},
    },
    domain::{
        committee_session::{CommitteeSession, CommitteeSessionId},
        committee_session_status::CommitteeSessionStatus,
        data_entry::DataEntryId,
        election::{CommitteeCategory, ElectionId, ElectionWithPoliticalGroups},
        filename::{format_datetime, slugify},
        polling_station::{
            PollingStationFileRequest, PollingStationId, PollingStationListResponse,
            PollingStationRequest, PollingStationRequestError, PollingStationResponse,
            PollingStationsRequest,
        },
        role::Role,
    },
    eml::{EMLImportError, EmlHash, polling_stations_from_eml_str},
    error::{ApiErrorResponse, ErrorReference},
    infra::audit_log::{AsAuditEvent, AuditEventLevel, AuditEventType, AuditService},
    repository::{
        committee_session_repo::get_election_committee_session,
        data_entry_repo, election_repo, investigation_repo, polling_station_repo,
        polling_station_repo::{
            create, create_many, delete, get_committee_category, get_for_election, has_any, update,
        },
        user_repo::User,
    },
    service::{change_committee_session_status, list_polling_stations_for_session},
};

#[derive(Serialize)]
pub struct PollingStationAuditData {
    pub polling_station_id: PollingStationId,
    pub polling_station_election_id: ElectionId,
    pub polling_station_committee_session_id: CommitteeSessionId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub polling_station_prev_data_entry_id: Option<DataEntryId>,
    pub polling_station_name: String,
    pub polling_station_number: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub polling_station_number_of_voters: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub polling_station_type: Option<String>,
    pub polling_station_address: String,
    pub polling_station_postal_code: String,
    pub polling_station_locality: String,
}

impl From<PollingStationResponse> for PollingStationAuditData {
    fn from(value: PollingStationResponse) -> Self {
        Self {
            polling_station_id: value.id,
            polling_station_election_id: value.election_id,
            polling_station_committee_session_id: value.committee_session_id,
            polling_station_prev_data_entry_id: value.prev_data_entry_id,
            polling_station_name: value.name,
            polling_station_number: value.number,
            polling_station_number_of_voters: value.number_of_voters,
            polling_station_type: value.polling_station_type.map(|t| t.to_string()),
            polling_station_address: value.address,
            polling_station_postal_code: value.postal_code,
            polling_station_locality: value.locality,
        }
    }
}

#[derive(Serialize)]
pub struct PollingStationImportAuditData {
    pub election_election_id: String,
    pub polling_station_election_id: String,
    pub file_name: String,
    pub file_hash: String,
    pub import_number_of_polling_stations: u64,
}

#[derive(Serialize)]
struct PollingStationCreatedAuditData(pub PollingStationAuditData);
impl AsAuditEvent for PollingStationCreatedAuditData {
    const EVENT_TYPE: AuditEventType = AuditEventType::PollingStationCreated;
    const EVENT_LEVEL: AuditEventLevel = AuditEventLevel::Success;
}

#[derive(Serialize)]
struct PollingStationUpdatedAuditData(pub PollingStationAuditData);
impl AsAuditEvent for PollingStationUpdatedAuditData {
    const EVENT_TYPE: AuditEventType = AuditEventType::PollingStationUpdated;
    const EVENT_LEVEL: AuditEventLevel = AuditEventLevel::Success;
}

#[derive(Serialize)]
struct PollingStationDeletedAuditData(pub PollingStationAuditData);
impl AsAuditEvent for PollingStationDeletedAuditData {
    const EVENT_TYPE: AuditEventType = AuditEventType::PollingStationDeleted;
    const EVENT_LEVEL: AuditEventLevel = AuditEventLevel::Info;
}
#[derive(Serialize)]
struct PollingStationsImportedAuditData(pub PollingStationImportAuditData);
impl AsAuditEvent for PollingStationsImportedAuditData {
    const EVENT_TYPE: AuditEventType = AuditEventType::PollingStationsImported;
    const EVENT_LEVEL: AuditEventLevel = AuditEventLevel::Success;
}

#[derive(Serialize)]
struct PollingStationsExportedAuditData {
    pub election_id: ElectionId,
    pub election_name: String,
    pub session_id: CommitteeSessionId,
    pub session_number: u32,
    pub file_name: String,
    pub number_of_polling_stations: usize,
}
impl AsAuditEvent for PollingStationsExportedAuditData {
    const EVENT_TYPE: AuditEventType = AuditEventType::PollingStationsExported;
    const EVENT_LEVEL: AuditEventLevel = AuditEventLevel::Success;
}

impl ApiErrorResponse for PollingStationRequestError {
    fn to_response_parts(&self) -> (StatusCode, ErrorResponse) {
        let message = match self {
            PollingStationRequestError::NumberRequired => "A polling station needs a number",
            PollingStationRequestError::NumberNotChangeable => {
                "The number of a polling station linked to a previous session cannot be changed"
            }
            PollingStationRequestError::TypeNotAllowed => {
                "A postal polling station cannot have a polling station type"
            }
            PollingStationRequestError::NumberOfVotersNotAllowed => {
                "A postal polling station cannot have a number of voters"
            }
            PollingStationRequestError::AddressNotAllowed => {
                "A postal polling station cannot have an address, postal code or locality"
            }
        };
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            ErrorResponse::new(message, ErrorReference::InvalidData, false),
        )
    }
}

pub fn router() -> OpenApiRouter<AppState> {
    use Role::*;

    const ADMIN_GSB_NBSB_ALL: &[Role] = &[
        Administrator,
        CoordinatorGSB,
        CoordinatorNBSB,
        TypistGSB,
        TypistNBSB,
    ];
    const ADMIN_GSB_NBSB_COORDINATOR: &[Role] = &[Administrator, CoordinatorGSB, CoordinatorNBSB];

    OpenApiRouter::default()
        .routes(routes!(polling_station_list).authorize(ADMIN_GSB_NBSB_ALL))
        .routes(routes!(polling_station_create).authorize(ADMIN_GSB_NBSB_COORDINATOR))
        .routes(routes!(polling_station_get).authorize(ADMIN_GSB_NBSB_ALL))
        .routes(routes!(polling_station_update).authorize(ADMIN_GSB_NBSB_COORDINATOR))
        .routes(routes!(polling_station_delete).authorize(ADMIN_GSB_NBSB_COORDINATOR))
        .routes(routes!(polling_station_validate_import).authorize(ADMIN_GSB_NBSB_COORDINATOR))
        .routes(routes!(polling_station_import).authorize(ADMIN_GSB_NBSB_COORDINATOR))
        .routes(routes!(polling_station_export).authorize(ADMIN_GSB_NBSB_COORDINATOR))
}

pub fn authorize_user_and_gsb_or_nbsb_election(
    user: &User,
    committee_category: CommitteeCategory,
) -> Result<(), APIError> {
    user.role().is_authorized(committee_category)?;

    if !committee_category.has_polling_stations() {
        return Err(AuthenticationError::Forbidden.into());
    }

    Ok(())
}

/// Get a list of all [PollingStation](crate::domain::polling_station::PollingStation)s for an election
#[utoipa::path(
    get,
    path = "/api/elections/{election_id}/polling_stations",
    responses(
        (status = 200, description = "Polling station listing successful", body = PollingStationListResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 404, description = "Election not found", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse),
    ),
    params(
        ("election_id" = ElectionId, description = "Election database id"),
    ),
)]
async fn polling_station_list(
    user: User,
    State(pool): State<SqlitePool>,
    Path(election_id): Path<ElectionId>,
) -> Result<PollingStationListResponse, APIError> {
    let mut conn = pool.acquire().await?;

    let election = election_repo::get(&mut conn, election_id).await?;
    authorize_user_and_gsb_or_nbsb_election(&user, election.committee_category)?;

    let committee_session = get_election_committee_session(&mut conn, election_id).await?;

    Ok(PollingStationListResponse {
        polling_stations: list_polling_stations_for_session(&mut conn, &committee_session)
            .await?
            .into_responses(election_id),
    })
}

pub fn validate_user_is_allowed_to_perform_action(
    user: &User,
    committee_session: &CommitteeSession,
) -> Result<(), APIError> {
    // Check if the user is allowed to perform the action in this committee session status,
    // respond with FORBIDDEN otherwise
    if user.role().is_coordinator()
        || (user.role().is_administrator()
            && (committee_session.status == CommitteeSessionStatus::Created
                || committee_session.status == CommitteeSessionStatus::InPreparation))
    {
        Ok(())
    } else {
        Err(AuthenticationError::Forbidden.into())
    }
}

/// Create a new [PollingStation](crate::domain::polling_station::PollingStation)
#[utoipa::path(
    post,
    path = "/api/elections/{election_id}/polling_stations",
    request_body = PollingStationRequest,
    responses(
        (status = 201, description = "Polling station created successfully", body = PollingStationResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 404, description = "Election not found", body = ErrorResponse),
        (status = 409, description = "Polling station already exists", body = ErrorResponse),
        (status = 422, description = "Invalid polling station data", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse),
    ),
    params(
        ("election_id" = ElectionId, description = "Election database id"),
    ),
)]
async fn polling_station_create(
    user: User,
    State(pool): State<SqlitePool>,
    Path(election_id): Path<ElectionId>,
    audit_service: AuditService,
    new_polling_station: PollingStationRequest,
) -> Result<(StatusCode, PollingStationResponse), APIError> {
    let mut tx = pool.begin_immediate().await?;

    let election = election_repo::get(&mut tx, election_id).await?;
    authorize_user_and_gsb_or_nbsb_election(&user, election.committee_category)?;

    let committee_session = get_election_committee_session(&mut tx, election_id).await?;
    validate_user_is_allowed_to_perform_action(&user, &committee_session)?;

    new_polling_station.validate_create(election.committee_category)?;
    let ps_id = create(&mut tx, election_id, new_polling_station).await?;
    if !committee_session.is_next_session() {
        polling_station_repo::create_data_entry(&mut tx, ps_id).await?;
    }
    let polling_station = polling_station_repo::get(&mut tx, ps_id).await?;
    let response: PollingStationResponse = polling_station.into_response(election_id);

    audit_service
        .log(
            &mut tx,
            &PollingStationCreatedAuditData(response.clone().into()),
            None,
        )
        .await?;

    if committee_session.status == CommitteeSessionStatus::Created
        && !committee_session.is_next_session()
    {
        change_committee_session_status(
            &mut tx,
            committee_session.id,
            CommitteeSessionStatus::InPreparation,
            audit_service,
        )
        .await?;
    } else if committee_session.status == CommitteeSessionStatus::Completed {
        change_committee_session_status(
            &mut tx,
            committee_session.id,
            CommitteeSessionStatus::DataEntry,
            audit_service,
        )
        .await?;
    };

    tx.commit().await?;

    Ok((StatusCode::CREATED, response))
}

/// Get a [PollingStation](crate::domain::polling_station::PollingStation)
#[utoipa::path(
    get,
    path = "/api/elections/{election_id}/polling_stations/{polling_station_id}",
    responses(
        (status = 200, description = "Polling station found", body = PollingStationResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 404, description = "Polling station not found", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse),
    ),
    params(
        ("election_id" = ElectionId, description = "Election database id"),
        ("polling_station_id" = PollingStationId, description = "Polling station database id"),
    ),
)]
async fn polling_station_get(
    user: User,
    State(pool): State<SqlitePool>,
    Path((election_id, polling_station_id)): Path<(ElectionId, PollingStationId)>,
) -> Result<(StatusCode, PollingStationResponse), APIError> {
    let mut conn = pool.acquire().await?;

    let committee_category = get_committee_category(&mut conn, polling_station_id).await?;
    authorize_user_and_gsb_or_nbsb_election(&user, committee_category)?;

    let polling_station = get_for_election(&mut conn, election_id, polling_station_id).await?;
    Ok((StatusCode::OK, polling_station.into_response(election_id)))
}

/// Update a [PollingStation](crate::domain::polling_station::PollingStation)
#[utoipa::path(
    put,
    path = "/api/elections/{election_id}/polling_stations/{polling_station_id}",
    request_body = PollingStationRequest,
    responses(
        (status = 200, description = "Polling station updated successfully", body = PollingStationResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 404, description = "Polling station not found", body = ErrorResponse),
        (status = 422, description = "Invalid polling station data", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse),
    ),
    params(
        ("election_id" = ElectionId, description = "Election database id"),
        ("polling_station_id" = PollingStationId, description = "Polling station database id"),
    ),
)]
async fn polling_station_update(
    user: User,
    State(pool): State<SqlitePool>,
    audit_service: AuditService,
    Path((election_id, polling_station_id)): Path<(ElectionId, PollingStationId)>,
    polling_station_update: PollingStationRequest,
) -> Result<(StatusCode, PollingStationResponse), APIError> {
    let mut tx = pool.begin_immediate().await?;

    let committee_category = get_committee_category(&mut tx, polling_station_id).await?;
    authorize_user_and_gsb_or_nbsb_election(&user, committee_category)?;

    let committee_session = get_election_committee_session(&mut tx, election_id).await?;
    validate_user_is_allowed_to_perform_action(&user, &committee_session)?;

    let existing = get_for_election(&mut tx, election_id, polling_station_id).await?;
    polling_station_update.validate_update(committee_category, &existing)?;
    let polling_station = update(
        &mut tx,
        election_id,
        polling_station_id,
        polling_station_update,
    )
    .await?;

    let response: PollingStationResponse = polling_station.into_response(election_id);

    audit_service
        .log(
            &mut tx,
            &PollingStationUpdatedAuditData(response.clone().into()),
            None,
        )
        .await?;

    if committee_session.status == CommitteeSessionStatus::Completed {
        change_committee_session_status(
            &mut tx,
            committee_session.id,
            CommitteeSessionStatus::DataEntry,
            audit_service,
        )
        .await?;
    }

    tx.commit().await?;

    Ok((StatusCode::OK, response))
}

/// Delete a [PollingStation](crate::domain::polling_station::PollingStation)
#[utoipa::path(
    delete,
    path = "/api/elections/{election_id}/polling_stations/{polling_station_id}",
    responses(
        (status = 204, description = "Polling station deleted successfully"),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 404, description = "Polling station not found", body = ErrorResponse),
        (status = 409, description = "Request cannot be completed", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse),
    ),
    params(
        ("election_id" = ElectionId, description = "Election database id"),
        ("polling_station_id" = PollingStationId, description = "Polling station database id"),
    ),
)]
async fn polling_station_delete(
    user: User,
    State(pool): State<SqlitePool>,
    audit_service: AuditService,
    Path((election_id, polling_station_id)): Path<(ElectionId, PollingStationId)>,
) -> Result<StatusCode, APIError> {
    let mut tx = pool.begin_immediate().await?;

    let committee_category = get_committee_category(&mut tx, polling_station_id).await?;
    authorize_user_and_gsb_or_nbsb_election(&user, committee_category)?;

    let committee_session = get_election_committee_session(&mut tx, election_id).await?;
    validate_user_is_allowed_to_perform_action(&user, &committee_session)?;

    let polling_station = get_for_election(&mut tx, election_id, polling_station_id).await?;

    if polling_station.prev_data_entry_id().is_some() {
        return Err(APIError::Conflict(
            "Polling station linked to a previous session cannot be deleted".to_string(),
            ErrorReference::InvalidStateTransition,
        ));
    }

    if committee_session.is_next_session() {
        // Also deletes the data entry, which belongs to the investigation
        delete_investigation_for_polling_station(
            &mut tx,
            &audit_service,
            &committee_session,
            polling_station.id(),
        )
        .await?;
    } else {
        delete_data_entry_for_polling_station(
            &mut tx,
            &audit_service,
            &committee_session,
            polling_station.id(),
        )
        .await?;
    }

    delete(&mut tx, election_id, polling_station_id).await?;

    let response: PollingStationResponse = polling_station.into_response(election_id);
    audit_service
        .log(
            &mut tx,
            &PollingStationDeletedAuditData(response.into()),
            None,
        )
        .await?;

    let has_items = if committee_session.is_next_session() {
        investigation_repo::has_investigations_for_committee_session(&mut tx, committee_session.id)
            .await?
    } else {
        data_entry_repo::has_any(&mut tx, committee_session.id).await?
    };

    if !has_items {
        change_committee_session_status(
            &mut tx,
            committee_session.id,
            CommitteeSessionStatus::Created,
            audit_service,
        )
        .await?;
    }

    tx.commit().await?;

    Ok(StatusCode::NO_CONTENT)
}

#[derive(Serialize, Deserialize, ToSchema, Debug)]
pub struct PollingStationValidateImportResponse {
    pub polling_stations: Vec<PollingStationRequest>,
    pub polling_station_definition_matches_election: bool,
}

/// Validate a file with Polling Stations
#[utoipa::path(
    post,
    path = "/api/elections/{election_id}/polling_stations/validate-import",
    request_body = PollingStationFileRequest,
    responses(
        (status = 200, description = "Polling stations validated", body = PollingStationValidateImportResponse),
        (status = 400, description = "Bad request", body = ErrorResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse),
    ),
    params(
        ("election_id" = ElectionId, description = "Election database id"),
    ),
)]
async fn polling_station_validate_import(
    user: User,
    State(pool): State<SqlitePool>,
    Path(election_id): Path<ElectionId>,
    Json(polling_station_request): Json<PollingStationFileRequest>,
) -> Result<(StatusCode, Json<PollingStationValidateImportResponse>), APIError> {
    let mut conn = pool.acquire().await?;

    let election = election_repo::get(&mut conn, election_id).await?;
    authorize_user_and_gsb_or_nbsb_election(&user, election.committee_category)?;

    let (election_identifier, polling_stations) =
        polling_stations_from_eml_str(&polling_station_request.data, election.committee_category)?;

    Ok((
        StatusCode::OK,
        Json(PollingStationValidateImportResponse {
            polling_stations,
            polling_station_definition_matches_election: election_identifier
                .matches_election(&election),
        }),
    ))
}

pub async fn create_imported_polling_stations(
    conn: &mut SqliteConnection,
    audit_service: AuditService,
    election: &ElectionWithPoliticalGroups,
    polling_stations_request: PollingStationsRequest,
) -> Result<Vec<PollingStationResponse>, APIError> {
    let mut tx = conn.begin().await?;

    let committee_session = get_election_committee_session(&mut tx, election.id).await?;
    let (ps_election_identifier, polling_stations) = polling_stations_from_eml_str(
        &polling_stations_request.polling_stations,
        election.committee_category,
    )?;
    let file_hash = EmlHash::from(polling_stations_request.polling_stations.as_bytes())
        .chunks
        .join(" ");

    // Create new polling stations
    let ps_ids = create_many(&mut tx, election.id, polling_stations).await?;
    let mut polling_station_list: Vec<_> = Vec::with_capacity(ps_ids.len());
    for id in ps_ids {
        if !committee_session.is_next_session() {
            polling_station_repo::create_data_entry(&mut tx, id).await?;
        }
        polling_station_list.push(polling_station_repo::get(&mut tx, id).await?);
    }

    // Create audit event
    audit_service
        .log(
            &mut tx,
            &PollingStationsImportedAuditData(PollingStationImportAuditData {
                election_election_id: election.election_id.clone(),
                polling_station_election_id: ps_election_identifier.election_id.clone(),
                file_name: polling_stations_request.file_name,
                file_hash,
                import_number_of_polling_stations: u64::try_from(polling_station_list.len())
                    .map_err(|_| EMLImportError::NumberOfPollingStationsNotInRange)?,
            }),
            if ps_election_identifier.matches_election(election) {
                None
            } else {
                Some("Imported polling stations did not match election".to_string())
            },
        )
        .await?;

    if committee_session.status == CommitteeSessionStatus::Created {
        // Change committee session status to InPreparation
        change_committee_session_status(
            &mut tx,
            committee_session.id,
            CommitteeSessionStatus::InPreparation,
            audit_service,
        )
        .await?;
    }

    tx.commit().await?;

    Ok(polling_station_list
        .into_iter()
        .map(|ps| ps.into_response(election.id))
        .collect())
}

/// Import file with Polling Stations
#[utoipa::path(
    post,
    path = "/api/elections/{election_id}/polling_stations/import",
    request_body = PollingStationsRequest,
    responses(
        (status = 200, description = "Polling stations imported", body = PollingStationListResponse),
        (status = 400, description = "Bad request", body = ErrorResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse),
    ),
    params(
        ("election_id" = ElectionId, description = "Election database id"),
    ),
)]
async fn polling_station_import(
    user: User,
    State(pool): State<SqlitePool>,
    Path(election_id): Path<ElectionId>,
    audit_service: AuditService,
    Json(polling_stations_request): Json<PollingStationsRequest>,
) -> Result<(StatusCode, PollingStationListResponse), APIError> {
    let mut tx = pool.begin_immediate().await?;

    let election = election_repo::get(&mut tx, election_id).await?;
    authorize_user_and_gsb_or_nbsb_election(&user, election.committee_category)?;

    let committee_session = get_election_committee_session(&mut tx, election_id).await?;

    if has_any(&mut tx, committee_session.id).await? {
        return Err(AuthenticationError::Forbidden.into());
    }

    let polling_stations = create_imported_polling_stations(
        &mut tx,
        audit_service,
        &election,
        polling_stations_request,
    )
    .await?;
    tx.commit().await?;

    Ok((
        StatusCode::OK,
        PollingStationListResponse { polling_stations },
    ))
}

/// Export Polling Stations for the requested election (most recent committee session)
#[utoipa::path(
    get,
    path = "/api/elections/{election_id}/polling_stations/export",
    responses(
        (
            status = 200,
            description = "List of polling stations (EML in ZIP)",
            content_type = "application/zip",
            headers(
                ("Content-Disposition", description = "attachment; filename=\"filename.zip\"")
            )
        ),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 404, description = "Not found", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse),
    ),
    params(
        ("election_id" = ElectionId, description = "Election database id"),
    ),
)]
async fn polling_station_export(
    user: User,
    State(pool): State<SqlitePool>,
    Path(election_id): Path<ElectionId>,
    audit_service: AuditService,
) -> Result<Attachment<Vec<u8>>, APIError> {
    let mut conn = pool.acquire().await?;

    let election = election_repo::get(&mut conn, election_id).await?;
    authorize_user_and_gsb_or_nbsb_election(&user, election.committee_category)?;

    let committee_session = get_election_committee_session(&mut conn, election_id).await?;
    let polling_stations =
        polling_station_repo::list_polling_stations(&mut conn, committee_session.id).await?;

    let eml = election.as_polling_stations_eml(&polling_stations, None, None)?;
    let xml = eml.write_eml_root_str(true, true)?;
    let eml_file_name = format!(
        "Stembureaus_{}_{}.eml.xml",
        election.election_id,
        slugify(&election.authority_region)
    );

    let zip = zip_single_file(&eml_file_name, xml.as_bytes()).await?;
    let zip_file_name = format!(
        "abacus-exporteren_stemgebieden-{}-eml_110b_stembureaus-{}.zip",
        slugify(&election.official_name).to_lowercase(),
        format_datetime(Local::now()),
    );

    audit_service
        .log(
            &mut conn,
            &PollingStationsExportedAuditData {
                election_id,
                election_name: election.name,
                session_id: committee_session.id,
                session_number: committee_session.number,
                file_name: zip_file_name.clone(),
                number_of_polling_stations: polling_stations.len(),
            },
            None,
        )
        .await?;

    Ok(Attachment::new(zip)
        .filename(&zip_file_name)
        .content_type("application/zip"))
}

#[cfg(test)]
mod tests {
    use std::assert_matches;

    use axum::response::IntoResponse;
    use sqlx::{SqlitePool, query};
    use test_log::test;

    use super::*;
    use crate::{
        domain::{
            election::ElectionId,
            polling_station::{
                PollingStationId, PollingStationRequest, PollingStationType,
                test_helpers::polling_station_request,
            },
        },
        repository::user_repo::UserId,
    };

    #[test(sqlx::test(fixtures(
        path = "../../fixtures",
        scripts("election_17_nbsb_no_polling_stations")
    )))]
    async fn test_postal_polling_station_crud(pool: SqlitePool) {
        let election_id = ElectionId::from(17);
        let user = User::test_user(Role::CoordinatorNBSB, UserId::from(1));
        let audit = AuditService::new(Some(user.clone()), None);
        let state = State(pool);
        let mut request = polling_station_request();

        let (status, created) = polling_station_create(
            user.clone(),
            state.clone(),
            Path(election_id),
            audit.clone(),
            request.clone(),
        )
        .await
        .unwrap();
        assert_eq!(status, StatusCode::CREATED);

        let ids = (election_id, created.id);
        let (status, station) = polling_station_get(user.clone(), state.clone(), Path(ids))
            .await
            .unwrap();
        assert_eq!(status, StatusCode::OK);
        assert_eq!(Some(station.number), request.number);
        assert_eq!(station.name, request.name);
        assert_eq!(station.polling_station_type, None);
        assert_eq!(station.number_of_voters, None);

        request.name = "Land Aruba te Oranjestad".into();
        let (status, _) = polling_station_update(
            user.clone(),
            state.clone(),
            audit.clone(),
            Path(ids),
            request,
        )
        .await
        .unwrap();
        assert_eq!(status, StatusCode::OK);

        let (status, updated) = polling_station_get(user.clone(), state.clone(), Path(ids))
            .await
            .unwrap();
        assert_eq!(status, StatusCode::OK);
        assert_eq!(updated.name, "Land Aruba te Oranjestad");
        assert_eq!(updated.number, station.number);
        assert_eq!(updated.polling_station_type, None);
        assert_eq!(updated.number_of_voters, None);

        let status = polling_station_delete(user.clone(), state.clone(), audit, Path(ids))
            .await
            .unwrap();
        assert_eq!(status, StatusCode::NO_CONTENT);
        let list = polling_station_list(user, state, Path(election_id))
            .await
            .unwrap();
        assert!(list.polling_stations.is_empty());
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_16_nbsb"))))]
    async fn test_postal_polling_station_rejects_unsupported_fields(pool: SqlitePool) {
        let election_id = ElectionId::from(16);
        let user = User::test_user(Role::CoordinatorNBSB, UserId::from(1));
        let audit = AuditService::new(Some(user.clone()), None);

        for request in [
            PollingStationRequest {
                polling_station_type: Some(PollingStationType::FixedLocation),
                ..polling_station_request()
            },
            PollingStationRequest {
                number_of_voters: Some(100),
                ..polling_station_request()
            },
            PollingStationRequest {
                address: "Teststraat 1".into(),
                ..polling_station_request()
            },
        ] {
            let create = polling_station_create(
                user.clone(),
                State(pool.clone()),
                Path(election_id),
                audit.clone(),
                request.clone(),
            )
            .await
            .into_response();
            assert_eq!(
                create.status(),
                StatusCode::UNPROCESSABLE_ENTITY,
                "{request:?}"
            );

            let update = polling_station_update(
                user.clone(),
                State(pool.clone()),
                audit.clone(),
                Path((election_id, PollingStationId::from(1611))),
                request,
            )
            .await
            .into_response();
            assert_eq!(update.status(), StatusCode::UNPROCESSABLE_ENTITY);
        }
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2", "election_3"))))]
    async fn test_polling_station_number_unique_per_election(pool: SqlitePool) {
        query!("DELETE FROM polling_stations")
            .execute(&pool)
            .await
            .unwrap();

        // Insert two unique polling stations
        let _ = query!(r#"
INSERT INTO polling_stations (id, committee_session_id, prev_data_entry_id, name, number, number_of_voters, polling_station_type, address, postal_code, locality)
VALUES
(1, 2, NULL, 'Op Rolletjes', 33, NULL, 'mobiel', 'Rijksweg A12 1', '1234 YQ', 'Den Haag'),
(2, 2, NULL, 'Testplek', 34, NULL, 'bijzonder', 'Teststraat 2b', '1234 QY', 'Testdorp')
"#)
            .execute(&pool)
            .await
            .unwrap();

        // Add a polling station with the same number to a different election
        let _ = query!(r#"
INSERT INTO polling_stations (id, committee_session_id, prev_data_entry_id, name, number, number_of_voters, polling_station_type, address, postal_code, locality)
VALUES
(3, 3, NULL, 'Op Rolletjes', 33, NULL, 'mobiel', 'Rijksweg A12 1', '1234 YQ', 'Den Haag');
"#)
            .execute(&pool)
            .await
            .unwrap();

        // Add a polling station with a duplicate number and assert that it fails
        let result = query!(r#"
INSERT INTO polling_stations (id, committee_session_id, prev_data_entry_id, name, number, number_of_voters, polling_station_type, address, postal_code, locality)
VALUES
(4, 2, NULL, 'Op Rolletjes', 33, NULL, 'mobiel', 'Rijksweg A12 1', '1234 YQ', 'Den Haag');
"#)
            .execute(&pool)
            .await;

        assert!(result.is_err());
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_7_four_sessions"))))]
    async fn test_create_number_required(pool: SqlitePool) {
        let data = PollingStationRequest {
            name: "Name".to_string(),
            number: None,
            number_of_voters: None,
            polling_station_type: None,
            address: "Address".to_string(),
            postal_code: "1234 AB".to_string(),
            locality: "Locality".to_string(),
        };
        let user = User::test_user(Role::CoordinatorGSB, UserId::from(1));
        let audit = AuditService::new(Some(user.clone()), None);
        let response =
            polling_station_create(user, State(pool), Path(ElectionId::from(7)), audit, data)
                .await
                .into_response();
        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_7_four_sessions"))))]
    async fn test_create_many_number_required(pool: SqlitePool) {
        let mut conn = pool.acquire().await.unwrap();
        let mut data = PollingStationRequest {
            name: "Name".to_string(),
            number: None,
            number_of_voters: None,
            polling_station_type: None,
            address: "Address".to_string(),
            postal_code: "1234 AB".to_string(),
            locality: "Locality".to_string(),
        };
        let result = create_many(&mut conn, ElectionId::from(7), vec![data.clone()]).await;
        assert!(result.is_err());

        data.number = Some(123);
        let result = create_many(&mut conn, ElectionId::from(7), vec![data]).await;
        assert!(result.is_ok());
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_7_four_sessions"))))]
    async fn test_update_number_allowed_when_no_prev_session(pool: SqlitePool) {
        let mut conn = pool.acquire().await.unwrap();
        let mut data = PollingStationRequest {
            name: "Name".to_string(),
            number: Some(123),
            number_of_voters: None,
            polling_station_type: None,
            address: "Address".to_string(),
            postal_code: "1234 AB".to_string(),
            locality: "Locality".to_string(),
        };

        // Add a new polling station
        let polling_station_id = create(&mut conn, ElectionId::from(7), data.clone())
            .await
            .unwrap();

        // Update number
        data.number = Some(456);
        let result = update(
            &mut conn,
            ElectionId::from(7),
            polling_station_id,
            data.clone(),
        )
        .await;

        assert!(result.is_ok());
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_7_four_sessions"))))]
    async fn test_update_number_restricted_when_prev_session(pool: SqlitePool) {
        let mut data = PollingStationRequest {
            name: "Name".to_string(),
            number: None,
            number_of_voters: None,
            polling_station_type: None,
            address: "Address".to_string(),
            postal_code: "1234 AB".to_string(),
            locality: "Locality".to_string(),
        };

        let election_id = ElectionId::from(7);
        let polling_station_id = PollingStationId::from(741);
        let user = User::test_user(Role::CoordinatorGSB, UserId::from(1));
        let audit = AuditService::new(Some(user.clone()), None);

        // Update a polling station that has a prev_data_entry_id reference
        // ... without number change
        let response = polling_station_update(
            user.clone(),
            State(pool.clone()),
            audit.clone(),
            Path((election_id, polling_station_id)),
            data.clone(),
        )
        .await
        .into_response();
        assert_eq!(response.status(), StatusCode::OK);

        // ... with number change
        data.number = Some(123);
        let response = polling_station_update(
            user,
            State(pool),
            audit,
            Path((election_id, polling_station_id)),
            data,
        )
        .await
        .into_response();
        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_7_four_sessions"))))]
    async fn test_delete_rejected_when_prev_session(pool: SqlitePool) {
        // Polling station 741 has a prev_data_entry_id
        let polling_station_id = PollingStationId::from(741);

        let user = User::test_user(Role::CoordinatorGSB, UserId::from(1));
        let audit = AuditService::new(Some(user.clone()), None);
        let result = polling_station_delete(
            user,
            State(pool.clone()),
            audit,
            Path((ElectionId::from(7), polling_station_id)),
        )
        .await;
        assert_matches!(
            result,
            Err(APIError::Conflict(
                _,
                ErrorReference::InvalidStateTransition
            ))
        );

        let mut conn = pool.acquire().await.unwrap();
        assert!(
            polling_station_repo::exists(&mut conn, polling_station_id)
                .await
                .unwrap()
        );
    }

    #[expect(clippy::bool_assert_comparison)]
    mod import {
        use axum::response::IntoResponse;
        use http_body_util::BodyExt;
        use serde_json::json;
        use test_log::test;

        use super::*;
        use crate::{
            domain::{
                committee_session::CommitteeSessionCreateRequest,
                election::tests::new_election_fixture,
            },
            infra::audit_log::assert_last_event,
            repository::{committee_session_repo, user_repo::UserId},
        };

        const POLLING_STATIONS_EML: &str = include_str!("../eml/tests/eml110b_test.eml.xml");

        async fn create_election_with_committee_session_in_preparation(
            conn: &mut SqliteConnection,
            election_id: &str,
            election_date: &str,
        ) -> Result<ElectionWithPoliticalGroups, sqlx::Error> {
            let election = election_repo::create(
                conn,
                new_election_fixture()
                    .with_election_id(election_id)
                    .with_election_date(election_date),
            )
            .await?;

            let session = committee_session_repo::create(
                conn,
                CommitteeSessionCreateRequest {
                    number: 1,
                    election_id: election.id,
                },
            )
            .await?;

            committee_session_repo::change_status(
                conn,
                session.id,
                CommitteeSessionStatus::InPreparation,
            )
            .await?;

            Ok(election)
        }

        async fn validate_import(
            pool: &SqlitePool,
            election_id: ElectionId,
            request: PollingStationFileRequest,
        ) -> PollingStationValidateImportResponse {
            let response = polling_station_validate_import(
                User::test_user(Role::CoordinatorGSB, UserId::from(1)),
                State(pool.clone()),
                Path(election_id),
                Json(request),
            )
            .await
            .into_response();

            let status = response.status();
            let body = response.into_body().collect().await.unwrap().to_bytes();
            assert_eq!(status, StatusCode::OK, "{:?}", body);

            serde_json::from_slice(&body).unwrap()
        }

        async fn import(
            pool: &SqlitePool,
            election_id: ElectionId,
            request: PollingStationsRequest,
        ) -> PollingStationListResponse {
            let user = User::test_user(Role::CoordinatorGSB, UserId::from(1));
            let response = polling_station_import(
                user.clone(),
                State(pool.clone()),
                Path(election_id),
                AuditService::new(Some(user), None),
                Json(request),
            )
            .await
            .into_response();

            let status = response.status();
            let body = response.into_body().collect().await.unwrap().to_bytes();
            assert_eq!(status, StatusCode::OK, "{:?}", body);

            serde_json::from_slice(&body).unwrap()
        }

        #[test(sqlx::test)]
        async fn test_import_ok(pool: SqlitePool) {
            let mut conn = pool.acquire().await.unwrap();

            let election = create_election_with_committee_session_in_preparation(
                &mut conn,
                "GR2022_Test",
                "2022-03-16",
            )
            .await
            .unwrap();

            // Validate import
            let request = PollingStationFileRequest {
                data: POLLING_STATIONS_EML.into(),
            };

            let response = validate_import(&pool, election.id, request).await;
            assert_eq!(response.polling_stations.len(), 20);
            assert_eq!(response.polling_station_definition_matches_election, true);

            // Import
            let request = PollingStationsRequest {
                file_name: "eml110b_test.eml.xml".to_string(),
                polling_stations: POLLING_STATIONS_EML.into(),
            };

            let response = import(&pool, election.id, request).await;
            assert_eq!(response.polling_stations.len(), 20);

            assert_last_event(
                &mut conn,
                AuditEventType::PollingStationsImported,
                AuditEventLevel::Success,
                json!({
                    "election_election_id": "GR2022_Test",
                    "polling_station_election_id": "GR2022_Test",
                    "file_name": "eml110b_test.eml.xml",
                    "file_hash": EmlHash::from(POLLING_STATIONS_EML.as_bytes()).chunks.join(" "),
                    "import_number_of_polling_stations": 20,
                }),
                None,
            )
            .await;
        }

        #[test(sqlx::test)]
        async fn test_import_does_not_match_election(pool: SqlitePool) {
            let mut conn = pool.acquire().await.unwrap();

            let election = create_election_with_committee_session_in_preparation(
                &mut conn,
                "PS2022_AnotherElection",
                "2022-03-16",
            )
            .await
            .unwrap();

            // Validate import
            let request = PollingStationFileRequest {
                data: POLLING_STATIONS_EML.into(),
            };

            let response = validate_import(&pool, election.id, request).await;
            assert_eq!(response.polling_stations.len(), 20);
            assert_eq!(response.polling_station_definition_matches_election, false);

            // Import
            let request = PollingStationsRequest {
                file_name: "eml110b_test.eml.xml".to_string(),
                polling_stations: POLLING_STATIONS_EML.into(),
            };

            let response = import(&pool, election.id, request).await;
            assert_eq!(response.polling_stations.len(), 20);

            assert_last_event(
                &mut conn,
                AuditEventType::PollingStationsImported,
                AuditEventLevel::Success,
                json!({
                    "election_election_id": "PS2022_AnotherElection",
                    "polling_station_election_id": "GR2022_Test",
                    "file_name": "eml110b_test.eml.xml",
                    "file_hash": EmlHash::from(POLLING_STATIONS_EML.as_bytes()).chunks.join(" "),
                    "import_number_of_polling_stations": 20,
                }),
                Some("Imported polling stations did not match election"),
            )
            .await;
        }
    }

    mod authorization {
        use axum::{
            Json,
            extract::{Path, State},
            response::{IntoResponse, Response},
        };
        use test_log::test;

        use super::*;
        use crate::{
            api::tests::{
                assert_committee_category_authorization_err,
                assert_committee_category_authorization_ok,
            },
            domain::role::Role,
            repository::user_repo::{User, UserId},
        };

        /// Elections and polling stations to call the handlers with
        struct Target {
            election_id: ElectionId,
            /// Election without polling stations
            import_election_id: ElectionId,
            polling_station_id: PollingStationId,
            polling_station_request: PollingStationRequest,
        }

        /// GSB elections from the fixtures `election_2` and `election_6_no_polling_stations`
        fn gsb_target() -> Target {
            Target {
                election_id: ElectionId::from(2),
                import_election_id: ElectionId::from(6),
                polling_station_id: PollingStationId::from(211),
                polling_station_request: PollingStationRequest {
                    name: "Test station".into(),
                    number: Some(42),
                    number_of_voters: Some(123),
                    polling_station_type: None,
                    address: "Teststraat 1".into(),
                    postal_code: "1234 AB".into(),
                    locality: "Testdorp".into(),
                },
            }
        }

        /// NBSB elections from the fixtures `election_16_nbsb` and `election_17_nbsb_no_polling_stations`
        fn nbsb_target() -> Target {
            Target {
                election_id: ElectionId::from(16),
                import_election_id: ElectionId::from(17),
                polling_station_id: PollingStationId::from(1611),
                polling_station_request: PollingStationRequest {
                    name: "Land Sint Maarten te Philipsburg".into(),
                    number: Some(3),
                    number_of_voters: None,
                    polling_station_type: None,
                    address: String::new(),
                    postal_code: String::new(),
                    locality: String::new(),
                },
            }
        }

        async fn call_handlers(
            pool: SqlitePool,
            coordinator_role: Role,
            target: Target,
        ) -> Vec<(&'static str, Response)> {
            let user = User::test_user(coordinator_role, UserId::from(1));
            let audit = AuditService::new(Some(user.clone()), None);

            let Target {
                election_id,
                import_election_id,
                polling_station_id,
                polling_station_request,
            } = target;

            #[rustfmt::skip]
            let results = vec![
                ("list", polling_station_list(user.clone(), State(pool.clone()), Path(election_id)).await.into_response()),
                ("create", polling_station_create(user.clone(), State(pool.clone()), Path(election_id), audit.clone(), polling_station_request.clone()).await.into_response()),
                ("import", polling_station_import(user.clone(), State(pool.clone()), Path(import_election_id), audit.clone(), Json(PollingStationsRequest { file_name: "test.xml".into(), polling_stations: "<xml/>".into() })).await.into_response()),
                ("validate_import", polling_station_validate_import(user.clone(), State(pool.clone()), Path(import_election_id), Json(PollingStationFileRequest { data: "<xml/>".into() })).await.into_response()),
                ("export", polling_station_export(user.clone(), State(pool.clone()), Path(election_id), audit.clone()).await.into_response()),
                ("get", polling_station_get(user.clone(), State(pool.clone()), Path((election_id, polling_station_id))).await.into_response()),
                ("update", polling_station_update(user.clone(), State(pool.clone()), audit.clone(), Path((election_id, polling_station_id)), polling_station_request.clone()).await.into_response()),
                ("delete", polling_station_delete(user.clone(), State(pool.clone()), audit.clone(), Path((election_id, polling_station_id))).await.into_response()),
            ];
            results
        }

        #[test(sqlx::test(fixtures(
            path = "../../fixtures",
            scripts(
                "election_2",
                "election_6_no_polling_stations",
                "election_16_nbsb",
                "election_17_nbsb_no_polling_stations"
            )
        )))]
        async fn test_committee_category_authorization_err(pool: SqlitePool) {
            for (role, target) in [
                (Role::CoordinatorCSB, gsb_target()),
                (Role::CoordinatorHSB, gsb_target()),
                (Role::CoordinatorNBSB, gsb_target()),
                (Role::CoordinatorCSB, nbsb_target()),
                (Role::CoordinatorHSB, nbsb_target()),
                (Role::CoordinatorGSB, nbsb_target()),
            ] {
                let results = call_handlers(pool.clone(), role, target).await;
                assert_committee_category_authorization_err(results).await;
            }
        }

        #[test(sqlx::test(fixtures(
            path = "../../fixtures",
            scripts("election_2", "election_6_no_polling_stations")
        )))]
        async fn test_committee_category_authorization_ok(pool: SqlitePool) {
            let results = call_handlers(pool, Role::CoordinatorGSB, gsb_target()).await;
            assert_committee_category_authorization_ok(results);
        }

        #[test(sqlx::test(fixtures(
            path = "../../fixtures",
            scripts("election_16_nbsb", "election_17_nbsb_no_polling_stations")
        )))]
        async fn test_committee_category_authorization_ok_nbsb(pool: SqlitePool) {
            let results = call_handlers(pool, Role::CoordinatorNBSB, nbsb_target()).await;
            assert_committee_category_authorization_ok(results);
        }
    }
}
