use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use chrono::NaiveDate;
use eml_nl::EMLError;
use serde::{Deserialize, Serialize};
use sqlx::{SqliteConnection, SqlitePool};
use strum::VariantArray;
use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::{
    APIError, AppState, ErrorResponse, SqlitePoolExt,
    api::{
        committee_session::create_committee_session,
        middleware::authentication::{RouteAuthorization, error::AuthenticationError},
        polling_station::create_imported_polling_stations,
    },
    domain::{
        committee_session::{
            CommitteeSession, CommitteeSessionCreateRequest, CommitteeSessionError,
            CommitteeSessionId,
        },
        committee_session_status::CommitteeSessionStatus,
        election::{
            CommitteeCategory, CommitteeDistrict, Election, ElectionCategory, ElectionDomain,
            ElectionId, ElectionNumberOfVotersChangeRequest, ElectionWithPoliticalGroups,
            NewElection, RegionDetails, RegionKey, VoteCountingMethod,
        },
        investigation::PollingStationInvestigation,
        polling_station::{PollingStationRequest, PollingStationResponse, PollingStationsRequest},
        role::Role,
        sub_committee::NewSubCommittee,
    },
    eml::{
        EMLImportError, EmlHash, RedactedEmlHash,
        committees::{CommitteeDetails, ElectionTreeDetails},
        election_identifier_from_eml, number_of_voters_from_polling_stations_eml,
        parse_polling_stations_eml_str, polling_stations_from_eml, polling_stations_from_eml_str,
    },
    infra::audit_log::{AsAuditEvent, AuditEventLevel, AuditEventType, AuditService},
    repository::{committee_session_repo, election_repo, signing_keypair_repo, user_repo::User},
    service::{create_sub_committee, list_polling_stations_for_session},
};

pub mod handlers;

pub fn router() -> OpenApiRouter<AppState> {
    use Role::*;

    const ALL_ROLES: &[Role] = Role::VARIANTS;
    const ADMIN: &[Role] = &[Administrator];
    const ADMIN_GSB_NBSB_COORDINATOR: &[Role] = &[Administrator, CoordinatorGSB, CoordinatorNBSB];
    const HSB_CSB_COORDINATOR: &[Role] = &[CoordinatorHSB, CoordinatorCSB];

    OpenApiRouter::default()
        .routes(routes!(election_import_validate).authorize(ADMIN))
        .routes(routes!(election_import).authorize(ADMIN))
        .routes(routes!(election_list).authorize(ALL_ROLES))
        .routes(routes!(election_details).authorize(ALL_ROLES))
        .routes(routes!(election_number_of_voters_change).authorize(ADMIN_GSB_NBSB_COORDINATOR))
        .routes(
            routes!(handlers::data_entry_import::election_data_entry_import_validate)
                .authorize(HSB_CSB_COORDINATOR),
        )
        .routes(
            routes!(handlers::data_entry_import::election_data_entry_import)
                .authorize(HSB_CSB_COORDINATOR),
        )
}

/// Election list response
///
/// Also includes a list of the current committee session for each election.
/// Does not include the candidate list (political groups) to keep the response size small.
#[derive(Serialize, Deserialize, ToSchema, Debug)]
#[serde(deny_unknown_fields)]
pub struct ElectionListResponse {
    pub committee_sessions: Vec<CommitteeSession>,
    pub elections: Vec<Election>,
}

/// Election details response, including the election's candidate list (political groups),
/// its polling stations and its committee sessions and current committee session
#[derive(Serialize, Deserialize, ToSchema, Debug)]
#[serde(deny_unknown_fields)]
pub struct ElectionDetailsResponse {
    pub current_committee_session: CommitteeSession,
    pub committee_sessions: Vec<CommitteeSession>,
    pub election: ElectionWithPoliticalGroups,
    pub polling_stations: Vec<PollingStationResponse>,
    pub investigations: Vec<PollingStationInvestigation>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    #[schema(nullable = false)]
    pub show_keypair_reminder: Option<KeypairReminder>,
}

#[derive(Serialize)]
pub struct ElectionAuditData {
    pub election_id: ElectionId,
    pub election_name: String,
    pub election_committee_category: String,
    pub election_counting_method: Option<String>,
    pub election_election_id: String,
    pub election_location: String,
    pub election_authority_id: String,
    pub election_authority_name: String,
    pub election_authority_region: String,
    pub election_district: CommitteeDistrict,
    pub election_domain: Option<ElectionDomain>,
    pub election_category: String,
    pub election_number_of_seats: u32,
    pub election_number_of_voters: u32,
    pub election_election_date: NaiveDate,
    pub election_nomination_date: NaiveDate,
}

impl From<Election> for ElectionAuditData {
    fn from(value: Election) -> Self {
        Self {
            election_id: value.id,
            election_name: value.name,
            election_committee_category: value.committee_category.to_string(),
            election_counting_method: value.counting_method.map(|cm| cm.to_string()),
            election_election_id: value.election_id,
            election_location: value.location,
            election_authority_id: value.authority_id,
            election_authority_name: value.authority_name,
            election_authority_region: value.authority_region,
            election_district: value.district,
            election_domain: value.domain,
            election_category: value.category.to_string(),
            election_number_of_seats: value.number_of_seats,
            election_number_of_voters: value.number_of_voters,
            election_election_date: value.election_date,
            election_nomination_date: value.nomination_date,
        }
    }
}

#[derive(Serialize)]
struct ElectionCreatedAuditData(pub ElectionAuditData);
impl AsAuditEvent for ElectionCreatedAuditData {
    const EVENT_TYPE: AuditEventType = AuditEventType::ElectionCreated;
    const EVENT_LEVEL: AuditEventLevel = AuditEventLevel::Success;
}

#[derive(Serialize)]
struct ElectionUpdatedAuditData(pub ElectionAuditData);
impl AsAuditEvent for ElectionUpdatedAuditData {
    const EVENT_TYPE: AuditEventType = AuditEventType::ElectionUpdated;
    const EVENT_LEVEL: AuditEventLevel = AuditEventLevel::Success;
}

/// Get a list of all elections, without their candidate lists and
/// a list of the current committee session for each election
#[utoipa::path(
    get,
    path = "/api/elections",
    responses(
        (status = 200, description = "Election list", body = ElectionListResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse),
    ),
)]
pub async fn election_list(
    user: User,
    State(pool): State<SqlitePool>,
) -> Result<Json<ElectionListResponse>, APIError> {
    let mut conn = pool.acquire().await?;
    let committee_category_filter = match user.role() {
        Role::CoordinatorCSB | Role::TypistCSB => Some(CommitteeCategory::CSB),
        Role::CoordinatorHSB | Role::TypistHSB => Some(CommitteeCategory::HSB),
        Role::CoordinatorGSB | Role::TypistGSB => Some(CommitteeCategory::GSB),
        Role::CoordinatorNBSB | Role::TypistNBSB => Some(CommitteeCategory::NBSB),
        Role::Administrator => None,
    };

    let elections = election_repo::list(&mut conn, committee_category_filter).await?;
    let committee_sessions =
        committee_session_repo::get_current_committee_session_for_filtered_elections(
            &mut conn,
            committee_category_filter,
        )
        .await?;
    Ok(Json(ElectionListResponse {
        committee_sessions,
        elections,
    }))
}

#[derive(Debug, Deserialize, PartialEq, Serialize, ToSchema)]
pub enum KeypairReminder {
    Dismissable,
    NonDismissable,
}

async fn get_show_keypair_reminder(
    conn: &mut SqliteConnection,
    election: &ElectionWithPoliticalGroups,
) -> Result<Option<KeypairReminder>, sqlx::Error> {
    if !election.committee_category.supports_signing() {
        // Don't show a reminder if signing is not supported
        return Ok(None);
    }

    signing_keypair_repo::get_show_reminder(conn, election.id)
        .await
        .map(|show_reminder| match show_reminder {
            // Certificate is generated and reminder should be shown dismissable
            Some(true) => Some(KeypairReminder::Dismissable),
            // Certificate is generated and reminder is dismissed
            Some(false) => None,
            // Certificate is not generated yet, so the reminder should be shown non-dismissable
            None => Some(KeypairReminder::NonDismissable),
        })
}

/// Get election details including the election's candidate list (political groups),
/// its polling stations and the current committee session and its investigations
#[utoipa::path(
    get,
    path = "/api/elections/{election_id}",
    responses(
        (status = 200, description = "Election", body = ElectionDetailsResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 404, description = "Not found", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse),
    ),
    params(
        ("election_id" = ElectionId, description = "Election database id"),
    ),
)]
pub async fn election_details(
    user: User,
    State(pool): State<SqlitePool>,
    Path(election_id): Path<ElectionId>,
) -> Result<Json<ElectionDetailsResponse>, APIError> {
    let mut conn = pool.acquire().await?;
    let election = election_repo::get(&mut conn, election_id).await?;
    user.role().is_authorized(election.committee_category)?;

    let committee_sessions =
        committee_session_repo::get_election_committee_session_list(&mut conn, election_id).await?;
    let current_committee_session = committee_sessions
        .first()
        .expect("There is always one committee session")
        .clone();
    let session_pss =
        list_polling_stations_for_session(&mut conn, &current_committee_session).await?;
    let investigations = session_pss.investigations();
    let polling_stations = session_pss.into_responses(election_id);
    let show_keypair_reminder = get_show_keypair_reminder(&mut conn, &election).await?;

    Ok(Json(ElectionDetailsResponse {
        current_committee_session,
        committee_sessions,
        election,
        polling_stations,
        investigations,
        show_keypair_reminder,
    }))
}

/// Change the number of voters of an [Election].
#[utoipa::path(
    put,
    path = "/api/elections/{election_id}/voters",
    request_body = ElectionNumberOfVotersChangeRequest,
    responses(
        (status = 204, description = "Election number of voters changed successfully"),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 404, description = "Election not found", body = ErrorResponse),
        (status = 409, description = "Request cannot be completed", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse),
    ),
    params(
        ("election_id" = ElectionId, description = "Election database id"),
    ),
)]
pub async fn election_number_of_voters_change(
    user: User,
    State(pool): State<SqlitePool>,
    audit_service: AuditService,
    Path(election_id): Path<ElectionId>,
    Json(request): Json<ElectionNumberOfVotersChangeRequest>,
) -> Result<StatusCode, APIError> {
    let mut tx = pool.begin_immediate().await?;

    let election = election_repo::get(&mut tx, election_id).await?;
    user.role().is_authorized(election.committee_category)?;

    // HSB and CSB elections derive their voter count from their subcommittees.
    if !election.committee_category.has_polling_stations() {
        return Err(AuthenticationError::Forbidden.into());
    }

    let current_committee_session =
        committee_session_repo::get_election_committee_session(&mut tx, election_id).await?;

    // Only allow if this is a first and not yet started committee session
    if !current_committee_session.is_next_session()
        && (current_committee_session.status == CommitteeSessionStatus::Created
            || current_committee_session.status == CommitteeSessionStatus::InPreparation)
    {
        let election =
            election_repo::change_number_of_voters(&mut tx, election_id, request.number_of_voters)
                .await?;

        audit_service
            .log(
                &mut tx,
                &ElectionUpdatedAuditData(election.clone().into()),
                None,
            )
            .await?;

        tx.commit().await?;

        Ok(StatusCode::NO_CONTENT)
    } else {
        tx.rollback().await?;

        Err(CommitteeSessionError::InvalidCommitteeSessionStatus.into())
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, ToSchema)]
#[serde(tag = "committee_category")]
pub enum ElectionCreationValidateRequest {
    GSB(GSBElectionCreationValidateRequest),
    NBSB(NBSBElectionCreationValidateRequest),
    HSB(HSBElectionCreationValidateRequest),
    CSB(CSBElectionCreationValidateRequest),
}

#[derive(Debug, Deserialize, Serialize, Clone, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct GSBElectionCreationValidateRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Option<Vec<String>>, nullable = false)]
    election_hash: Option<[String; crate::eml::hash::CHUNK_COUNT]>,
    election_data: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Option<Vec<String>>, nullable = false)]
    candidate_hash: Option<[String; crate::eml::hash::CHUNK_COUNT]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    candidate_data: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    polling_station_data: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    counting_method: Option<VoteCountingMethod>,

    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    number_of_voters: Option<u32>,

    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    polling_station_file_name: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    selected_region: Option<RegionKey>,
}

#[derive(Debug, Deserialize, Serialize, Clone, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct NBSBElectionCreationValidateRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Option<Vec<String>>, nullable = false)]
    election_hash: Option<[String; crate::eml::hash::CHUNK_COUNT]>,
    election_data: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Option<Vec<String>>, nullable = false)]
    candidate_hash: Option<[String; crate::eml::hash::CHUNK_COUNT]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    candidate_data: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    polling_station_data: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    number_of_voters: Option<u32>,

    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    polling_station_file_name: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, Clone, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct HSBElectionCreationValidateRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Option<Vec<String>>, nullable = false)]
    election_hash: Option<[String; crate::eml::hash::CHUNK_COUNT]>,
    election_data: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Option<Vec<String>>, nullable = false)]
    candidate_hash: Option<[String; crate::eml::hash::CHUNK_COUNT]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    candidate_data: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    selected_region: Option<RegionKey>,
}

#[derive(Debug, Deserialize, Serialize, Clone, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CSBElectionCreationValidateRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Option<Vec<String>>, nullable = false)]
    election_hash: Option<[String; crate::eml::hash::CHUNK_COUNT]>,
    election_data: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Option<Vec<String>>, nullable = false)]
    candidate_hash: Option<[String; crate::eml::hash::CHUNK_COUNT]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    candidate_data: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, Clone, ToSchema)]
#[serde(tag = "committee_category")]
pub enum ElectionDefinitionValidateResponse {
    GSB(GSBElectionDefinitionValidateResponse),
    NBSB(NBSBElectionDefinitionValidateResponse),
    HSB(HSBElectionDefinitionValidateResponse),
    CSB(CSBElectionDefinitionValidateResponse),
}

#[derive(Debug, Deserialize, Serialize, Clone, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct GSBElectionDefinitionValidateResponse {
    hash: RedactedEmlHash,
    election: NewElection,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    polling_stations: Option<Vec<PollingStationRequest>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub polling_station_definition_matches_election: Option<bool>,
    number_of_voters: u32,
    gsb_list: Vec<RegionDetails>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    hsb_list: Option<Vec<RegionDetails>>,
}

#[derive(Debug, Deserialize, Serialize, Clone, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct NBSBElectionDefinitionValidateResponse {
    hash: RedactedEmlHash,
    election: NewElection,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    polling_stations: Option<Vec<PollingStationRequest>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub polling_station_definition_matches_election: Option<bool>,
    number_of_voters: u32,
}

#[derive(Debug, Deserialize, Serialize, Clone, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct HSBElectionDefinitionValidateResponse {
    hash: RedactedEmlHash,
    election: NewElection,
}

#[derive(Debug, Deserialize, Serialize, Clone, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CSBElectionDefinitionValidateResponse {
    hash: RedactedEmlHash,
    election: NewElection,
}

/// Uploads election definition, validates it and returns the associated election data and
/// a redacted hash, to be filled by the administrator.
#[utoipa::path(
    post,
    path = "/api/elections/import/validate",
    request_body = ElectionCreationValidateRequest,
    responses(
        (status = 200, description = "Election validated", body = ElectionDefinitionValidateResponse),
        (status = 400, description = "Bad request", body = ErrorResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse),
    ),
)]
pub async fn election_import_validate(
    Json(request): Json<ElectionCreationValidateRequest>,
) -> Result<Json<ElectionDefinitionValidateResponse>, APIError> {
    match request {
        ElectionCreationValidateRequest::GSB(edu) => validate_gsb_election(&edu),
        ElectionCreationValidateRequest::NBSB(edu) => validate_nbsb_election(&edu),
        ElectionCreationValidateRequest::HSB(edu) => validate_hsb_election(&edu),
        ElectionCreationValidateRequest::CSB(edu) => validate_csb_election(&edu),
    }
}

/// Validate a GSB election
fn validate_gsb_election(
    edu: &GSBElectionCreationValidateRequest,
) -> Result<Json<ElectionDefinitionValidateResponse>, APIError> {
    check_hash(edu.election_data.as_bytes(), edu.election_hash.as_ref())?;
    if let Some(ref data) = edu.candidate_data {
        check_hash(data.as_bytes(), edu.candidate_hash.as_ref())?;
    }

    let mut hash = RedactedEmlHash::from(edu.election_data.as_bytes());
    let (mut election, election_tree_details) = parse_election_candidates_eml(
        &edu.election_data,
        Some((CommitteeCategory::GSB, edu.selected_region)),
        true,
        edu.candidate_data.as_deref(),
    )?;

    if let Some(ref data) = edu.candidate_data {
        hash = RedactedEmlHash::from(data.as_bytes());
    }

    if let Some(cm) = edu.counting_method {
        election.counting_method = Some(cm);
    }

    // parse and validate polling stations, and update number of voters
    let polling_stations;
    let mut polling_station_definition_matches_election = None;
    let mut number_of_voters = 0;
    if let Some(data) = &edu.polling_station_data {
        if edu.polling_station_file_name.is_none() {
            return Err(APIError::EmlImportError(EMLImportError::MissingFileName));
        }

        let eml = parse_polling_stations_eml_str(data)?;
        let election_identifier = election_identifier_from_eml(&eml)?;
        polling_stations = Some(polling_stations_from_eml(&eml, CommitteeCategory::GSB)?);
        number_of_voters = number_of_voters_from_polling_stations_eml(&eml)?;
        polling_station_definition_matches_election =
            Some(election_identifier.matches_new_election(&election));
    } else {
        polling_stations = None;
    }

    if let Some(nov) = edu.number_of_voters {
        number_of_voters = nov;
    }

    let gsb_list: Vec<RegionDetails> = election_tree_details
        .get_committees(CommitteeCategory::GSB)
        .iter()
        .map(|c| c.responsible_region.clone())
        .collect();

    let hsb_list: Vec<RegionDetails> = election_tree_details
        .get_committees(CommitteeCategory::HSB)
        .iter()
        .map(|c| c.responsible_region.clone())
        .collect();

    Ok(Json(ElectionDefinitionValidateResponse::GSB(
        GSBElectionDefinitionValidateResponse {
            hash,
            election,
            polling_stations,
            number_of_voters,
            polling_station_definition_matches_election,
            gsb_list,
            // Convert empty list to None
            hsb_list: (!hsb_list.is_empty()).then_some(hsb_list),
        },
    )))
}

/// Validate an NBSB election
fn validate_nbsb_election(
    edu: &NBSBElectionCreationValidateRequest,
) -> Result<Json<ElectionDefinitionValidateResponse>, APIError> {
    check_hash(edu.election_data.as_bytes(), edu.election_hash.as_ref())?;
    if let Some(ref data) = edu.candidate_data {
        check_hash(data.as_bytes(), edu.candidate_hash.as_ref())?;
    }

    let mut hash = RedactedEmlHash::from(edu.election_data.as_bytes());
    let (election, _) = parse_election_candidates_eml(
        &edu.election_data,
        Some((CommitteeCategory::NBSB, None)),
        false,
        edu.candidate_data.as_deref(),
    )?;

    if let Some(ref data) = edu.candidate_data {
        hash = RedactedEmlHash::from(data.as_bytes());
    }

    // parse and validate polling stations, and update number of voters
    let polling_stations;
    let mut polling_station_definition_matches_election = None;
    let mut number_of_voters = 0;
    if let Some(data) = &edu.polling_station_data {
        if edu.polling_station_file_name.is_none() {
            return Err(APIError::EmlImportError(EMLImportError::MissingFileName));
        }

        let eml = parse_polling_stations_eml_str(data)?;
        let election_identifier = election_identifier_from_eml(&eml)?;
        polling_stations = Some(polling_stations_from_eml(&eml, CommitteeCategory::NBSB)?);
        // TODO: The number of voters is always 0 in the polling station file with postal polling stations, remove?
        number_of_voters = number_of_voters_from_polling_stations_eml(&eml)?;
        polling_station_definition_matches_election =
            Some(election_identifier.matches_new_election(&election));
    } else {
        polling_stations = None;
    }

    if let Some(nov) = edu.number_of_voters {
        number_of_voters = nov;
    }

    Ok(Json(ElectionDefinitionValidateResponse::NBSB(
        NBSBElectionDefinitionValidateResponse {
            hash,
            election,
            polling_stations,
            number_of_voters,
            polling_station_definition_matches_election,
        },
    )))
}

fn validate_hsb_election(
    edu: &HSBElectionCreationValidateRequest,
) -> Result<Json<ElectionDefinitionValidateResponse>, APIError> {
    check_hash(edu.election_data.as_bytes(), edu.election_hash.as_ref())?;
    if let Some(ref data) = edu.candidate_data {
        check_hash(data.as_bytes(), edu.candidate_hash.as_ref())?;
    }

    let mut hash = RedactedEmlHash::from(edu.election_data.as_bytes());
    let (election, _) = parse_election_candidates_eml(
        &edu.election_data,
        Some((CommitteeCategory::HSB, edu.selected_region)),
        false,
        edu.candidate_data.as_deref(),
    )?;

    match election.category {
        ElectionCategory::HouseOfRepresentatives => {}
        ElectionCategory::Municipal
        | ElectionCategory::WaterAuthority
        | ElectionCategory::Provincial => {
            return Err(EMLImportError::CommitteeCategoryForElectionCategoryNotSupported.into());
        }
    }

    if let Some(ref data) = edu.candidate_data {
        hash = RedactedEmlHash::from(data.as_bytes());
    }

    Ok(Json(ElectionDefinitionValidateResponse::HSB(
        HSBElectionDefinitionValidateResponse { hash, election },
    )))
}

fn validate_csb_election(
    edu: &CSBElectionCreationValidateRequest,
) -> Result<Json<ElectionDefinitionValidateResponse>, APIError> {
    check_hash(edu.election_data.as_bytes(), edu.election_hash.as_ref())?;
    if let Some(ref data) = edu.candidate_data {
        check_hash(data.as_bytes(), edu.candidate_hash.as_ref())?;
    }

    let mut hash = RedactedEmlHash::from(edu.election_data.as_bytes());
    let (election, _) = parse_election_candidates_eml(
        &edu.election_data,
        Some((CommitteeCategory::CSB, None)),
        false,
        edu.candidate_data.as_deref(),
    )?;
    match election.category {
        ElectionCategory::Municipal | ElectionCategory::WaterAuthority => {}
        // PS & TK CSB support will be implemented later
        ElectionCategory::Provincial | ElectionCategory::HouseOfRepresentatives => {
            return Err(EMLImportError::CommitteeCategoryForElectionCategoryNotSupported.into());
        }
    }

    if let Some(ref data) = edu.candidate_data {
        hash = RedactedEmlHash::from(data.as_bytes());
    }

    Ok(Json(ElectionDefinitionValidateResponse::CSB(
        CSBElectionDefinitionValidateResponse { hash, election },
    )))
}

#[derive(Debug, Deserialize, Serialize, Clone, ToSchema)]
#[serde(tag = "committee_category")]
pub enum ElectionCreationRequest {
    GSB(GSBElectionCreationRequest),
    NBSB(NBSBElectionCreationRequest),
    HSB(HSBElectionCreationRequest),
    CSB(CSBElectionCreationRequest),
}

#[derive(Debug, Deserialize, Serialize, Clone, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct GSBElectionCreationRequest {
    election_hash: [String; crate::eml::hash::CHUNK_COUNT],
    election_data: String,
    candidate_hash: [String; crate::eml::hash::CHUNK_COUNT],
    candidate_data: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    polling_station_data: Option<String>,
    counting_method: VoteCountingMethod,
    number_of_voters: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    polling_station_file_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    selected_region: Option<RegionKey>,
}

#[derive(Debug, Deserialize, Serialize, Clone, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct NBSBElectionCreationRequest {
    election_hash: [String; crate::eml::hash::CHUNK_COUNT],
    election_data: String,
    candidate_hash: [String; crate::eml::hash::CHUNK_COUNT],
    candidate_data: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    polling_station_data: Option<String>,
    number_of_voters: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    polling_station_file_name: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, Clone, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct HSBElectionCreationRequest {
    election_hash: [String; crate::eml::hash::CHUNK_COUNT],
    election_data: String,
    candidate_hash: [String; crate::eml::hash::CHUNK_COUNT],
    candidate_data: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    selected_region: Option<RegionKey>,
}

#[derive(Debug, Deserialize, Serialize, Clone, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CSBElectionCreationRequest {
    election_hash: [String; crate::eml::hash::CHUNK_COUNT],
    election_data: String,
    candidate_hash: [String; crate::eml::hash::CHUNK_COUNT],
    candidate_data: String,
}

async fn create_election(
    conn: &mut SqliteConnection,
    audit_service: &AuditService,
    new_election: NewElection,
    election_data_hash: [String; 16],
    candidate_data_hash: [String; 16],
) -> Result<ElectionWithPoliticalGroups, APIError> {
    let election = election_repo::create(conn, new_election).await?;
    let message = format!(
        "Election file hash: {}, candidates file hash: {}",
        election_data_hash.join(" "),
        candidate_data_hash.join(" ")
    );
    audit_service
        .log(
            conn,
            &ElectionCreatedAuditData(Election::from(election.clone()).into()),
            Some(message),
        )
        .await?;
    Ok(election)
}

/// Uploads election definition, validates it, saves it to the database, and returns the created election
#[utoipa::path(
    post,
    path = "/api/elections/import",
    request_body = ElectionCreationRequest,
    responses(
        (status = 201, description = "Election imported", body = ElectionWithPoliticalGroups),
        (status = 400, description = "Bad request", body = ErrorResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse),
    ),
)]
pub async fn election_import(
    State(pool): State<SqlitePool>,
    audit_service: AuditService,
    Json(request): Json<ElectionCreationRequest>,
) -> Result<(StatusCode, Json<ElectionWithPoliticalGroups>), APIError> {
    match request {
        ElectionCreationRequest::GSB(edu) => import_gsb_election(edu, &pool, &audit_service).await,
        ElectionCreationRequest::NBSB(edu) => {
            import_nbsb_election(edu, &pool, &audit_service).await
        }
        ElectionCreationRequest::HSB(edu) => import_hsb_election(edu, &pool, &audit_service).await,
        ElectionCreationRequest::CSB(edu) => import_csb_election(edu, &pool, &audit_service).await,
    }
}

async fn import_gsb_election(
    edu: GSBElectionCreationRequest,
    pool: &SqlitePool,
    audit_service: &AuditService,
) -> Result<(StatusCode, Json<ElectionWithPoliticalGroups>), APIError> {
    let election_data_hash = check_hash(edu.election_data.as_bytes(), Some(&edu.election_hash))?;
    let candidate_data_hash = check_hash(edu.candidate_data.as_bytes(), Some(&edu.candidate_hash))?;

    let (mut new_election, _) = parse_election_candidates_eml(
        &edu.election_data,
        Some((CommitteeCategory::GSB, edu.selected_region)),
        false,
        Some(&edu.candidate_data),
    )?;

    // Validate polling stations
    if let Some(polling_station_data) = edu.polling_station_data.as_ref() {
        if edu.polling_station_file_name.is_none() {
            return Err(APIError::EmlImportError(EMLImportError::MissingFileName));
        }
        polling_stations_from_eml_str(polling_station_data, CommitteeCategory::GSB)?;
    }

    new_election.counting_method = Some(edu.counting_method);
    new_election.number_of_voters = edu.number_of_voters;

    let mut tx = pool.begin_immediate().await?;
    let election = create_election_with_committee_session(
        &mut tx,
        audit_service,
        new_election,
        &[],
        election_data_hash,
        candidate_data_hash,
    )
    .await?;

    if let Some(polling_station_data) = edu.polling_station_data {
        let polling_stations_request = PollingStationsRequest {
            file_name: edu
                .polling_station_file_name
                .ok_or(EMLImportError::MissingFileName)?,
            polling_stations: polling_station_data,
        };
        create_imported_polling_stations(
            &mut tx,
            audit_service.clone(),
            &election,
            polling_stations_request,
        )
        .await?;
    }

    tx.commit().await?;

    Ok((StatusCode::CREATED, Json(election)))
}

async fn import_nbsb_election(
    edu: NBSBElectionCreationRequest,
    pool: &SqlitePool,
    audit_service: &AuditService,
) -> Result<(StatusCode, Json<ElectionWithPoliticalGroups>), APIError> {
    let election_data_hash = check_hash(edu.election_data.as_bytes(), Some(&edu.election_hash))?;
    let candidate_data_hash = check_hash(edu.candidate_data.as_bytes(), Some(&edu.candidate_hash))?;

    let (mut new_election, _) = parse_election_candidates_eml(
        &edu.election_data,
        Some((CommitteeCategory::NBSB, None)),
        false,
        Some(&edu.candidate_data),
    )?;

    // Validate polling stations
    if let Some(polling_station_data) = edu.polling_station_data.as_ref() {
        if edu.polling_station_file_name.is_none() {
            return Err(APIError::EmlImportError(EMLImportError::MissingFileName));
        }
        polling_stations_from_eml_str(polling_station_data, CommitteeCategory::NBSB)?;
    }

    new_election.number_of_voters = edu.number_of_voters;

    let mut tx = pool.begin_immediate().await?;
    let election = create_election_with_committee_session(
        &mut tx,
        audit_service,
        new_election,
        &[],
        election_data_hash,
        candidate_data_hash,
    )
    .await?;

    if let Some(polling_station_data) = edu.polling_station_data {
        let polling_stations_request = PollingStationsRequest {
            file_name: edu
                .polling_station_file_name
                .ok_or(EMLImportError::MissingFileName)?,
            polling_stations: polling_station_data,
        };
        create_imported_polling_stations(
            &mut tx,
            audit_service.clone(),
            &election,
            polling_stations_request,
        )
        .await?;
    }

    tx.commit().await?;

    Ok((StatusCode::CREATED, Json(election)))
}

async fn import_hsb_election(
    edu: HSBElectionCreationRequest,
    pool: &SqlitePool,
    audit_service: &AuditService,
) -> Result<(StatusCode, Json<ElectionWithPoliticalGroups>), APIError> {
    let election_data_hash = check_hash(edu.election_data.as_bytes(), Some(&edu.election_hash))?;
    let candidate_data_hash = check_hash(edu.candidate_data.as_bytes(), Some(&edu.candidate_hash))?;

    let (new_election, election_tree_details) = parse_election_candidates_eml(
        &edu.election_data,
        Some((CommitteeCategory::HSB, edu.selected_region)),
        false,
        Some(&edu.candidate_data),
    )?;

    match new_election.category {
        ElectionCategory::HouseOfRepresentatives => {}
        // PS support will be implemented later
        ElectionCategory::Provincial
        | ElectionCategory::WaterAuthority
        | ElectionCategory::Municipal => {
            return Err(EMLImportError::CommitteeCategoryForElectionCategoryNotSupported.into());
        }
    }

    let sub_committees = if let Some(region_key) = edu.selected_region {
        election_tree_details
            .get_subcommittees(region_key)
            .into_iter()
            // Only GSBs are entered by a HSB, not the NBSB
            .filter(|c| c.category == CommitteeCategory::GSB)
            .collect::<Vec<_>>()
    } else {
        vec![]
    };

    let mut tx = pool.begin_immediate().await?;
    let election = create_election_with_committee_session(
        &mut tx,
        audit_service,
        new_election,
        &sub_committees,
        election_data_hash,
        candidate_data_hash,
    )
    .await?;
    tx.commit().await?;

    Ok((StatusCode::CREATED, Json(election)))
}

async fn import_csb_election(
    edu: CSBElectionCreationRequest,
    pool: &SqlitePool,
    audit_service: &AuditService,
) -> Result<(StatusCode, Json<ElectionWithPoliticalGroups>), APIError> {
    let election_data_hash = check_hash(edu.election_data.as_bytes(), Some(&edu.election_hash))?;
    let candidate_data_hash = check_hash(edu.candidate_data.as_bytes(), Some(&edu.candidate_hash))?;

    let (new_election, election_tree_details) = parse_election_candidates_eml(
        &edu.election_data,
        Some((CommitteeCategory::CSB, None)),
        false,
        Some(&edu.candidate_data),
    )?;

    match new_election.category {
        ElectionCategory::Municipal | ElectionCategory::WaterAuthority => {}
        // PS & TK CSB support will be implemented later
        ElectionCategory::Provincial | ElectionCategory::HouseOfRepresentatives => {
            return Err(EMLImportError::CommitteeCategoryForElectionCategoryNotSupported.into());
        }
    }

    let mut tx = pool.begin_immediate().await?;
    let election = create_election_with_committee_session(
        &mut tx,
        audit_service,
        new_election,
        election_tree_details.get_committees(CommitteeCategory::GSB),
        election_data_hash,
        candidate_data_hash,
    )
    .await?;

    tx.commit().await?;

    Ok((StatusCode::CREATED, Json(election)))
}

/// Check if the user's entered hash matches the hash of given data
pub fn check_hash(
    data: &[u8],
    user_hash: Option<&[String; crate::eml::hash::CHUNK_COUNT]>,
) -> Result<[String; crate::eml::hash::CHUNK_COUNT], APIError> {
    let computed = EmlHash::from(data).chunks;
    if let Some(user_hash) = user_hash
        && *user_hash != computed
    {
        return Err(APIError::InvalidHashError);
    }
    Ok(computed)
}

/// Parse EML_NL 110 election definition and EML_NL 230 candidate list into a [`NewElection`]
fn parse_election_candidates_eml(
    election_eml_data: &str,
    selected_committee: Option<(CommitteeCategory, Option<RegionKey>)>,
    fallback_to_csb: bool,
    candidate_eml_data: Option<&str>,
) -> Result<(NewElection, ElectionTreeDetails), APIError> {
    let (mut election, election_tree) =
        NewElection::from_eml_str(election_eml_data, selected_committee, fallback_to_csb)?;

    // Committees concerning all districts are not supported yet.
    // When `fallback_to_csb` is true, we allow it so that the list
    // of GSBs can be shown.
    if election.district == CommitteeDistrict::All && !fallback_to_csb {
        return Err(APIError::EmlImportError(
            EMLImportError::UnsupportedDistrictElection,
        ));
    }

    if let Some(candidate_eml_data) = candidate_eml_data {
        let district = election.district.clone();
        election.add_candidates_from_eml_str(candidate_eml_data, &district)?;
    }

    Ok((election, election_tree))
}

/// Create an election with a committee session
async fn create_election_with_committee_session(
    tx: &mut SqliteConnection,
    audit_service: &AuditService,
    new_election: NewElection,
    sub_committees: &[CommitteeDetails],
    election_data_hash: [String; 16],
    candidate_data_hash: [String; 16],
) -> Result<ElectionWithPoliticalGroups, APIError> {
    let election = create_election(
        tx,
        audit_service,
        new_election,
        election_data_hash,
        candidate_data_hash,
    )
    .await?;
    let committee_session = create_committee_session(
        tx,
        audit_service,
        CommitteeSessionCreateRequest {
            number: 1,
            election_id: election.id,
        },
    )
    .await?;

    create_sub_committees(tx, committee_session.id, sub_committees).await?;

    // CSB and HSB elections have sub committees created at import time, so they can
    // go straight to InPreparation.
    if matches!(
        election.committee_category,
        CommitteeCategory::CSB | CommitteeCategory::HSB
    ) {
        let committee_session = committee_session_repo::change_status(
            tx,
            committee_session.id,
            CommitteeSessionStatus::InPreparation,
        )
        .await?;
        audit_service
            .log(
                tx,
                &crate::service::CommitteeSessionUpdatedAuditData(committee_session.into()),
                None,
            )
            .await?;
    }

    Ok(election)
}

/// Create sub electoral committees for CSB elections
async fn create_sub_committees(
    tx: &mut SqliteConnection,
    committee_session_id: CommitteeSessionId,
    sub_committees: &[CommitteeDetails],
) -> Result<(), APIError> {
    for committee in sub_committees {
        let region_number = committee
            .responsible_region
            .key
            .number
            .ok_or(EMLImportError::MissingCommitteeNumber)? as u32;
        create_sub_committee(
            tx,
            committee_session_id,
            NewSubCommittee {
                number: region_number,
                name: committee.responsible_region.name.clone(),
                category: committee.category,
                authority_id: committee.managing_authority_id.clone(),
                authority_name: committee.managing_authority_name(),
            },
        )
        .await?;
    }
    Ok(())
}

impl From<EMLImportError> for APIError {
    fn from(err: EMLImportError) -> Self {
        APIError::EmlImportError(err)
    }
}

impl From<EMLError> for APIError {
    fn from(err: EMLError) -> Self {
        APIError::EmlError(err)
    }
}

#[cfg(test)]
mod tests {
    use std::assert_matches;

    use axum::{
        Json,
        extract::{Path, State},
        response::{IntoResponse, Response},
    };
    use test_log::test;

    use super::*;
    use crate::{
        api::{
            election::handlers::data_entry_import::{
                DataEntryImportRequest, DataEntryImportValidateRequest, election_data_entry_import,
                election_data_entry_import_validate,
            },
            tests::{
                assert_committee_category_authorization_err,
                assert_committee_category_authorization_ok,
            },
        },
        domain::election::RegionCategory,
        eml::committees::NBSB_REGION_NUMBER,
        repository::user_repo::UserId,
    };

    mod get_show_keypair_reminder {
        use test_log::test;

        use super::*;
        use crate::repository::{election_repo::get, signing_keypair_repo::set_show_reminder};

        #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_9_csb"))))]
        async fn none_when_signing_not_supported(pool: SqlitePool) {
            let mut conn = pool.acquire().await.unwrap();
            let election = get(&mut conn, ElectionId::from(9)).await.unwrap();
            let show_reminder = get_show_keypair_reminder(&mut conn, &election)
                .await
                .unwrap();
            assert_eq!(show_reminder, None);
        }

        #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_1"))))]
        async fn non_dismissable_when_certificate_not_generated(pool: SqlitePool) {
            let mut conn = pool.acquire().await.unwrap();
            let election = get(&mut conn, ElectionId::from(1)).await.unwrap();
            let show_reminder = get_show_keypair_reminder(&mut conn, &election)
                .await
                .unwrap();
            assert_eq!(show_reminder, Some(KeypairReminder::NonDismissable));
        }

        #[test(sqlx::test(fixtures(
            path = "../../fixtures",
            scripts("election_1", "signing_keypair")
        )))]
        async fn dismissable_when_certificate_generated(pool: SqlitePool) {
            let mut conn = pool.acquire().await.unwrap();
            let election = get(&mut conn, ElectionId::from(1)).await.unwrap();
            let show_reminder = get_show_keypair_reminder(&mut conn, &election)
                .await
                .unwrap();
            assert_eq!(show_reminder, Some(KeypairReminder::Dismissable));
        }

        #[test(sqlx::test(fixtures(
            path = "../../fixtures",
            scripts("election_1", "signing_keypair")
        )))]
        async fn none_when_dismissed(pool: SqlitePool) {
            let mut conn = pool.acquire().await.unwrap();
            let election = get(&mut conn, ElectionId::from(1)).await.unwrap();
            set_show_reminder(&mut conn, election.id, false)
                .await
                .unwrap();
            let show_reminder = get_show_keypair_reminder(&mut conn, &election)
                .await
                .unwrap();
            assert_eq!(show_reminder, None);
        }
    }

    async fn call_handlers(
        pool: SqlitePool,
        coordinator_role: Role,
    ) -> Vec<(&'static str, Response)> {
        let user = User::test_user(coordinator_role, UserId::from(1));
        let audit = AuditService::new(Some(user.clone()), None);
        let election_id = ElectionId::from(2);
        let import_hash = std::array::from_fn(|_| String::new());

        #[rustfmt::skip]
        let results = vec![
            ("details", election_details(user.clone(), State(pool.clone()), Path(election_id)).await.into_response()),
            ("voters", election_number_of_voters_change(user.clone(), State(pool.clone()), audit.clone(), Path(election_id), Json(ElectionNumberOfVotersChangeRequest { number_of_voters: 1000 })).await.into_response()),
            ("import_validate", election_data_entry_import_validate(user.clone(), State(pool.clone()), Path(election_id), DataEntryImportValidateRequest { hash: None, data: vec![] }).await.into_response()),
            ("import", election_data_entry_import(user.clone(), State(pool.clone()), Path(election_id), audit, DataEntryImportRequest { hash: import_hash, data: vec![] }).await.into_response()),
        ];
        results
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
    async fn test_committee_category_authorization_err(pool: SqlitePool) {
        let results = call_handlers(pool.clone(), Role::CoordinatorCSB).await;
        assert_committee_category_authorization_err(results).await;

        let results = call_handlers(pool, Role::CoordinatorHSB).await;
        assert_committee_category_authorization_err(results).await;
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
    async fn test_committee_category_authorization_ok(pool: SqlitePool) {
        let results = call_handlers(pool, Role::CoordinatorGSB).await;
        assert_committee_category_authorization_ok(results);
    }

    #[test(sqlx::test(fixtures(
        path = "../../fixtures",
        scripts("election_14_hsb_tk", "election_16_nbsb")
    )))]
    async fn test_number_of_voters_change_committee_category(pool: SqlitePool) {
        for (role, election_id, expected_status) in [
            (Role::CoordinatorNBSB, 16, StatusCode::NO_CONTENT),
            (Role::CoordinatorHSB, 14, StatusCode::FORBIDDEN),
        ] {
            let user = User::test_user(role, UserId::from(1));
            let audit = AuditService::new(Some(user.clone()), None);
            let response = election_number_of_voters_change(
                user,
                State(pool.clone()),
                audit,
                Path(ElectionId::from(election_id)),
                Json(ElectionNumberOfVotersChangeRequest {
                    number_of_voters: 1000,
                }),
            )
            .await
            .into_response();
            assert_eq!(response.status(), expected_status, "{role:?}");
        }
    }

    #[test]
    fn test_gsb_election_excludes_nbsb() {
        let request = GSBElectionCreationValidateRequest {
            election_hash: None,
            election_data: include_str!("../eml/tests/eml110a_test_TK.eml.xml").to_string(),
            candidate_hash: None,
            candidate_data: None,
            polling_station_data: None,
            counting_method: None,
            number_of_voters: None,
            polling_station_file_name: None,
            selected_region: None,
        };

        let Json(ElectionDefinitionValidateResponse::GSB(response)) =
            validate_gsb_election(&request).unwrap()
        else {
            panic!("should be a GSB response");
        };
        let numbers: Vec<_> = response.gsb_list.iter().map(|r| r.key.number).collect();
        assert_eq!(numbers, [Some(123), Some(124), Some(125), Some(126)]);
    }

    /// The NBSB is not a GSB, so creating a GSB election for it fails
    #[test]
    fn test_parse_election_candidates_eml_gsb_rejects_nbsb() {
        let nbsb_key = RegionKey {
            category: RegionCategory::Municipality,
            number: Some(NBSB_REGION_NUMBER),
        };
        assert_matches!(
            parse_election_candidates_eml(
                include_str!("../eml/tests/eml110a_test_TK.eml.xml"),
                Some((CommitteeCategory::GSB, Some(nbsb_key))),
                false,
                None,
            ),
            Err(APIError::EmlImportError(EMLImportError::UnknownCommittee))
        );
    }
}
