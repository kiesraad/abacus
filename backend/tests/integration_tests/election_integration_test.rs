#![cfg(test)]

mod election_list {
    use abacus::domain::election::CommitteeCategory;
    use axum::http::StatusCode;
    use sqlx::SqlitePool;
    use test_log::test;

    use crate::{
        shared::{FixtureUser::*, login},
        utils::serve_api,
    };

    #[test(sqlx::test(fixtures(
        path = "../../fixtures",
        scripts("election_4", "election_5_with_results", "election_9_csb", "users")
    )))]
    async fn test_election_list_works(pool: SqlitePool) {
        let addr = serve_api(pool).await;

        let url = format!("http://{addr}/api/elections");
        let typist_cookie = login(&addr, TypistGSB).await;
        let response = reqwest::Client::new()
            .get(&url)
            .header("cookie", typist_cookie)
            .send()
            .await
            .unwrap();

        // Ensure the response is what we expect
        assert_eq!(response.status(), StatusCode::OK);
        let body: serde_json::Value = response.json().await.unwrap();
        let committee_sessions = body["committee_sessions"].as_array().unwrap();
        assert_eq!(committee_sessions.len(), 2);
        assert_eq!(committee_sessions[1]["number"], 2);
        assert_eq!(committee_sessions[1]["status"], "data_entry");
        assert_eq!(body["elections"].as_array().unwrap().len(), 2);
    }

    #[test(sqlx::test(fixtures(
        path = "../../fixtures",
        scripts("election_4", "election_9_csb", "election_14_hsb_tk", "users")
    )))]
    async fn test_election_list_works_admin_can_see_all_elections(pool: SqlitePool) {
        let addr = serve_api(pool).await;

        let url = format!("http://{addr}/api/elections");
        let typist_cookie = login(&addr, Admin).await;
        let response = reqwest::Client::new()
            .get(&url)
            .header("cookie", typist_cookie)
            .send()
            .await
            .unwrap();

        // Ensure the response is what we expect
        assert_eq!(response.status(), StatusCode::OK);
        let body: serde_json::Value = response.json().await.unwrap();
        assert_eq!(body["committee_sessions"].as_array().unwrap().len(), 3);
        assert_eq!(body["elections"].as_array().unwrap().len(), 3);
    }

    #[test(sqlx::test(fixtures(
        path = "../../fixtures",
        scripts("election_4", "election_9_csb", "election_14_hsb_tk", "users")
    )))]
    async fn test_election_listing_only_elections_of_same_committee_as_user(pool: SqlitePool) {
        let cases = [
            (
                CoordinatorCSB,
                CommitteeCategory::CSB.to_string().to_uppercase(),
            ),
            (
                CoordinatorHSB,
                CommitteeCategory::HSB.to_string().to_uppercase(),
            ),
            (
                CoordinatorGSB,
                CommitteeCategory::GSB.to_string().to_uppercase(),
            ),
            (TypistCSB, CommitteeCategory::CSB.to_string().to_uppercase()),
            (TypistHSB, CommitteeCategory::HSB.to_string().to_uppercase()),
            (TypistGSB, CommitteeCategory::GSB.to_string().to_uppercase()),
        ];
        let addr = serve_api(pool).await;
        for (user, committee_category) in cases {
            let user_cookie = login(&addr, user).await;
            let url = format!("http://{addr}/api/elections");
            let response = reqwest::Client::new()
                .get(&url)
                .header("cookie", user_cookie)
                .send()
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::OK);
            let body: serde_json::Value = response.json().await.unwrap();
            assert_eq!(body["committee_sessions"].as_array().unwrap().len(), 1);
            let elections = body["elections"].as_array().unwrap();
            assert_eq!(elections.len(), 1);
            assert_eq!(elections[0]["committee_category"], committee_category);
        }
    }
}

mod election_details {
    use axum::http::StatusCode;
    use sqlx::SqlitePool;
    use test_log::test;

    use crate::{
        shared::{FixtureUser::*, login},
        utils::serve_api,
    };

    #[test(sqlx::test(fixtures(
        path = "../../fixtures",
        scripts("election_5_with_results", "users")
    )))]
    async fn test_election_details_works(pool: SqlitePool) {
        let addr = serve_api(pool).await;

        let url = format!("http://{addr}/api/elections/5");
        let typist_cookie = login(&addr, TypistGSB).await;
        let response = reqwest::Client::new()
            .get(&url)
            .header("cookie", typist_cookie)
            .send()
            .await
            .unwrap();

        // Ensure the response is what we expect
        assert_eq!(response.status(), StatusCode::OK);
        let body: serde_json::Value = response.json().await.unwrap();
        assert_eq!(body["current_committee_session"]["status"], "data_entry");
        assert_eq!(body["committee_sessions"].as_array().unwrap().len(), 2);
        assert_eq!(
            body["election"]["name"],
            "Corrigendum Gemeenteraad Juinen 2026"
        );
        let polling_stations = body["polling_stations"].as_array().unwrap();
        assert_eq!(polling_stations.len(), 2);
        assert!(polling_stations.iter().any(|ps| ps["name"] == "Testgebouw"));
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("users"))))]
    async fn test_election_details_not_found(pool: SqlitePool) {
        let addr = serve_api(pool).await;

        let url: String = format!("http://{addr}/api/elections/1");
        let typist_cookie = login(&addr, TypistGSB).await;
        let response = reqwest::Client::new()
            .get(&url)
            .header("cookie", typist_cookie)
            .send()
            .await
            .unwrap();

        // Ensure the response is what we expect
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }
}

mod election_import {
    use axum::http::StatusCode;
    use sqlx::SqlitePool;
    use test_log::test;

    use crate::{
        shared::{FixtureUser::*, login},
        utils::serve_api,
    };

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("users"))))]
    async fn test_election_import_payload_too_large(pool: SqlitePool) {
        use abacus::MAX_BODY_SIZE_MB;
        use reqwest::Body;

        let addr = serve_api(pool).await;

        // Create a payload that is larger than MAX_BODY_SIZE_MB
        let body = Vec::from_iter((0..MAX_BODY_SIZE_MB * 1024 * 1024 + 1).map(|_| b'a'));

        let url = format!("http://{addr}/api/elections/import");
        let admin_cookie = login(&addr, Admin).await;
        let response = reqwest::Client::new()
            .post(&url)
            .header("cookie", admin_cookie)
            .header("Content-Type", "application/json")
            .body(Body::from(body))
            .send()
            .await
            .unwrap();

        // Ensure the response is what we expect
        assert_eq!(response.status(), StatusCode::PAYLOAD_TOO_LARGE);
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("users"))))]
    async fn test_election_import_payload_not_too_large(pool: SqlitePool) {
        use abacus::MAX_BODY_SIZE_MB;
        use reqwest::Body;

        let addr = serve_api(pool).await;

        // Create a MAX_BODY_SIZE_MB payload (should return a 400 instead of a 413)
        let body = Vec::from_iter((0..MAX_BODY_SIZE_MB * 1024 * 1024).map(|_| b'a'));

        let url = format!("http://{addr}/api/elections/import");
        let admin_cookie = login(&addr, Admin).await;
        let response = reqwest::Client::new()
            .post(&url)
            .header("cookie", admin_cookie)
            .header("Content-Type", "application/json")
            .body(Body::from(body))
            .send()
            .await
            .unwrap();

        // Ensure the response is what we expect
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }
}

mod election_number_of_voters_change {
    use axum::http::StatusCode;
    use sqlx::SqlitePool;
    use test_log::test;

    use crate::{
        shared::{FixtureUser::*, create_polling_station, get_election_committee_session, login},
        utils::serve_api,
    };

    #[test(sqlx::test(fixtures(
        path = "../../fixtures",
        scripts("election_6_no_polling_stations", "users")
    )))]
    async fn test_election_number_of_voters_change_first_session_created_works_for_coordinator(
        pool: SqlitePool,
    ) {
        let addr = serve_api(pool).await;
        let coordinator_cookie = login(&addr, CoordinatorGSB).await;
        let election_id = 6;

        let committee_session =
            get_election_committee_session(&addr, &coordinator_cookie, election_id).await;
        assert_eq!(committee_session["status"], "created");

        let url = format!("http://{addr}/api/elections/{election_id}/voters");
        let response = reqwest::Client::new()
            .put(&url)
            .header("cookie", coordinator_cookie)
            .json(&serde_json::json!({
                "number_of_voters": 12345,
            }))
            .send()
            .await
            .unwrap();

        // Ensure the response is what we expect
        assert_eq!(
            response.status(),
            StatusCode::NO_CONTENT,
            "Unexpected response status"
        );
    }

    #[test(sqlx::test(fixtures(
        path = "../../fixtures",
        scripts("election_6_no_polling_stations", "users")
    )))]
    async fn test_election_number_of_voters_change_first_session_in_preparation_works_for_administrator(
        pool: SqlitePool,
    ) {
        let addr = serve_api(pool).await;
        let coordinator_cookie = login(&addr, CoordinatorGSB).await;
        let election_id = 6;

        let committee_session =
            get_election_committee_session(&addr, &coordinator_cookie, election_id).await;
        assert_eq!(committee_session["status"], "created");

        create_polling_station(&addr, &coordinator_cookie, election_id, 1).await;

        let committee_session =
            get_election_committee_session(&addr, &coordinator_cookie, election_id).await;
        assert_eq!(committee_session["status"], "in_preparation");

        let url = format!("http://{addr}/api/elections/{election_id}/voters");
        let admin_cookie = login(&addr, Admin).await;
        let response = reqwest::Client::new()
            .put(&url)
            .header("cookie", admin_cookie)
            .json(&serde_json::json!({
                "number_of_voters": 12345,
            }))
            .send()
            .await
            .unwrap();

        // Ensure the response is what we expect
        assert_eq!(
            response.status(),
            StatusCode::NO_CONTENT,
            "Unexpected response status"
        );
    }

    #[test(sqlx::test(fixtures(
        path = "../../fixtures",
        scripts("election_7_four_sessions", "users")
    )))]
    async fn test_election_number_of_voters_change_not_first_session_fails(pool: SqlitePool) {
        let addr = serve_api(pool).await;
        let coordinator_cookie = login(&addr, CoordinatorGSB).await;

        let url = format!("http://{addr}/api/elections/7/voters");
        let response = reqwest::Client::new()
            .put(&url)
            .header("cookie", coordinator_cookie)
            .json(&serde_json::json!({
                "number_of_voters": 12345,
            }))
            .send()
            .await
            .unwrap();

        // Ensure the response is what we expect
        assert_eq!(
            response.status(),
            StatusCode::CONFLICT,
            "Unexpected response status"
        );
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2", "users"))))]
    async fn test_election_number_of_voters_change_first_session_in_progress_fails(
        pool: SqlitePool,
    ) {
        let addr = serve_api(pool).await;
        let coordinator_cookie = login(&addr, CoordinatorGSB).await;

        let url = format!("http://{addr}/api/elections/2/voters");
        let response = reqwest::Client::new()
            .put(&url)
            .header("cookie", coordinator_cookie)
            .json(&serde_json::json!({
                "number_of_voters": 12345,
            }))
            .send()
            .await
            .unwrap();

        // Ensure the response is what we expect
        assert_eq!(
            response.status(),
            StatusCode::CONFLICT,
            "Unexpected response status"
        );
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("users"))))]
    async fn test_election_number_of_voters_change_not_found(pool: SqlitePool) {
        let addr = serve_api(pool).await;
        let coordinator_cookie = login(&addr, CoordinatorGSB).await;

        let url = format!("http://{addr}/api/elections/1/voters");
        let response = reqwest::Client::new()
            .put(&url)
            .header("cookie", coordinator_cookie)
            .json(&serde_json::json!({
                "number_of_voters": 0,
            }))
            .send()
            .await
            .unwrap();

        // Ensure the response is what we expect
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }
}
