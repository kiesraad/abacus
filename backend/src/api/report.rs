use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
};
use chrono::{DateTime, Local};
use pdf_gen::zip::{ZipResponse, ZipResponseError, zip_files, zip_single_file};
use sqlx::{SqliteConnection, SqlitePool};
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::{
    APIError, AppState, ErrorResponse, SqlitePoolExt,
    api::middleware::authentication::RouteAuthorization,
    domain::{
        committee_session::{CommitteeSession, CommitteeSessionId},
        election::{ElectionId, ElectionWithPoliticalGroups},
        filename::{format_datetime, hyphenate},
        role::Role,
        tabulation::TabulationError,
    },
    error::{ApiErrorResponse, ErrorReference},
    infra::audit_log::AuditService,
    repository::{
        committee_session_repo::{self},
        election_repo,
        user_repo::User,
    },
    service::{get_files_csb_election, get_files_gsb_election, get_files_hsb_election},
};

#[derive(Debug, PartialEq)]
pub enum ReportApiError {
    ApportionmentStateNotFinalised,
}

impl ApiErrorResponse for ReportApiError {
    fn to_response_parts(&self) -> (StatusCode, ErrorResponse) {
        match self {
            ReportApiError::ApportionmentStateNotFinalised => (
                StatusCode::CONFLICT,
                ErrorResponse::new(
                    "Apportionment state not finalised",
                    ErrorReference::InvalidApportionmentState,
                    false,
                ),
            ),
        }
    }
}

impl ApiErrorResponse for TabulationError {
    /// Tabulation only reads stored results, so any failure is an internal
    /// server error and not a user error.
    fn to_response_parts(&self) -> (StatusCode, ErrorResponse) {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            ErrorResponse::new(
                "Internal server error",
                ErrorReference::InternalServerError,
                false,
            ),
        )
    }
}

pub fn router() -> OpenApiRouter<AppState> {
    use Role::*;

    OpenApiRouter::default()
        .routes(routes!(election_download_zip_results_gsb).authorize(&[CoordinatorGSB]))
        .routes(routes!(election_download_zip_results_hsb).authorize(&[CoordinatorHSB]))
        .routes(routes!(election_download_zip_results_csb).authorize(&[CoordinatorCSB]))
        .routes(routes!(election_download_zip_attachment_csb).authorize(&[CoordinatorCSB]))
        .routes(routes!(election_download_zip_total_counts_csb).authorize(&[CoordinatorCSB]))
}

// TODO: TK CSB doesn't have a region category
pub fn download_zip_filename(
    base: &str,
    election: &ElectionWithPoliticalGroups,
    created_at: DateTime<Local>,
) -> String {
    format!(
        "{}_{}_{}_{}-{}.zip",
        base,
        election.election_id.to_lowercase(),
        election.region_category(),
        hyphenate(&election.authority_region),
        format_datetime(created_at),
    )
}

/// Replaces the extension of the given filename with .zip
pub fn with_zip_extension(filename: &str) -> String {
    let base = filename.split('.').next().unwrap_or("Noname");
    format!("{}.zip", base)
}

pub async fn get_election_committee_session(
    conn: &mut SqliteConnection,
    election_id: ElectionId,
    committee_session_id: CommitteeSessionId,
) -> Result<(ElectionWithPoliticalGroups, CommitteeSession), APIError> {
    let committee_session = committee_session_repo::get(conn, committee_session_id).await?;
    if committee_session.election_id != election_id {
        return Err(APIError::NotFound(
            "Committee session does not match election".to_string(),
            ErrorReference::EntryNotFound,
        ));
    }

    let election = election_repo::get(conn, election_id).await?;

    Ok((election, committee_session))
}

/// Download a zip containing a PDF for the PV, the signed EML and the CSV with GSB election results, plus the overview PDF (Model P 2a) for next sessions
#[utoipa::path(
    get,
    path = "/api/elections/{election_id}/committee_sessions/{committee_session_id}/download_zip_results",
    responses(
        (
            status = 200,
            description = "ZIP",
            content_type = "application/zip",
            headers(
                ("Content-Disposition", description = "attachment; filename=\"filename.zip\"")
            )
        ),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 404, description = "Not found", body = ErrorResponse),
        (status = 409, description = "Request cannot be completed", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse),
    ),
    params(
        ("election_id" = ElectionId, description = "Election database id"),
        ("committee_session_id" = CommitteeSessionId, description = "Committee session database id"),
    ),
)]
pub async fn election_download_zip_results_gsb(
    user: User,
    State(pool): State<SqlitePool>,
    audit_service: AuditService,
    Path((election_id, committee_session_id)): Path<(ElectionId, CommitteeSessionId)>,
) -> Result<impl IntoResponse, APIError> {
    let mut tx = pool.begin_immediate().await?;

    let committee_category =
        committee_session_repo::get_committee_category(&mut tx, committee_session_id).await?;
    user.role().is_authorized(committee_category)?;

    let (election, committee_session) =
        get_election_committee_session(&mut tx, election_id, committee_session_id).await?;
    let files = get_files_gsb_election(&mut tx, audit_service, committee_session.id).await?;
    tx.commit().await?;

    let base_name = if committee_session.is_next_session() {
        "correctie"
    } else {
        "definitieve-documenten"
    };
    let created_at = files.created_at().with_timezone(&Local);
    let download_zip_filename = download_zip_filename(base_name, &election, created_at);

    // The EML is always generated and stored together with its signature
    let results_eml = match (files.results_eml, files.results_eml_signature) {
        (Some(eml), Some(signature)) => Some((eml, signature)),
        (None, None) => None,
        _ => {
            return Err(APIError::DataIntegrityError(
                "GSB results EML and its signature should both be present".to_string(),
            ));
        }
    };

    let (zip_response, mut zip_writer) = ZipResponse::new(&download_zip_filename);

    tokio::spawn(async move {
        if let Some(pdf_file) = files.results_pdf {
            zip_writer.add_file(&pdf_file.name, &pdf_file.data).await?;
        }

        if let Some((eml, signature)) = results_eml {
            let xml_zip_filename = with_zip_extension(&eml.name);
            let xml_zip =
                zip_files(&[(&eml.name, &eml.data), (&signature.name, &signature.data)]).await?;
            zip_writer.add_file(&xml_zip_filename, &xml_zip).await?;
        }

        if let Some(csv_file) = files.results_csv {
            zip_writer.add_file(&csv_file.name, &csv_file.data).await?;
        }

        if let Some(overview_file) = files.overview_pdf {
            zip_writer
                .add_file(&overview_file.name, &overview_file.data)
                .await?;
        }

        zip_writer.finish().await?;

        Ok::<(), ZipResponseError>(())
    });

    Ok(zip_response)
}

/// Download a zip containing a PDF for the PV, the signed EML and the CSV with HSB election results
#[utoipa::path(
    get,
    path = "/api/elections/{election_id}/committee_sessions/{committee_session_id}/download_zip_results_hsb",
    responses(
        (
            status = 200,
            description = "ZIP",
            content_type = "application/zip",
            headers(
                ("Content-Disposition", description = "attachment; filename=\"filename.zip\"")
            )
        ),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 404, description = "Not found", body = ErrorResponse),
        (status = 409, description = "Request cannot be completed", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse),
    ),
    params(
        ("election_id" = ElectionId, description = "Election database id"),
        ("committee_session_id" = CommitteeSessionId, description = "Committee session database id"),
    ),
)]
pub async fn election_download_zip_results_hsb(
    user: User,
    State(pool): State<SqlitePool>,
    audit_service: AuditService,
    Path((election_id, committee_session_id)): Path<(ElectionId, CommitteeSessionId)>,
) -> Result<impl IntoResponse, APIError> {
    let mut tx = pool.begin_immediate().await?;

    let committee_category =
        committee_session_repo::get_committee_category(&mut tx, committee_session_id).await?;
    user.role().is_authorized(committee_category)?;

    let (election, committee_session) =
        get_election_committee_session(&mut tx, election_id, committee_session_id).await?;
    let files = get_files_hsb_election(&mut tx, audit_service, committee_session.id).await?;
    tx.commit().await?;

    let created_at = files.created_at().with_timezone(&Local);
    let download_zip_filename =
        download_zip_filename("definitieve-documenten", &election, created_at);

    // The EML is always generated and stored together with its signature
    let results_eml = match (files.results_eml, files.results_eml_signature) {
        (Some(eml), Some(signature)) => Some((eml, signature)),
        (None, None) => None,
        _ => {
            return Err(APIError::DataIntegrityError(
                "HSB results EML and its signature should both be present".to_string(),
            ));
        }
    };

    let (zip_response, mut zip_writer) = ZipResponse::new(&download_zip_filename);

    tokio::spawn(async move {
        if let Some(pdf_file) = files.results_pdf {
            zip_writer.add_file(&pdf_file.name, &pdf_file.data).await?;
        }

        if let Some((eml, signature)) = results_eml {
            let xml_zip_filename = with_zip_extension(&eml.name);
            let xml_zip =
                zip_files(&[(&eml.name, &eml.data), (&signature.name, &signature.data)]).await?;
            zip_writer.add_file(&xml_zip_filename, &xml_zip).await?;
        }

        if let Some(csv_file) = files.results_csv {
            zip_writer.add_file(&csv_file.name, &csv_file.data).await?;
        }

        zip_writer.finish().await?;

        Ok::<(), ZipResponseError>(())
    });

    Ok(zip_response)
}

/// Download a zip containing a PDF for the PV and the EML with CSB election results
#[utoipa::path(
    get,
    path = "/api/elections/{election_id}/committee_sessions/{committee_session_id}/download_zip_results_csb",
    responses(
        (
            status = 200,
            description = "ZIP",
            content_type = "application/zip",
            headers(
                ("Content-Disposition", description = "attachment; filename=\"filename.zip\"")
            )
        ),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 404, description = "Not found", body = ErrorResponse),
        (status = 409, description = "Request cannot be completed", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse),
    ),
    params(
        ("election_id" = ElectionId, description = "Election database id"),
        ("committee_session_id" = CommitteeSessionId, description = "Committee session database id"),
    ),
)]
pub async fn election_download_zip_results_csb(
    user: User,
    State(pool): State<SqlitePool>,
    audit_service: AuditService,
    Path((election_id, committee_session_id)): Path<(ElectionId, CommitteeSessionId)>,
) -> Result<impl IntoResponse, APIError> {
    let mut tx = pool.begin_immediate().await?;

    let committee_category =
        committee_session_repo::get_committee_category(&mut tx, committee_session_id).await?;
    user.role().is_authorized(committee_category)?;

    let (election, committee_session) =
        get_election_committee_session(&mut tx, election_id, committee_session_id).await?;
    let files = get_files_csb_election(&mut tx, audit_service, committee_session.id).await?;
    tx.commit().await?;

    let created_at = files.created_at().with_timezone(&Local);
    let download_zip_filename =
        download_zip_filename("vaststelling-uitslag", &election, created_at);

    let (zip_response, mut zip_writer) = ZipResponse::new(&download_zip_filename);

    tokio::spawn(async move {
        if let Some(pdf_file) = files.results_pdf {
            zip_writer.add_file(&pdf_file.name, &pdf_file.data).await?;
        }

        if let Some(eml_results_file) = files.results_eml {
            let xml_zip_filename = with_zip_extension(&eml_results_file.name);
            let xml_zip = zip_single_file(&eml_results_file.name, &eml_results_file.data).await?;
            zip_writer.add_file(&xml_zip_filename, &xml_zip).await?;
        }

        zip_writer.finish().await?;

        Ok::<(), ZipResponseError>(())
    });

    Ok(zip_response)
}

/// Download a zip containing a PDF with model P 22-2 Bijlage 1 for CSB
#[utoipa::path(
    get,
    path = "/api/elections/{election_id}/committee_sessions/{committee_session_id}/download_zip_attachment_csb",
    responses(
        (
            status = 200,
            description = "ZIP",
            content_type = "application/zip",
            headers(
                ("Content-Disposition", description = "attachment; filename=\"filename.zip\"")
            )
        ),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 404, description = "Not found", body = ErrorResponse),
        (status = 409, description = "Request cannot be completed", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse),
    ),
    params(
        ("election_id" = ElectionId, description = "Election database id"),
        ("committee_session_id" = CommitteeSessionId, description = "Committee session database id"),
    ),
)]
pub async fn election_download_zip_attachment_csb(
    user: User,
    State(pool): State<SqlitePool>,
    audit_service: AuditService,
    Path((election_id, committee_session_id)): Path<(ElectionId, CommitteeSessionId)>,
) -> Result<impl IntoResponse, APIError> {
    let mut tx = pool.begin_immediate().await?;

    let committee_category =
        committee_session_repo::get_committee_category(&mut tx, committee_session_id).await?;
    user.role().is_authorized(committee_category)?;

    let (election, committee_session) =
        get_election_committee_session(&mut tx, election_id, committee_session_id).await?;
    let files = get_files_csb_election(&mut tx, audit_service, committee_session.id).await?;
    tx.commit().await?;

    let created_at = files.created_at().with_timezone(&Local);
    let download_zip_filename = download_zip_filename("model-p22-2-bijlage", &election, created_at);

    let (zip_response, mut zip_writer) = ZipResponse::new(&download_zip_filename);

    tokio::spawn(async move {
        if let Some(attachment_pdf_file) = files.attachment_pdf {
            zip_writer
                .add_file(&attachment_pdf_file.name, &attachment_pdf_file.data)
                .await?;
        }

        zip_writer.finish().await?;

        Ok::<(), ZipResponseError>(())
    });

    Ok(zip_response)
}

/// Download a zip containing the CSV and a zip with the EML with CSB total counts
#[utoipa::path(
    get,
    path = "/api/elections/{election_id}/committee_sessions/{committee_session_id}/download_zip_total_counts_csb",
    responses(
        (
            status = 200,
            description = "ZIP",
            content_type = "application/zip",
            headers(
                ("Content-Disposition", description = "attachment; filename=\"filename.zip\"")
            )
        ),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 404, description = "Not found", body = ErrorResponse),
        (status = 409, description = "Request cannot be completed", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse),
    ),
    params(
        ("election_id" = ElectionId, description = "Election database id"),
        ("committee_session_id" = CommitteeSessionId, description = "Committee session database id"),
    ),
)]
pub async fn election_download_zip_total_counts_csb(
    user: User,
    State(pool): State<SqlitePool>,
    audit_service: AuditService,
    Path((election_id, committee_session_id)): Path<(ElectionId, CommitteeSessionId)>,
) -> Result<impl IntoResponse, APIError> {
    let mut tx = pool.begin_immediate().await?;

    let committee_category =
        committee_session_repo::get_committee_category(&mut tx, committee_session_id).await?;
    user.role().is_authorized(committee_category)?;

    let (election, committee_session) =
        get_election_committee_session(&mut tx, election_id, committee_session_id).await?;
    let files = get_files_csb_election(&mut tx, audit_service, committee_session.id).await?;
    tx.commit().await?;

    let created_at = files.created_at().with_timezone(&Local);
    let download_zip_filename =
        download_zip_filename("definitieve-documenten", &election, created_at);

    let (zip_response, mut zip_writer) = ZipResponse::new(&download_zip_filename);

    tokio::spawn(async move {
        if let Some(csv_counts) = files.csv_counts {
            zip_writer
                .add_file(&csv_counts.name, &csv_counts.data)
                .await?;
        }

        if let Some(total_counts_eml_file) = files.total_counts_eml {
            let xml_zip_filename = with_zip_extension(&total_counts_eml_file.name);
            let xml_zip =
                zip_single_file(&total_counts_eml_file.name, &total_counts_eml_file.data).await?;
            zip_writer.add_file(&xml_zip_filename, &xml_zip).await?;
        }

        zip_writer.finish().await?;

        Ok::<(), ZipResponseError>(())
    });

    Ok(zip_response)
}

#[cfg(test)]
mod tests {
    use axum::{
        extract::{Path, State},
        response::{IntoResponse, Response},
    };
    use chrono::NaiveDateTime;
    use http_body_util::BodyExt;
    use sqlx::SqlitePool;
    use test_log::test;

    use super::*;
    use crate::{
        api::tests::{
            assert_committee_category_authorization_err, assert_committee_category_authorization_ok,
        },
        domain::{
            committee_session_status::CommitteeSessionStatus,
            data_entry::DataEntrySourceNumber,
            election::{CandidateNumber, PGNumber},
            role::Role,
            validate::DataError,
        },
        repository::{
            committee_session_repo::{self, change_status},
            user_repo::{User, UserId},
        },
    };

    async fn call_handlers_gsb(
        pool: SqlitePool,
        coordinator_role: Role,
        election_id: ElectionId,
    ) -> Vec<(&'static str, Response)> {
        let user = User::test_user(coordinator_role, UserId::from(1));
        let audit = AuditService::new(Some(user.clone()), None);
        let committee_session_id = CommitteeSessionId::from(5);

        #[rustfmt::skip]
            let results = vec![
                ("download_zip_results_gsb", election_download_zip_results_gsb(user.clone(), State(pool.clone()), audit.clone(), Path((election_id, committee_session_id))).await.into_response()),
            ];
        results
    }

    async fn call_handlers_hsb(
        pool: SqlitePool,
        coordinator_role: Role,
        election_id: ElectionId,
    ) -> Vec<(&'static str, Response)> {
        let user = User::test_user(coordinator_role, UserId::from(1));
        let audit = AuditService::new(Some(user.clone()), None);
        let committee_session_id = CommitteeSessionId::from(1501);

        #[rustfmt::skip]
            let results = vec![
                ("download_zip_results_hsb", election_download_zip_results_hsb(user.clone(), State(pool.clone()), audit.clone(), Path((election_id, committee_session_id))).await.into_response()),
            ];
        results
    }

    async fn call_handlers_csb(
        pool: SqlitePool,
        coordinator_role: Role,
        election_id: ElectionId,
    ) -> Vec<(&'static str, Response)> {
        let mut conn = pool.acquire().await.unwrap();
        let user = User::test_user(coordinator_role, UserId::from(1));
        let audit = AuditService::new(Some(user.clone()), None);
        let committee_session_id = CommitteeSessionId::from(801);

        // Change committee session status to completed
        change_status(
            &mut conn,
            committee_session_id,
            CommitteeSessionStatus::Completed,
        )
        .await
        .unwrap();

        // Change committee session details
        committee_session_repo::update(
            &mut conn,
            committee_session_id,
            "Juinen".to_string(),
            NaiveDateTime::parse_from_str("2026-03-19T09:15", "%Y-%m-%dT%H:%M").unwrap(),
        )
        .await
        .unwrap();

        #[rustfmt::skip]
            let results = vec![
                ("download_zip_results_csb", election_download_zip_results_csb(user.clone(), State(pool.clone()), audit.clone(), Path((election_id, committee_session_id))).await.into_response()),
                ("download_zip_attachment_csb", election_download_zip_attachment_csb(user.clone(), State(pool.clone()), audit.clone(), Path((election_id, committee_session_id))).await.into_response()),
                ("download_zip_total_counts_csb", election_download_zip_total_counts_csb(user.clone(), State(pool.clone()), audit.clone(), Path((election_id, committee_session_id))).await.into_response()),
            ];
        results
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_5_with_results"))))]
    async fn test_gsb_election_committee_category_authorization_err(pool: SqlitePool) {
        let results = call_handlers_gsb(pool, Role::CoordinatorCSB, ElectionId::from(5)).await;
        assert_committee_category_authorization_err(results).await;
    }

    #[test(sqlx::test(fixtures(
        path = "../../fixtures",
        scripts("election_5_with_results", "signing_keypair")
    )))]
    async fn test_gsb_election_committee_category_authorization_ok(pool: SqlitePool) {
        let results = call_handlers_gsb(pool, Role::CoordinatorGSB, ElectionId::from(5)).await;
        assert_committee_category_authorization_ok(results);
    }

    #[test(sqlx::test(fixtures(
        path = "../../fixtures",
        scripts("election_15_hsb_tk_with_results")
    )))]
    async fn test_hsb_election_committee_category_authorization_err(pool: SqlitePool) {
        let results = call_handlers_hsb(pool, Role::CoordinatorGSB, ElectionId::from(15)).await;
        assert_committee_category_authorization_err(results).await;
    }

    #[test(sqlx::test(fixtures(
        path = "../../fixtures",
        scripts("election_15_hsb_tk_with_results")
    )))]
    async fn test_hsb_election_committee_category_authorization_ok(pool: SqlitePool) {
        let results = call_handlers_hsb(pool, Role::CoordinatorHSB, ElectionId::from(15)).await;
        assert_committee_category_authorization_ok(results);
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_8_csb_with_results"))))]
    async fn test_csb_election_committee_category_authorization_err(pool: SqlitePool) {
        let results = call_handlers_csb(pool, Role::CoordinatorGSB, ElectionId::from(8)).await;
        assert_committee_category_authorization_err(results).await;
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_8_csb_with_results"))))]
    async fn test_csb_election_committee_category_authorization_ok(pool: SqlitePool) {
        let results = call_handlers_csb(pool, Role::CoordinatorCSB, ElectionId::from(8)).await;
        assert_committee_category_authorization_ok(results);
    }

    #[test(sqlx::test(fixtures(
        path = "../../fixtures",
        scripts(
            "election_5_with_results",
            "election_8_csb_with_results",
            "election_15_hsb_tk_with_results"
        )
    )))]
    async fn test_err_election_committee_session_mismatch(pool: SqlitePool) {
        // Passing non-matching election ids
        let gsb_results =
            call_handlers_gsb(pool.clone(), Role::CoordinatorGSB, ElectionId::from(4)).await;
        let hsb_results =
            call_handlers_hsb(pool.clone(), Role::CoordinatorHSB, ElectionId::from(14)).await;
        let csb_results = call_handlers_csb(pool, Role::CoordinatorCSB, ElectionId::from(7)).await;

        let results = gsb_results
            .into_iter()
            .chain(hsb_results)
            .chain(csb_results);
        for (handler, response) in results {
            let body = response.into_body().collect().await.unwrap().to_bytes();
            let error: ErrorResponse = serde_json::from_slice(&body).unwrap();
            assert_eq!(
                error.reference,
                ErrorReference::EntryNotFound,
                "handler '{handler}'"
            );
            assert_eq!(
                error.error, "Committee session does not match election",
                "handler '{handler}'"
            );
        }
    }

    #[test]
    fn tabulation_error_response_parts() {
        let errors = [
            TabulationError::DataEntrySourceRepeated(DataEntrySourceNumber::PollingStation(1)),
            TabulationError::InvalidData(
                DataEntrySourceNumber::PollingStation(1),
                DataError::new("invalid"),
            ),
            TabulationError::CandidateNotFound {
                political_group: PGNumber::from(1),
                candidate: CandidateNumber::from(3),
            },
        ];
        for error in errors {
            let (status, response) = error.to_response_parts();
            assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "{error:?}");
            assert_eq!(response.reference, ErrorReference::InternalServerError);
            assert_eq!(response.error, "Internal server error");
            assert!(!response.fatal);
        }
    }
}
