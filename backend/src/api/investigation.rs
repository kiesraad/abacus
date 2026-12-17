use axum::{
    Json,
    extract::{FromRef, FromRequestParts, Path, State},
    http::{StatusCode, request::Parts},
};
use axum_extra::response::Attachment;
use chrono::Datelike;
use pdf_gen::generate_pdf;
use serde::Serialize;
use sqlx::{SqliteConnection, SqlitePool};
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::{
    APIError, AppState, ErrorResponse, SqlitePoolExt,
    api::{
        committee_session::verify_committee_session_details_exist,
        data_entry::{delete_data_entry, delete_data_entry_for_polling_station},
        middleware::authentication::RouteAuthorization,
    },
    domain::{
        committee_session::{CommitteeSession, CommitteeSessionError},
        committee_session_status::CommitteeSessionStatus,
        data_entry::DataEntryStatus,
        election::{ElectionWithPoliticalGroups, VoteCountingMethod},
        investigation::{
            InvestigationStatus, InvestigationTransitionError, PollingStationInvestigation,
            PollingStationInvestigationConcludeRequest, PollingStationInvestigationCreateRequest,
            PollingStationInvestigationUpdateRequest,
        },
        models::{
            ModelNa14_1Versie2Input, ModelNa14_2Bijlage1Input, ToPdfFileModel,
            votes_table::VotesTablesWithOnlyPreviousVotes,
        },
        polling_station::{
            PollingStation, PollingStationForSession, PollingStationId, PollingStationNumber,
        },
        results::{
            PollingStationResults, common_polling_station_results::CommonPollingStationResults,
            cso_first_session_results::CSOFirstSessionResults,
            dso_first_session_results::DSOFirstSessionResults,
        },
        role::Role,
    },
    error::ErrorReference,
    infra::audit_log::{AsAuditEvent, AuditEventLevel, AuditEventType, AuditService},
    repository::{
        committee_session_repo,
        data_entry_repo::{self, previous_results_for_polling_station},
        election_repo, investigation_repo, polling_station_repo,
        user_repo::User,
    },
    service::change_committee_session_status,
};

#[derive(Serialize)]
struct InvestigationCreatedAuditData(pub PollingStationInvestigation);
impl AsAuditEvent for InvestigationCreatedAuditData {
    const EVENT_TYPE: AuditEventType = AuditEventType::InvestigationCreated;
    const EVENT_LEVEL: AuditEventLevel = AuditEventLevel::Success;
}

#[derive(Serialize)]
struct InvestigationConcludedAuditData(pub PollingStationInvestigation);
impl AsAuditEvent for InvestigationConcludedAuditData {
    const EVENT_TYPE: AuditEventType = AuditEventType::InvestigationConcluded;
    const EVENT_LEVEL: AuditEventLevel = AuditEventLevel::Success;
}

#[derive(Serialize)]
struct InvestigationUpdatedAuditData(pub PollingStationInvestigation);
impl AsAuditEvent for InvestigationUpdatedAuditData {
    const EVENT_TYPE: AuditEventType = AuditEventType::InvestigationUpdated;
    const EVENT_LEVEL: AuditEventLevel = AuditEventLevel::Success;
}

#[derive(Serialize)]
struct InvestigationDeletedAuditData(pub PollingStationInvestigation);
impl AsAuditEvent for InvestigationDeletedAuditData {
    const EVENT_TYPE: AuditEventType = AuditEventType::InvestigationDeleted;
    const EVENT_LEVEL: AuditEventLevel = AuditEventLevel::Info;
}

pub fn router() -> OpenApiRouter<AppState> {
    use Role::*;

    const GSB_COORDINATOR: &[Role] = &[CoordinatorGSB, CoordinatorNBSB];

    OpenApiRouter::default()
        .routes(routes!(polling_station_investigation_create).authorize(GSB_COORDINATOR))
        .routes(routes!(polling_station_investigation_conclude).authorize(GSB_COORDINATOR))
        .routes(routes!(polling_station_investigation_update).authorize(GSB_COORDINATOR))
        .routes(routes!(polling_station_investigation_delete).authorize(GSB_COORDINATOR))
        .routes(
            routes!(polling_station_investigation_download_corrigendum_pdf)
                .authorize(GSB_COORDINATOR),
        )
}

/// Validate that the committee session is in a state that allows mutations
async fn validate_and_get_committee_session(
    conn: &mut SqliteConnection,
    polling_station_id: PollingStationId,
) -> Result<CommitteeSession, APIError> {
    let polling_station = polling_station_repo::get(conn, polling_station_id).await?;

    // Get latest committee session for the election
    let committee_session =
        committee_session_repo::get(conn, polling_station.committee_session_id()).await?;

    // Ensure this is not the first session and that the polling station is part of the last session
    if !committee_session.is_next_session()
        || polling_station.committee_session_id() != committee_session.id
    {
        return Err(CommitteeSessionError::InvalidCommitteeSessionStatus.into());
    }

    Ok(committee_session)
}

/// Delete the investigation and its linked data entry.
/// Returns `false` if the polling station has no investigation.
pub async fn delete_investigation_for_polling_station(
    conn: &mut SqliteConnection,
    audit_service: &AuditService,
    committee_session: &CommitteeSession,
    polling_station_id: PollingStationId,
) -> Result<bool, APIError> {
    let Some(old_status) = investigation_repo::get(conn, polling_station_id).await? else {
        return Ok(false);
    };
    let investigation = PollingStationInvestigation::from((polling_station_id, &old_status));

    // Use the linked ID instead of the status, so this also removes a data entry
    // that an earlier deleted investigation left behind
    match polling_station_repo::get_data_entry_id(conn, polling_station_id).await {
        Ok(data_entry_id) => {
            delete_data_entry(conn, audit_service, polling_station_id, data_entry_id).await?
        }
        Err(sqlx::Error::RowNotFound) => {}
        Err(err) => return Err(err.into()),
    }
    investigation_repo::delete(conn, polling_station_id).await?;
    audit_service
        .log(conn, &InvestigationDeletedAuditData(investigation), None)
        .await?;

    if committee_session.status == CommitteeSessionStatus::Completed {
        change_committee_session_status(
            conn,
            committee_session.id,
            CommitteeSessionStatus::DataEntry,
            audit_service.clone(),
        )
        .await?;
    }
    Ok(true)
}

impl From<InvestigationTransitionError> for APIError {
    fn from(err: InvestigationTransitionError) -> Self {
        match err {
            InvestigationTransitionError::Invalid => APIError::Conflict(
                "Invalid investigation state transition".into(),
                ErrorReference::InvalidStateTransition,
            ),
            InvestigationTransitionError::RequiresCorrectedResults => APIError::Conflict(
                "Investigation requires corrected results, because the polling station newly created in this committee session".into(),
                ErrorReference::InvestigationRequiresCorrectedResults,
            ),
        }
    }
}

pub struct CurrentSessionPollingStationId(pub PollingStationId);

impl<S> FromRequestParts<S> for CurrentSessionPollingStationId
where
    SqlitePool: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = APIError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let path_extractor = Path::<PollingStationId>::from_request_parts(parts, state).await;
        let pool = SqlitePool::from_ref(state);
        let mut conn = pool.acquire().await?;

        if let Ok(Path(id)) = path_extractor
            && polling_station_repo::get(&mut conn, id).await.is_ok()
        {
            return Ok(CurrentSessionPollingStationId(id));
        }

        Err(APIError::NotFound(
            "Polling station not found for the current committee session".to_string(),
            ErrorReference::EntryNotFound,
        ))
    }
}

/// Create an investigation for a polling station
#[utoipa::path(
    post,
    path = "/api/polling_stations/{polling_station_id}/investigation",
    request_body = PollingStationInvestigationCreateRequest,
    responses(
        (status = 201, description = "Polling station investigation created successfully", body = PollingStationInvestigation),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 404, description = "Polling station not found", body = ErrorResponse),
        (status = 409, description = "Request cannot be completed", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse),
    ),
    params(
        ("polling_station_id" = PollingStationId, description = "Polling station database id"),
    ),
)]
async fn polling_station_investigation_create(
    user: User,
    State(pool): State<SqlitePool>,
    audit_service: AuditService,
    CurrentSessionPollingStationId(polling_station_id): CurrentSessionPollingStationId,
    Json(request): Json<PollingStationInvestigationCreateRequest>,
) -> Result<(StatusCode, PollingStationInvestigation), APIError> {
    let mut tx = pool.begin_immediate().await?;

    let committee_category =
        polling_station_repo::get_committee_category(&mut tx, polling_station_id).await?;
    user.role().is_authorized(committee_category)?;

    let committee_session = validate_and_get_committee_session(&mut tx, polling_station_id).await?;

    let status = InvestigationStatus::new(request.reason);

    investigation_repo::create(&mut tx, polling_station_id, &status)
        .await
        .map_err(|err| match err {
            sqlx::Error::RowNotFound => APIError::Conflict(
                "Investigation already exists for this polling station".into(),
                ErrorReference::EntryNotUnique,
            ),
            other => other.into(),
        })?;

    let investigation = PollingStationInvestigation::from((polling_station_id, &status));
    audit_service
        .log(
            &mut tx,
            &InvestigationCreatedAuditData(investigation.clone()),
            None,
        )
        .await?;

    if committee_session.status == CommitteeSessionStatus::Created {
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
    }

    tx.commit().await?;

    Ok((StatusCode::CREATED, investigation))
}

/// Conclude an investigation for a polling station
#[utoipa::path(
    post,
    path = "/api/polling_stations/{polling_station_id}/investigation/conclude",
    request_body = PollingStationInvestigationConcludeRequest,
    responses(
        (status = 200, description = "Polling station investigation concluded successfully", body = PollingStationInvestigation),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 404, description = "Investigation not found", body = ErrorResponse),
        (status = 409, description = "Request cannot be completed", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse),
    ),
    params(
        ("polling_station_id" = PollingStationId, description = "Polling station database id"),
    ),
)]
async fn polling_station_investigation_conclude(
    user: User,
    State(pool): State<SqlitePool>,
    audit_service: AuditService,
    CurrentSessionPollingStationId(polling_station_id): CurrentSessionPollingStationId,
    Json(request): Json<PollingStationInvestigationConcludeRequest>,
) -> Result<PollingStationInvestigation, APIError> {
    let mut tx = pool.begin_immediate().await?;

    let committee_category =
        polling_station_repo::get_committee_category(&mut tx, polling_station_id).await?;
    user.role().is_authorized(committee_category)?;

    let committee_session = validate_and_get_committee_session(&mut tx, polling_station_id).await?;

    let current = investigation_repo::get(&mut tx, polling_station_id)
        .await?
        .ok_or_else(|| {
            APIError::NotFound(
                "Investigation not found".into(),
                ErrorReference::EntryNotFound,
            )
        })?;

    let status = if request.corrected_results {
        let data_entry_id = polling_station_repo::create_data_entry(&mut tx, polling_station_id)
            .await
            .map_err(APIError::from)?;
        current.conclude_with_new_results(request.findings, data_entry_id)?
    } else {
        let ps = polling_station_repo::get_next_session(&mut tx, polling_station_id).await?;
        current.conclude_without_new_results(request.findings, ps.is_new_polling_station())?
    };

    investigation_repo::save(&mut tx, polling_station_id, &status).await?;

    let investigation = PollingStationInvestigation::from((polling_station_id, &status));
    audit_service
        .log(
            &mut tx,
            &InvestigationConcludedAuditData(investigation.clone()),
            None,
        )
        .await?;

    if committee_session.status == CommitteeSessionStatus::InPreparation
        || committee_session.status == CommitteeSessionStatus::Completed
    {
        change_committee_session_status(
            &mut tx,
            committee_session.id,
            CommitteeSessionStatus::DataEntry,
            audit_service,
        )
        .await?;
    }

    tx.commit().await?;

    Ok(investigation)
}

/// Determine the correct state transition based on the current state and request
async fn apply_update(
    conn: &mut SqliteConnection,
    audit_service: &AuditService,
    committee_session: &CommitteeSession,
    polling_station_id: PollingStationId,
    current: InvestigationStatus,
    request: PollingStationInvestigationUpdateRequest,
) -> Result<InvestigationStatus, APIError> {
    match (&current, request.corrected_results) {
        // InProgress: text-only update
        (InvestigationStatus::InProgress(_), None) => {
            let mut status = current;
            status.update_in_progress(request.reason)?;
            Ok(status)
        }
        // InProgress + corrected_results set: invalid (must use conclude endpoint)
        (InvestigationStatus::InProgress(_), Some(_)) => {
            Err(InvestigationTransitionError::Invalid.into())
        }
        // Concluded + corrected_results omitted -> reopen to InProgress
        (
            InvestigationStatus::ConcludedWithoutNewResults(_)
            | InvestigationStatus::ConcludedWithNewResults(_),
            None,
        ) => {
            reopen_investigation(
                conn,
                audit_service,
                committee_session,
                polling_station_id,
                current,
                &request,
            )
            .await
        }
        // ConcludedWithoutNewResults: same-state text update
        (InvestigationStatus::ConcludedWithoutNewResults(_), Some(false)) => {
            let ps = polling_station_repo::get_next_session(conn, polling_station_id).await?;
            let findings = request.findings.unwrap_or_default();
            Ok(current.switch_to_without_new_results(
                request.reason,
                findings,
                ps.is_new_polling_station(),
            )?)
        }
        // ConcludedWithoutNewResults -> ConcludedWithNewResults
        (InvestigationStatus::ConcludedWithoutNewResults(_), Some(true)) => {
            switch_to_with_new_results(conn, polling_station_id, current, request).await
        }
        // ConcludedWithNewResults: same-state text update
        (InvestigationStatus::ConcludedWithNewResults(_), Some(true)) => {
            let de_id = polling_station_repo::get_data_entry_id(conn, polling_station_id)
                .await
                .map_err(APIError::from)?;
            let findings = request.findings.unwrap_or_default();
            Ok(current.switch_to_with_new_results(request.reason, findings, de_id)?)
        }
        // ConcludedWithNewResults -> ConcludedWithoutNewResults
        (InvestigationStatus::ConcludedWithNewResults(_), Some(false)) => {
            switch_to_without_new_results(
                conn,
                audit_service,
                committee_session,
                polling_station_id,
                current,
                request,
            )
            .await
        }
    }
}

/// Delete the data entry linked to the polling station, if any.
/// Requires `accept_data_entry_deletion` unless the data entry is still empty.
async fn delete_linked_data_entry(
    conn: &mut SqliteConnection,
    audit_service: &AuditService,
    committee_session: &CommitteeSession,
    polling_station_id: PollingStationId,
    accept_data_entry_deletion: Option<bool>,
) -> Result<(), APIError> {
    let ps = polling_station_repo::get(conn, polling_station_id).await?;
    let Some(data_entry_id) = ps.data_entry_id() else {
        return Ok(());
    };
    let status = data_entry_repo::get_status(conn, data_entry_id).await?;
    if status != DataEntryStatus::Empty && accept_data_entry_deletion != Some(true) {
        return Err(APIError::Conflict(
            "Investigation has data entries or results".into(),
            ErrorReference::InvestigationHasDataEntryOrResult,
        ));
    }
    delete_data_entry_for_polling_station(
        conn,
        audit_service,
        committee_session,
        polling_station_id,
    )
    .await
}

/// Reopen a concluded investigation back to InProgress
///
/// Deletes linked data entries if present (see [`delete_linked_data_entry`]).
async fn reopen_investigation(
    conn: &mut SqliteConnection,
    audit_service: &AuditService,
    committee_session: &CommitteeSession,
    polling_station_id: PollingStationId,
    current: InvestigationStatus,
    request: &PollingStationInvestigationUpdateRequest,
) -> Result<InvestigationStatus, APIError> {
    delete_linked_data_entry(
        conn,
        audit_service,
        committee_session,
        polling_station_id,
        request.accept_data_entry_deletion,
    )
    .await?;
    let mut status = current.reopen()?;
    status.update_in_progress(request.reason.clone())?;
    Ok(status)
}

/// Switch a concluded investigation to ConcludedWithoutNewResults
async fn switch_to_without_new_results(
    conn: &mut SqliteConnection,
    audit_service: &AuditService,
    committee_session: &CommitteeSession,
    polling_station_id: PollingStationId,
    current: InvestigationStatus,
    request: PollingStationInvestigationUpdateRequest,
) -> Result<InvestigationStatus, APIError> {
    let ps = polling_station_repo::get_next_session(conn, polling_station_id).await?;

    delete_linked_data_entry(
        conn,
        audit_service,
        committee_session,
        polling_station_id,
        request.accept_data_entry_deletion,
    )
    .await?;

    let findings = request.findings.unwrap_or_default();
    let status = current.switch_to_without_new_results(
        request.reason,
        findings,
        ps.is_new_polling_station(),
    )?;
    Ok(status)
}

/// Switch a concluded investigation to ConcludedWithNewResults
async fn switch_to_with_new_results(
    conn: &mut SqliteConnection,
    polling_station_id: PollingStationId,
    current: InvestigationStatus,
    request: PollingStationInvestigationUpdateRequest,
) -> Result<InvestigationStatus, APIError> {
    let de_id = polling_station_repo::create_data_entry(conn, polling_station_id)
        .await
        .map_err(APIError::from)?;

    let findings = request.findings.unwrap_or_default();
    let status = current.switch_to_with_new_results(request.reason, findings, de_id)?;
    Ok(status)
}

/// Update an investigation for a polling station
#[utoipa::path(
    put,
    path = "/api/polling_stations/{polling_station_id}/investigation",
    request_body = PollingStationInvestigationUpdateRequest,
    responses(
        (status = 200, description = "Polling station investigation updated successfully", body = PollingStationInvestigation),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 404, description = "Investigation not found", body = ErrorResponse),
        (status = 409, description = "Request cannot be completed", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse),
    ),
    params(
        ("polling_station_id" = PollingStationId, description = "Polling station database id"),
    ),
)]
async fn polling_station_investigation_update(
    user: User,
    State(pool): State<SqlitePool>,
    audit_service: AuditService,
    CurrentSessionPollingStationId(polling_station_id): CurrentSessionPollingStationId,
    Json(request): Json<PollingStationInvestigationUpdateRequest>,
) -> Result<PollingStationInvestigation, APIError> {
    let mut tx = pool.begin_immediate().await?;

    let committee_category =
        polling_station_repo::get_committee_category(&mut tx, polling_station_id).await?;
    user.role().is_authorized(committee_category)?;

    let committee_session = validate_and_get_committee_session(&mut tx, polling_station_id).await?;

    let ps = polling_station_repo::get_next_session(&mut tx, polling_station_id).await?;
    if ps.is_new_polling_station() && request.corrected_results == Some(false) {
        return Err(APIError::Conflict(
            "Investigation requires corrected results, because it is not part of a previous session".into(),
            ErrorReference::InvestigationRequiresCorrectedResults,
        ));
    }

    let current = investigation_repo::get(&mut tx, polling_station_id)
        .await?
        .ok_or_else(|| {
            APIError::NotFound(
                "Investigation not found".into(),
                ErrorReference::EntryNotFound,
            )
        })?;

    let status = apply_update(
        &mut tx,
        &audit_service,
        &committee_session,
        polling_station_id,
        current,
        request,
    )
    .await?;

    investigation_repo::save(&mut tx, polling_station_id, &status).await?;

    let investigation = PollingStationInvestigation::from((polling_station_id, &status));
    audit_service
        .log(
            &mut tx,
            &InvestigationUpdatedAuditData(investigation.clone()),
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

    Ok(investigation)
}

/// Delete an investigation for a polling station
#[utoipa::path(
    delete,
    path = "/api/polling_stations/{polling_station_id}/investigation",
    responses(
        (status = 204, description = "Polling station investigation deleted successfully"),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 404, description = "Investigation not found", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse),
    ),
    params(
        ("polling_station_id" = PollingStationId, description = "Polling station database id"),
    ),
)]
async fn polling_station_investigation_delete(
    user: User,
    State(pool): State<SqlitePool>,
    audit_service: AuditService,
    CurrentSessionPollingStationId(polling_station_id): CurrentSessionPollingStationId,
) -> Result<StatusCode, APIError> {
    let mut tx = pool.begin_immediate().await?;

    let committee_category =
        polling_station_repo::get_committee_category(&mut tx, polling_station_id).await?;
    user.role().is_authorized(committee_category)?;

    let committee_session = validate_and_get_committee_session(&mut tx, polling_station_id).await?;

    if !delete_investigation_for_polling_station(
        &mut tx,
        &audit_service,
        &committee_session,
        polling_station_id,
    )
    .await?
    {
        return Err(APIError::NotFound(
            "Investigation not found".into(),
            ErrorReference::EntryNotFound,
        ));
    }

    // Change committee session status if last investigation is deleted
    if !investigation_repo::has_investigations_for_committee_session(&mut tx, committee_session.id)
        .await?
    {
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

async fn get_previous_results(
    conn: &mut SqliteConnection,
    ps: &PollingStationForSession,
    election: &ElectionWithPoliticalGroups,
) -> Result<CommonPollingStationResults, APIError> {
    match ps.prev_data_entry_id() {
        Some(_) => match previous_results_for_polling_station(conn, ps.id()).await {
            Ok(results) => Ok(results),
            Err(_) => Err(APIError::NotFound(
                "Previous results not found for the current polling station".to_string(),
                ErrorReference::EntryNotFound,
            )),
        },
        None => match election.counting_method {
            Some(VoteCountingMethod::CSO) => {
                Ok(CSOFirstSessionResults::empty(election).as_common())
            }
            Some(VoteCountingMethod::DSO) => {
                Ok(DSOFirstSessionResults::empty(election).as_common())
            }
            None => Err(APIError::DataIntegrityError(
                "GSB election needs to have a vote counting method".to_string(),
            )),
        },
    }
}

fn get_corrigendum_file_name(
    election: &ElectionWithPoliticalGroups,
    polling_station_number: PollingStationNumber,
) -> Result<String, APIError> {
    match election.counting_method {
        Some(VoteCountingMethod::CSO) => Ok(format!(
            "Model_Na14-2_{}{}_Stembureau_{}_Bijlage_1.pdf",
            election.category.to_eml_code(),
            election.election_date.year(),
            polling_station_number
        )),
        Some(VoteCountingMethod::DSO) => Ok(format!(
            "Model_Na14-1_versie_2_{}{}_Stembureau_{}.pdf",
            election.category.to_eml_code(),
            election.election_date.year(),
            polling_station_number
        )),
        None => Err(APIError::DataIntegrityError(
            "GSB election needs to have a vote counting method".to_string(),
        )),
    }
}

/// Download a corrigendum for a polling station
#[utoipa::path(
    get,
    path = "/api/polling_stations/{polling_station_id}/investigation/download_corrigendum_pdf",
    responses(
        (
            status = 200,
            description = "PDF",
            content_type = "application/pdf",
            headers(
                ("Content-Disposition", description = "attachment; filename=\"filename.pdf\"")
            )
        ),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 404, description = "Not found", body = ErrorResponse),
        (status = 409, description = "Request cannot be completed", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse),
    ),
    params(
        ("polling_station_id" = PollingStationId, description = "Polling station database id"),
    ),
)]
async fn polling_station_investigation_download_corrigendum_pdf(
    user: User,
    State(pool): State<SqlitePool>,
    CurrentSessionPollingStationId(polling_station_id): CurrentSessionPollingStationId,
) -> Result<Attachment<Vec<u8>>, APIError> {
    let mut conn = pool.acquire().await?;

    let committee_category =
        polling_station_repo::get_committee_category(&mut conn, polling_station_id).await?;
    user.role().is_authorized(committee_category)?;

    let status = investigation_repo::get(&mut conn, polling_station_id)
        .await?
        .ok_or_else(|| {
            APIError::NotFound(
                "Investigation not found".into(),
                ErrorReference::EntryNotFound,
            )
        })?;
    let investigation = PollingStationInvestigation::from((polling_station_id, &status));

    let ps = polling_station_repo::get(&mut conn, polling_station_id).await?;
    let committee_session =
        committee_session_repo::get(&mut conn, ps.committee_session_id()).await?;
    let election: ElectionWithPoliticalGroups =
        election_repo::get(&mut conn, committee_session.election_id).await?;
    if election.counting_method == Some(VoteCountingMethod::DSO) {
        verify_committee_session_details_exist(&committee_session)?;
    }

    let previous_results = get_previous_results(&mut conn, &ps, &election).await?;

    let polling_station: PollingStation = ps.into_polling_station();

    let votes_tables = VotesTablesWithOnlyPreviousVotes::new(&election, &previous_results)?;

    let name = get_corrigendum_file_name(&election, polling_station.number)?;
    let input = match election.counting_method {
        Some(VoteCountingMethod::CSO) => ModelNa14_2Bijlage1Input {
            votes_tables,
            election: election.into(),
            polling_station,
            previous_results: previous_results.into(),
            investigation,
        }
        .to_pdf_file_model(name.clone()),
        Some(VoteCountingMethod::DSO) => ModelNa14_1Versie2Input {
            committee_session,
            votes_tables,
            election: election.into(),
            polling_station,
            previous_results: previous_results.into(),
            investigation,
        }
        .to_pdf_file_model(name.clone()),
        None => {
            return Err(APIError::DataIntegrityError(
                "GSB election needs to have a vote counting method".to_string(),
            ));
        }
    };

    let content = generate_pdf(input).await?;

    Ok(Attachment::new(content.buffer)
        .filename(&name)
        .content_type("application/pdf"))
}

#[cfg(test)]
mod tests {
    use sqlx::SqlitePool;
    use test_log::test;

    use super::*;
    use crate::{
        domain::{data_entry::DataEntryId, polling_station::PollingStationId},
        infra::audit_log::list_event_names,
        repository::{polling_station_repo::exists, user_repo::UserId},
    };

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_5_with_results"))))]
    async fn test_delete_investigation_deletes_linked_data_entry(pool: SqlitePool) {
        let mut conn = pool.acquire().await.unwrap();
        let audit_service = AuditService::new(
            Some(User::test_user(Role::CoordinatorGSB, UserId::from(1))),
            None,
        );
        let polling_station_id = PollingStationId::from(5211);
        let committee_session = validate_and_get_committee_session(&mut conn, polling_station_id)
            .await
            .unwrap();

        assert!(
            delete_investigation_for_polling_station(
                &mut conn,
                &audit_service,
                &committee_session,
                polling_station_id,
            )
            .await
            .unwrap()
        );

        assert!(
            investigation_repo::get(&mut conn, polling_station_id)
                .await
                .unwrap()
                .is_none()
        );
        assert!(matches!(
            polling_station_repo::get_data_entry_id(&mut conn, polling_station_id).await,
            Err(sqlx::Error::RowNotFound)
        ));
        assert!(matches!(
            data_entry_repo::get(&mut conn, DataEntryId::from(502)).await,
            Err(sqlx::Error::RowNotFound)
        ));
        assert_eq!(
            list_event_names(&mut conn).await.unwrap(),
            ["DataEntryDeleted", "InvestigationDeleted"]
        );
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_7_four_sessions"))))]
    async fn test_validation_ok(pool: SqlitePool) {
        let mut conn = pool.acquire().await.unwrap();

        let polling_station_id = PollingStationId::from(741); // session 4 (last)
        assert!(exists(&mut conn, polling_station_id).await.unwrap());

        let res = validate_and_get_committee_session(&mut conn, polling_station_id).await;

        let committee_session = res.unwrap();
        assert_eq!(committee_session.number, 4);
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_7_four_sessions"))))]
    async fn test_validation_err_polling_station_not_from_last_session(pool: SqlitePool) {
        let mut conn = pool.acquire().await.unwrap();

        let polling_station_id = PollingStationId::from(731); // session 3 (out of 4)
        assert!(exists(&mut conn, polling_station_id).await.unwrap());

        let res = validate_and_get_committee_session(&mut conn, polling_station_id).await;

        assert!(res.is_err());
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2"))))]
    async fn test_validation_err_polling_station_from_first_and_only_session(pool: SqlitePool) {
        let mut conn = pool.acquire().await.unwrap();

        let polling_station_id = PollingStationId::from(211); // part of first and only session
        assert!(exists(&mut conn, polling_station_id).await.unwrap());

        let res = validate_and_get_committee_session(&mut conn, polling_station_id).await;

        assert!(res.is_err());
    }

    mod authorization {
        use axum::{
            Json,
            extract::State,
            response::{IntoResponse, Response},
        };
        use http_body_util::BodyExt;
        use test_log::test;

        use super::*;
        use crate::{
            api::tests::{
                assert_committee_category_authorization_err,
                assert_committee_category_authorization_ok,
            },
            repository::user_repo::UserId,
        };

        async fn call_handlers(
            pool: SqlitePool,
            coordinator_role: Role,
            polling_station_id: PollingStationId,
        ) -> Vec<(&'static str, Response)> {
            let user = User::test_user(coordinator_role, UserId::from(1));
            let audit = AuditService::new(Some(user.clone()), None);

            #[rustfmt::skip]
            let results = vec![
                ("create", polling_station_investigation_create(user.clone(), State(pool.clone()), audit.clone(), CurrentSessionPollingStationId(polling_station_id), Json(PollingStationInvestigationCreateRequest { reason: "reason".into() })).await.into_response()),
                ("conclude", polling_station_investigation_conclude(user.clone(), State(pool.clone()), audit.clone(), CurrentSessionPollingStationId(polling_station_id), Json(PollingStationInvestigationConcludeRequest { findings: "findings".into(), corrected_results: false })).await.into_response()),
                ("update", polling_station_investigation_update(user.clone(), State(pool.clone()), audit.clone(), CurrentSessionPollingStationId(polling_station_id), Json(PollingStationInvestigationUpdateRequest { reason: "reason".into(), findings: Some("findings".into()), corrected_results: Some(false), accept_data_entry_deletion: Some(true) })).await.into_response()),
                ("delete", polling_station_investigation_delete(user.clone(), State(pool.clone()), audit.clone(), CurrentSessionPollingStationId(polling_station_id)).await.into_response()),
                ("download_corrigendum_pdf", polling_station_investigation_download_corrigendum_pdf(user.clone(), State(pool.clone()), CurrentSessionPollingStationId(polling_station_id)).await.into_response()),
            ];
            results
        }

        #[test(sqlx::test(fixtures(
            path = "../../fixtures",
            scripts("election_7_four_sessions")
        )))]
        async fn test_cso_committee_category_authorization_err(pool: SqlitePool) {
            let results =
                call_handlers(pool, Role::CoordinatorCSB, PollingStationId::from(741)).await;
            assert_committee_category_authorization_err(results).await;
        }

        #[test(sqlx::test(fixtures(
            path = "../../fixtures",
            scripts("election_7_four_sessions")
        )))]
        async fn test_cso_committee_category_authorization_ok(pool: SqlitePool) {
            let results =
                call_handlers(pool, Role::CoordinatorGSB, PollingStationId::from(741)).await;
            assert_committee_category_authorization_ok(results);
        }

        #[test(sqlx::test(fixtures(
            path = "../../fixtures",
            scripts("election_12_dso_with_results")
        )))]
        async fn test_dso_committee_category_authorization_err(pool: SqlitePool) {
            let results =
                call_handlers(pool, Role::CoordinatorCSB, PollingStationId::from(1229)).await;
            assert_committee_category_authorization_err(results).await;
        }

        #[test(sqlx::test(fixtures(
            path = "../../fixtures",
            scripts("election_12_dso_with_results")
        )))]
        async fn test_dso_committee_category_authorization_ok(pool: SqlitePool) {
            let results =
                call_handlers(pool, Role::CoordinatorGSB, PollingStationId::from(1229)).await;
            assert_committee_category_authorization_ok(results);
        }

        #[test(sqlx::test(fixtures(
            path = "../../fixtures",
            scripts("election_12_dso_with_results")
        )))]
        async fn polling_station_investigation_download_corrigendum_pdf_dso_missing_details_err(
            pool: SqlitePool,
        ) {
            let user = User::test_user(Role::CoordinatorGSB, UserId::from(1));
            let response = polling_station_investigation_download_corrigendum_pdf(
                user.clone(),
                State(pool.clone()),
                CurrentSessionPollingStationId(PollingStationId::from(12211)),
            )
            .await
            .into_response();
            let status = response.status();
            assert_eq!(
                status,
                StatusCode::NOT_FOUND,
                "handler 'polling_station_investigation_download_corrigendum_pdf'"
            );

            let body = response.into_body().collect().await.unwrap().to_bytes();
            let error: ErrorResponse = serde_json::from_slice(&body).unwrap();
            assert_eq!(
                error.reference,
                ErrorReference::EntryNotFound,
                "handler 'polling_station_investigation_download_corrigendum_pdf'"
            );
            let expected_error =
                "Committee session is missing start date, start time and location details";
            assert!(
                error.error.contains(expected_error),
                "handler 'polling_station_investigation_download_corrigendum_pdf'"
            );
        }
    }
}
