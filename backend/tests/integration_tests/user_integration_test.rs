#![cfg(test)]

use hyper::StatusCode;
use sqlx::SqlitePool;
use test_log::test;

use crate::{
    shared::{FixtureUser::*, login, login_with_credentials},
    utils::serve_api,
};

mod user_login {
    use hyper::StatusCode;
    use sqlx::SqlitePool;
    use test_log::test;

    use crate::{
        shared::{FixtureUser::*, login},
        utils::serve_api,
    };

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("users"))))]
    async fn test_user_login(pool: SqlitePool) {
        let addr = serve_api(pool).await;
        login(&addr, Admin).await;
        login(&addr, CoordinatorGSB).await;
        login(&addr, TypistGSB).await;
        login(&addr, Typist2GSB).await;
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("users"))))]
    async fn test_user_login_invalidates_old_session(pool: SqlitePool) {
        let addr = serve_api(pool).await;
        let url = format!("http://{addr}/api/account");

        // Account 1: first login
        let typist_cookie_session_1a = login(&addr, TypistGSB).await;
        // Account 1: second login, should invalidate first
        let typist_cookie_session_1b = login(&addr, TypistGSB).await;
        // Account 2: shouldn't affect account 1
        let typist_cookie_session_2a = login(&addr, Typist2GSB).await;

        let response = reqwest::Client::new()
            .get(&url)
            .header("cookie", &typist_cookie_session_1a)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);

        let response = reqwest::Client::new()
            .get(&url)
            .header("cookie", &typist_cookie_session_1b)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);

        let response = reqwest::Client::new()
            .get(&url)
            .header("cookie", &typist_cookie_session_2a)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2", "users"))))]
    async fn test_user_last_activity_at_updating(pool: SqlitePool) {
        let addr = serve_api(pool).await;
        let admin_cookie = login(&addr, Admin).await;

        // Assert the user has no last activity timestamp yet
        let users_url = format!("http://{addr}/api/users");
        let response = reqwest::Client::new()
            .get(&users_url)
            .header("cookie", &admin_cookie)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body: serde_json::Value = response.json().await.unwrap();
        let typist_user = body["users"]
            .as_array()
            .unwrap()
            .iter()
            .find(|u| u["role"] == "typist_gsb")
            .unwrap();
        assert!(typist_user["last_activity_at"].is_null());

        // Log in as the typist and call account to trigger an update
        let typist_cookie = login(&addr, TypistGSB).await;
        let url = format!("http://{addr}/api/account");
        let response = reqwest::Client::new()
            .get(&url)
            .header("cookie", &typist_cookie)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);

        // Test that a timestamp is present
        let response = reqwest::Client::new()
            .get(&users_url)
            .header("cookie", admin_cookie)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body: serde_json::Value = response.json().await.unwrap();
        let user = body["users"].as_array().unwrap().first().unwrap();
        assert!(!user["last_activity_at"].is_null());
    }
}

mod user_list {
    use abacus::domain::role::Role;
    use hyper::StatusCode;
    use sqlx::SqlitePool;
    use test_log::test;

    use crate::{
        shared::{FixtureUser::*, login},
        utils::serve_api,
    };

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("users"))))]
    async fn test_user_listing(pool: SqlitePool) {
        let addr = serve_api(pool).await;
        let admin_cookie = login(&addr, Admin).await;

        let url = format!("http://{addr}/api/users");
        let response = reqwest::Client::new()
            .get(&url)
            .header("cookie", admin_cookie)
            .send()
            .await
            .unwrap();
        assert_eq!(
            response.status(),
            StatusCode::OK,
            "Unexpected response status"
        );
        let body: serde_json::Value = response.json().await.unwrap();
        let users = body["users"].as_array().unwrap();
        assert_eq!(users.len(), 14);
        assert!(users.iter().any(|ps| {
            [
                "admin1",
                "admin2",
                "coordinator1",
                "coordinator2",
                "coordinator3",
                "coordinator4",
                "coordinator5",
                "coordinator6",
                "typist1",
                "typist2",
                "typist3",
                "typist4",
                "typist5",
                "typist6",
            ]
            .iter()
            .any(|u| ps["username"] == *u)
        }))
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("users"))))]
    async fn test_user_listing_only_typist_users_of_same_committee_for_coordinator(
        pool: SqlitePool,
    ) {
        let cases = [
            (CoordinatorCSB, Role::TypistCSB.to_string()),
            (CoordinatorHSB, Role::TypistHSB.to_string()),
            (CoordinatorGSB, Role::TypistGSB.to_string()),
        ];
        let addr = serve_api(pool).await;
        for (coordinator, typist_role) in cases {
            let coordinator_cookie = login(&addr, coordinator).await;

            let url = format!("http://{addr}/api/users");
            let response = reqwest::Client::new()
                .get(&url)
                .header("cookie", &coordinator_cookie)
                .send()
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::OK);
            let body: serde_json::Value = response.json().await.unwrap();
            let users = body["users"].as_array().unwrap();
            assert!(!users.is_empty());
            assert!(users.iter().all(|user| user["role"] == typist_role));
        }
    }
}

mod user_create {
    use std::net::SocketAddr;

    use axum::http::HeaderValue;
    use hyper::StatusCode;
    use reqwest::Response;
    use sqlx::SqlitePool;
    use test_log::test;

    use crate::{
        shared::{FixtureUser::*, login},
        utils::serve_api,
    };

    async fn post_user_create(
        addr: SocketAddr,
        cookie: &HeaderValue,
        data: &serde_json::Value,
    ) -> Response {
        let url = format!("http://{addr}/api/users");
        reqwest::Client::new()
            .post(&url)
            .json(data)
            .header("cookie", cookie)
            .send()
            .await
            .unwrap()
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("users"))))]
    async fn test_user_creation(pool: SqlitePool) {
        let addr = serve_api(pool).await;
        let admin_cookie = login(&addr, Admin).await;
        let response = post_user_create(
            addr,
            &admin_cookie,
            &serde_json::json!({
                "role": "administrator",
                "username": "username",
                "fullname": "fullname",
                "temp_password": "MyLongPassword13"
            }),
        )
        .await;
        assert_eq!(
            response.status(),
            StatusCode::CREATED,
            "Unexpected response status"
        );
        let body: serde_json::Value = response.json().await.unwrap();
        assert_eq!(body["role"], "administrator");
        assert_eq!(body["username"], "username");
        assert_eq!(body["fullname"], "fullname");
        assert!(body.get("temp_password").is_none());
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("users"))))]
    async fn test_user_creation_duplicate_username(pool: SqlitePool) {
        let addr = serve_api(pool).await;
        let admin_cookie = login(&addr, Admin).await;
        let response = post_user_create(
            addr,
            &admin_cookie,
            &serde_json::json!({
                "role": "administrator",
                "username": "username",
                "fullname": "fullname",
                "temp_password": "MyLongPassword13"
            }),
        )
        .await;
        assert_eq!(
            response.status(),
            StatusCode::CREATED,
            "Unexpected response status"
        );

        let response = post_user_create(
            addr,
            &admin_cookie,
            &serde_json::json!({
                "role": "administrator",
                "username": "Username",
                "fullname": "fullname",
                "temp_password": "MyLongPassword13"
            }),
        )
        .await;
        assert_eq!(
            response.status(),
            StatusCode::CONFLICT,
            "Unexpected response status"
        );
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("users"))))]
    async fn test_user_creation_anonymous(pool: SqlitePool) {
        let addr = serve_api(pool).await;
        let admin_cookie = login(&addr, Admin).await;
        let response = post_user_create(
            addr,
            &admin_cookie,
            &serde_json::json!({
                "role": "typist_gsb",
                "username": "username",
                "temp_password": "MyLongPassword13"
            }),
        )
        .await;
        assert_eq!(
            response.status(),
            StatusCode::CREATED,
            "Unexpected response status"
        );
        let body: serde_json::Value = response.json().await.unwrap();
        assert_eq!(body["role"], "typist_gsb");
        assert_eq!(body["username"], "username");
        assert!(body.get("fullname").is_none());
        assert!(body.get("temp_password").is_none());
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("users"))))]
    async fn test_user_creation_invalid_password(pool: SqlitePool) {
        let addr = serve_api(pool).await;
        let admin_cookie = login(&addr, Admin).await;
        let response = post_user_create(
            addr,
            &admin_cookie,
            &serde_json::json!({
                "role": "typist_gsb",
                "username": "username",
                "temp_password": "too_short"
            }),
        )
        .await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("users"))))]
    async fn test_coordinator_gsb_can_only_create_gsb_typists(pool: SqlitePool) {
        let addr = serve_api(pool).await;
        let coordinator_cookie = login(&addr, CoordinatorGSB).await;
        let mut data = serde_json::json!({
            "role": "typist_gsb",
            "username": "new_typist",
            "fullname": "New Typist",
            "temp_password": "MyLongPassword13"
        });
        let response = post_user_create(addr, &coordinator_cookie, &data).await;
        assert_eq!(response.status(), StatusCode::CREATED);
        let body: serde_json::Value = response.json().await.unwrap();
        assert_eq!(body["role"], "typist_gsb");
        assert_eq!(body["username"], "new_typist");

        data["username"] = serde_json::json!("new_user");
        data["role"] = serde_json::json!("typist_hsb");
        let response = post_user_create(addr, &coordinator_cookie, &data).await;
        assert_eq!(response.status(), StatusCode::FORBIDDEN);

        data["role"] = serde_json::json!("typist_csb");
        let response = post_user_create(addr, &coordinator_cookie, &data).await;
        assert_eq!(response.status(), StatusCode::FORBIDDEN);

        data["role"] = serde_json::json!("administrator");
        let response = post_user_create(addr, &coordinator_cookie, &data).await;
        assert_eq!(response.status(), StatusCode::FORBIDDEN);

        data["role"] = serde_json::json!("coordinator_gsb");
        let response = post_user_create(addr, &coordinator_cookie, &data).await;
        assert_eq!(response.status(), StatusCode::FORBIDDEN);

        data["role"] = serde_json::json!("coordinator_hsb");
        let response = post_user_create(addr, &coordinator_cookie, &data).await;
        assert_eq!(response.status(), StatusCode::FORBIDDEN);

        data["role"] = serde_json::json!("coordinator_csb");
        let response = post_user_create(addr, &coordinator_cookie, &data).await;
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("users"))))]
    async fn test_coordinator_hsb_can_only_create_hsb_typists(pool: SqlitePool) {
        let addr = serve_api(pool).await;
        let coordinator_cookie = login(&addr, CoordinatorHSB).await;
        let mut data = serde_json::json!({
            "role": "typist_hsb",
            "username": "new_typist",
            "fullname": "New Typist",
            "temp_password": "MyLongPassword13"
        });
        let response = post_user_create(addr, &coordinator_cookie, &data).await;
        assert_eq!(response.status(), StatusCode::CREATED);
        let body: serde_json::Value = response.json().await.unwrap();
        assert_eq!(body["role"], "typist_hsb");
        assert_eq!(body["username"], "new_typist");

        data["username"] = serde_json::json!("new_user");
        data["role"] = serde_json::json!("typist_gsb");
        let response = post_user_create(addr, &coordinator_cookie, &data).await;
        assert_eq!(response.status(), StatusCode::FORBIDDEN);

        data["role"] = serde_json::json!("typist_csb");
        let response = post_user_create(addr, &coordinator_cookie, &data).await;
        assert_eq!(response.status(), StatusCode::FORBIDDEN);

        data["role"] = serde_json::json!("administrator");
        let response = post_user_create(addr, &coordinator_cookie, &data).await;
        assert_eq!(response.status(), StatusCode::FORBIDDEN);

        data["role"] = serde_json::json!("coordinator_gsb");
        let response = post_user_create(addr, &coordinator_cookie, &data).await;
        assert_eq!(response.status(), StatusCode::FORBIDDEN);

        data["role"] = serde_json::json!("coordinator_hsb");
        let response = post_user_create(addr, &coordinator_cookie, &data).await;
        assert_eq!(response.status(), StatusCode::FORBIDDEN);

        data["role"] = serde_json::json!("coordinator_csb");
        let response = post_user_create(addr, &coordinator_cookie, &data).await;
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("users"))))]
    async fn test_coordinator_csb_can_only_create_csb_typists(pool: SqlitePool) {
        let addr = serve_api(pool).await;
        let coordinator_cookie = login(&addr, CoordinatorCSB).await;
        let mut data = serde_json::json!({
            "role": "typist_csb",
            "username": "new_typist",
            "fullname": "New Typist",
            "temp_password": "MyLongPassword13"
        });
        let response = post_user_create(addr, &coordinator_cookie, &data).await;
        assert_eq!(response.status(), StatusCode::CREATED);
        let body: serde_json::Value = response.json().await.unwrap();
        assert_eq!(body["role"], "typist_csb");
        assert_eq!(body["username"], "new_typist");

        data["username"] = serde_json::json!("new_user");
        data["role"] = serde_json::json!("typist_gsb");
        let response = post_user_create(addr, &coordinator_cookie, &data).await;
        assert_eq!(response.status(), StatusCode::FORBIDDEN);

        data["role"] = serde_json::json!("typist_hsb");
        let response = post_user_create(addr, &coordinator_cookie, &data).await;
        assert_eq!(response.status(), StatusCode::FORBIDDEN);

        data["role"] = serde_json::json!("administrator");
        let response = post_user_create(addr, &coordinator_cookie, &data).await;
        assert_eq!(response.status(), StatusCode::FORBIDDEN);

        data["role"] = serde_json::json!("coordinator_gsb");
        let response = post_user_create(addr, &coordinator_cookie, &data).await;
        assert_eq!(response.status(), StatusCode::FORBIDDEN);

        data["role"] = serde_json::json!("coordinator_hsb");
        let response = post_user_create(addr, &coordinator_cookie, &data).await;
        assert_eq!(response.status(), StatusCode::FORBIDDEN);

        data["role"] = serde_json::json!("coordinator_csb");
        let response = post_user_create(addr, &coordinator_cookie, &data).await;
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
    }
}

mod user_update {
    use hyper::StatusCode;
    use sqlx::SqlitePool;
    use test_log::test;

    use crate::{
        shared::{FixtureUser::*, login},
        utils::serve_api,
    };

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("users"))))]
    async fn test_user_update_password_invalid(pool: SqlitePool) {
        let addr = serve_api(pool).await;
        let admin_cookie = login(&addr, Admin).await;

        let url = format!("http://{addr}/api/users/2");
        let response = reqwest::Client::new()
            .put(&url)
            .json(&serde_json::json!({
                "temp_password": "too_short"
            }))
            .header("cookie", admin_cookie)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("users"))))]
    async fn test_user_update_not_found(pool: SqlitePool) {
        let addr = serve_api(pool).await;
        let admin_cookie = login(&addr, Admin).await;

        let url = format!("http://{addr}/api/users/9999");
        let response = reqwest::Client::new()
            .put(&url)
            .json(&serde_json::json!({
                "fullname": "Does Not Exist",
            }))
            .header("cookie", &admin_cookie)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("users"))))]
    async fn test_coordinator_can_only_update_typists(pool: SqlitePool) {
        let addr = serve_api(pool).await;
        let coordinator_cookie = login(&addr, CoordinatorGSB).await;

        let typist_url = format!("http://{addr}/api/users/5");
        let response = reqwest::Client::new()
            .put(&typist_url)
            .json(&serde_json::json!({"fullname": "Updated Typist"}))
            .header("cookie", &coordinator_cookie)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body: serde_json::Value = response.json().await.unwrap();
        assert_eq!(body["fullname"], "Updated Typist");

        let admin_url = format!("http://{addr}/api/users/1");
        let response = reqwest::Client::new()
            .put(&admin_url)
            .json(&serde_json::json!({"fullname": "Should Fail"}))
            .header("cookie", &coordinator_cookie)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::FORBIDDEN);

        let coordinator_url = format!("http://{addr}/api/users/3");
        let response = reqwest::Client::new()
            .put(&coordinator_url)
            .json(&serde_json::json!({"fullname": "Should Fail"}))
            .header("cookie", &coordinator_cookie)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
    }
}

mod user_get {
    use hyper::StatusCode;
    use sqlx::SqlitePool;
    use test_log::test;

    use crate::{
        shared::{FixtureUser::*, login},
        utils::serve_api,
    };

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("users"))))]
    async fn test_user_get(pool: SqlitePool) {
        let addr = serve_api(pool).await;
        let admin_cookie = login(&addr, Admin).await;

        let url = format!("http://{addr}/api/users/1");
        let response = reqwest::Client::new()
            .get(&url)
            .header("cookie", admin_cookie)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body: serde_json::Value = response.json().await.unwrap();
        assert_eq!(body["id"], 1);
        assert_eq!(body["role"], "administrator");
        assert_eq!(body["username"], "admin1");
        assert_eq!(body["fullname"], "Sanne Molenaar");
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("users"))))]
    async fn test_user_get_not_found(pool: SqlitePool) {
        let addr = serve_api(pool).await;
        let admin_cookie = login(&addr, Admin).await;

        let url = format!("http://{addr}/api/users/40404");
        let response = reqwest::Client::new()
            .get(&url)
            .header("cookie", admin_cookie)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("users"))))]
    async fn test_coordinator_can_only_get_typists(pool: SqlitePool) {
        let addr = serve_api(pool).await;
        let coordinator_cookie = login(&addr, CoordinatorGSB).await;

        let typist_url = format!("http://{addr}/api/users/5");
        let response = reqwest::Client::new()
            .get(&typist_url)
            .header("cookie", &coordinator_cookie)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body: serde_json::Value = response.json().await.unwrap();
        assert_eq!(body["id"], 5);
        assert_eq!(body["role"], "typist_gsb");

        let admin_url = format!("http://{addr}/api/users/1");
        let response = reqwest::Client::new()
            .get(&admin_url)
            .header("cookie", &coordinator_cookie)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::FORBIDDEN);

        let coordinator_url = format!("http://{addr}/api/users/3");
        let response = reqwest::Client::new()
            .get(&coordinator_url)
            .header("cookie", &coordinator_cookie)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
    }
}

mod user_delete {
    use hyper::StatusCode;
    use sqlx::SqlitePool;
    use test_log::test;

    use crate::{
        shared::{FixtureUser::*, login},
        utils::serve_api,
    };

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("users"))))]
    async fn test_user_delete(pool: SqlitePool) {
        let addr = serve_api(pool).await;
        let admin_cookie = login(&addr, Admin).await;

        let url = format!("http://{addr}/api/users/2");
        let response = reqwest::Client::new()
            .delete(&url)
            .header("cookie", &admin_cookie)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NO_CONTENT);

        let response = reqwest::Client::new()
            .delete(&url)
            .header("cookie", admin_cookie)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("users"))))]
    async fn test_user_delete_not_found(pool: SqlitePool) {
        let addr = serve_api(pool).await;
        let admin_cookie = login(&addr, Admin).await;

        let url = format!("http://{addr}/api/users/9999");
        let response = reqwest::Client::new()
            .delete(&url)
            .header("cookie", admin_cookie)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("users"))))]
    async fn test_prevent_delete_own_account(pool: SqlitePool) {
        let addr = serve_api(pool).await;
        let admin_cookie = login(&addr, Admin).await;

        let url = format!("http://{addr}/api/users/1");
        let response = reqwest::Client::new()
            .delete(&url)
            .header("cookie", &admin_cookie)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("users"))))]
    async fn test_can_delete_logged_in_user(pool: SqlitePool) {
        let addr = serve_api(pool).await;
        // Log in typist user
        login(&addr, TypistGSB).await;
        let admin_cookie = login(&addr, Admin).await;

        // Try to delete typist user
        let url = format!("http://{addr}/api/users/5");
        let response = reqwest::Client::new()
            .delete(&url)
            .header("cookie", &admin_cookie)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
    }

    #[test(sqlx::test(fixtures(path = "../../fixtures", scripts("users"))))]
    async fn test_coordinator_can_only_delete_typists(pool: SqlitePool) {
        let addr = serve_api(pool).await;
        let coordinator_cookie = login(&addr, CoordinatorGSB).await;

        let typist_url = format!("http://{addr}/api/users/5");
        let response = reqwest::Client::new()
            .delete(&typist_url)
            .header("cookie", &coordinator_cookie)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NO_CONTENT);

        let admin_url = format!("http://{addr}/api/users/1");
        let response = reqwest::Client::new()
            .delete(&admin_url)
            .header("cookie", &coordinator_cookie)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::FORBIDDEN);

        let coordinator_url = format!("http://{addr}/api/users/3");
        let response = reqwest::Client::new()
            .delete(&coordinator_url)
            .header("cookie", &coordinator_cookie)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
    }
}

#[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_1", "users"))))]
async fn test_cant_do_anything_when_password_needs_change(pool: SqlitePool) {
    let addr = serve_api(pool).await;
    let admin_cookie = login(&addr, Admin).await;

    let url = format!("http://{addr}/api/users/5");
    let response = reqwest::Client::new()
        .put(&url)
        .header("cookie", &admin_cookie)
        .json(&serde_json::json!({
            "temp_password": "TotallyValidTempP4ssW0rd"
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    // Login again with the temporary password
    let typist_cookie = login_with_credentials(&addr, "typist1", "TotallyValidTempP4ssW0rd").await;

    // Can't call arbitrary endpoint
    let some_endpoint = format!("http://{addr}/api/elections/1/polling_stations");
    let response = reqwest::Client::new()
        .get(&some_endpoint)
        .header("cookie", &typist_cookie)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);

    // User sets password
    let url = format!("http://{addr}/api/account");
    let response = reqwest::Client::new()
        .put(&url)
        .json(&serde_json::json!({
            "username": "typist1",
            "password": "Typist1Password01",
        }))
        .header("cookie", &typist_cookie)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    // Can call the endpoint again to test that the user can call it again
    let response = reqwest::Client::new()
        .get(&some_endpoint)
        .header("cookie", &typist_cookie)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}
