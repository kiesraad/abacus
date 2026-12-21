use axum::{
    Json,
    extract::{FromRequest, Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{SqliteConnection, SqlitePool};
use strum::VariantArray;
use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::{
    APIError, AppState, SqlitePoolExt,
    api::middleware::authentication::{RouteAuthorization, error::AuthenticationError},
    domain::{
        committee_session::{CommitteeSession, CommitteeSessionError},
        committee_session_status::CommitteeSessionStatus,
        data_entry::{
            ClientState, DataEntryId, DataEntryOrigin, DataEntryRow, DataEntrySource,
            DataEntrySourceContext, DataEntryStatus, DataEntryStatusName, DataEntryStatusResponse,
            DataEntryTransitionError, DataEntryUpdate, EntriesDifferent,
        },
        election::ElectionId,
        entry_number::EntryNumber,
        investigation::InvestigationStatus,
        polling_station::PollingStationId,
        results::{
            PollingStationResults, Results,
            common_polling_station_results::CommonPollingStationResults,
        },
        role::Role,
        validate::{DataError, ValidateRoot, ValidationResults},
    },
    error::{ErrorReference, ErrorResponse},
    infra::audit_log::{AsAuditEvent, AuditEvent, AuditEventLevel, AuditEventType, AuditService},
    repository::{
        committee_session_repo,
        data_entry_repo::{self},
        election_repo, investigation_repo, polling_station_repo,
        user_repo::{User, UserId},
    },
    service::{
        change_committee_session_status, validate_committee_session_is_current_committee_session,
    },
};

impl From<DataError> for APIError {
    fn from(err: DataError) -> Self {
        APIError::InvalidData(err)
    }
}

impl From<DataEntryTransitionError> for APIError {
    fn from(err: DataEntryTransitionError) -> Self {
        match err {
            DataEntryTransitionError::FirstEntryAlreadyClaimed
            | DataEntryTransitionError::SecondEntryAlreadyClaimed => {
                APIError::Conflict(err.to_string(), ErrorReference::DataEntryAlreadyClaimed)
            }
            DataEntryTransitionError::FirstEntryAlreadyFinalised
            | DataEntryTransitionError::SecondEntryAlreadyFinalised => {
                APIError::Conflict(err.to_string(), ErrorReference::DataEntryAlreadyFinalised)
            }
            _ => APIError::Conflict(err.to_string(), ErrorReference::InvalidStateTransition),
        }
    }
}

#[derive(Serialize)]
pub struct DataEntryAuditData {
    pub data_entry_id: DataEntryId,
    pub data_entry_status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data_entry_progress: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_entry_origin: Option<DataEntryOrigin>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub second_entry_user_id: Option<UserId>,
}

impl From<DataEntryRow> for DataEntryAuditData {
    fn from(value: DataEntryRow) -> Self {
        let state = value.state.0;

        Self {
            data_entry_id: value.id,
            data_entry_status: state.status_name().to_string(),
            data_entry_progress: state.get_data_entry_progress().map(|p| format!("{p}%")),
            first_entry_origin: state.get_first_entry_origin(),
            second_entry_user_id: state.get_second_entry_user_id(),
        }
    }
}

#[derive(Serialize)]
struct DataEntryStartedAuditData(pub DataEntryAuditData);
impl AsAuditEvent for DataEntryStartedAuditData {
    const EVENT_TYPE: AuditEventType = AuditEventType::DataEntryStarted;
    const EVENT_LEVEL: AuditEventLevel = AuditEventLevel::Success;
}

#[derive(Serialize)]
struct DataEntrySavedAuditData(pub DataEntryAuditData);
impl AsAuditEvent for DataEntrySavedAuditData {
    const EVENT_TYPE: AuditEventType = AuditEventType::DataEntrySaved;
    const EVENT_LEVEL: AuditEventLevel = AuditEventLevel::Success;
}

#[derive(Serialize)]
struct DataEntryResumedAuditData(pub DataEntryAuditData);
impl AsAuditEvent for DataEntryResumedAuditData {
    const EVENT_TYPE: AuditEventType = AuditEventType::DataEntryResumed;
    const EVENT_LEVEL: AuditEventLevel = AuditEventLevel::Success;
}

#[derive(Serialize)]
struct DataEntryDeletedAuditData(pub DataEntryAuditData);
impl AsAuditEvent for DataEntryDeletedAuditData {
    const EVENT_TYPE: AuditEventType = AuditEventType::DataEntryDeleted;
    const EVENT_LEVEL: AuditEventLevel = AuditEventLevel::Info;
}
#[derive(Serialize)]
struct DataEntryDiscardedAuditData(pub DataEntryAuditData);
impl AsAuditEvent for DataEntryDiscardedAuditData {
    const EVENT_TYPE: AuditEventType = AuditEventType::DataEntryDiscarded;
    const EVENT_LEVEL: AuditEventLevel = AuditEventLevel::Info;
}
#[derive(Serialize)]
struct DataEntryResetAuditData(pub DataEntryAuditData);
impl AsAuditEvent for DataEntryResetAuditData {
    const EVENT_TYPE: AuditEventType = AuditEventType::DataEntryReset;
    const EVENT_LEVEL: AuditEventLevel = AuditEventLevel::Info;
}

#[derive(Serialize)]
struct DataEntryFinalisedAuditData(pub DataEntryAuditData);
impl AsAuditEvent for DataEntryFinalisedAuditData {
    const EVENT_TYPE: AuditEventType = AuditEventType::DataEntryFinalised;
    const EVENT_LEVEL: AuditEventLevel = AuditEventLevel::Success;
}

/// Response structure for getting data entry results
#[derive(Serialize, Deserialize, ToSchema, Debug)]
#[serde(deny_unknown_fields)]
pub struct ClaimDataEntryResponse {
    pub data: Results,
    #[schema(value_type = Object)]
    pub client_state: Option<serde_json::Value>,
    pub validation_results: ValidationResults,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    #[schema(nullable = false)]
    pub previous_results: Option<CommonPollingStationResults>,
    pub source: DataEntrySource,
    pub status: DataEntryStatusName,
    /// Whether the typist is correcting an entry that was completed before
    pub is_correction: bool,
    /// Fields for which a warning should be shown that a difference should be corrected
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub correction_warnings: Option<Vec<String>>,
}

pub fn router() -> OpenApiRouter<AppState> {
    use Role::*;

    const TYPIST: &[Role] = &[TypistCSB, TypistHSB, TypistGSB, TypistNBSB];
    const COORDINATOR: &[Role] = &[
        CoordinatorCSB,
        CoordinatorHSB,
        CoordinatorGSB,
        CoordinatorNBSB,
    ];
    const ALL_ROLES: &[Role] = Role::VARIANTS;

    OpenApiRouter::default()
        .routes(routes!(data_entry_claim).authorize(TYPIST))
        .routes(routes!(data_entry_save).authorize(TYPIST))
        .routes(routes!(data_entry_discard).authorize(TYPIST))
        .routes(routes!(data_entry_finalise).authorize(TYPIST))
        .routes(routes!(data_entry_reset).authorize(COORDINATOR))
        .routes(routes!(data_entry_get).authorize(COORDINATOR))
        .routes(routes!(data_entry_resolve_errors).authorize(COORDINATOR))
        .routes(routes!(data_entry_get_differences).authorize(COORDINATOR))
        .routes(routes!(data_entry_resolve_differences).authorize(COORDINATOR))
        .routes(routes!(election_status).authorize(ALL_ROLES))
}

async fn get_authorized_data(
    conn: &mut SqliteConnection,
    data_entry_id: DataEntryId,
    user: &User,
) -> Result<(DataEntrySourceContext, DataEntryStatus), APIError> {
    let context = data_entry_repo::resolve_source(conn, data_entry_id).await?;
    user.role()
        .is_authorized(context.election.committee_category)?;

    let data_entry_status = data_entry_repo::get_status(conn, data_entry_id).await?;
    data_entry_status.verify_results_model(&context.election, &context.committee_session)?;

    // Investigation check: only for polling stations in next sessions
    if let DataEntrySource::PollingStation(ref ps) = context.source
        && context.committee_session.is_next_session()
        && !matches!(
            investigation_repo::get(conn, ps.id()).await,
            Ok(Some(InvestigationStatus::ConcludedWithNewResults(_)))
        )
    {
        return Err(APIError::Conflict(
            "Data entry not allowed, no investigation with corrected results.".to_string(),
            ErrorReference::DataEntryNotAllowed,
        ));
    }

    Ok((context, data_entry_status))
}

async fn validate_and_get_data(
    conn: &mut SqliteConnection,
    data_entry_id: DataEntryId,
    user: &User,
) -> Result<(DataEntrySourceContext, DataEntryStatus), APIError> {
    let (context, data_entry_status) = get_authorized_data(conn, data_entry_id, user).await?;

    // Validate state based on user role
    if user.role().is_typist() {
        if context.committee_session.status == CommitteeSessionStatus::Paused {
            return Err(CommitteeSessionError::CommitteeSessionPaused.into());
        } else if context.committee_session.status != CommitteeSessionStatus::DataEntry {
            return Err(CommitteeSessionError::InvalidCommitteeSessionStatus.into());
        }
    } else if user.role().is_coordinator() {
        if context.committee_session.status != CommitteeSessionStatus::DataEntry
            && context.committee_session.status != CommitteeSessionStatus::Paused
        {
            return Err(CommitteeSessionError::InvalidCommitteeSessionStatus.into());
        }
    } else {
        return Err(AuthenticationError::Forbidden.into());
    }

    Ok((context, data_entry_status))
}

/// Unlink and delete a data entry, without changing the committee session status
pub async fn delete_data_entry(
    conn: &mut SqliteConnection,
    audit_service: &AuditService,
    polling_station_id: PollingStationId,
    data_entry_id: DataEntryId,
) -> Result<(), APIError> {
    polling_station_repo::unlink_data_entry(conn, polling_station_id).await?;
    let data_entry = data_entry_repo::delete(conn, data_entry_id).await?;

    audit_service
        .log(conn, &DataEntryDeletedAuditData(data_entry.into()), None)
        .await?;

    Ok(())
}

pub async fn delete_data_entry_for_polling_station(
    conn: &mut SqliteConnection,
    audit_service: &AuditService,
    committee_session: &CommitteeSession,
    polling_station_id: PollingStationId,
) -> Result<(), APIError> {
    let ps = polling_station_repo::get(conn, polling_station_id).await?;
    let Some(data_entry_id) = ps.data_entry_id() else {
        return Ok(());
    };

    delete_data_entry(conn, audit_service, polling_station_id, data_entry_id).await?;

    if committee_session.status == CommitteeSessionStatus::Completed {
        change_committee_session_status(
            conn,
            committee_session.id,
            CommitteeSessionStatus::DataEntry,
            audit_service.clone(),
        )
        .await?;
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, ToSchema, FromRequest)]
#[from_request(via(axum::Json), rejection(APIError))]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
pub enum ResolveDifferencesAction {
    KeepFirstAndDiscardSecond,
    KeepFirstAndCorrectSecond,
    KeepSecondAndDiscardFirst,
    KeepSecondAndCorrectFirst,
    DiscardBoth,
}

impl ResolveDifferencesAction {
    pub fn audit_event(&self) -> AuditEventType {
        match self {
            ResolveDifferencesAction::KeepFirstAndDiscardSecond => {
                AuditEventType::DataEntryKeptFirst
            }
            ResolveDifferencesAction::KeepFirstAndCorrectSecond => {
                AuditEventType::DataEntryKeptFirstReturnedSecond
            }
            ResolveDifferencesAction::KeepSecondAndDiscardFirst => {
                AuditEventType::DataEntryKeptSecond
            }
            ResolveDifferencesAction::KeepSecondAndCorrectFirst => {
                AuditEventType::DataEntryKeptSecondReturnedFirst
            }
            ResolveDifferencesAction::DiscardBoth => AuditEventType::DataEntryDiscardedBoth,
        }
    }
}

async fn get_previous_results(
    tx: &mut SqliteConnection,
    source: &DataEntrySource,
) -> Result<Option<CommonPollingStationResults>, APIError> {
    let prev_data_entry_id = match source {
        DataEntrySource::PollingStation(ps) => ps.prev_data_entry_id(),
        _ => None,
    };

    // If there is a previous data entry with status definitive
    let previous_results: Option<CommonPollingStationResults> = match prev_data_entry_id {
        Some(prev_id) => match data_entry_repo::get_status(tx, prev_id).await? {
            // Match polling station results only and get the common results
            DataEntryStatus::Definitive(d) => match d.results {
                Results::CSOFirstSession(r) => Some(r.as_common()),
                Results::DSOFirstSession(r) => Some(r.as_common()),
                Results::CSONextSession(r) => Some(r.as_common()),
                Results::DSONextSession(r) => Some(r.as_common()),
                Results::GSB(_) | Results::BSB(_) => None,
            },
            _ => None,
        },
        None => None,
    };

    Ok(previous_results)
}

/// Claim a data entry, returning any existing progress
#[utoipa::path(
    post,
    path = "/api/data_entries/{data_entry_id}/{entry_number}/claim",
    responses(
        (status = 200, description = "Data entry claimed successfully", body = ClaimDataEntryResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 409, description = "Request cannot be completed", body = ErrorResponse),
        (status = 422, description = "Invalid data", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse),
    ),
    params(
        ("data_entry_id" = DataEntryId, description = "Data entry database id"),
        ("entry_number" = u8, description = "Data entry number (first or second data entry)"),
    ),
)]
async fn data_entry_claim(
    user: User,
    State(pool): State<SqlitePool>,
    Path((data_entry_id, entry_number)): Path<(DataEntryId, EntryNumber)>,
    audit_service: AuditService,
) -> Result<Json<ClaimDataEntryResponse>, APIError> {
    let mut tx = pool.begin_immediate().await?;

    let (context, state) = validate_and_get_data(&mut tx, data_entry_id, &user).await?;

    let previous_results = get_previous_results(&mut tx, &context.source).await?;

    let initial = Results::new(
        &context.election,
        &context.committee_session,
        previous_results.as_ref(),
    );

    // Transition to the new state
    let new_state = match entry_number {
        EntryNumber::FirstEntry => state.clone().claim_first_entry(user.id(), initial)?,
        EntryNumber::SecondEntry => state.clone().claim_second_entry(user.id(), initial)?,
    };

    // Validate the state
    let data = new_state
        .get_data()
        .expect("data should be present because data entry is in progress");
    let validation_results = new_state.start_validate(&context.election)?;

    // Save the new data entry state
    let data_entry = data_entry_repo::update(&mut tx, data_entry_id, &new_state).await?;

    match state {
        DataEntryStatus::Empty | DataEntryStatus::FirstEntryFinalised(_) => {
            audit_service
                .log(&mut tx, &DataEntryStartedAuditData(data_entry.into()), None)
                .await?;
        }
        _ => {
            audit_service
                .log(&mut tx, &DataEntryResumedAuditData(data_entry.into()), None)
                .await?;
        }
    }

    let client_state = new_state.get_client_state().map(|v| v.to_owned());

    tx.commit().await?;

    let correction_warnings = match new_state {
        DataEntryStatus::FirstEntryCorrection(_) | DataEntryStatus::SecondEntryCorrection(_) => {
            new_state.compare_entries()
        }
        _ => None,
    };

    Ok(Json(ClaimDataEntryResponse {
        data: data.clone(),
        client_state,
        validation_results,
        previous_results,
        source: context.source,
        status: new_state.status_name(),
        is_correction: new_state.is_correction(),
        correction_warnings,
    }))
}

/// Request structure for saving data entry
#[derive(Serialize, Deserialize, ToSchema, Clone, Debug, FromRequest)]
#[from_request(via(axum::Json), rejection(APIError))]
#[serde(deny_unknown_fields)]
pub struct DataEntry {
    /// Data entry progress between 0 and 100
    #[schema(maximum = 100)]
    pub progress: u8,
    /// Data entry for a polling station
    pub data: Results,
    #[schema(value_type = Object)]
    /// Client state for the data entry (arbitrary JSON)
    pub client_state: ClientState,
}

/// Response structure for saving data entry
#[derive(Serialize, Deserialize, ToSchema, Debug)]
#[serde(deny_unknown_fields)]
pub struct SaveDataEntryResponse {
    pub validation_results: ValidationResults,
}

impl IntoResponse for SaveDataEntryResponse {
    fn into_response(self) -> Response {
        Json(self).into_response()
    }
}

/// Save a data entry
#[utoipa::path(
    post,
    path = "/api/data_entries/{data_entry_id}/{entry_number}",
    request_body = DataEntry,
    responses(
        (status = 200, description = "Data entry saved successfully", body = SaveDataEntryResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 404, description = "Not found", body = ErrorResponse),
        (status = 409, description = "Request cannot be completed", body = ErrorResponse),
        (status = 422, description = "JSON error or invalid data (Unprocessable Content)", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse),
    ),
    params(
        ("data_entry_id" = DataEntryId, description = "Data entry database id"),
        ("entry_number" = u8, description = "Data entry number (first or second data entry)"),
    ),
)]
async fn data_entry_save(
    user: User,
    State(pool): State<SqlitePool>,
    Path((data_entry_id, entry_number)): Path<(DataEntryId, EntryNumber)>,
    audit_service: AuditService,
    data_entry_request: DataEntry,
) -> Result<SaveDataEntryResponse, APIError> {
    let mut tx = pool.begin_immediate().await?;

    let (context, state) = validate_and_get_data(&mut tx, data_entry_id, &user).await?;

    let update = DataEntryUpdate {
        progress: data_entry_request.progress,
        user_id: user.id(),
        entry: data_entry_request.data,
        client_state: data_entry_request.client_state,
    };

    // Transition to the new state
    let new_state = match entry_number {
        EntryNumber::FirstEntry => state.update_first_entry(update)?,
        EntryNumber::SecondEntry => state.update_second_entry(update)?,
    };

    // Validate the state
    let validation_results = new_state.start_validate(&context.election)?;

    // Save the new data entry state
    let data_entry = data_entry_repo::update(&mut tx, data_entry_id, &new_state).await?;

    audit_service
        .log(&mut tx, &DataEntrySavedAuditData(data_entry.into()), None)
        .await?;

    tx.commit().await?;

    Ok(SaveDataEntryResponse { validation_results })
}

/// Discard an in-progress data entry or a correction. Discarding a
/// correction finalises the other entry as the first entry.
#[utoipa::path(
    delete,
    path = "/api/data_entries/{data_entry_id}/{entry_number}",
    responses(
        (status = 204, description = "Data entry discarded successfully"),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 404, description = "Not found", body = ErrorResponse),
        (status = 409, description = "Request cannot be completed", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse),
    ),
    params(
        ("data_entry_id" = DataEntryId, description = "Data entry database id"),
        ("entry_number" = u8, description = "Data entry number (first or second data entry)"),
    ),
)]
async fn data_entry_discard(
    user: User,
    State(pool): State<SqlitePool>,
    Path((data_entry_id, entry_number)): Path<(DataEntryId, EntryNumber)>,
    audit_service: AuditService,
) -> Result<StatusCode, APIError> {
    let mut tx = pool.begin_immediate().await?;

    let (context, state) = validate_and_get_data(&mut tx, data_entry_id, &user).await?;

    let user_id = user.id();
    let new_state = match entry_number {
        EntryNumber::FirstEntry => {
            state.discard_first_entry_in_progress(user_id, &context.election)?
        }
        EntryNumber::SecondEntry => {
            state.discard_second_entry_in_progress(user_id, &context.election)?
        }
    };

    let entry = data_entry_repo::update(&mut tx, data_entry_id, &new_state).await?;

    audit_service
        .log(&mut tx, &DataEntryDiscardedAuditData(entry.into()), None)
        .await?;

    tx.commit().await?;

    Ok(StatusCode::NO_CONTENT)
}

/// Finalise the data entry
#[utoipa::path(
    post,
    path = "/api/data_entries/{data_entry_id}/{entry_number}/finalise",
    responses(
        (status = 200, description = "Data entry finalised successfully", body = DataEntryStatusResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 404, description = "Not found", body = ErrorResponse),
        (status = 409, description = "Request cannot be completed", body = ErrorResponse),
        (status = 422, description = "JSON error or invalid data (Unprocessable Content)", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse),
    ),
    params(
        ("data_entry_id" = DataEntryId, description = "Data entry database id"),
        ("entry_number" = u8, description = "Data entry number (first or second data entry)"),
    ),
)]
async fn data_entry_finalise(
    user: User,
    State(pool): State<SqlitePool>,
    Path((data_entry_id, entry_number)): Path<(DataEntryId, EntryNumber)>,
    audit_service: AuditService,
) -> Result<Json<DataEntryStatusResponse>, APIError> {
    let mut tx = pool.begin_immediate().await?;

    let (context, state) = validate_and_get_data(&mut tx, data_entry_id, &user).await?;

    let user_id = user.id();
    let data_entry = match entry_number {
        EntryNumber::FirstEntry => {
            let new_state = state.finalise_first_entry(&context.election, user_id)?;
            data_entry_repo::update(&mut tx, data_entry_id, &new_state).await?
        }
        EntryNumber::SecondEntry => {
            let new_state = state.finalise_second_entry(&context.election, user_id)?;
            data_entry_repo::update(&mut tx, data_entry_id, &new_state).await?
        }
    };

    audit_service
        .log(
            &mut tx,
            &DataEntryFinalisedAuditData(data_entry.clone().into()),
            None,
        )
        .await?;

    tx.commit().await?;

    Ok(Json(data_entry.into()))
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, ToSchema, FromRequest)]
#[from_request(via(axum::Json), rejection(APIError))]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
pub enum ResolveErrorsAction {
    DiscardFirstEntry,
    ResumeFirstEntry,
}

impl ResolveErrorsAction {
    pub fn audit_event_type(&self) -> AuditEventType {
        match self {
            ResolveErrorsAction::DiscardFirstEntry => AuditEventType::DataEntryDiscardedFirst,
            ResolveErrorsAction::ResumeFirstEntry => AuditEventType::DataEntryReturnedFirst,
        }
    }
}

/// Reset the data entry to empty
#[utoipa::path(
    delete,
    path = "/api/data_entries/{data_entry_id}",
    responses(
        (status = 204, description = "Data entries deleted successfully"),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 404, description = "Not found", body = ErrorResponse),
        (status = 409, description = "Request cannot be completed", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse),
    ),
    params(
        ("data_entry_id" = DataEntryId, description = "Data entry database id"),
    ),
)]
async fn data_entry_reset(
    user: User,
    State(pool): State<SqlitePool>,
    Path(data_entry_id): Path<DataEntryId>,
    audit_service: AuditService,
) -> Result<StatusCode, APIError> {
    let mut tx = pool.begin_immediate().await?;

    let context = data_entry_repo::resolve_source(&mut tx, data_entry_id).await?;
    user.role()
        .is_authorized(context.election.committee_category)?;
    validate_committee_session_is_current_committee_session(
        &mut tx,
        context.committee_session.election_id,
        context.committee_session.id,
    )
    .await?;

    let data_entry = data_entry_repo::get(&mut tx, data_entry_id).await?;

    if data_entry.state.status_name() == DataEntryStatusName::FirstEntryHasErrors
        || data_entry.state.status_name() == DataEntryStatusName::EntriesDifferent
    {
        tx.rollback().await?;

        Err(APIError::Conflict(
            "Data entry cannot be reset.".to_string(),
            ErrorReference::DataEntryCannotBeReset,
        ))
    } else {
        data_entry_repo::update(&mut tx, data_entry_id, &DataEntryStatus::Empty).await?;

        audit_service
            .log(&mut tx, &DataEntryResetAuditData(data_entry.into()), None)
            .await?;

        if context.committee_session.status == CommitteeSessionStatus::Completed {
            change_committee_session_status(
                &mut tx,
                context.committee_session.id,
                CommitteeSessionStatus::DataEntry,
                audit_service,
            )
            .await?;
        }

        tx.commit().await?;

        Ok(StatusCode::NO_CONTENT)
    }
}

#[derive(Serialize, Deserialize, ToSchema, Debug)]
#[serde(deny_unknown_fields)]
pub struct DataEntryGetResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub user_id: Option<UserId>,
    pub data: Results,
    pub status: DataEntryStatusName,
    pub validation_results: ValidationResults,
    pub source: DataEntrySource,
}

/// Get data entry with validation results
#[utoipa::path(
    get,
    path = "/api/data_entries/{data_entry_id}/get",
    responses(
        (status = 200, description = "Data entry with validation results", body = DataEntryGetResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 404, description = "Data entry not found", body = ErrorResponse),
        (status = 409, description = "Request cannot be completed", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse),
    ),
    params(
        ("data_entry_id" = DataEntryId, description = "Data entry database id"),
    ),
)]
#[expect(clippy::too_many_lines, reason = "Written out cases take many lines")]
async fn data_entry_get(
    user: User,
    State(pool): State<SqlitePool>,
    Path(data_entry_id): Path<DataEntryId>,
) -> Result<Json<DataEntryGetResponse>, APIError> {
    use DataEntryStatus::*;

    let mut conn = pool.acquire().await?;
    let (context, state) = get_authorized_data(&mut conn, data_entry_id, &user).await?;
    validate_committee_session_is_current_committee_session(
        &mut conn,
        context.committee_session.election_id,
        context.committee_session.id,
    )
    .await?;

    // Read-only view should stay available in completed state, unlike other handlers
    if !matches!(
        context.committee_session.status,
        CommitteeSessionStatus::DataEntry
            | CommitteeSessionStatus::Paused
            | CommitteeSessionStatus::Completed
    ) {
        return Err(CommitteeSessionError::InvalidCommitteeSessionStatus.into());
    }

    Ok(Json(match state.clone() {
        FirstEntryInProgress(first_entry_in_progress_state) => DataEntryGetResponse {
            user_id: Some(first_entry_in_progress_state.first_entry_user_id),
            data: first_entry_in_progress_state.first_entry,
            status: state.status_name(),
            validation_results: ValidationResults::default(),
            source: context.source,
        },
        FirstEntryCorrection(first_entry_correction_state) => DataEntryGetResponse {
            user_id: Some(first_entry_correction_state.first_entry_user_id),
            data: first_entry_correction_state.first_entry,
            status: state.status_name(),
            validation_results: ValidationResults::default(),
            source: context.source,
        },
        FirstEntryHasErrors(first_entry_has_errors_state) => DataEntryGetResponse {
            user_id: Some(first_entry_has_errors_state.first_entry_user_id),
            data: first_entry_has_errors_state.finalised_first_entry,
            status: state.status_name(),
            validation_results: state.start_validate(&context.election)?,
            source: context.source,
        },
        FirstEntryFinalised(first_entry_finalised_state) => DataEntryGetResponse {
            user_id: match first_entry_finalised_state.first_entry_origin {
                DataEntryOrigin::Import => None,
                DataEntryOrigin::Typist(user_id) => Some(user_id),
            },
            data: first_entry_finalised_state.finalised_first_entry,
            status: state.status_name(),
            validation_results: state.start_validate(&context.election)?,
            source: context.source,
        },
        SecondEntryInProgress(second_entry_in_progress_state) => DataEntryGetResponse {
            user_id: state.get_second_entry_user_id(),
            data: second_entry_in_progress_state.second_entry,
            status: state.status_name(),
            validation_results: ValidationResults::default(),
            source: context.source,
        },
        SecondEntryCorrection(second_entry_correction_state) => DataEntryGetResponse {
            user_id: state.get_second_entry_user_id(),
            data: second_entry_correction_state.second_entry,
            status: state.status_name(),
            validation_results: ValidationResults::default(),
            source: context.source,
        },
        Definitive(definitive_state) => DataEntryGetResponse {
            user_id: None,
            data: definitive_state.results,
            status: state.status_name(),
            validation_results: state.start_validate(&context.election)?,
            source: context.source,
        },
        Empty | EntriesDifferent(_) => Err(APIError::Conflict(
            "Data entry is in the wrong state".to_string(),
            ErrorReference::DataEntryGetNotAllowed,
        ))?,
    }))
}

/// Resolve accepted data entry errors by providing a `ResolveErrorsAction`
#[utoipa::path(
    post,
    path = "/api/data_entries/{data_entry_id}/resolve_errors",
    request_body = ResolveErrorsAction,
    responses(
        (status = 200, description = "Errors resolved successfully", body = DataEntryStatusResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 404, description = "Not found", body = ErrorResponse),
        (status = 409, description = "Request cannot be completed", body = ErrorResponse),
        (status = 422, description = "JSON error or invalid data (Unprocessable Content)", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse),
    ),
    params(
        ("data_entry_id" = DataEntryId, description = "Data entry database id"),
    ),
)]
async fn data_entry_resolve_errors(
    user: User,
    State(pool): State<SqlitePool>,
    Path(data_entry_id): Path<DataEntryId>,
    audit_service: AuditService,
    action: ResolveErrorsAction,
) -> Result<Json<DataEntryStatusResponse>, APIError> {
    let mut tx = pool.begin_immediate().await?;

    let (.., state) = validate_and_get_data(&mut tx, data_entry_id, &user).await?;

    let new_state = match action {
        ResolveErrorsAction::DiscardFirstEntry => state.discard_first_entry_with_errors()?,
        ResolveErrorsAction::ResumeFirstEntry => state.resume_first_entry_with_errors()?,
    };

    let data_entry = data_entry_repo::update(&mut tx, data_entry_id, &new_state).await?;
    let event_type = action.audit_event_type();
    let data = serde_json::to_value(DataEntryAuditData::from(data_entry.clone()))?;
    audit_service
        .log(
            &mut tx,
            &AuditEvent {
                event_type,
                event_level: AuditEventLevel::Info,
                data,
            },
            None,
        )
        .await?;

    tx.commit().await?;

    Ok(Json(new_state.into()))
}

#[derive(Serialize, Deserialize, ToSchema, Debug)]
#[serde(deny_unknown_fields)]
pub struct DataEntryGetDifferencesResponse {
    pub first_entry_origin: DataEntryOrigin,
    pub first_entry: Results,
    pub first_entry_has_errors: bool,
    pub second_entry_user_id: UserId,
    pub second_entry: Results,
    pub second_entry_has_errors: bool,
    pub source: DataEntrySource,
}

/// Get data entry differences to be resolved
#[utoipa::path(
    get,
    path = "/api/data_entries/{data_entry_id}/resolve_differences",
    responses(
        (status = 200, description = "Data entry differences to be resolved", body = DataEntryGetDifferencesResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 404, description = "No data entry with differences found", body = ErrorResponse),
        (status = 409, description = "Request cannot be completed", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse),
    ),
    params(
        ("data_entry_id" = DataEntryId, description = "Data entry database id"),
    ),
)]
async fn data_entry_get_differences(
    user: User,
    State(pool): State<SqlitePool>,
    Path(data_entry_id): Path<DataEntryId>,
) -> Result<Json<DataEntryGetDifferencesResponse>, APIError> {
    let mut conn = pool.acquire().await?;

    let (context, state) = validate_and_get_data(&mut conn, data_entry_id, &user).await?;

    match state {
        DataEntryStatus::EntriesDifferent(EntriesDifferent {
            first_entry_origin,
            first_entry,
            second_entry_user_id,
            second_entry,
            ..
        }) => {
            let first_entry_has_errors =
                first_entry.start_validate(&context.election)?.has_errors();
            let second_entry_has_errors =
                second_entry.start_validate(&context.election)?.has_errors();

            Ok(Json(DataEntryGetDifferencesResponse {
                first_entry_origin,
                first_entry,
                first_entry_has_errors,
                second_entry_user_id,
                second_entry,
                second_entry_has_errors,
                source: context.source,
            }))
        }
        _ => Err(APIError::NotFound(
            "No data entry with differences found".to_string(),
            ErrorReference::EntryNotFound,
        )),
    }
}

/// Resolve data entry differences by providing a `ResolveDifferencesAction`
#[utoipa::path(
    post,
    path = "/api/data_entries/{data_entry_id}/resolve_differences",
    request_body = ResolveDifferencesAction,
    responses(
        (status = 200, description = "Differences resolved successfully", body = DataEntryStatusResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 404, description = "Not found", body = ErrorResponse),
        (status = 409, description = "Request cannot be completed", body = ErrorResponse),
        (status = 422, description = "JSON error or invalid data (Unprocessable Content)", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse),
    ),
    params(
        ("data_entry_id" = DataEntryId, description = "Data entry database id"),
    ),
)]
async fn data_entry_resolve_differences(
    user: User,
    State(pool): State<SqlitePool>,
    Path(data_entry_id): Path<DataEntryId>,
    audit_service: AuditService,
    action: ResolveDifferencesAction,
) -> Result<Json<DataEntryStatusResponse>, APIError> {
    let mut tx = pool.begin_immediate().await?;

    let (context, state) = validate_and_get_data(&mut tx, data_entry_id, &user).await?;

    let new_state = match action {
        ResolveDifferencesAction::KeepFirstAndDiscardSecond => {
            state.keep_first_entry(&context.election)?
        }
        ResolveDifferencesAction::KeepFirstAndCorrectSecond => {
            state.correct_second_entry(&context.election)?
        }
        ResolveDifferencesAction::KeepSecondAndDiscardFirst => {
            state.keep_second_entry(&context.election)?
        }
        ResolveDifferencesAction::KeepSecondAndCorrectFirst => {
            state.correct_first_entry(&context.election)?
        }
        ResolveDifferencesAction::DiscardBoth => state.discard_entries()?,
    };

    let data_entry = data_entry_repo::update(&mut tx, data_entry_id, &new_state).await?;
    let event_type = action.audit_event();
    let data = serde_json::to_value(DataEntryAuditData::from(data_entry.clone()))?;
    audit_service
        .log(
            &mut tx,
            &AuditEvent {
                event_type,
                event_level: AuditEventLevel::Info,
                data,
            },
            None,
        )
        .await?;

    tx.commit().await?;

    Ok(Json(new_state.into()))
}

/// Election data entry statuses response
#[derive(Serialize, Deserialize, ToSchema, Debug)]
#[serde(deny_unknown_fields)]
pub struct ElectionStatusResponse {
    pub statuses: Vec<ElectionStatusResponseEntry>,
}

/// Election data entry statuses response entry
#[derive(Serialize, Deserialize, ToSchema, Debug)]
#[serde(deny_unknown_fields)]
pub struct ElectionStatusResponseEntry {
    /// Data entry id
    pub data_entry_id: DataEntryId,
    /// Data entry source (polling station or subcommittee)
    pub source: DataEntrySource,
    /// Data entry status
    pub status: DataEntryStatusName,
    /// Time when the data entry was last updated
    pub updated_at: DateTime<Utc>,
    /// First entry origin (import or typist user id)
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = DataEntryOrigin)]
    pub first_entry_origin: Option<DataEntryOrigin>,
    /// Second entry user id
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = u8)]
    pub second_entry_user_id: Option<UserId>,
    /// Current data entry progress as a percentage (0 to 100)
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = u8)]
    pub data_entry_progress: Option<u8>,
    /// Time when the data entry was finalised
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = String)]
    pub finished_at: Option<DateTime<Utc>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    /// Whether the finalised first or second data entry has warnings
    pub finalised_with_warnings: Option<bool>,
}

/// Get election polling stations data entry statuses
#[utoipa::path(
    get,
    path = "/api/elections/{election_id}/status",
    responses(
        (status = 200, description = "Election", body = ElectionStatusResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 404, description = "Not found", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse),
    ),
    params(
        ("election_id" = ElectionId, description = "Election database id"),
    ),
)]
async fn election_status(
    user: User,
    State(pool): State<SqlitePool>,
    Path(election_id): Path<ElectionId>,
) -> Result<Json<ElectionStatusResponse>, APIError> {
    let mut conn = pool.acquire().await?;

    let election = election_repo::get(&mut conn, election_id).await?;
    user.role().is_authorized(election.committee_category)?;

    let current_committee_session =
        committee_session_repo::get_election_committee_session(&mut conn, election_id).await?;

    let statuses =
        crate::service::election_statuses(&mut conn, &election.into(), &current_committee_session)
            .await?;

    Ok(Json(ElectionStatusResponse { statuses }))
}

#[cfg(test)]
mod tests {
    use std::assert_matches;

    use axum::http::StatusCode;
    use http_body_util::BodyExt;
    use sqlx::SqlitePool;
    use test_log::test;

    use super::*;
    use crate::{
        domain::{
            committee_session::CommitteeSessionId,
            committee_session_status::CommitteeSessionStatus,
            data_entry::DataEntryOrigin,
            results::tests::example_results,
            role::Role,
            validate::{ValidationResult, ValidationResultCode},
        },
        infra::audit_log::{self, AuditEventLevel},
        repository::{
            committee_session_repo::change_status,
            polling_station_repo::insert_test_polling_station,
        },
        service::create_test_investigation,
    };

    fn example_data_entry() -> DataEntry {
        DataEntry {
            progress: 100,
            data: example_results(),
            client_state: ClientState(None),
        }
    }

    fn example_data_entry_with_warning() -> DataEntry {
        DataEntry {
            progress: 100,
            data: example_results().with_warning(),
            client_state: ClientState(None),
        }
    }

    /// Check if a polling station has a linked data entry.
    async fn ps_has_data_entry(
        conn: &mut SqliteConnection,
        polling_station_id: PollingStationId,
    ) -> bool {
        let ps = polling_station_repo::get(conn, polling_station_id)
            .await
            .unwrap();
        ps.data_entry_id().is_some()
    }

    /// Get the data entry row for a polling station (panics if none linked).
    async fn get_data_entry_for_ps(
        conn: &mut SqliteConnection,
        polling_station_id: PollingStationId,
    ) -> DataEntryRow {
        let ps = polling_station_repo::get(conn, polling_station_id)
            .await
            .unwrap();
        let data_entry_id = ps
            .data_entry_id()
            .expect("polling station should have a data entry");
        data_entry_repo::get(conn, data_entry_id).await.unwrap()
    }

    async fn get_data_entry_status(
        pool: SqlitePool,
        data_entry_id: DataEntryId,
    ) -> DataEntryStatus {
        let mut conn = pool.acquire().await.unwrap();
        data_entry_repo::get_status(&mut conn, data_entry_id)
            .await
            .unwrap()
    }

    async fn claim(
        pool: SqlitePool,
        data_entry_id: DataEntryId,
        entry_number: EntryNumber,
    ) -> Response {
        let user = match entry_number {
            EntryNumber::FirstEntry => User::test_user(Role::TypistGSB, UserId::from(1)),
            EntryNumber::SecondEntry => User::test_user(Role::TypistGSB, UserId::from(2)),
        };
        data_entry_claim(
            user.clone(),
            State(pool),
            Path((data_entry_id, entry_number)),
            AuditService::new(Some(user), None),
        )
        .await
        .into_response()
    }

    /// Claim the first entry and deserialise the response body
    async fn claim_and_parse(
        pool: SqlitePool,
        data_entry_id: DataEntryId,
    ) -> ClaimDataEntryResponse {
        let response = claim(pool, data_entry_id, EntryNumber::FirstEntry).await;
        assert_eq!(response.status(), StatusCode::OK);
        let body = response.into_body().collect().await.unwrap().to_bytes();
        serde_json::from_slice(&body).unwrap()
    }

    async fn save(
        pool: SqlitePool,
        request_body: DataEntry,
        data_entry_id: DataEntryId,
        entry_number: EntryNumber,
    ) -> Response {
        let user = match entry_number {
            EntryNumber::FirstEntry => User::test_user(Role::TypistGSB, UserId::from(1)),
            EntryNumber::SecondEntry => User::test_user(Role::TypistGSB, UserId::from(2)),
        };
        data_entry_save(
            user.clone(),
            State(pool),
            Path((data_entry_id, entry_number)),
            AuditService::new(Some(user), None),
            request_body.clone(),
        )
        .await
        .into_response()
    }

    async fn discard(
        pool: SqlitePool,
        data_entry_id: DataEntryId,
        entry_number: EntryNumber,
    ) -> Response {
        let user = match entry_number {
            EntryNumber::FirstEntry => User::test_user(Role::TypistGSB, UserId::from(1)),
            EntryNumber::SecondEntry => User::test_user(Role::TypistGSB, UserId::from(2)),
        };
        data_entry_discard(
            user.clone(),
            State(pool),
            Path((data_entry_id, entry_number)),
            AuditService::new(Some(user), None),
        )
        .await
        .into_response()
    }

    async fn reset(pool: SqlitePool, data_entry_id: DataEntryId) -> Response {
        let user = User::test_user(Role::CoordinatorGSB, UserId::from(1));
        data_entry_reset(
            user.clone(),
            State(pool),
            Path(data_entry_id),
            AuditService::new(Some(user), None),
        )
        .await
        .into_response()
    }

    async fn finalise(
        pool: SqlitePool,
        data_entry_id: DataEntryId,
        entry_number: EntryNumber,
    ) -> Response {
        let user = match entry_number {
            EntryNumber::FirstEntry => User::test_user(Role::TypistGSB, UserId::from(1)),
            EntryNumber::SecondEntry => User::test_user(Role::TypistGSB, UserId::from(2)),
        };
        data_entry_finalise(
            user.clone(),
            State(pool),
            Path((data_entry_id, entry_number)),
            AuditService::new(Some(user), None),
        )
        .await
        .into_response()
    }

    async fn resolve_differences(
        pool: SqlitePool,
        data_entry_id: DataEntryId,
        action: ResolveDifferencesAction,
    ) -> Response {
        let user = User::test_user(Role::CoordinatorGSB, UserId::from(1));
        data_entry_resolve_differences(
            user.clone(),
            State(pool),
            Path(data_entry_id),
            AuditService::new(Some(user), None),
            action,
        )
        .await
        .into_response()
    }

    async fn resolve_errors(
        pool: SqlitePool,
        data_entry_id: DataEntryId,
        action: ResolveErrorsAction,
    ) -> Response {
        let user = User::test_user(Role::CoordinatorGSB, UserId::from(1));
        data_entry_resolve_errors(
            user.clone(),
            State(pool),
            Path(data_entry_id),
            AuditService::new(Some(user), None),
            action,
        )
        .await
        .into_response()
    }

    /// Finalise the example first entry and the given, different second entry.
    async fn finalise_different_entries_with(pool: SqlitePool, second_entry: DataEntry) {
        // Save and finalise the first data entry
        let request_body = example_data_entry();
        let data_entry_id = DataEntryId::from(201);
        let response = claim(pool.clone(), data_entry_id, EntryNumber::FirstEntry).await;
        assert_eq!(response.status(), StatusCode::OK);
        let response = save(
            pool.clone(),
            request_body.clone(),
            data_entry_id,
            EntryNumber::FirstEntry,
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);
        let response = finalise(pool.clone(), data_entry_id, EntryNumber::FirstEntry).await;
        assert_eq!(response.status(), StatusCode::OK);

        // Save and finalise the different second data entry
        let response = claim(pool.clone(), data_entry_id, EntryNumber::SecondEntry).await;
        assert_eq!(response.status(), StatusCode::OK);
        let response = save(
            pool.clone(),
            second_entry,
            data_entry_id,
            EntryNumber::SecondEntry,
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);
        let response = finalise(pool.clone(), data_entry_id, EntryNumber::SecondEntry).await;
        assert_eq!(response.status(), StatusCode::OK);

        let body = response.into_body().collect().await.unwrap().to_bytes();
        let DataEntryStatusResponse { status } = serde_json::from_slice(&body).unwrap();

        assert_eq!(status, DataEntryStatusName::EntriesDifferent);
    }

    async fn finalise_different_entries(pool: SqlitePool) {
        let mut second_entry = example_data_entry();
        second_entry.data.voters_counts_mut().poll_card_count = 100;
        second_entry
            .data
            .voters_counts_mut()
            .proxy_certificate_count = 0;

        finalise_different_entries_with(pool, second_entry).await;
    }

    /// Like `finalise_different_entries`, but the second entry has an error.
    async fn finalise_different_entries_second_entry_has_errors(pool: SqlitePool) {
        let mut second_entry = example_data_entry();
        second_entry.data.voters_counts_mut().poll_card_count = 100;

        finalise_different_entries_with(pool, second_entry).await;
    }

    /// Like `finalise_different_entries`, but the first entry has an error.
    async fn finalise_different_entries_first_entry_has_errors(pool: SqlitePool) {
        let data_entry_id = DataEntryId::from(201);
        finalise_different_entries(pool.clone()).await;

        // Keep the second entry and let the original typist correct the first entry
        let response = resolve_differences(
            pool.clone(),
            data_entry_id,
            ResolveDifferencesAction::KeepSecondAndCorrectFirst,
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);

        // The corrected first entry has an error and still differs from the second entry
        let mut first_entry = example_data_entry();
        first_entry.data.voters_counts_mut().poll_card_count = 100;

        let response = claim(pool.clone(), data_entry_id, EntryNumber::FirstEntry).await;
        assert_eq!(response.status(), StatusCode::OK);
        let response = save(
            pool.clone(),
            first_entry,
            data_entry_id,
            EntryNumber::FirstEntry,
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);
        let response = finalise(pool.clone(), data_entry_id, EntryNumber::FirstEntry).await;
        assert_eq!(response.status(), StatusCode::OK);

        let body = response.into_body().collect().await.unwrap().to_bytes();
        let DataEntryStatusResponse { status } = serde_json::from_slice(&body).unwrap();

        assert_eq!(status, DataEntryStatusName::EntriesDifferent);
    }

    async fn finalise_with_errors(pool: SqlitePool) {
        let mut request_body = example_data_entry();
        let data_entry_id = DataEntryId::from(201);

        request_body.data.voters_counts_mut().poll_card_count = 100; // incorrect value

        let response = claim(pool.clone(), data_entry_id, EntryNumber::FirstEntry).await;
        assert_eq!(response.status(), StatusCode::OK);
        let response = save(
            pool.clone(),
            request_body.clone(),
            data_entry_id,
            EntryNumber::FirstEntry,
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);

        // Check that finalise with errors results in FirstEntryHasErrors
        let response = finalise(pool.clone(), data_entry_id, EntryNumber::FirstEntry).await;
        assert_eq!(response.status(), StatusCode::OK);

        let body = response.into_body().collect().await.unwrap().to_bytes();
        let DataEntryStatusResponse { status } = serde_json::from_slice(&body).unwrap();

        assert_eq!(status, DataEntryStatusName::FirstEntryHasErrors);
    }

    pub async fn change_status_committee_session(
        pool: SqlitePool,
        committee_session_id: CommitteeSessionId,
        status: CommitteeSessionStatus,
    ) -> CommitteeSession {
        let mut conn = pool.acquire().await.unwrap();
        change_status(&mut conn, committee_session_id, status)
            .await
            .unwrap()
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
    async fn test_claim_data_entry_cso_ok(pool: SqlitePool) {
        let data_entry_id = DataEntryId::from(201);
        let response = claim(pool.clone(), data_entry_id, EntryNumber::FirstEntry).await;
        assert_eq!(response.status(), StatusCode::OK);

        let body = response.into_body().collect().await.unwrap().to_bytes();
        let ClaimDataEntryResponse {
            data,
            source,
            status,
            ..
        } = serde_json::from_slice(&body).unwrap();
        assert_matches!(data, Results::CSOFirstSession(_));
        assert_matches!(source, DataEntrySource::PollingStation(_));
        assert_eq!(status, DataEntryStatusName::FirstEntryInProgress);
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_11_dso"))))]
    async fn test_claim_data_entry_dso_ok(pool: SqlitePool) {
        let data_entry_id = DataEntryId::from(1101);
        let response = claim(pool.clone(), data_entry_id, EntryNumber::FirstEntry).await;
        assert_eq!(response.status(), StatusCode::OK);

        let body = response.into_body().collect().await.unwrap().to_bytes();
        let ClaimDataEntryResponse {
            data,
            source,
            status,
            ..
        } = serde_json::from_slice(&body).unwrap();
        assert_matches!(data, Results::DSOFirstSession(_));
        assert_matches!(source, DataEntrySource::PollingStation(_));
        assert_eq!(status, DataEntryStatusName::FirstEntryInProgress);
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_9_csb"))))]
    async fn test_claim_data_entry_gsb_ok(pool: SqlitePool) {
        let data_entry_id = DataEntryId::from(901);
        let user = User::test_user(Role::TypistCSB, UserId::from(9));
        let response = data_entry_claim(
            user.clone(),
            State(pool),
            Path((data_entry_id, EntryNumber::FirstEntry)),
            AuditService::new(Some(user), None),
        )
        .await
        .into_response();
        assert_eq!(response.status(), StatusCode::OK);

        let body = response.into_body().collect().await.unwrap().to_bytes();
        let ClaimDataEntryResponse {
            data,
            source,
            status,
            ..
        } = serde_json::from_slice(&body).unwrap();
        assert_matches!(data, Results::GSB(_));
        assert_matches!(source, DataEntrySource::SubCommittee(_));
        assert_eq!(status, DataEntryStatusName::FirstEntryInProgress);
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
    async fn test_claim_data_entry_committee_session_status_is_paused(pool: SqlitePool) {
        let polling_station_id = PollingStationId::from(211);
        change_status_committee_session(
            pool.clone(),
            CommitteeSessionId::from(2),
            CommitteeSessionStatus::Paused,
        )
        .await;

        let data_entry_id = DataEntryId::from(201);
        let response = claim(pool.clone(), data_entry_id, EntryNumber::FirstEntry).await;
        assert_eq!(response.status(), StatusCode::CONFLICT);
        let body = response.into_body().collect().await.unwrap().to_bytes();
        let result: ErrorResponse = serde_json::from_slice(&body).unwrap();
        assert_eq!(result.reference, ErrorReference::CommitteeSessionPaused);

        // Check that the data entry is still Empty
        let mut conn = pool.acquire().await.unwrap();
        let data_entry = get_data_entry_for_ps(&mut conn, polling_station_id).await;
        assert_eq!(data_entry.state.0, DataEntryStatus::Empty);
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
    async fn test_claim_data_entry_committee_session_status_not_paused_or_data_entry(
        pool: SqlitePool,
    ) {
        let polling_station_id = PollingStationId::from(211);
        change_status_committee_session(
            pool.clone(),
            CommitteeSessionId::from(2),
            CommitteeSessionStatus::Completed,
        )
        .await;

        let data_entry_id = DataEntryId::from(201);
        let response = claim(pool.clone(), data_entry_id, EntryNumber::FirstEntry).await;
        assert_eq!(response.status(), StatusCode::CONFLICT);
        let body = response.into_body().collect().await.unwrap().to_bytes();
        let result: ErrorResponse = serde_json::from_slice(&body).unwrap();
        assert_eq!(
            result.reference,
            ErrorReference::InvalidCommitteeSessionStatus
        );

        // Check that the data entry is still Empty
        let mut conn = pool.acquire().await.unwrap();
        let data_entry = get_data_entry_for_ps(&mut conn, polling_station_id).await;
        assert_eq!(data_entry.state.0, DataEntryStatus::Empty);
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_7_four_sessions"))))]
    async fn test_claim_data_entry_cso_next_session_ok(pool: SqlitePool) {
        let mut conn = pool.acquire().await.unwrap();
        let polling_station_id = PollingStationId::from(742);
        // Insert investigation with corrected_results and create empty data entry
        // (simulates what the investigation conclude flow does)
        create_test_investigation(&mut conn, polling_station_id, Some(true)).await;
        let ps = polling_station_repo::get(&mut conn, polling_station_id)
            .await
            .unwrap();
        let data_entry_id = ps
            .data_entry_id()
            .expect("data entry should be set after creating investigation with corrected results");

        change_status_committee_session(
            pool.clone(),
            CommitteeSessionId::from(704),
            CommitteeSessionStatus::DataEntry,
        )
        .await;

        let response = claim(pool.clone(), data_entry_id, EntryNumber::FirstEntry).await;
        assert_eq!(response.status(), StatusCode::OK);

        let body = response.into_body().collect().await.unwrap().to_bytes();
        let ClaimDataEntryResponse {
            data,
            source,
            status,
            ..
        } = serde_json::from_slice(&body).unwrap();
        assert_matches!(data, Results::CSONextSession(_));
        assert_matches!(source, DataEntrySource::PollingStation(_));
        assert_eq!(status, DataEntryStatusName::FirstEntryInProgress);

        // Check that row exists
        assert!(ps_has_data_entry(&mut conn, polling_station_id).await);
    }

    #[test(sqlx::test(fixtures(
        path = "../../fixtures",
        scripts("election_12_dso_with_results")
    )))]
    async fn test_claim_data_entry_dso_next_session_ok(pool: SqlitePool) {
        let mut conn = pool.acquire().await.unwrap();

        let response = claim(
            pool.clone(),
            DataEntryId::from(1202),
            EntryNumber::FirstEntry,
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);

        let body = response.into_body().collect().await.unwrap().to_bytes();
        let ClaimDataEntryResponse {
            data,
            source,
            status,
            ..
        } = serde_json::from_slice(&body).unwrap();
        assert_matches!(data, Results::DSONextSession(_));
        assert_matches!(source, DataEntrySource::PollingStation(_));
        assert_eq!(status, DataEntryStatusName::FirstEntryInProgress);

        // Check that row exists
        assert!(ps_has_data_entry(&mut conn, PollingStationId::from(12211)).await);
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_7_four_sessions"))))]
    async fn test_claim_data_entry_prev_session_err(pool: SqlitePool) {
        let data_entry_id = DataEntryId::from(701);
        let response = claim(pool.clone(), data_entry_id, EntryNumber::FirstEntry).await;
        assert_eq!(response.status(), StatusCode::CONFLICT);
        let body = response.into_body().collect().await.unwrap().to_bytes();
        let result: ErrorResponse = serde_json::from_slice(&body).unwrap();
        assert_eq!(
            result.reference,
            ErrorReference::InvalidCommitteeSessionStatus
        );
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
    async fn test_create_data_entry(pool: SqlitePool) {
        let request_body = example_data_entry();
        let polling_station_id = PollingStationId::from(211);

        let data_entry_id = DataEntryId::from(201);
        let response = claim(pool.clone(), data_entry_id, EntryNumber::FirstEntry).await;
        assert_eq!(response.status(), StatusCode::OK);
        let response = save(
            pool.clone(),
            request_body.clone(),
            data_entry_id,
            EntryNumber::FirstEntry,
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);

        // Check if a row was created
        let mut conn = pool.acquire().await.unwrap();
        assert!(ps_has_data_entry(&mut conn, polling_station_id).await);
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
    async fn test_create_data_entry_committee_session_status_is_paused(pool: SqlitePool) {
        let request_body = example_data_entry();
        let committee_session_id = CommitteeSessionId::from(2);
        let polling_station_id = PollingStationId::from(211);
        let data_entry_id = DataEntryId::from(201);

        let response = claim(pool.clone(), data_entry_id, EntryNumber::FirstEntry).await;
        assert_eq!(response.status(), StatusCode::OK);

        change_status_committee_session(
            pool.clone(),
            committee_session_id,
            CommitteeSessionStatus::Paused,
        )
        .await;

        let response = save(
            pool.clone(),
            request_body.clone(),
            data_entry_id,
            EntryNumber::FirstEntry,
        )
        .await;
        assert_eq!(response.status(), StatusCode::CONFLICT);
        let body = response.into_body().collect().await.unwrap().to_bytes();
        let result: ErrorResponse = serde_json::from_slice(&body).unwrap();
        assert_eq!(result.reference, ErrorReference::CommitteeSessionPaused);

        // Check that the row was not updated
        let mut conn = pool.acquire().await.unwrap();
        let data_entry = get_data_entry_for_ps(&mut conn, polling_station_id).await;
        let status: DataEntryStatus = data_entry.state.0;
        let DataEntryStatus::FirstEntryInProgress(state) = status else {
            panic!("Expected entry to be in FirstEntryInProgress state");
        };
        assert_ne!(state.first_entry, request_body.data);
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
    async fn test_create_data_entry_committee_session_status_not_paused_or_data_entry(
        pool: SqlitePool,
    ) {
        let request_body = example_data_entry();
        let committee_session_id = CommitteeSessionId::from(2);
        let polling_station_id = PollingStationId::from(211);
        let data_entry_id = DataEntryId::from(201);

        let response = claim(pool.clone(), data_entry_id, EntryNumber::FirstEntry).await;
        assert_eq!(response.status(), StatusCode::OK);

        change_status_committee_session(
            pool.clone(),
            committee_session_id,
            CommitteeSessionStatus::Completed,
        )
        .await;

        let response = save(
            pool.clone(),
            request_body.clone(),
            data_entry_id,
            EntryNumber::FirstEntry,
        )
        .await;
        assert_eq!(response.status(), StatusCode::CONFLICT);
        let body = response.into_body().collect().await.unwrap().to_bytes();
        let result: ErrorResponse = serde_json::from_slice(&body).unwrap();
        assert_eq!(
            result.reference,
            ErrorReference::InvalidCommitteeSessionStatus
        );

        // Check that the row was not updated
        let mut conn = pool.acquire().await.unwrap();
        let data_entry = get_data_entry_for_ps(&mut conn, polling_station_id).await;
        let status: DataEntryStatus = data_entry.state.0;
        let DataEntryStatus::FirstEntryInProgress(state) = status else {
            panic!("Expected entry to be in FirstEntryInProgress state");
        };
        assert_ne!(state.first_entry, request_body.data);
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_5_with_results"))))]
    async fn test_create_data_entry_uniqueness(pool: SqlitePool) {
        let mut conn = pool.acquire().await.unwrap();

        let polling_station_id = PollingStationId::from(529);

        // Add investigation with corrected_results and create empty data entry
        create_test_investigation(&mut conn, polling_station_id, Some(true)).await;
        let ps = polling_station_repo::get(&mut conn, polling_station_id)
            .await
            .unwrap();
        let data_entry_id = ps
            .data_entry_id()
            .expect("data entry should be set after creating investigation with corrected results");

        // Claim a polling station that had entries/a result in the previous committee session
        let response = claim(pool.clone(), data_entry_id, EntryNumber::FirstEntry).await;
        assert_eq!(response.status(), StatusCode::OK);

        // Check that a data entry is linked
        assert!(ps_has_data_entry(&mut conn, polling_station_id).await);
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
    async fn test_update_data_entry(pool: SqlitePool) {
        let request_body = example_data_entry();
        let polling_station_id = PollingStationId::from(211);
        let data_entry_id = DataEntryId::from(201);

        let response = claim(pool.clone(), data_entry_id, EntryNumber::FirstEntry).await;
        assert_eq!(response.status(), StatusCode::OK);
        let response = save(
            pool.clone(),
            request_body.clone(),
            data_entry_id,
            EntryNumber::FirstEntry,
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);

        // Check if the row is there
        let mut conn = pool.acquire().await.unwrap();
        assert!(ps_has_data_entry(&mut conn, polling_station_id).await);

        // Check if the data was updated
        let data_entry = get_data_entry_for_ps(&mut conn, polling_station_id).await;

        let status: DataEntryStatus = data_entry.state.0;
        let DataEntryStatus::FirstEntryInProgress(state) = status else {
            panic!("Expected entry to be in FirstEntryInProgress state");
        };
        let Results::CSOFirstSession(first_entry) = state.first_entry else {
            panic!("Expected entry to be CSOFirstSession model");
        };
        let Results::CSOFirstSession(request_first_entry) = request_body.data else {
            panic!("Expected request data to be CSOFirstSession model");
        };

        assert_eq!(
            first_entry.voters_counts.poll_card_count,
            request_first_entry.voters_counts.poll_card_count,
        );
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
    async fn test_finalise_data_entry(pool: SqlitePool) {
        let request_body = example_data_entry();
        let data_entry_id = DataEntryId::from(201);

        let response = claim(pool.clone(), data_entry_id, EntryNumber::FirstEntry).await;
        assert_eq!(response.status(), StatusCode::OK);
        let response = save(
            pool.clone(),
            request_body.clone(),
            data_entry_id,
            EntryNumber::FirstEntry,
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);
        let response = finalise(pool.clone(), data_entry_id, EntryNumber::FirstEntry).await;
        assert_eq!(response.status(), StatusCode::OK);
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
    async fn test_finalise_data_entry_committee_session_status_is_paused(pool: SqlitePool) {
        let request_body = example_data_entry();
        let committee_session_id = CommitteeSessionId::from(2);
        let data_entry_id = DataEntryId::from(201);

        let response = claim(pool.clone(), data_entry_id, EntryNumber::FirstEntry).await;
        assert_eq!(response.status(), StatusCode::OK);
        let response = save(
            pool.clone(),
            request_body.clone(),
            data_entry_id,
            EntryNumber::FirstEntry,
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);

        change_status_committee_session(
            pool.clone(),
            committee_session_id,
            CommitteeSessionStatus::Paused,
        )
        .await;

        let response = finalise(pool.clone(), data_entry_id, EntryNumber::FirstEntry).await;
        assert_eq!(response.status(), StatusCode::CONFLICT);
        let body = response.into_body().collect().await.unwrap().to_bytes();
        let result: ErrorResponse = serde_json::from_slice(&body).unwrap();
        assert_eq!(result.reference, ErrorReference::CommitteeSessionPaused);
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
    async fn test_finalise_data_entry_committee_session_status_not_paused_or_data_entry(
        pool: SqlitePool,
    ) {
        let request_body = example_data_entry();
        let data_entry_id = DataEntryId::from(201);

        let response = claim(pool.clone(), data_entry_id, EntryNumber::FirstEntry).await;
        assert_eq!(response.status(), StatusCode::OK);
        let response = save(
            pool.clone(),
            request_body.clone(),
            data_entry_id,
            EntryNumber::FirstEntry,
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);

        change_status_committee_session(
            pool.clone(),
            CommitteeSessionId::from(2),
            CommitteeSessionStatus::Completed,
        )
        .await;

        let response = finalise(pool.clone(), data_entry_id, EntryNumber::FirstEntry).await;
        assert_eq!(response.status(), StatusCode::CONFLICT);
        let body = response.into_body().collect().await.unwrap().to_bytes();
        let result: ErrorResponse = serde_json::from_slice(&body).unwrap();
        assert_eq!(
            result.reference,
            ErrorReference::InvalidCommitteeSessionStatus
        );
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
    async fn test_first_entry_finalise_with_errors(pool: SqlitePool) {
        finalise_with_errors(pool.clone()).await;

        // Check that it has been logged in the audit log
        let mut conn = pool.acquire().await.unwrap();
        let audit_log = audit_log::list_all(&mut conn).await.unwrap();
        let last_event = audit_log.last().unwrap();

        assert_eq!(*last_event.event_name(), AuditEventType::DataEntryFinalised);
        assert_eq!(*last_event.event_level(), AuditEventLevel::Success);
        assert_eq!(
            *last_event.event(),
            serde_json::json!({
                "data_entry_id": 201,
                "data_entry_status": "first_entry_has_errors",
                "first_entry_origin": {"type": "Typist", "user_id": 1},
            })
        );
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
    async fn test_save_second_data_entry(pool: SqlitePool) {
        let request_body = example_data_entry();
        let polling_station_id = PollingStationId::from(211);
        let data_entry_id = DataEntryId::from(201);

        // Save the first data entry and finalise it
        let response = claim(pool.clone(), data_entry_id, EntryNumber::FirstEntry).await;
        assert_eq!(response.status(), StatusCode::OK);
        let response = save(
            pool.clone(),
            request_body.clone(),
            data_entry_id,
            EntryNumber::FirstEntry,
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);
        let response = finalise(pool.clone(), data_entry_id, EntryNumber::FirstEntry).await;
        assert_eq!(response.status(), StatusCode::OK);

        // Save a second data entry
        let response = claim(pool.clone(), data_entry_id, EntryNumber::SecondEntry).await;
        assert_eq!(response.status(), StatusCode::OK);
        let response = save(
            pool.clone(),
            request_body.clone(),
            data_entry_id,
            EntryNumber::SecondEntry,
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);

        // Check if entry is now in SecondEntryInProgress state
        let mut conn = pool.acquire().await.unwrap();
        let data_entry = get_data_entry_for_ps(&mut conn, polling_station_id).await;
        let status: DataEntryStatus = data_entry.state.0;
        assert_matches!(status, DataEntryStatus::SecondEntryInProgress(_));
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
    async fn test_finalise_second_data_entry(pool: SqlitePool) {
        let request_body = example_data_entry();
        let data_entry_id = DataEntryId::from(201);

        // Save and finalise the first data entry
        let response = claim(pool.clone(), data_entry_id, EntryNumber::FirstEntry).await;
        assert_eq!(response.status(), StatusCode::OK);
        let response = save(
            pool.clone(),
            request_body.clone(),
            data_entry_id,
            EntryNumber::FirstEntry,
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);
        let response = finalise(pool.clone(), data_entry_id, EntryNumber::FirstEntry).await;
        assert_eq!(response.status(), StatusCode::OK);

        // Save and finalise the second data entry
        let response = claim(pool.clone(), data_entry_id, EntryNumber::SecondEntry).await;
        assert_eq!(response.status(), StatusCode::OK);
        let response = save(
            pool.clone(),
            request_body.clone(),
            data_entry_id,
            EntryNumber::SecondEntry,
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);
        let response = finalise(pool.clone(), data_entry_id, EntryNumber::SecondEntry).await;
        assert_eq!(response.status(), StatusCode::OK);

        // Check that the status is 'Definitive'
        let status = get_data_entry_status(pool.clone(), data_entry_id).await;
        assert_matches!(status, DataEntryStatus::Definitive(_));

        // Check that we can't save a new data entry after finalising
        let response = save(
            pool.clone(),
            request_body.clone(),
            data_entry_id,
            EntryNumber::FirstEntry,
        )
        .await;
        assert_eq!(response.status(), StatusCode::CONFLICT);
        let response = save(
            pool.clone(),
            request_body.clone(),
            data_entry_id,
            EntryNumber::SecondEntry,
        )
        .await;
        assert_eq!(response.status(), StatusCode::CONFLICT);
    }

    // test creating first and different second data entry
    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
    async fn test_first_second_data_entry_different(pool: SqlitePool) {
        finalise_different_entries(pool.clone()).await;
        let polling_station_id = PollingStationId::from(211);

        // Check if entry is now in EntriesDifferent state
        let mut conn = pool.acquire().await.unwrap();
        let data_entry = get_data_entry_for_ps(&mut conn, polling_station_id).await;
        let status: DataEntryStatus = data_entry.state.0;
        assert_matches!(status, DataEntryStatus::EntriesDifferent(_));
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
    async fn test_data_entry_discard_first_entry(pool: SqlitePool) {
        // create data entry
        let request_body = example_data_entry();
        let polling_station_id = PollingStationId::from(211);
        let data_entry_id = DataEntryId::from(201);

        let response = claim(pool.clone(), data_entry_id, EntryNumber::FirstEntry).await;
        assert_eq!(response.status(), StatusCode::OK);
        let response = save(
            pool.clone(),
            request_body.clone(),
            data_entry_id,
            EntryNumber::FirstEntry,
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);

        let mut conn = pool.acquire().await.unwrap();
        assert!(ps_has_data_entry(&mut conn, polling_station_id).await);

        // discard data entry
        let response = discard(pool.clone(), data_entry_id, EntryNumber::FirstEntry).await;
        assert_eq!(response.status(), StatusCode::NO_CONTENT);

        // Check that the data entry is reset to Empty
        let data_entry = get_data_entry_for_ps(&mut conn, polling_station_id).await;
        assert_eq!(data_entry.state.0, DataEntryStatus::Empty);

        audit_log::assert_last_event(
            &mut conn,
            AuditEventType::DataEntryDiscarded,
            AuditEventLevel::Info,
            serde_json::to_value(DataEntryAuditData::from(data_entry.clone())).unwrap(),
            None,
        )
        .await;
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
    async fn test_data_entry_discard_second_entry(pool: SqlitePool) {
        // create data entry with warning
        let request_body = example_data_entry_with_warning();
        let polling_station_id = PollingStationId::from(211);
        let data_entry_id = DataEntryId::from(201);

        let response = claim(pool.clone(), data_entry_id, EntryNumber::FirstEntry).await;
        assert_eq!(response.status(), StatusCode::OK);

        let response = save(
            pool.clone(),
            request_body.clone(),
            data_entry_id,
            EntryNumber::FirstEntry,
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);
        let response = finalise(pool.clone(), data_entry_id, EntryNumber::FirstEntry).await;
        assert_eq!(response.status(), StatusCode::OK);

        let user = User::test_user(Role::CoordinatorGSB, UserId::from(1));
        let response = data_entry_get(user, State(pool.clone()), Path(data_entry_id))
            .await
            .into_response();
        assert_eq!(response.status(), StatusCode::OK);
        let body = response.into_body().collect().await.unwrap().to_bytes();
        let result: DataEntryGetResponse = serde_json::from_slice(&body).unwrap();

        let warnings = result.validation_results.warnings;
        assert_eq!(warnings.len(), 1);
        assert_eq!(warnings[0].code, ValidationResultCode::W201);
        assert_eq!(
            warnings[0].fields,
            vec!["data.votes_counts.blank_votes_count",]
        );
        let errors = result.validation_results.errors;
        assert_eq!(errors.len(), 0);

        // Check that the data entry is created
        let mut conn = pool.acquire().await.unwrap();
        assert!(ps_has_data_entry(&mut conn, polling_station_id).await);

        let response = claim(pool.clone(), data_entry_id, EntryNumber::SecondEntry).await;
        assert_eq!(response.status(), StatusCode::OK);
        let response = save(
            pool.clone(),
            request_body.clone(),
            data_entry_id,
            EntryNumber::SecondEntry,
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);

        // Check that the data entry is in SecondEntryInProgress state
        let data_entry = get_data_entry_for_ps(&mut conn, polling_station_id).await;
        let status: DataEntryStatus = data_entry.state.0;
        assert_matches!(status, DataEntryStatus::SecondEntryInProgress(_));

        // discard second data entry
        let response = discard(pool.clone(), data_entry_id, EntryNumber::SecondEntry).await;
        assert_eq!(response.status(), StatusCode::NO_CONTENT);

        // Check that the second data entry is deleted
        let data_entry = get_data_entry_for_ps(&mut conn, polling_station_id).await;
        let status: DataEntryStatus = data_entry.state.0;
        assert_matches!(status, DataEntryStatus::FirstEntryFinalised(_));
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
    async fn test_data_entry_discard_committee_session_status_is_paused(pool: SqlitePool) {
        // create data entry
        let request_body = example_data_entry();
        let polling_station_id = PollingStationId::from(211);
        let data_entry_id = DataEntryId::from(201);

        let response = claim(pool.clone(), data_entry_id, EntryNumber::FirstEntry).await;
        assert_eq!(response.status(), StatusCode::OK);
        let response = save(
            pool.clone(),
            request_body.clone(),
            data_entry_id,
            EntryNumber::FirstEntry,
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);

        change_status_committee_session(
            pool.clone(),
            CommitteeSessionId::from(2),
            CommitteeSessionStatus::Paused,
        )
        .await;

        // discard data entry
        let response = discard(pool.clone(), data_entry_id, EntryNumber::FirstEntry).await;
        assert_eq!(response.status(), StatusCode::CONFLICT);
        let body = response.into_body().collect().await.unwrap().to_bytes();
        let result: ErrorResponse = serde_json::from_slice(&body).unwrap();
        assert_eq!(result.reference, ErrorReference::CommitteeSessionPaused);

        // Check if entry is still in FirstEntryInProgress state
        let mut conn = pool.acquire().await.unwrap();
        let data_entry = get_data_entry_for_ps(&mut conn, polling_station_id).await;
        let status: DataEntryStatus = data_entry.state.0;
        assert_matches!(status, DataEntryStatus::FirstEntryInProgress(_));
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
    async fn test_data_entry_discard_committee_session_status_not_paused_or_data_entry(
        pool: SqlitePool,
    ) {
        // create data entry
        let request_body = example_data_entry();
        let polling_station_id = PollingStationId::from(211);
        let data_entry_id = DataEntryId::from(201);

        let response = claim(pool.clone(), data_entry_id, EntryNumber::FirstEntry).await;
        assert_eq!(response.status(), StatusCode::OK);
        let response = save(
            pool.clone(),
            request_body.clone(),
            data_entry_id,
            EntryNumber::FirstEntry,
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);

        change_status_committee_session(
            pool.clone(),
            CommitteeSessionId::from(2),
            CommitteeSessionStatus::Completed,
        )
        .await;

        // discard data entry
        let response = discard(pool.clone(), data_entry_id, EntryNumber::FirstEntry).await;
        assert_eq!(response.status(), StatusCode::CONFLICT);
        let body = response.into_body().collect().await.unwrap().to_bytes();
        let result: ErrorResponse = serde_json::from_slice(&body).unwrap();
        assert_eq!(
            result.reference,
            ErrorReference::InvalidCommitteeSessionStatus
        );

        // Check if entry is still in FirstEntryInProgress state
        let mut conn = pool.acquire().await.unwrap();
        let data_entry = get_data_entry_for_ps(&mut conn, polling_station_id).await;
        let status: DataEntryStatus = data_entry.state.0;
        assert_matches!(status, DataEntryStatus::FirstEntryInProgress(_));
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
    async fn test_data_entry_discard_nonexistent(pool: SqlitePool) {
        let user = User::test_user(Role::TypistGSB, UserId::from(1));
        // check that discarding a non-existing data entry returns 404
        let response = data_entry_discard(
            User::test_user(Role::TypistGSB, UserId::from(1)),
            State(pool.clone()),
            Path((DataEntryId::from(201), EntryNumber::FirstEntry)),
            AuditService::new(Some(user), None),
        )
        .await
        .into_response();

        assert_eq!(response.status(), StatusCode::CONFLICT);
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
    async fn test_data_entry_discard_finalised_not_possible(pool: SqlitePool) {
        let mut conn = pool.acquire().await.unwrap();
        let polling_station_id = PollingStationId::from(211);
        let data_entry_id = DataEntryId::from(201);

        for entry_number in 1..=2 {
            let entry_number = EntryNumber::try_from(entry_number).unwrap();
            // create and finalise the first data entry
            let request_body = example_data_entry();
            let response = claim(pool.clone(), data_entry_id, entry_number).await;
            assert_eq!(response.status(), StatusCode::OK);
            let response = save(
                pool.clone(),
                request_body.clone(),
                data_entry_id,
                entry_number,
            )
            .await;
            assert_eq!(response.status(), StatusCode::OK);
            let response = finalise(pool.clone(), data_entry_id, entry_number).await;
            assert_eq!(response.status(), StatusCode::OK);

            // check that discarding finalised or non-existent data entry returns 404
            for _entry_number in 1..=2 {
                let response = discard(pool.clone(), data_entry_id, entry_number).await;
                assert_eq!(response.status(), StatusCode::CONFLICT);
            }

            // after the first data entry, check if it is still in the database
            // (after the second data entry, the results are finalised so we do not expect rows)
            if entry_number == EntryNumber::FirstEntry {
                assert!(ps_has_data_entry(&mut conn, polling_station_id).await);
            }
        }
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
    async fn test_data_entry_discard_first_entry_correction(pool: SqlitePool) {
        let polling_station_id = PollingStationId::from(211);
        let data_entry_id = DataEntryId::from(201);
        finalise_different_entries(pool.clone()).await;

        let response = resolve_differences(
            pool.clone(),
            data_entry_id,
            ResolveDifferencesAction::KeepSecondAndCorrectFirst,
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);

        // discard the correction as the typist correcting the first entry
        let response = discard(pool.clone(), data_entry_id, EntryNumber::FirstEntry).await;
        assert_eq!(response.status(), StatusCode::NO_CONTENT);

        let mut conn = pool.acquire().await.unwrap();
        let data_entry = get_data_entry_for_ps(&mut conn, polling_station_id).await;

        audit_log::assert_last_event(
            &mut conn,
            AuditEventType::DataEntryDiscarded,
            AuditEventLevel::Info,
            serde_json::to_value(DataEntryAuditData::from(data_entry.clone())).unwrap(),
            None,
        )
        .await;

        // the kept second entry has become the finalised first entry
        let DataEntryStatus::FirstEntryFinalised(state) = data_entry.state.0 else {
            panic!("Expected entry to be in FirstEntryFinalised state");
        };
        assert_eq!(
            state.first_entry_origin,
            DataEntryOrigin::Typist(UserId::from(2))
        );
        let Results::CSOFirstSession(first_entry) = state.finalised_first_entry else {
            panic!("Expected entry to be CSOFirstSession model");
        };
        assert_eq!(first_entry.voters_counts.poll_card_count, 100);
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
    async fn test_data_entry_discard_second_entry_correction(pool: SqlitePool) {
        let polling_station_id = PollingStationId::from(211);
        let data_entry_id = DataEntryId::from(201);
        finalise_different_entries(pool.clone()).await;

        let response = resolve_differences(
            pool.clone(),
            data_entry_id,
            ResolveDifferencesAction::KeepFirstAndCorrectSecond,
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);

        // discard the correction as the typist correcting the second entry
        let response = discard(pool.clone(), data_entry_id, EntryNumber::SecondEntry).await;
        assert_eq!(response.status(), StatusCode::NO_CONTENT);

        let mut conn = pool.acquire().await.unwrap();
        let data_entry = get_data_entry_for_ps(&mut conn, polling_station_id).await;

        audit_log::assert_last_event(
            &mut conn,
            AuditEventType::DataEntryDiscarded,
            AuditEventLevel::Info,
            serde_json::to_value(DataEntryAuditData::from(data_entry.clone())).unwrap(),
            None,
        )
        .await;

        // The finalised first entry is kept unchanged
        let DataEntryStatus::FirstEntryFinalised(state) = data_entry.state.0 else {
            panic!("Expected entry to be in FirstEntryFinalised state");
        };
        assert_eq!(
            state.first_entry_origin,
            DataEntryOrigin::Typist(UserId::from(1))
        );
        let Results::CSOFirstSession(first_entry) = state.finalised_first_entry else {
            panic!("Expected entry to be CSOFirstSession model");
        };
        assert_eq!(first_entry.voters_counts.poll_card_count, 99);
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
    async fn test_data_entry_discard_first_entry_correction_other_user_fails(pool: SqlitePool) {
        let polling_station_id = PollingStationId::from(211);
        let data_entry_id = DataEntryId::from(201);
        finalise_different_entries(pool.clone()).await;

        let response = resolve_differences(
            pool.clone(),
            data_entry_id,
            ResolveDifferencesAction::KeepSecondAndCorrectFirst,
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);

        // discarding the correction as a different typist fails
        let user = User::test_user(Role::TypistGSB, UserId::from(2));
        let response = data_entry_discard(
            user.clone(),
            State(pool.clone()),
            Path((data_entry_id, EntryNumber::FirstEntry)),
            AuditService::new(Some(user), None),
        )
        .await
        .into_response();
        assert_eq!(response.status(), StatusCode::CONFLICT);
        let body = response.into_body().collect().await.unwrap().to_bytes();
        let result: ErrorResponse = serde_json::from_slice(&body).unwrap();
        assert_eq!(result.reference, ErrorReference::InvalidStateTransition);

        // check that the data entry is still in FirstEntryCorrection state
        let mut conn = pool.acquire().await.unwrap();
        let data_entry = get_data_entry_for_ps(&mut conn, polling_station_id).await;
        assert_matches!(data_entry.state.0, DataEntryStatus::FirstEntryCorrection(_));
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
    async fn test_data_entry_reset_first_entry_in_progress(pool: SqlitePool) {
        // create data entry
        let polling_station_id = PollingStationId::from(211);
        let data_entry_id = DataEntryId::from(201);
        let request_body = example_data_entry();
        let response = claim(pool.clone(), data_entry_id, EntryNumber::FirstEntry).await;
        assert_eq!(response.status(), StatusCode::OK);
        let response = save(
            pool.clone(),
            request_body.clone(),
            data_entry_id,
            EntryNumber::FirstEntry,
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);

        let mut conn = pool.acquire().await.unwrap();
        let in_progress = get_data_entry_for_ps(&mut conn, polling_station_id).await;
        assert_matches!(
            in_progress.state.0,
            DataEntryStatus::FirstEntryInProgress(_)
        );

        // Reset data entry with status FirstEntryInProgress
        let response = reset(pool.clone(), data_entry_id).await;
        assert_eq!(response.status(), StatusCode::NO_CONTENT);

        // Check that the data entry is reset to Empty
        let reset = get_data_entry_for_ps(&mut conn, polling_station_id).await;
        assert_eq!(reset.state.0, DataEntryStatus::Empty);

        audit_log::assert_last_event(
            &mut conn,
            AuditEventType::DataEntryReset,
            AuditEventLevel::Info,
            serde_json::to_value(DataEntryAuditData::from(in_progress.clone())).unwrap(),
            None,
        )
        .await;
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_3"))))]
    async fn test_data_entry_reset_definitive(pool: SqlitePool) {
        let committee_session_id = CommitteeSessionId::from(3);
        let polling_station_id = PollingStationId::from(313);
        let data_entry_id = DataEntryId::from(303);

        // create data entry
        let request_body = example_data_entry();
        let response = claim(pool.clone(), data_entry_id, EntryNumber::FirstEntry).await;
        assert_eq!(response.status(), StatusCode::OK);
        let response = save(
            pool.clone(),
            request_body.clone(),
            data_entry_id,
            EntryNumber::FirstEntry,
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);
        let response = finalise(pool.clone(), data_entry_id, EntryNumber::FirstEntry).await;
        assert_eq!(response.status(), StatusCode::OK);
        let response = claim(pool.clone(), data_entry_id, EntryNumber::SecondEntry).await;
        assert_eq!(response.status(), StatusCode::OK);
        let response = save(
            pool.clone(),
            request_body.clone(),
            data_entry_id,
            EntryNumber::SecondEntry,
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);
        let response = finalise(pool.clone(), data_entry_id, EntryNumber::SecondEntry).await;
        assert_eq!(response.status(), StatusCode::OK);

        let mut conn = pool.acquire().await.unwrap();
        assert!(ps_has_data_entry(&mut conn, polling_station_id).await);
        change_status_committee_session(
            pool.clone(),
            committee_session_id,
            CommitteeSessionStatus::Completed,
        )
        .await;

        // delete data entry with status Definitive
        let response = reset(pool.clone(), data_entry_id).await;
        assert_eq!(response.status(), StatusCode::NO_CONTENT);

        // Check that the data entry is reset to Empty
        let data_entry = get_data_entry_for_ps(&mut conn, polling_station_id).await;
        assert_eq!(data_entry.state.0, DataEntryStatus::Empty);

        // Check that the committee session status is changed to DataEntry
        let committee_session = committee_session_repo::get(&mut conn, committee_session_id)
            .await
            .unwrap();

        assert_eq!(committee_session.status, CommitteeSessionStatus::DataEntry);
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_7_four_sessions"))))]
    async fn test_data_entry_reset_fails_previous_committee_session(pool: SqlitePool) {
        let data_entry_id = DataEntryId::from(701);

        let response = reset(pool.clone(), data_entry_id).await;
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
        let body = response.into_body().collect().await.unwrap().to_bytes();
        let result: ErrorResponse = serde_json::from_slice(&body).unwrap();
        assert_eq!(result.reference, ErrorReference::EntryNotFound);

        // Check that the data entry and committee session are not changed
        let status = get_data_entry_status(pool.clone(), data_entry_id).await;
        assert_matches!(status, DataEntryStatus::Definitive(_));

        let mut conn = pool.acquire().await.unwrap();
        let committee_session =
            committee_session_repo::get(&mut conn, CommitteeSessionId::from(701))
                .await
                .unwrap();
        assert_eq!(committee_session.status, CommitteeSessionStatus::Completed);
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
    async fn test_data_entry_reset_fails_entries_different(pool: SqlitePool) {
        let polling_station_id = PollingStationId::from(211);
        let data_entry_id = DataEntryId::from(201);
        finalise_different_entries(pool.clone()).await;

        let mut conn = pool.acquire().await.unwrap();
        assert!(ps_has_data_entry(&mut conn, polling_station_id).await);

        // delete data entry with status EntriesDifferent fails
        let response = reset(pool.clone(), data_entry_id).await;
        assert_eq!(response.status(), StatusCode::CONFLICT);
        let body = response.into_body().collect().await.unwrap().to_bytes();
        let result: ErrorResponse = serde_json::from_slice(&body).unwrap();
        assert_eq!(result.reference, ErrorReference::DataEntryCannotBeReset);

        // Check that the data entry is not deleted
        assert!(ps_has_data_entry(&mut conn, polling_station_id).await);
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
    async fn test_data_entry_reset_fails_first_entry_has_errors(pool: SqlitePool) {
        let polling_station_id = PollingStationId::from(211);
        let data_entry_id = DataEntryId::from(201);
        finalise_with_errors(pool.clone()).await;

        let mut conn = pool.acquire().await.unwrap();
        assert!(ps_has_data_entry(&mut conn, polling_station_id).await);

        // delete data entry with status FirstEntryHasErrors fails
        let response = reset(pool.clone(), data_entry_id).await;
        assert_eq!(response.status(), StatusCode::CONFLICT);
        let body = response.into_body().collect().await.unwrap().to_bytes();
        let result: ErrorResponse = serde_json::from_slice(&body).unwrap();
        assert_eq!(result.reference, ErrorReference::DataEntryCannotBeReset);

        // Check that the data entry is not deleted
        assert!(ps_has_data_entry(&mut conn, polling_station_id).await);
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
    async fn test_data_entry_reset_first_entry_correction(pool: SqlitePool) {
        let polling_station_id = PollingStationId::from(211);
        let data_entry_id = DataEntryId::from(201);
        finalise_different_entries(pool.clone()).await;

        let response = resolve_differences(
            pool.clone(),
            data_entry_id,
            ResolveDifferencesAction::KeepSecondAndCorrectFirst,
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);

        let mut conn = pool.acquire().await.unwrap();
        let correction = get_data_entry_for_ps(&mut conn, polling_station_id).await;
        assert_matches!(correction.state.0, DataEntryStatus::FirstEntryCorrection(_));

        // reset data entry with status FirstEntryCorrection
        let response = reset(pool.clone(), data_entry_id).await;
        assert_eq!(response.status(), StatusCode::NO_CONTENT);

        // check that the data entry is reset to Empty
        let data_entry = get_data_entry_for_ps(&mut conn, polling_station_id).await;
        assert_eq!(data_entry.state.0, DataEntryStatus::Empty);

        audit_log::assert_last_event(
            &mut conn,
            AuditEventType::DataEntryReset,
            AuditEventLevel::Info,
            serde_json::to_value(DataEntryAuditData::from(correction.clone())).unwrap(),
            None,
        )
        .await;
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
    async fn test_data_entry_reset_second_entry_correction(pool: SqlitePool) {
        let polling_station_id = PollingStationId::from(211);
        let data_entry_id = DataEntryId::from(201);
        finalise_different_entries(pool.clone()).await;

        let response = resolve_differences(
            pool.clone(),
            data_entry_id,
            ResolveDifferencesAction::KeepFirstAndCorrectSecond,
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);

        let mut conn = pool.acquire().await.unwrap();
        let correction = get_data_entry_for_ps(&mut conn, polling_station_id).await;
        assert_matches!(
            correction.state.0,
            DataEntryStatus::SecondEntryCorrection(_)
        );

        // reset data entry with status SecondEntryCorrection
        let response = reset(pool.clone(), data_entry_id).await;
        assert_eq!(response.status(), StatusCode::NO_CONTENT);

        // check that the data entry is reset to Empty
        let data_entry = get_data_entry_for_ps(&mut conn, polling_station_id).await;
        assert_eq!(data_entry.state.0, DataEntryStatus::Empty);

        audit_log::assert_last_event(
            &mut conn,
            AuditEventType::DataEntryReset,
            AuditEventLevel::Info,
            serde_json::to_value(DataEntryAuditData::from(correction.clone())).unwrap(),
            None,
        )
        .await;
    }

    mod data_entry_resolve_differences {
        use test_log::test;

        use super::*;

        #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
        async fn test_keep_first(pool: SqlitePool) {
            let polling_station_id = PollingStationId::from(211);
            let data_entry_id = DataEntryId::from(201);
            finalise_different_entries(pool.clone()).await;
            let response = resolve_differences(
                pool.clone(),
                data_entry_id,
                ResolveDifferencesAction::KeepFirstAndDiscardSecond,
            )
            .await;
            assert_eq!(response.status(), StatusCode::OK);

            let mut conn = pool.acquire().await.unwrap();
            let data_entry = get_data_entry_for_ps(&mut conn, polling_station_id).await;

            audit_log::assert_last_event(
                &mut conn,
                AuditEventType::DataEntryKeptFirst,
                AuditEventLevel::Info,
                serde_json::to_value(DataEntryAuditData::from(data_entry.clone())).unwrap(),
                None,
            )
            .await;

            let status: DataEntryStatus = data_entry.state.0;
            let DataEntryStatus::FirstEntryFinalised(state) = status else {
                panic!("Expected entry to be in FirstEntryFinalised state");
            };
            let Results::CSOFirstSession(first_entry) = state.finalised_first_entry else {
                panic!("Expected entry to be CSOFirstSession model");
            };

            assert_eq!(first_entry.voters_counts.poll_card_count, 99);
        }

        #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
        async fn test_keep_second(pool: SqlitePool) {
            let polling_station_id = PollingStationId::from(211);
            let data_entry_id = DataEntryId::from(201);
            finalise_different_entries(pool.clone()).await;

            change_status_committee_session(
                pool.clone(),
                CommitteeSessionId::from(2),
                CommitteeSessionStatus::Paused,
            )
            .await;

            let response = resolve_differences(
                pool.clone(),
                data_entry_id,
                ResolveDifferencesAction::KeepSecondAndDiscardFirst,
            )
            .await;
            assert_eq!(response.status(), StatusCode::OK);

            let mut conn = pool.acquire().await.unwrap();
            let data_entry = get_data_entry_for_ps(&mut conn, polling_station_id).await;

            audit_log::assert_last_event(
                &mut conn,
                AuditEventType::DataEntryKeptSecond,
                AuditEventLevel::Info,
                serde_json::to_value(DataEntryAuditData::from(data_entry.clone())).unwrap(),
                None,
            )
            .await;

            let status: DataEntryStatus = data_entry.state.0;
            let DataEntryStatus::FirstEntryFinalised(state) = status else {
                panic!("Expected entry to be in FirstEntryFinalised state");
            };
            let Results::CSOFirstSession(first_entry) = state.finalised_first_entry else {
                panic!("Expected entry to be CSOFirstSession model");
            };

            assert_eq!(first_entry.voters_counts.poll_card_count, 100);
        }

        #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
        async fn test_keep_first_and_correct_second(pool: SqlitePool) {
            let polling_station_id = PollingStationId::from(211);
            let data_entry_id = DataEntryId::from(201);
            finalise_different_entries(pool.clone()).await;
            let response = resolve_differences(
                pool.clone(),
                data_entry_id,
                ResolveDifferencesAction::KeepFirstAndCorrectSecond,
            )
            .await;
            assert_eq!(response.status(), StatusCode::OK);

            let mut conn = pool.acquire().await.unwrap();
            let data_entry = get_data_entry_for_ps(&mut conn, polling_station_id).await;

            audit_log::assert_last_event(
                &mut conn,
                AuditEventType::DataEntryKeptFirstReturnedSecond,
                AuditEventLevel::Info,
                serde_json::to_value(DataEntryAuditData::from(data_entry.clone())).unwrap(),
                None,
            )
            .await;

            let status: DataEntryStatus = data_entry.state.0;
            let DataEntryStatus::SecondEntryCorrection(state) = status else {
                panic!("Expected entry to be in SecondEntryCorrection state");
            };

            let Results::CSOFirstSession(first_entry) = state.finalised_first_entry else {
                panic!("Expected entry to be CSOFirstSession model");
            };
            let Results::CSOFirstSession(second_entry) = state.second_entry else {
                panic!("Expected entry to be CSOFirstSession model");
            };

            assert_eq!(first_entry.voters_counts.poll_card_count, 99);
            assert_eq!(second_entry.voters_counts.poll_card_count, 100);
        }

        #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
        async fn test_keep_second_and_correct_first(pool: SqlitePool) {
            let polling_station_id = PollingStationId::from(211);
            let data_entry_id = DataEntryId::from(201);
            finalise_different_entries(pool.clone()).await;

            change_status_committee_session(
                pool.clone(),
                CommitteeSessionId::from(2),
                CommitteeSessionStatus::Paused,
            )
            .await;

            let response = resolve_differences(
                pool.clone(),
                data_entry_id,
                ResolveDifferencesAction::KeepSecondAndCorrectFirst,
            )
            .await;
            assert_eq!(response.status(), StatusCode::OK);

            let mut conn = pool.acquire().await.unwrap();
            let data_entry = get_data_entry_for_ps(&mut conn, polling_station_id).await;

            audit_log::assert_last_event(
                &mut conn,
                AuditEventType::DataEntryKeptSecondReturnedFirst,
                AuditEventLevel::Info,
                serde_json::to_value(DataEntryAuditData::from(data_entry.clone())).unwrap(),
                None,
            )
            .await;

            let status: DataEntryStatus = data_entry.state.0;
            let DataEntryStatus::FirstEntryCorrection(state) = status else {
                panic!("Expected entry to be in FirstEntryCorrection state");
            };

            let Results::CSOFirstSession(first_entry) = state.first_entry else {
                panic!("Expected entry to be CSOFirstSession model");
            };
            let Results::CSOFirstSession(second_entry) = state.finalised_second_entry else {
                panic!("Expected entry to be CSOFirstSession model");
            };

            assert_eq!(first_entry.voters_counts.poll_card_count, 99);
            assert_eq!(second_entry.voters_counts.poll_card_count, 100);
        }

        async fn get_differences(
            pool: SqlitePool,
            data_entry_id: DataEntryId,
        ) -> DataEntryGetDifferencesResponse {
            let user = User::test_user(Role::CoordinatorGSB, UserId::from(1));
            let response = data_entry_get_differences(user, State(pool), Path(data_entry_id))
                .await
                .into_response();
            assert_eq!(response.status(), StatusCode::OK);

            let body = response.into_body().collect().await.unwrap().to_bytes();
            serde_json::from_slice(&body).unwrap()
        }

        #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
        async fn test_get_differences_second_entry_has_errors(pool: SqlitePool) {
            let data_entry_id = DataEntryId::from(201);
            finalise_different_entries_second_entry_has_errors(pool.clone()).await;

            let differences = get_differences(pool.clone(), data_entry_id).await;
            assert!(differences.second_entry_has_errors);
            assert!(!differences.first_entry_has_errors);
        }

        #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
        async fn test_get_differences_first_entry_has_errors(pool: SqlitePool) {
            let data_entry_id = DataEntryId::from(201);
            finalise_different_entries_first_entry_has_errors(pool.clone()).await;

            let differences = get_differences(pool.clone(), data_entry_id).await;
            assert!(differences.first_entry_has_errors);
            assert!(!differences.second_entry_has_errors);
        }

        #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
        async fn test_keep_first_has_errors_rejects_correction(pool: SqlitePool) {
            let polling_station_id = PollingStationId::from(211);
            let data_entry_id = DataEntryId::from(201);
            finalise_different_entries_first_entry_has_errors(pool.clone()).await;

            let response = resolve_differences(
                pool.clone(),
                data_entry_id,
                ResolveDifferencesAction::KeepFirstAndCorrectSecond,
            )
            .await;
            assert_eq!(response.status(), StatusCode::CONFLICT);
            let body = response.into_body().collect().await.unwrap().to_bytes();
            let result: ErrorResponse = serde_json::from_slice(&body).unwrap();
            assert_eq!(result.reference, ErrorReference::InvalidStateTransition);

            // The state must be unchanged
            let mut conn = pool.acquire().await.unwrap();
            let data_entry = get_data_entry_for_ps(&mut conn, polling_station_id).await;
            assert_matches!(data_entry.state.0, DataEntryStatus::EntriesDifferent(_));
        }

        #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
        async fn test_keep_first_has_errors_discard_second(pool: SqlitePool) {
            let polling_station_id = PollingStationId::from(211);
            let data_entry_id = DataEntryId::from(201);
            finalise_different_entries_first_entry_has_errors(pool.clone()).await;

            let response = resolve_differences(
                pool.clone(),
                data_entry_id,
                ResolveDifferencesAction::KeepFirstAndDiscardSecond,
            )
            .await;
            assert_eq!(response.status(), StatusCode::OK);

            let mut conn = pool.acquire().await.unwrap();
            let data_entry = get_data_entry_for_ps(&mut conn, polling_station_id).await;
            let DataEntryStatus::FirstEntryHasErrors(state) = data_entry.state.0 else {
                panic!("Expected entry to be in FirstEntryHasErrors state");
            };
            assert_eq!(
                state.finalised_first_entry.voters_counts().poll_card_count,
                100
            );
        }

        #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
        async fn test_keep_second_has_errors_rejects_correction(pool: SqlitePool) {
            let polling_station_id = PollingStationId::from(211);
            let data_entry_id = DataEntryId::from(201);
            finalise_different_entries_second_entry_has_errors(pool.clone()).await;

            let response = resolve_differences(
                pool.clone(),
                data_entry_id,
                ResolveDifferencesAction::KeepSecondAndCorrectFirst,
            )
            .await;
            assert_eq!(response.status(), StatusCode::CONFLICT);
            let body = response.into_body().collect().await.unwrap().to_bytes();
            let result: ErrorResponse = serde_json::from_slice(&body).unwrap();
            assert_eq!(result.reference, ErrorReference::InvalidStateTransition);

            // The state must be unchanged
            let mut conn = pool.acquire().await.unwrap();
            let data_entry = get_data_entry_for_ps(&mut conn, polling_station_id).await;
            assert_matches!(data_entry.state.0, DataEntryStatus::EntriesDifferent(_));
        }

        #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
        async fn test_discard_both(pool: SqlitePool) {
            let polling_station_id = PollingStationId::from(211);
            let data_entry_id = DataEntryId::from(201);
            finalise_different_entries(pool.clone()).await;

            // Check that the data entry is created
            let mut conn = pool.acquire().await.unwrap();
            assert!(ps_has_data_entry(&mut conn, polling_station_id).await);

            let response = resolve_differences(
                pool.clone(),
                data_entry_id,
                ResolveDifferencesAction::DiscardBoth,
            )
            .await;
            assert_eq!(response.status(), StatusCode::OK);

            // Check that the data entry is reset to Empty
            let data_entry = get_data_entry_for_ps(&mut conn, polling_station_id).await;
            assert_eq!(data_entry.state.0, DataEntryStatus::Empty);

            audit_log::assert_last_event(
                &mut conn,
                AuditEventType::DataEntryDiscardedBoth,
                AuditEventLevel::Info,
                serde_json::to_value(DataEntryAuditData::from(data_entry)).unwrap(),
                None,
            )
            .await;
        }

        #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
        async fn test_committee_session_status_not_ok(pool: SqlitePool) {
            let polling_station_id = PollingStationId::from(211);
            let data_entry_id = DataEntryId::from(201);
            finalise_different_entries(pool.clone()).await;

            change_status_committee_session(
                pool.clone(),
                CommitteeSessionId::from(2),
                CommitteeSessionStatus::Completed,
            )
            .await;

            let response = resolve_differences(
                pool.clone(),
                data_entry_id,
                ResolveDifferencesAction::DiscardBoth,
            )
            .await;
            assert_eq!(response.status(), StatusCode::CONFLICT);
            let body = response.into_body().collect().await.unwrap().to_bytes();
            let result: ErrorResponse = serde_json::from_slice(&body).unwrap();
            assert_eq!(
                result.reference,
                ErrorReference::InvalidCommitteeSessionStatus
            );

            let mut conn = pool.acquire().await.unwrap();
            let data_entry = get_data_entry_for_ps(&mut conn, polling_station_id).await;
            let status: DataEntryStatus = data_entry.state.0;
            assert_matches!(status, DataEntryStatus::EntriesDifferent(_));
        }
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
    async fn test_data_entry_resolve_errors_resume_first(pool: SqlitePool) {
        let polling_station_id = PollingStationId::from(211);
        let data_entry_id = DataEntryId::from(201);
        finalise_with_errors(pool.clone()).await;

        let response = resolve_errors(
            pool.clone(),
            data_entry_id,
            ResolveErrorsAction::ResumeFirstEntry,
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);

        let mut conn = pool.acquire().await.unwrap();
        let data_entry = get_data_entry_for_ps(&mut conn, polling_station_id).await;
        let status: DataEntryStatus = data_entry.state.0;
        assert_matches!(status, DataEntryStatus::FirstEntryInProgress(_));
    }

    /// Test that a first entry returned for correction is has is_correction set
    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
    async fn test_claim_data_entry_resumed_first_entry_is_correction(pool: SqlitePool) {
        let data_entry_id = DataEntryId::from(201);

        // check that is_correction is false for a new entry, then finalise with errors
        let claimed = claim_and_parse(pool.clone(), data_entry_id).await;
        assert_eq!(claimed.status, DataEntryStatusName::FirstEntryInProgress);
        assert!(!claimed.is_correction);
        finalise_with_errors(pool.clone()).await;

        // resolve errors by resuming first entry (return for correction)
        let response = resolve_errors(
            pool.clone(),
            data_entry_id,
            ResolveErrorsAction::ResumeFirstEntry,
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);

        // is_correction is true and client state is empty
        let claimed = claim_and_parse(pool.clone(), data_entry_id).await;
        assert_eq!(claimed.status, DataEntryStatusName::FirstEntryInProgress);
        assert!(claimed.is_correction);
        assert_eq!(claimed.client_state, None);
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
    async fn test_data_entry_resolve_errors_discard_first(pool: SqlitePool) {
        let polling_station_id = PollingStationId::from(211);
        let data_entry_id = DataEntryId::from(201);
        finalise_with_errors(pool.clone()).await;

        // Check that the data entry is created
        let mut conn = pool.acquire().await.unwrap();
        assert!(ps_has_data_entry(&mut conn, polling_station_id).await);

        let response = resolve_errors(
            pool.clone(),
            data_entry_id,
            ResolveErrorsAction::DiscardFirstEntry,
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);

        // Check that the data entry is reset to Empty
        let data_entry = get_data_entry_for_ps(&mut conn, polling_station_id).await;
        assert_eq!(data_entry.state.0, DataEntryStatus::Empty);
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
    async fn test_data_entry_resolve_errors_committee_session_status_not_ok(pool: SqlitePool) {
        let polling_station_id = PollingStationId::from(211);
        let data_entry_id = DataEntryId::from(201);
        finalise_with_errors(pool.clone()).await;

        change_status_committee_session(
            pool.clone(),
            CommitteeSessionId::from(2),
            CommitteeSessionStatus::Completed,
        )
        .await;

        let response = resolve_errors(
            pool.clone(),
            data_entry_id,
            ResolveErrorsAction::DiscardFirstEntry,
        )
        .await;
        assert_eq!(response.status(), StatusCode::CONFLICT);
        let body = response.into_body().collect().await.unwrap().to_bytes();
        let result: ErrorResponse = serde_json::from_slice(&body).unwrap();
        assert_eq!(
            result.reference,
            ErrorReference::InvalidCommitteeSessionStatus
        );

        let mut conn = pool.acquire().await.unwrap();
        let data_entry = get_data_entry_for_ps(&mut conn, polling_station_id).await;
        let status: DataEntryStatus = data_entry.state.0;
        assert_matches!(status, DataEntryStatus::FirstEntryHasErrors(_));
    }

    async fn claim_previous_results(
        pool: SqlitePool,
        data_entry_id: DataEntryId,
    ) -> Option<CommonPollingStationResults> {
        let response = claim(pool.clone(), data_entry_id, EntryNumber::FirstEntry).await;
        assert_eq!(response.status(), StatusCode::OK);
        let body = response.into_body().collect().await.unwrap().to_bytes();
        let result: ClaimDataEntryResponse = serde_json::from_slice(&body).unwrap();
        result.previous_results
    }

    /// No previous results, should return none
    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_7_four_sessions"))))]
    async fn test_previous_results_none(pool: SqlitePool) {
        let mut conn = pool.acquire().await.unwrap();
        let committee_session_id = CommitteeSessionId::from(704);
        let polling_station_id = PollingStationId::from(743);
        // Add new polling station
        insert_test_polling_station(
            &mut conn,
            polling_station_id,
            committee_session_id,
            None,
            123,
        )
        .await
        .unwrap();

        // Add investigation with corrected_results and create empty data entry
        create_test_investigation(&mut conn, polling_station_id, Some(true)).await;
        let ps = polling_station_repo::get(&mut conn, polling_station_id)
            .await
            .unwrap();
        let data_entry_id = ps
            .data_entry_id()
            .expect("data entry should be set after creating investigation with corrected results");

        change_status_committee_session(
            pool.clone(),
            committee_session_id,
            CommitteeSessionStatus::DataEntry,
        )
        .await;

        assert!(
            claim_previous_results(pool.clone(), data_entry_id)
                .await
                .is_none()
        );
    }

    /// Should get result from third session, even though there were also results in the first session
    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_7_four_sessions"))))]
    async fn test_previous_results(pool: SqlitePool) {
        let mut conn = pool.acquire().await.unwrap();
        let polling_station_id = PollingStationId::from(742);
        // Add investigation with corrected_results and create empty data entry
        create_test_investigation(&mut conn, polling_station_id, Some(true)).await;
        let ps = polling_station_repo::get(&mut conn, polling_station_id)
            .await
            .unwrap();
        let data_entry_id = ps
            .data_entry_id()
            .expect("data entry should be set after creating investigation with corrected results");

        change_status_committee_session(
            pool.clone(),
            CommitteeSessionId::from(704),
            CommitteeSessionStatus::DataEntry,
        )
        .await;

        let previous_results = claim_previous_results(pool.clone(), data_entry_id)
            .await
            .unwrap();
        // Check by difference in fixture results data
        assert_eq!(previous_results.voters_counts.proxy_certificate_count, 4);
    }

    /// First committee session, should return all polling station statuses
    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
    async fn test_statuses_first_session_all_polling_stations(pool: SqlitePool) {
        let user = User::test_user(Role::CoordinatorGSB, UserId::from(1));
        let response = election_status(user, State(pool.clone()), Path(ElectionId::from(2)))
            .await
            .into_response();

        assert_eq!(response.status(), StatusCode::OK);
        let body = response.into_body().collect().await.unwrap().to_bytes();
        let result: ElectionStatusResponse = serde_json::from_slice(&body).unwrap();
        assert_eq!(result.statuses.len(), 2);
    }

    /// New committee session without investigations, should return no polling station statuses
    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_7_four_sessions"))))]
    async fn test_statuses_second_session_no_polling_stations(pool: SqlitePool) {
        let user = User::test_user(Role::CoordinatorGSB, UserId::from(1));
        let response = election_status(user, State(pool.clone()), Path(ElectionId::from(7)))
            .await
            .into_response();

        assert_eq!(response.status(), StatusCode::OK);
        let body = response.into_body().collect().await.unwrap().to_bytes();
        let result: ElectionStatusResponse = serde_json::from_slice(&body).unwrap();
        assert_eq!(result.statuses.len(), 0);
    }

    /// Second committee session with 1 investigation, should return 1 polling station status
    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_5_with_results"))))]
    async fn test_statuses_second_session_with_investigation(pool: SqlitePool) {
        let user = User::test_user(Role::CoordinatorGSB, UserId::from(1));
        let response = election_status(user, State(pool.clone()), Path(ElectionId::from(5)))
            .await
            .into_response();

        assert_eq!(response.status(), StatusCode::OK);
        let body = response.into_body().collect().await.unwrap().to_bytes();
        let result: ElectionStatusResponse = serde_json::from_slice(&body).unwrap();
        assert_eq!(result.statuses.len(), 1);
    }

    mod data_entry_get {
        use test_log::test;

        use super::*;

        async fn call_data_entry_get(
            pool: SqlitePool,
            data_entry_id: DataEntryId,
        ) -> Result<DataEntryGetResponse, ErrorResponse> {
            let user = User::test_user(Role::CoordinatorGSB, UserId::from(1));
            let response = data_entry_get(user, State(pool), Path(data_entry_id))
                .await
                .into_response();

            let is_success = response.status().is_success();
            let body = response.into_body().collect().await.unwrap().to_bytes();

            if is_success {
                Ok(serde_json::from_slice(&body).unwrap())
            } else {
                Err(serde_json::from_slice(&body).unwrap())
            }
        }

        #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
        async fn test_status_empty(pool: SqlitePool) {
            let result = call_data_entry_get(pool.clone(), DataEntryId::from(201))
                .await
                .err()
                .unwrap();

            assert_eq!(result.reference, ErrorReference::DataEntryGetNotAllowed);
        }

        #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
        async fn test_status_first_entry_in_progress(pool: SqlitePool) {
            let data_entry_id = DataEntryId::from(201);

            claim(pool.clone(), data_entry_id, EntryNumber::FirstEntry).await;

            let result = call_data_entry_get(pool.clone(), data_entry_id)
                .await
                .unwrap();

            assert_eq!(result.status, DataEntryStatusName::FirstEntryInProgress);
            assert_eq!(result.user_id, Some(UserId::from(1)));
            assert_eq!(result.data.voters_counts().poll_card_count, 0);
            assert!(!result.validation_results.has_errors());
            assert!(!result.validation_results.has_warnings());
        }

        #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
        async fn test_status_first_entry_has_errors(pool: SqlitePool) {
            let mut data_entry_body = example_data_entry();
            let data_entry_id = DataEntryId::from(201);

            data_entry_body.data.voters_counts_mut().poll_card_count = 1234; // incorrect value

            claim(pool.clone(), data_entry_id, EntryNumber::FirstEntry).await;
            save(
                pool.clone(),
                data_entry_body,
                data_entry_id,
                EntryNumber::FirstEntry,
            )
            .await;
            finalise(pool.clone(), data_entry_id, EntryNumber::FirstEntry).await;

            let result = call_data_entry_get(pool.clone(), data_entry_id)
                .await
                .unwrap();

            assert_eq!(result.status, DataEntryStatusName::FirstEntryHasErrors);
            assert_eq!(result.user_id, Some(UserId::from(1)));
            assert_eq!(result.data.voters_counts().poll_card_count, 1234);
            assert_eq!(
                result.validation_results.errors,
                [ValidationResult {
                    code: ValidationResultCode::F201,
                    fields: vec![
                        "data.voters_counts.poll_card_count".into(),
                        "data.voters_counts.proxy_certificate_count".into(),
                        "data.voters_counts.total_admitted_voters_count".into()
                    ],
                    context: None,
                },]
            );
        }

        #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
        async fn test_status_first_entry_finalised(pool: SqlitePool) {
            let data_entry_body = example_data_entry_with_warning();
            let data_entry_id = DataEntryId::from(201);

            claim(pool.clone(), data_entry_id, EntryNumber::FirstEntry).await;
            save(
                pool.clone(),
                data_entry_body,
                data_entry_id,
                EntryNumber::FirstEntry,
            )
            .await;
            finalise(pool.clone(), data_entry_id, EntryNumber::FirstEntry).await;

            let result = call_data_entry_get(pool.clone(), data_entry_id)
                .await
                .unwrap();

            assert_eq!(result.status, DataEntryStatusName::FirstEntryFinalised);
            assert_eq!(result.user_id, Some(UserId::from(1)));
            assert_eq!(result.data.voters_counts().poll_card_count, 199);
            assert!(!result.validation_results.has_errors());
            assert!(result.validation_results.has_warnings());
        }

        #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
        async fn test_status_second_entry_in_progress(pool: SqlitePool) {
            let data_entry_body = example_data_entry_with_warning();
            let data_entry_id = DataEntryId::from(201);

            // Complete first entry
            claim(pool.clone(), data_entry_id, EntryNumber::FirstEntry).await;
            save(
                pool.clone(),
                data_entry_body,
                data_entry_id,
                EntryNumber::FirstEntry,
            )
            .await;
            finalise(pool.clone(), data_entry_id, EntryNumber::FirstEntry).await;

            // Start second entry
            claim(pool.clone(), data_entry_id, EntryNumber::SecondEntry).await;

            let result = call_data_entry_get(pool.clone(), data_entry_id)
                .await
                .unwrap();

            assert_eq!(result.status, DataEntryStatusName::SecondEntryInProgress);
            assert_eq!(result.user_id, Some(UserId::from(2)));
            assert_eq!(result.data.voters_counts().poll_card_count, 0);
            assert!(!result.validation_results.has_errors());
            assert!(!result.validation_results.has_warnings());
        }

        #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
        async fn test_status_entries_different(pool: SqlitePool) {
            let data_entry_body = example_data_entry();
            let data_entry_id = DataEntryId::from(201);

            // Complete first entry
            claim(pool.clone(), data_entry_id, EntryNumber::FirstEntry).await;
            save(
                pool.clone(),
                data_entry_body,
                data_entry_id,
                EntryNumber::FirstEntry,
            )
            .await;
            finalise(pool.clone(), data_entry_id, EntryNumber::FirstEntry).await;

            // Start and complete second entry with different values
            let mut data_entry_body = example_data_entry();
            data_entry_body.data.voters_counts_mut().poll_card_count = 80;
            data_entry_body
                .data
                .voters_counts_mut()
                .proxy_certificate_count = 20;

            claim(pool.clone(), data_entry_id, EntryNumber::SecondEntry).await;
            save(
                pool.clone(),
                data_entry_body,
                data_entry_id,
                EntryNumber::SecondEntry,
            )
            .await;
            finalise(pool.clone(), data_entry_id, EntryNumber::SecondEntry).await;

            let result = call_data_entry_get(pool.clone(), data_entry_id)
                .await
                .err()
                .unwrap();

            assert_eq!(result.reference, ErrorReference::DataEntryGetNotAllowed);
        }

        #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
        async fn test_status_definitive(pool: SqlitePool) {
            let data_entry_body = example_data_entry_with_warning();
            let data_entry_id = DataEntryId::from(201);

            // Complete first entry
            claim(pool.clone(), data_entry_id, EntryNumber::FirstEntry).await;
            save(
                pool.clone(),
                data_entry_body,
                data_entry_id,
                EntryNumber::FirstEntry,
            )
            .await;
            finalise(pool.clone(), data_entry_id, EntryNumber::FirstEntry).await;

            // Complete second entry
            let data_entry_body = example_data_entry_with_warning();
            claim(pool.clone(), data_entry_id, EntryNumber::SecondEntry).await;
            save(
                pool.clone(),
                data_entry_body,
                data_entry_id,
                EntryNumber::SecondEntry,
            )
            .await;
            finalise(pool.clone(), data_entry_id, EntryNumber::SecondEntry).await;

            let result = call_data_entry_get(pool.clone(), data_entry_id)
                .await
                .unwrap();

            assert_eq!(result.status, DataEntryStatusName::Definitive);
            assert_eq!(result.user_id, None);
            assert!(!result.validation_results.has_errors());
            assert!(result.validation_results.has_warnings());
        }

        #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
        async fn test_committee_session_status(pool: SqlitePool) {
            let data_entry_id = DataEntryId::from(201);

            // Complete first entry
            claim(pool.clone(), data_entry_id, EntryNumber::FirstEntry).await;
            save(
                pool.clone(),
                example_data_entry(),
                data_entry_id,
                EntryNumber::FirstEntry,
            )
            .await;
            finalise(pool.clone(), data_entry_id, EntryNumber::FirstEntry).await;

            // Complete second entry
            claim(pool.clone(), data_entry_id, EntryNumber::SecondEntry).await;
            save(
                pool.clone(),
                example_data_entry(),
                data_entry_id,
                EntryNumber::SecondEntry,
            )
            .await;
            finalise(pool.clone(), data_entry_id, EntryNumber::SecondEntry).await;

            for (status, allowed) in [
                (CommitteeSessionStatus::Created, false),
                (CommitteeSessionStatus::InPreparation, false),
                (CommitteeSessionStatus::DataEntry, true),
                (CommitteeSessionStatus::Paused, true),
                (CommitteeSessionStatus::Completed, true),
            ] {
                change_status_committee_session(pool.clone(), CommitteeSessionId::from(2), status)
                    .await;

                let result = call_data_entry_get(pool.clone(), data_entry_id).await;

                if allowed {
                    assert_eq!(result.unwrap().status, DataEntryStatusName::Definitive);
                } else {
                    assert_eq!(
                        result.err().unwrap().reference,
                        ErrorReference::InvalidCommitteeSessionStatus
                    );
                }
            }
        }

        #[test(sqlx::test(fixtures(
            path = "../../fixtures",
            scripts("election_7_four_sessions")
        )))]
        async fn test_previous_committee_session_fails(pool: SqlitePool) {
            let result = call_data_entry_get(pool.clone(), DataEntryId::from(701))
                .await
                .err()
                .unwrap();

            assert_eq!(result.reference, ErrorReference::EntryNotFound);
        }
    }

    mod authorization {
        use test_log::test;

        use super::*;
        use crate::api::tests::{
            assert_committee_category_authorization_err, assert_committee_category_authorization_ok,
        };

        async fn call_handlers(
            pool: SqlitePool,
            typist_role: Role,
            coordinator_role: Role,
        ) -> Vec<(&'static str, Response)> {
            let typist_user = User::test_user(typist_role, UserId::from(1));
            let typist_audit = AuditService::new(Some(typist_user.clone()), None);

            let coordinator_user = User::test_user(coordinator_role, UserId::from(1));
            let coordinator_audit = AuditService::new(Some(coordinator_user.clone()), None);

            let data_entry_id = DataEntryId::from(201);
            let election_id = ElectionId::from(2);
            let entry_number = EntryNumber::FirstEntry;

            #[rustfmt::skip]
            let results = vec![
                ("claim",               data_entry_claim(typist_user.clone(), State(pool.clone()), Path((data_entry_id, entry_number)), typist_audit.clone()).await.into_response()),
                ("save",                data_entry_save(typist_user.clone(), State(pool.clone()), Path((data_entry_id, entry_number)), typist_audit.clone(), example_data_entry()).await.into_response()),
                ("discard",             data_entry_discard(typist_user.clone(), State(pool.clone()), Path((data_entry_id, entry_number)), typist_audit.clone()).await.into_response()),
                ("finalise",            data_entry_finalise(typist_user.clone(), State(pool.clone()), Path((data_entry_id, entry_number)), typist_audit.clone()).await.into_response()),
                ("reset",               data_entry_reset(coordinator_user.clone(), State(pool.clone()), Path(data_entry_id), coordinator_audit.clone()).await.into_response()),
                ("get",                 data_entry_get(coordinator_user.clone(), State(pool.clone()), Path(data_entry_id)).await.into_response()),
                ("resolve_errors",      data_entry_resolve_errors(coordinator_user.clone(), State(pool.clone()), Path(data_entry_id), coordinator_audit.clone(), ResolveErrorsAction::DiscardFirstEntry).await.into_response()),
                ("get_differences",     data_entry_get_differences(coordinator_user.clone(), State(pool.clone()), Path(data_entry_id)).await.into_response()),
                ("resolve_differences", data_entry_resolve_differences(coordinator_user.clone(), State(pool.clone()), Path(data_entry_id), coordinator_audit.clone(), ResolveDifferencesAction::DiscardBoth).await.into_response()),
                ("election_status",     election_status(coordinator_user.clone(), State(pool.clone()), Path(election_id)).await.into_response()),
            ];
            results
        }

        #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
        async fn test_committee_category_authorization_err(pool: SqlitePool) {
            let results = call_handlers(pool.clone(), Role::TypistCSB, Role::CoordinatorCSB).await;
            assert_committee_category_authorization_err(results).await;

            let results = call_handlers(pool, Role::TypistHSB, Role::CoordinatorHSB).await;
            assert_committee_category_authorization_err(results).await;
        }

        #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
        async fn test_committee_category_authorization_ok(pool: SqlitePool) {
            let results = call_handlers(pool, Role::TypistGSB, Role::CoordinatorGSB).await;
            assert_committee_category_authorization_ok(results);
        }
    }
}
