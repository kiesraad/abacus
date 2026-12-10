use chrono::NaiveDateTime;
use sqlx::SqliteConnection;

use crate::{
    domain::{
        committee_session::CommitteeSessionId, committee_session_status::CommitteeSessionStatus,
    },
    repository::committee_session_repo,
};

/// Change committee session status to completed and add committee session details
pub async fn complete_committee_session(
    conn: &mut SqliteConnection,
    committee_session_id: CommitteeSessionId,
) {
    committee_session_repo::change_status(
        conn,
        committee_session_id,
        CommitteeSessionStatus::Completed,
    )
    .await
    .unwrap();

    committee_session_repo::update(
        conn,
        committee_session_id,
        "Juinen".to_string(),
        NaiveDateTime::parse_from_str("2026-03-19T09:15", "%Y-%m-%dT%H:%M").unwrap(),
    )
    .await
    .unwrap();
}
