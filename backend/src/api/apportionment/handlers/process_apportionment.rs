use axum::{
    Json,
    extract::{Path, State},
};
use serde::Serialize;
use sqlx::SqlitePool;
use utoipa::ToSchema;

use crate::{
    APIError, ErrorResponse,
    api::{apportionment::structs::ElectionApportionmentResponse, election::ElectionAuditData},
    audit_log::AuditService,
    domain::{
        apportionment::SeatAssignment,
        election::{Election, ElectionId},
        tabulation::ElectionTotals,
    },
    infra::audit_log::{AsAuditEvent, AuditEventLevel, AuditEventType},
    repository::{election_repo, user_repo::User},
    service,
    service::ApportionmentResult,
};

#[derive(Serialize)]
pub struct ApportionmentProcessed(pub ElectionAuditData);
impl AsAuditEvent for ApportionmentProcessed {
    const EVENT_TYPE: AuditEventType = AuditEventType::ApportionmentProcessed;
    const EVENT_LEVEL: AuditEventLevel = AuditEventLevel::Success;
}

#[derive(Debug, PartialEq, Serialize, ToSchema)]
#[serde(tag = "status")]
pub enum ProcessApportionmentResponse {
    Finalised(ElectionApportionmentResponse),
    DrawingLotsRequired {
        election_totals: ElectionTotals,
        seat_assignment: SeatAssignment,
    },
}

/// Get the apportionment for an election
#[utoipa::path(
    post,
    path = "/api/elections/{election_id}/apportionment",
    responses(
        (status = 200, description = "Election Apportionment", body = ProcessApportionmentResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 404, description = "Not found", body = ErrorResponse),
        (status = 412, description = "Election apportionment is not yet available", body = ErrorResponse),
        (status = 422, description = "Election apportionment is not possible", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse),
    ),
    params(
        ("election_id" = ElectionId, description = "Election database id"),
    ),
)]
pub async fn process_apportionment(
    user: User,
    State(pool): State<SqlitePool>,
    audit_service: AuditService,
    Path(id): Path<ElectionId>,
) -> Result<Json<ProcessApportionmentResponse>, APIError> {
    use ProcessApportionmentResponse::*;
    let mut conn = pool.acquire().await?;

    let election = election_repo::get(&mut conn, id).await?;
    user.role().is_authorized(election.committee_category)?;

    let apportionment_result = service::process_apportionment(&mut conn, &election).await?;
    let apportionment_output = match apportionment_result {
        ApportionmentResult::Ok(apportionment_output) => Finalised(apportionment_output),
        ApportionmentResult::ListDrawingLotsRequired(_, election_totals, seat_assignment)
        | ApportionmentResult::CandidateDrawingLotsRequired(_, election_totals, seat_assignment) => {
            DrawingLotsRequired {
                election_totals,
                seat_assignment,
            }
        }
    };

    audit_service
        .log(
            &mut conn,
            &ApportionmentProcessed(Election::from(election).into()),
            None,
        )
        .await?;

    Ok(Json(apportionment_output))
}

#[cfg(test)]
mod tests {
    use axum::{
        extract::{Path, State},
        http::StatusCode,
        response::{IntoResponse, Response},
    };
    use http_body_util::BodyExt;
    use sqlx::SqlitePool;
    use test_log::test;

    use super::*;
    use crate::{
        domain::{
            committee_session::CommitteeSessionId,
            committee_session_status::CommitteeSessionStatus, role::Role,
        },
        error::ErrorReference,
        repository::user_repo::{User, UserId},
        service::change_committee_session_status,
    };

    #[test(sqlx::test(fixtures(
        path = "../../../../fixtures",
        scripts("election_8_csb_with_results")
    )))]
    async fn test_election_apportionment(pool: SqlitePool) {
        let mut conn = pool.acquire().await.unwrap();

        let user = User::test_user(Role::CoordinatorCSB, UserId::from(3));
        let audit_service = AuditService::new(Some(user.clone()), None);

        change_committee_session_status(
            &mut conn,
            CommitteeSessionId::from(801),
            CommitteeSessionStatus::Completed,
            audit_service.clone(),
        )
        .await
        .unwrap();

        let response =
            process_apportionment(user, State(pool), audit_service, Path(ElectionId::from(8)))
                .await
                .into_response();

        assert_eq!(response.status(), StatusCode::OK);
    }

    #[test(sqlx::test(fixtures(path = "../../../../fixtures", scripts("election_9_csb"))))]
    async fn test_election_apportionment_not_complete(pool: SqlitePool) {
        let user = User::test_user(Role::CoordinatorCSB, UserId::from(3));
        let audit_service = AuditService::new(Some(user.clone()), None);

        let response =
            process_apportionment(user, State(pool), audit_service, Path(ElectionId::from(9)))
                .await
                .into_response();

        assert_eq!(response.status(), StatusCode::PRECONDITION_FAILED);
        let body = response.into_body().collect().await.unwrap().to_bytes();
        let result: ErrorResponse = serde_json::from_slice(&body).unwrap();
        assert_eq!(
            result.reference,
            ErrorReference::ApportionmentCommitteeSessionNotCompleted
        );
    }

    mod authorization {
        use test_log::test;

        use super::*;
        use crate::api::tests::{
            assert_committee_category_authorization_err, assert_committee_category_authorization_ok,
        };

        async fn call_handlers(
            pool: SqlitePool,
            coordinator_role: Role,
        ) -> Vec<(&'static str, Response)> {
            let user = User::test_user(coordinator_role, UserId::from(3));
            let audit = AuditService::new(Some(user.clone()), None);

            #[rustfmt::skip]
            let results = vec![
                ("apportionment", process_apportionment(user.clone(), State(pool.clone()), audit.clone(), Path(ElectionId::from(8))).await.into_response()),
            ];
            results
        }

        #[test(sqlx::test(fixtures(
            path = "../../../../fixtures",
            scripts("election_8_csb_with_results")
        )))]
        async fn test_committee_category_authorization_err(pool: SqlitePool) {
            let results = call_handlers(pool.clone(), Role::CoordinatorGSB).await;
            assert_committee_category_authorization_err(results).await;

            let results = call_handlers(pool, Role::CoordinatorHSB).await;
            assert_committee_category_authorization_err(results).await;
        }

        #[test(sqlx::test(fixtures(
            path = "../../../../fixtures",
            scripts("election_8_csb_with_results")
        )))]
        async fn test_committee_category_authorization_ok(pool: SqlitePool) {
            let results = call_handlers(pool, Role::CoordinatorCSB).await;
            assert_committee_category_authorization_ok(results);
        }
    }
}
