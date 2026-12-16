use axum::{
    Json,
    extract::{Path, State},
};
use sqlx::SqlitePool;

use crate::{
    APIError, ErrorResponse, SqlitePoolExt,
    api::apportionment::{
        ApportionmentApiError, ApportionmentError, InvalidDeceasedCandidateAuditData,
    },
    domain::{
        apportionment_state::{ApportionmentState, DeceasedCandidate},
        election::ElectionId,
    },
    infra::audit_log::AuditService,
    repository::{election_repo, user_repo::User},
    service::{get_apportionment_state, update_apportionment_state},
};

/// Add deceased candidate
#[utoipa::path(
    post,
    path = "/api/elections/{election_id}/apportionment/add_deceased_candidate",
    request_body = DeceasedCandidate,
    responses(
        (status = 200, description = "Added deceased candidate", body = ApportionmentState),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 404, description = "Not found", body = ErrorResponse),
        (status = 409, description = "Invalid state", body = ErrorResponse),
        (status = 422, description = "Invalid deceased candidate", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse),
    ),
    params(
        ("election_id" = ElectionId, description = "Election database id"),
    ),
)]
pub async fn add_deceased_candidate(
    user: User,
    State(pool): State<SqlitePool>,
    audit_service: AuditService,
    Path(election_id): Path<ElectionId>,
    Json(candidate): Json<DeceasedCandidate>,
) -> Result<Json<ApportionmentState>, APIError> {
    let mut tx = pool.begin_immediate().await?;
    let election = election_repo::get(&mut tx, election_id).await?;

    user.role().is_authorized(election.committee_category)?;

    // Check the apportionment preconditions
    get_apportionment_state(&mut tx, election_id).await?;

    // Ensure the list and candidate are valid for the election
    if let Some(list) = election
        .political_groups
        .into_iter()
        .find(|g| g.number == candidate.pg_number)
    {
        if !list
            .candidates
            .into_iter()
            .any(|c| c.number == candidate.candidate_number)
        {
            audit_service
                .log(
                    &mut tx,
                    &ApportionmentError(InvalidDeceasedCandidateAuditData {
                        election_id,
                        deceased_candidate: candidate,
                    }),
                    None,
                )
                .await?;

            tx.commit().await?;
            return Err(ApportionmentApiError::InvalidDeceasedCandidate.into());
        }
    } else {
        audit_service
            .log(
                &mut tx,
                &ApportionmentError(InvalidDeceasedCandidateAuditData {
                    election_id,
                    deceased_candidate: candidate,
                }),
                None,
            )
            .await?;

        tx.commit().await?;
        return Err(ApportionmentApiError::InvalidDeceasedCandidate.into());
    }

    let state = update_apportionment_state(&mut tx, &audit_service, election_id, |state| {
        state.add_deceased_candidate(candidate)
    })
    .await?;

    tx.commit().await?;
    Ok(Json(state))
}

#[cfg(test)]
mod tests {
    use test_log::test;

    use super::*;
    use crate::{
        AuditEventLevel, AuditEventType, audit_log,
        domain::{
            apportionment_state::ApportionmentState, committee_session::CommitteeSessionId,
            committee_session_status::CommitteeSessionStatus, role::Role,
        },
        error::assert_delegated,
        repository::{apportionment_state_repo, committee_session_repo, user_repo::UserId},
    };

    #[test(sqlx::test(fixtures(
        path = "../../../../fixtures",
        scripts("election_8_csb_with_results")
    )))]
    async fn test_add_deceased_candidate(pool: SqlitePool) {
        let mut conn = pool.acquire().await.unwrap();
        let user = User::test_user(Role::CoordinatorCSB, UserId::from(3));
        let audit_service = AuditService::new(Some(user.clone()), None);
        let id = CommitteeSessionId::from(801);

        committee_session_repo::change_status(&mut conn, id, CommitteeSessionStatus::Completed)
            .await
            .expect("should change committee session status");

        apportionment_state_repo::upsert(
            &mut conn,
            id,
            &ApportionmentState::RegisteringDeceasedCandidates {
                deceased_candidates: vec![],
            },
        )
        .await
        .expect("should upsert initial state");

        let candidate = DeceasedCandidate::from(4, 4);
        let state = add_deceased_candidate(
            user,
            State(pool),
            audit_service,
            Path(ElectionId::from(8)),
            Json::from(candidate),
        )
        .await
        .expect("should call the handler successfully");

        assert_eq!(
            state.0,
            ApportionmentState::RegisteringDeceasedCandidates {
                deceased_candidates: vec![candidate]
            }
        );
    }

    #[test(sqlx::test(fixtures(
        path = "../../../../fixtures",
        scripts("election_8_csb_with_results")
    )))]
    async fn test_add_invalid_deceased_candidate(pool: SqlitePool) {
        let mut conn = pool.acquire().await.unwrap();
        let user = User::test_user(Role::CoordinatorCSB, UserId::from(3));
        let audit_service = AuditService::new(Some(user.clone()), None);
        let id = CommitteeSessionId::from(801);

        committee_session_repo::change_status(&mut conn, id, CommitteeSessionStatus::Completed)
            .await
            .expect("should change committee session status");

        apportionment_state_repo::upsert(
            &mut conn,
            id,
            &ApportionmentState::RegisteringDeceasedCandidates {
                deceased_candidates: vec![],
            },
        )
        .await
        .expect("should upsert initial state");

        let candidate = DeceasedCandidate::from(4, 10);
        let error = add_deceased_candidate(
            user,
            State(pool),
            audit_service,
            Path(ElectionId::from(8)),
            Json::from(candidate),
        )
        .await
        .expect_err("Should fail");

        assert_delegated(error, &ApportionmentApiError::InvalidDeceasedCandidate);

        audit_log::assert_last_event(
            &mut conn,
            AuditEventType::ApportionmentError,
            AuditEventLevel::Error,
            serde_json::json!({
                "deceased_candidate": {
                    "candidate_number": 10,
                    "pg_number": 4,
                },
                "election_id": 8,
            }),
            None,
        )
        .await;
    }

    #[test(sqlx::test(fixtures(
        path = "../../../../fixtures",
        scripts("election_8_csb_with_results")
    )))]
    async fn test_add_invalid_deceased_candidate_list(pool: SqlitePool) {
        let mut conn = pool.acquire().await.unwrap();
        let user = User::test_user(Role::CoordinatorCSB, UserId::from(3));
        let audit_service = AuditService::new(Some(user.clone()), None);
        let id = CommitteeSessionId::from(801);

        committee_session_repo::change_status(&mut conn, id, CommitteeSessionStatus::Completed)
            .await
            .expect("should change committee session status");

        apportionment_state_repo::upsert(
            &mut conn,
            id,
            &ApportionmentState::RegisteringDeceasedCandidates {
                deceased_candidates: vec![],
            },
        )
        .await
        .expect("should upsert initial state");

        let candidate = DeceasedCandidate::from(10, 4);
        let error = add_deceased_candidate(
            user,
            State(pool),
            audit_service,
            Path(ElectionId::from(8)),
            Json::from(candidate),
        )
        .await
        .expect_err("Should fail");

        assert_delegated(error, &ApportionmentApiError::InvalidDeceasedCandidate);

        audit_log::assert_last_event(
            &mut conn,
            AuditEventType::ApportionmentError,
            AuditEventLevel::Error,
            serde_json::json!({
                "deceased_candidate": {
                    "candidate_number": 4,
                    "pg_number": 10,
                },
                "election_id": 8,
            }),
            None,
        )
        .await;
    }
}
