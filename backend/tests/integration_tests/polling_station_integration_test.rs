#![cfg(test)]

use std::net::SocketAddr;

use abacus::{
    domain::{election::CommitteeCategory, polling_station::PollingStationType},
    eml::polling_stations_from_eml_str,
};
use async_zip::base::read::mem::ZipFileReader;
use axum::http::{HeaderValue, StatusCode};
use reqwest::Response;
use sqlx::SqlitePool;
use test_log::test;

use crate::{
    integration_tests::report_integration_test::{download_zip_assert, read_zip_entry},
    shared::{
        FixtureUser::*, change_status_committee_session, claim_data_entry, create_cso_result,
        create_investigation, create_polling_station, example_cso_data_entry,
        get_election_committee_session, get_election_details, get_investigations, get_statuses,
        login, save_data_entry,
    },
    utils::serve_api,
};

async fn get_polling_station(
    addr: &SocketAddr,
    cookie: &HeaderValue,
    election_id: u32,
    polling_station_id: u32,
) -> Response {
    let url =
        format!("http://{addr}/api/elections/{election_id}/polling_stations/{polling_station_id}");
    reqwest::Client::new()
        .get(&url)
        .header("cookie", cookie)
        .send()
        .await
        .unwrap()
}

async fn import_polling_stations(
    addr: &SocketAddr,
    cookie: &HeaderValue,
    election_id: u32,
    file_name: &str,
    polling_stations: serde_json::Value,
) -> Response {
    let url = format!("http://{addr}/api/elections/{election_id}/polling_stations/import");
    reqwest::Client::new()
        .post(&url)
        .json(&serde_json::json!({
            "file_name": file_name,
            "polling_stations": polling_stations,
        }))
        .header("cookie", cookie)
        .send()
        .await
        .unwrap()
}

async fn import_validate_polling_stations(
    addr: &SocketAddr,
    cookie: &HeaderValue,
    election_id: u32,
    data: &str,
) -> Response {
    let url = format!("http://{addr}/api/elections/{election_id}/polling_stations/validate-import");
    reqwest::Client::new()
        .post(&url)
        .json(&serde_json::json!({
            "data": data,
        }))
        .header("cookie", cookie)
        .send()
        .await
        .unwrap()
}

async fn update_polling_station(
    addr: &SocketAddr,
    cookie: &HeaderValue,
    election_id: u32,
    polling_station_id: u32,
    body: serde_json::Value,
) -> Response {
    let url =
        format!("http://{addr}/api/elections/{election_id}/polling_stations/{polling_station_id}");
    reqwest::Client::new()
        .put(&url)
        .header("cookie", cookie)
        .header("Content-Type", "application/json")
        .body(body.to_string())
        .send()
        .await
        .unwrap()
}

async fn delete_polling_station(
    addr: &SocketAddr,
    cookie: &HeaderValue,
    election_id: u32,
    polling_station_id: u32,
) -> Response {
    let url =
        format!("http://{addr}/api/elections/{election_id}/polling_stations/{polling_station_id}");
    reqwest::Client::new()
        .delete(&url)
        .header("cookie", cookie)
        .send()
        .await
        .unwrap()
}

async fn export_polling_stations(
    addr: &SocketAddr,
    cookie: &HeaderValue,
    election_id: u32,
) -> Response {
    let url = format!("http://{addr}/api/elections/{election_id}/polling_stations/export");
    reqwest::Client::new()
        .get(&url)
        .header("cookie", cookie)
        .send()
        .await
        .unwrap()
}

#[test(sqlx::test(fixtures(
    path = "../../fixtures",
    scripts("election_7_four_sessions", "users")
)))]
async fn test_listing(pool: SqlitePool) {
    let addr = serve_api(pool).await;
    let coordinator_cookie = login(&addr, CoordinatorGSB).await;
    let url = format!("http://{addr}/api/elections/7/polling_stations");
    let response = reqwest::Client::new()
        .get(&url)
        .header("cookie", coordinator_cookie)
        .send()
        .await
        .unwrap();

    assert_eq!(
        response.status(),
        StatusCode::OK,
        "Unexpected response status"
    );

    // Validate response and make sure they are from the last committee session
    let body: serde_json::Value = response.json().await.unwrap();
    let polling_stations = body["polling_stations"].as_array().unwrap();
    assert_eq!(polling_stations.len(), 2);
    let map = polling_stations
        .iter()
        .map(|ps| {
            (
                ps["id"].as_u64().unwrap(),
                ps["prev_data_entry_id"].as_u64(),
            )
        })
        .collect::<Vec<(u64, Option<u64>)>>();
    assert_eq!(map, vec![(741, Some(703)), (742, Some(704))]);
}

#[test(sqlx::test(fixtures(
    path = "../../fixtures",
    scripts("election_6_no_polling_stations", "users")
)))]
async fn test_creation_for_committee_session_with_created_and_in_preparation_status_as_coordinator_works(
    pool: SqlitePool,
) {
    let addr = serve_api(pool).await;
    let coordinator_cookie = login(&addr, CoordinatorGSB).await;
    let election_id = 6;

    let committee_session =
        get_election_committee_session(&addr, &coordinator_cookie, election_id).await;
    assert_eq!(committee_session["status"], "created");

    let response = create_polling_station(&addr, &coordinator_cookie, election_id, 1).await;

    assert_eq!(
        response.status(),
        StatusCode::CREATED,
        "Unexpected response status"
    );
    let body: serde_json::Value = response.json().await.unwrap();
    assert_eq!(body["committee_session_id"], committee_session["id"]);
    assert_eq!(body["name"], "Test polling station");
    assert_eq!(body["polling_station_type"], "FixedLocation");

    let committee_session =
        get_election_committee_session(&addr, &coordinator_cookie, election_id).await;
    assert_eq!(committee_session["status"], "in_preparation");

    // Create another polling station
    let response = create_polling_station(&addr, &coordinator_cookie, election_id, 2).await;

    assert_eq!(
        response.status(),
        StatusCode::CREATED,
        "Unexpected response status"
    );
}

#[test(sqlx::test(fixtures(
    path = "../../fixtures",
    scripts("election_6_no_polling_stations", "users")
)))]
async fn test_creation_for_committee_session_with_created_and_in_preparation_status_as_administrator_works(
    pool: SqlitePool,
) {
    let addr = serve_api(pool).await;
    let admin_cookie = login(&addr, Admin).await;
    let election_id = 6;

    let committee_session = get_election_committee_session(&addr, &admin_cookie, election_id).await;
    assert_eq!(committee_session["status"], "created");

    let response = create_polling_station(&addr, &admin_cookie, election_id, 1).await;

    assert_eq!(
        response.status(),
        StatusCode::CREATED,
        "Unexpected response status"
    );
    let body: serde_json::Value = response.json().await.unwrap();
    assert_eq!(body["committee_session_id"], committee_session["id"]);
    assert_eq!(body["name"], "Test polling station");
    assert_eq!(body["polling_station_type"], "FixedLocation");

    let committee_session = get_election_committee_session(&addr, &admin_cookie, election_id).await;
    assert_eq!(committee_session["status"], "in_preparation");

    // Create another polling station
    let response = create_polling_station(&addr, &admin_cookie, election_id, 2).await;

    assert_eq!(
        response.status(),
        StatusCode::CREATED,
        "Unexpected response status"
    );
}

#[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_4", "users"))))]
async fn test_creation_for_committee_session_with_data_entry_status_as_coordinator_works(
    pool: SqlitePool,
) {
    let addr = serve_api(pool).await;
    let coordinator_cookie = login(&addr, CoordinatorGSB).await;
    let election_id = 4;

    let committee_session =
        get_election_committee_session(&addr, &coordinator_cookie, election_id).await;
    assert_eq!(committee_session["status"], "data_entry");

    let response = create_polling_station(&addr, &coordinator_cookie, election_id, 5).await;

    assert_eq!(
        response.status(),
        StatusCode::CREATED,
        "Unexpected response status"
    );
    let body: serde_json::Value = response.json().await.unwrap();
    assert_eq!(body["committee_session_id"], committee_session["id"]);
    assert_eq!(body["name"], "Test polling station");
    assert_eq!(body["polling_station_type"], "FixedLocation");
}

#[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_4", "users"))))]
async fn test_creation_for_committee_session_with_data_entry_status_as_administrator_fails(
    pool: SqlitePool,
) {
    let addr = serve_api(pool).await;
    let admin_cookie = login(&addr, Admin).await;
    let election_id = 4;

    let committee_session = get_election_committee_session(&addr, &admin_cookie, election_id).await;
    assert_eq!(committee_session["status"], "data_entry");

    let response = create_polling_station(&addr, &admin_cookie, election_id, 5).await;

    assert_eq!(
        response.status(),
        StatusCode::FORBIDDEN,
        "Unexpected response status"
    );
}

#[test(sqlx::test(fixtures(
    path = "../../fixtures",
    scripts("election_7_four_sessions", "users")
)))]
async fn test_get(pool: SqlitePool) {
    let addr = serve_api(pool).await;
    let coordinator_cookie = login(&addr, CoordinatorGSB).await;

    let response = get_polling_station(&addr, &coordinator_cookie, 7, 742).await;
    let body: serde_json::Value = response.json().await.unwrap();
    assert_eq!(body["committee_session_id"], 704);
    assert_eq!(body["prev_data_entry_id"], 704);
    assert_eq!(body["name"], "TestB");
    assert_eq!(body["polling_station_type"], "FixedLocation");
}

#[test(sqlx::test(fixtures(
    path = "../../fixtures",
    scripts("election_7_four_sessions", "users")
)))]
async fn test_get_from_previous_committee_session_fails(pool: SqlitePool) {
    let addr = serve_api(pool).await;
    let coordinator_cookie = login(&addr, CoordinatorGSB).await;
    let election_id = 7;
    let polling_station_id = 721;

    // Assert that the polling station exists, for a previous session
    let investigations = get_investigations(&addr, &coordinator_cookie, election_id, 702).await;
    assert_eq!(investigations[0]["polling_station_id"], polling_station_id);

    // Not found for the current session
    let response =
        get_polling_station(&addr, &coordinator_cookie, election_id, polling_station_id).await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[test(sqlx::test(fixtures(
    path = "../../fixtures",
    scripts("election_7_four_sessions", "users")
)))]
async fn test_update_for_committee_session_with_created_status_as_coordinator_works(
    pool: SqlitePool,
) {
    let addr = serve_api(pool).await;
    let coordinator_cookie = login(&addr, CoordinatorGSB).await;
    let election_id = 7;
    let polling_station_id = 741;

    let committee_session =
        get_election_committee_session(&addr, &coordinator_cookie, election_id).await;
    assert_eq!(committee_session["status"], "created");

    let response = update_polling_station(
        &addr,
        &coordinator_cookie,
        election_id,
        polling_station_id,
        serde_json::json!({
            "name": "Testverandering",
            "number_of_voters": 2000,
            "polling_station_type": "Special",
            "address": "Teststraat 2a",
            "postal_code": "1234 QY",
            "locality": "Testdorp",
        }),
    )
    .await;

    assert_eq!(
        response.status(),
        StatusCode::OK,
        "Unexpected response status"
    );

    // Validate response
    let body: serde_json::Value = response.json().await.unwrap();
    assert_eq!(body["name"], "Testverandering");
    assert_eq!(body["address"], "Teststraat 2a");

    // Validate that the changes are persisted
    let response =
        get_polling_station(&addr, &coordinator_cookie, election_id, polling_station_id).await;
    let body: serde_json::Value = response.json().await.unwrap();
    assert_eq!(body["name"], "Testverandering");
    assert_eq!(body["address"], "Teststraat 2a");

    let committee_session =
        get_election_committee_session(&addr, &coordinator_cookie, election_id).await;
    assert_eq!(committee_session["status"], "created");
}

#[test(sqlx::test(fixtures(
    path = "../../fixtures",
    scripts("election_7_four_sessions", "users")
)))]
async fn test_update_for_committee_session_with_created_status_as_administrator_works(
    pool: SqlitePool,
) {
    let addr = serve_api(pool).await;
    let admin_cookie = login(&addr, Admin).await;
    let election_id = 7;
    let polling_station_id = 741;

    let committee_session = get_election_committee_session(&addr, &admin_cookie, election_id).await;
    assert_eq!(committee_session["status"], "created");

    let response = update_polling_station(
        &addr,
        &admin_cookie,
        election_id,
        polling_station_id,
        serde_json::json!({
            "name": "Testverandering",
            "number_of_voters": 2000,
            "polling_station_type": "Special",
            "address": "Teststraat 2a",
            "postal_code": "1234 QY",
            "locality": "Testdorp",
        }),
    )
    .await;

    assert_eq!(
        response.status(),
        StatusCode::OK,
        "Unexpected response status"
    );

    // Validate response
    let body: serde_json::Value = response.json().await.unwrap();
    assert_eq!(body["name"], "Testverandering");
    assert_eq!(body["address"], "Teststraat 2a");

    // Validate that the changes are persisted
    let response = get_polling_station(&addr, &admin_cookie, election_id, polling_station_id).await;
    let body: serde_json::Value = response.json().await.unwrap();
    assert_eq!(body["name"], "Testverandering");
    assert_eq!(body["address"], "Teststraat 2a");

    let committee_session = get_election_committee_session(&addr, &admin_cookie, election_id).await;
    assert_eq!(committee_session["status"], "created");
}

#[test(sqlx::test(fixtures(
    path = "../../fixtures",
    scripts("election_6_no_polling_stations", "users")
)))]
async fn test_update_for_committee_session_with_in_preparation_status_as_coordinator_works(
    pool: SqlitePool,
) {
    let addr = serve_api(pool).await;
    let coordinator_cookie = login(&addr, CoordinatorGSB).await;
    let election_id = 6;

    let committee_session =
        get_election_committee_session(&addr, &coordinator_cookie, election_id).await;
    assert_eq!(committee_session["status"], "created");

    let response = create_polling_station(&addr, &coordinator_cookie, election_id, 1).await;
    let body: serde_json::Value = response.json().await.unwrap();
    let polling_station_id = u32::try_from(body.get("id").unwrap().as_u64().unwrap()).unwrap();

    let committee_session =
        get_election_committee_session(&addr, &coordinator_cookie, election_id).await;
    assert_eq!(committee_session["status"], "in_preparation");

    let response = update_polling_station(
        &addr,
        &coordinator_cookie,
        election_id,
        polling_station_id,
        serde_json::json!({
            "name": "Testverandering",
            "number_of_voters": 2000,
            "polling_station_type": "Special",
            "address": "Teststraat 2a",
            "postal_code": "1234 QY",
            "locality": "Testdorp",
        }),
    )
    .await;

    assert_eq!(
        response.status(),
        StatusCode::OK,
        "Unexpected response status"
    );

    // Validate response
    let body: serde_json::Value = response.json().await.unwrap();
    assert_eq!(body["name"], "Testverandering");
    assert_eq!(body["address"], "Teststraat 2a");

    // Validate that the changes are persisted
    let response =
        get_polling_station(&addr, &coordinator_cookie, election_id, polling_station_id).await;
    let body: serde_json::Value = response.json().await.unwrap();
    assert_eq!(body["name"], "Testverandering");
    assert_eq!(body["address"], "Teststraat 2a");

    let committee_session =
        get_election_committee_session(&addr, &coordinator_cookie, election_id).await;
    assert_eq!(committee_session["status"], "in_preparation");
}

#[test(sqlx::test(fixtures(
    path = "../../fixtures",
    scripts("election_6_no_polling_stations", "users")
)))]
async fn test_update_for_committee_session_with_in_preparation_status_as_administrator_works(
    pool: SqlitePool,
) {
    let addr = serve_api(pool).await;
    let admin_cookie = login(&addr, Admin).await;
    let election_id = 6;

    let committee_session = get_election_committee_session(&addr, &admin_cookie, election_id).await;
    assert_eq!(committee_session["status"], "created");

    let response = create_polling_station(&addr, &admin_cookie, election_id, 1).await;
    let body: serde_json::Value = response.json().await.unwrap();
    let polling_station_id = u32::try_from(body.get("id").unwrap().as_u64().unwrap()).unwrap();

    let committee_session = get_election_committee_session(&addr, &admin_cookie, election_id).await;
    assert_eq!(committee_session["status"], "in_preparation");

    let response = update_polling_station(
        &addr,
        &admin_cookie,
        election_id,
        polling_station_id,
        serde_json::json!({
            "name": "Testverandering",
            "number_of_voters": 2000,
            "polling_station_type": "Special",
            "address": "Teststraat 2a",
            "postal_code": "1234 QY",
            "locality": "Testdorp",
        }),
    )
    .await;

    assert_eq!(
        response.status(),
        StatusCode::OK,
        "Unexpected response status"
    );

    // Validate response
    let body: serde_json::Value = response.json().await.unwrap();
    assert_eq!(body["name"], "Testverandering");
    assert_eq!(body["address"], "Teststraat 2a");

    // Validate that the changes are persisted
    let response = get_polling_station(&addr, &admin_cookie, election_id, polling_station_id).await;
    let body: serde_json::Value = response.json().await.unwrap();
    assert_eq!(body["name"], "Testverandering");
    assert_eq!(body["address"], "Teststraat 2a");

    let committee_session = get_election_committee_session(&addr, &admin_cookie, election_id).await;
    assert_eq!(committee_session["status"], "in_preparation");
}

#[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_4", "users"))))]
async fn test_update_for_committee_session_with_data_entry_status_as_coordinator_works(
    pool: SqlitePool,
) {
    let addr = serve_api(pool).await;
    let coordinator_cookie = login(&addr, CoordinatorGSB).await;
    let election_id = 4;
    let polling_station_id = 417;

    let committee_session =
        get_election_committee_session(&addr, &coordinator_cookie, election_id).await;
    assert_eq!(committee_session["status"], "data_entry");

    let response = update_polling_station(
        &addr,
        &coordinator_cookie,
        election_id,
        polling_station_id,
        serde_json::json!({
            "name": "Testverandering",
            "number_of_voters": 2000,
            "polling_station_type": "Special",
            "address": "Teststraat 2a",
            "postal_code": "1234 QY",
            "locality": "Testdorp",
        }),
    )
    .await;

    assert_eq!(
        response.status(),
        StatusCode::OK,
        "Unexpected response status"
    );

    // Validate response
    let body: serde_json::Value = response.json().await.unwrap();
    assert_eq!(body["name"], "Testverandering");
    assert_eq!(body["address"], "Teststraat 2a");

    // Validate that the changes are persisted
    let response =
        get_polling_station(&addr, &coordinator_cookie, election_id, polling_station_id).await;
    let body: serde_json::Value = response.json().await.unwrap();
    assert_eq!(body["name"], "Testverandering");
    assert_eq!(body["address"], "Teststraat 2a");
}

#[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_4", "users"))))]
async fn test_update_for_committee_session_with_data_entry_status_as_administrator_fails(
    pool: SqlitePool,
) {
    let addr = serve_api(pool).await;
    let admin_cookie = login(&addr, Admin).await;
    let election_id = 4;
    let polling_station_id = 417;

    let committee_session = get_election_committee_session(&addr, &admin_cookie, election_id).await;
    assert_eq!(committee_session["status"], "data_entry");

    let response = update_polling_station(
        &addr,
        &admin_cookie,
        election_id,
        polling_station_id,
        serde_json::json!({
            "name": "Testverandering",
            "number_of_voters": 2000,
            "polling_station_type": "Special",
            "address": "Teststraat 2a",
            "postal_code": "1234 QY",
            "locality": "Testdorp",
        }),
    )
    .await;

    assert_eq!(
        response.status(),
        StatusCode::FORBIDDEN,
        "Unexpected response status"
    );
}

#[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2", "users"))))]
async fn test_update_empty_type_ok(pool: SqlitePool) {
    let addr = serve_api(pool).await;
    let coordinator_cookie = login(&addr, CoordinatorGSB).await;

    let response = update_polling_station(
        &addr,
        &coordinator_cookie,
        2,
        212,
        serde_json::json!({
            "name": "Testverandering",
            "number": 34,
            "number_of_voters": 2000,
            "address": "Teststraat 2a",
            "postal_code": "1234 QY",
            "locality": "Testdorp",
        }),
    )
    .await;

    assert_eq!(
        response.status(),
        StatusCode::OK,
        "Unexpected response status"
    );

    let body: serde_json::Value = response.json().await.unwrap();
    assert_eq!(body["name"], "Testverandering");
    assert_eq!(body["polling_station_type"], serde_json::Value::Null);
}

#[test(sqlx::test(fixtures(
    path = "../../fixtures",
    scripts("election_7_four_sessions", "users")
)))]
async fn test_update_from_previous_committee_session_fails(pool: SqlitePool) {
    let addr = serve_api(pool).await;
    let coordinator_cookie = login(&addr, CoordinatorGSB).await;
    let election_id = 7;
    let polling_station_id = 721;

    // Assert that the polling station exists, for a previous session
    let investigations = get_investigations(&addr, &coordinator_cookie, election_id, 702).await;
    assert_eq!(investigations[0]["polling_station_id"], polling_station_id);

    // Not found for the current session
    let response = update_polling_station(
        &addr,
        &coordinator_cookie,
        election_id,
        polling_station_id,
        serde_json::json!({
            "name": "Testverandering",
            "number": 34,
            "number_of_voters": 2000,
            "address": "Teststraat 2a",
            "postal_code": "1234 QY",
            "locality": "Testdorp",
        }),
    )
    .await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2", "users"))))]
async fn test_update_not_found(pool: SqlitePool) {
    let addr = serve_api(pool).await;
    let coordinator_cookie = login(&addr, CoordinatorGSB).await;

    let response = update_polling_station(
        &addr,
        &coordinator_cookie,
        2,
        40404,
        serde_json::json!({
            "name": "Testverandering",
            "number": 34,
            "number_of_voters": 2000,
            "address": "Teststraat 2a",
            "polling_station_type": "Special",
            "postal_code": "1234 QY",
            "locality": "Testdorp",
        }),
    )
    .await;

    assert_eq!(
        response.status(),
        StatusCode::NOT_FOUND,
        "Unexpected response status"
    );
}

#[test(sqlx::test(fixtures(
    path = "../../fixtures",
    scripts("election_7_four_sessions", "users")
)))]
async fn test_delete_for_committee_session_with_created_status_as_coordinator_works(
    pool: SqlitePool,
) {
    let addr = serve_api(pool).await;
    let coordinator_cookie = login(&addr, CoordinatorGSB).await;
    let election_id = 7;

    // Polling stations from the previous session cannot be deleted, so add a new one
    let response = create_polling_station(&addr, &coordinator_cookie, election_id, 3).await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let body: serde_json::Value = response.json().await.unwrap();
    let polling_station_id = u32::try_from(body.get("id").unwrap().as_u64().unwrap()).unwrap();

    let committee_session =
        get_election_committee_session(&addr, &coordinator_cookie, election_id).await;
    assert_eq!(committee_session["status"], "created");

    let response =
        delete_polling_station(&addr, &coordinator_cookie, election_id, polling_station_id).await;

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
async fn test_delete_for_committee_session_with_created_status_as_administrator_works(
    pool: SqlitePool,
) {
    let addr = serve_api(pool).await;
    let admin_cookie = login(&addr, Admin).await;
    let election_id = 7;

    // Polling stations from the previous session cannot be deleted, so add a new one
    let response = create_polling_station(&addr, &admin_cookie, election_id, 3).await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let body: serde_json::Value = response.json().await.unwrap();
    let polling_station_id = u32::try_from(body.get("id").unwrap().as_u64().unwrap()).unwrap();

    let committee_session = get_election_committee_session(&addr, &admin_cookie, election_id).await;
    assert_eq!(committee_session["status"], "created");

    let response =
        delete_polling_station(&addr, &admin_cookie, election_id, polling_station_id).await;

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
async fn test_delete_for_committee_session_with_in_preparation_status_as_coordinator_works(
    pool: SqlitePool,
) {
    let addr = serve_api(pool).await;
    let coordinator_cookie = login(&addr, CoordinatorGSB).await;
    let election_id = 6;

    let committee_session =
        get_election_committee_session(&addr, &coordinator_cookie, election_id).await;
    assert_eq!(committee_session["status"], "created");

    let response = create_polling_station(&addr, &coordinator_cookie, election_id, 1).await;
    let body: serde_json::Value = response.json().await.unwrap();
    let polling_station_id = u32::try_from(body.get("id").unwrap().as_u64().unwrap()).unwrap();

    let committee_session =
        get_election_committee_session(&addr, &coordinator_cookie, election_id).await;
    assert_eq!(committee_session["status"], "in_preparation");

    let response =
        delete_polling_station(&addr, &coordinator_cookie, election_id, polling_station_id).await;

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
async fn test_delete_for_committee_session_with_in_preparation_status_as_administrator_works(
    pool: SqlitePool,
) {
    let addr = serve_api(pool).await;
    let admin_cookie = login(&addr, Admin).await;
    let election_id = 6;

    let committee_session = get_election_committee_session(&addr, &admin_cookie, election_id).await;
    assert_eq!(committee_session["status"], "created");

    let response = create_polling_station(&addr, &admin_cookie, election_id, 1).await;
    let body: serde_json::Value = response.json().await.unwrap();
    let polling_station_id = u32::try_from(body.get("id").unwrap().as_u64().unwrap()).unwrap();

    let committee_session = get_election_committee_session(&addr, &admin_cookie, election_id).await;
    assert_eq!(committee_session["status"], "in_preparation");

    let response =
        delete_polling_station(&addr, &admin_cookie, election_id, polling_station_id).await;

    assert_eq!(
        response.status(),
        StatusCode::NO_CONTENT,
        "Unexpected response status"
    );
}

#[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2", "users"))))]
async fn test_delete_for_committee_session_with_data_entry_status_as_coordinator_works(
    pool: SqlitePool,
) {
    let addr = serve_api(pool).await;
    let coordinator_cookie = login(&addr, CoordinatorGSB).await;
    let election_id = 2;

    let committee_session =
        get_election_committee_session(&addr, &coordinator_cookie, election_id).await;
    assert_eq!(committee_session["status"], "data_entry");

    let response = delete_polling_station(&addr, &coordinator_cookie, election_id, 212).await;

    assert_eq!(
        response.status(),
        StatusCode::NO_CONTENT,
        "Unexpected response status"
    );

    let committee_session =
        get_election_committee_session(&addr, &coordinator_cookie, election_id).await;
    assert_eq!(committee_session["status"], "data_entry");

    let gone = get_polling_station(&addr, &coordinator_cookie, election_id, 212).await;
    assert_eq!(
        gone.status(),
        StatusCode::NOT_FOUND,
        "Unexpected response status"
    );

    // Remove last polling station for election
    let response = delete_polling_station(&addr, &coordinator_cookie, election_id, 211).await;
    assert_eq!(
        response.status(),
        StatusCode::NO_CONTENT,
        "Unexpected response status"
    );

    let committee_session =
        get_election_committee_session(&addr, &coordinator_cookie, election_id).await;
    assert_eq!(committee_session["status"], "created");
}

#[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2", "users"))))]
async fn test_delete_for_committee_session_with_data_entry_status_as_administrator_fails(
    pool: SqlitePool,
) {
    let addr = serve_api(pool).await;
    let admin_cookie = login(&addr, Admin).await;
    let election_id = 2;
    let polling_station_id = 211;

    let committee_session = get_election_committee_session(&addr, &admin_cookie, election_id).await;
    assert_eq!(committee_session["status"], "data_entry");

    // Assert that the polling station does exist
    let response = get_polling_station(&addr, &admin_cookie, election_id, polling_station_id).await;
    assert_eq!(response.status(), StatusCode::OK);

    let response =
        delete_polling_station(&addr, &admin_cookie, election_id, polling_station_id).await;

    assert_eq!(
        response.status(),
        StatusCode::FORBIDDEN,
        "Unexpected response status"
    );
}

#[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2", "users"))))]
async fn test_delete_with_data_entry_works(pool: SqlitePool) {
    let addr = serve_api(pool).await;
    let election_id = 2;
    let polling_station_id = 211;

    let typist_cookie = login(&addr, TypistGSB).await;
    let data_entry_id = 201;
    claim_data_entry(&addr, &typist_cookie, data_entry_id, 1).await;
    save_data_entry(
        &addr,
        &typist_cookie,
        data_entry_id,
        1,
        example_cso_data_entry(None),
    )
    .await;

    let coordinator_cookie = login(&addr, CoordinatorGSB).await;
    let statuses = get_statuses(&addr, &coordinator_cookie, election_id).await;
    assert_eq!(statuses.len(), 2);

    let response =
        delete_polling_station(&addr, &coordinator_cookie, election_id, polling_station_id).await;

    assert_eq!(
        response.status(),
        StatusCode::NO_CONTENT,
        "Unexpected response status"
    );

    // Data entry is deleted
    let statuses = get_statuses(&addr, &coordinator_cookie, election_id).await;
    assert_eq!(statuses.len(), 1);
}

#[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2", "users"))))]
async fn test_delete_with_result_works(pool: SqlitePool) {
    let addr = serve_api(pool).await;
    let election_id = 2;
    let polling_station_id = 211;

    let coordinator_cookie = login(&addr, CoordinatorGSB).await;
    create_cso_result(&addr, 201, election_id).await;
    let statuses = get_statuses(&addr, &coordinator_cookie, election_id).await;
    assert_eq!(statuses.len(), 2);

    let response =
        delete_polling_station(&addr, &coordinator_cookie, election_id, polling_station_id).await;

    assert_eq!(
        response.status(),
        StatusCode::NO_CONTENT,
        "Unexpected response status"
    );

    // Data entry result is deleted
    let statuses = get_statuses(&addr, &coordinator_cookie, election_id).await;
    assert_eq!(statuses.len(), 1);
}

#[test(sqlx::test(fixtures(
    path = "../../fixtures",
    scripts("election_5_with_results", "users")
)))]
async fn test_delete_with_investigation_works(pool: SqlitePool) {
    let addr = serve_api(pool).await;
    let election_id = 5;
    let coordinator_cookie = login(&addr, CoordinatorGSB).await;

    // Polling stations from the previous session cannot be deleted, so add a new one
    let response = create_polling_station(&addr, &coordinator_cookie, election_id, 43).await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let body: serde_json::Value = response.json().await.unwrap();
    let polling_station_id = u32::try_from(body.get("id").unwrap().as_u64().unwrap()).unwrap();

    assert_eq!(
        create_investigation(&addr, polling_station_id)
            .await
            .status(),
        StatusCode::CREATED
    );
    let coordinator_cookie = login(&addr, CoordinatorGSB).await;
    let election_details = get_election_details(&addr, &coordinator_cookie, election_id).await;
    assert_eq!(
        election_details["investigations"].as_array().unwrap().len(),
        2
    );

    let response =
        delete_polling_station(&addr, &coordinator_cookie, election_id, polling_station_id).await;

    assert_eq!(
        response.status(),
        StatusCode::NO_CONTENT,
        "Unexpected response status"
    );

    let election_details = get_election_details(&addr, &coordinator_cookie, election_id).await;
    assert_eq!(
        election_details["investigations"].as_array().unwrap().len(),
        1
    );
}

#[test(sqlx::test(fixtures(
    path = "../../fixtures",
    scripts("election_7_four_sessions", "users")
)))]
async fn test_delete_from_previous_committee_session_fails(pool: SqlitePool) {
    let addr = serve_api(pool).await;
    let coordinator_cookie = login(&addr, CoordinatorGSB).await;
    let election_id = 7;
    let polling_station_id = 721;

    // Assert that the polling station exists, for a previous session
    let investigations = get_investigations(&addr, &coordinator_cookie, election_id, 702).await;
    assert_eq!(investigations[0]["polling_station_id"], polling_station_id);

    // Not found for the current session
    let response =
        delete_polling_station(&addr, &coordinator_cookie, election_id, polling_station_id).await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2", "users"))))]
async fn test_delete_not_found(pool: SqlitePool) {
    let addr = serve_api(pool).await;
    let coordinator_cookie = login(&addr, CoordinatorGSB).await;

    let response = delete_polling_station(&addr, &coordinator_cookie, 2, 40404).await;

    assert_eq!(
        response.status(),
        StatusCode::NOT_FOUND,
        "Unexpected response status"
    );
}

#[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2", "users"))))]
async fn test_non_unique_number(pool: SqlitePool) {
    let addr = serve_api(pool).await;
    let coordinator_cookie = login(&addr, CoordinatorGSB).await;
    let election_id = 2;

    let response = create_polling_station(&addr, &coordinator_cookie, election_id, 33).await;

    assert_eq!(
        response.status(),
        StatusCode::CONFLICT,
        "Unexpected response status"
    );
}

#[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2", "users"))))]
async fn test_list_invalid_election(pool: SqlitePool) {
    let addr = serve_api(pool).await;
    let coordinator_cookie = login(&addr, CoordinatorGSB).await;
    let url = format!("http://{addr}/api/elections/1234/polling_stations");
    let response = reqwest::Client::new()
        .get(&url)
        .header("cookie", coordinator_cookie)
        .send()
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2", "users"))))]
async fn test_import_validate_correct_file(pool: SqlitePool) {
    let addr = serve_api(pool).await;
    let coordinator_cookie = login(&addr, CoordinatorGSB).await;
    let response = import_validate_polling_stations(
        &addr,
        &coordinator_cookie,
        2,
        include_str!("../../src/eml/tests/eml110b_test.eml.xml"),
    )
    .await;

    assert_eq!(response.status(), StatusCode::OK);
    let body: serde_json::Value = response.json().await.unwrap();
    assert_eq!(body["polling_stations"].as_array().unwrap().len(), 20);
}

#[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2", "users"))))]
async fn test_import_validate_wrong_file(pool: SqlitePool) {
    let addr = serve_api(pool).await;
    let coordinator_cookie = login(&addr, CoordinatorGSB).await;
    let response = import_validate_polling_stations(
        &addr,
        &coordinator_cookie,
        2,
        include_str!("../../src/eml/tests/eml110a_test.eml.xml"),
    )
    .await;

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[test(sqlx::test(fixtures(
    path = "../../fixtures",
    scripts("election_6_no_polling_stations", "users")
)))]
async fn test_import_missing_data(pool: SqlitePool) {
    let addr = serve_api(pool).await;
    let coordinator_cookie = login(&addr, CoordinatorGSB).await;
    let response = import_polling_stations(
        &addr,
        &coordinator_cookie,
        6,
        "eml110b_test.eml.xml",
        serde_json::Value::Null,
    )
    .await;

    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
}

#[test(sqlx::test(fixtures(
    path = "../../fixtures",
    scripts("election_7_four_sessions", "users")
)))]
async fn test_import_fails_when_polling_stations_exist(pool: SqlitePool) {
    let addr = serve_api(pool).await;
    let coordinator_cookie = login(&addr, CoordinatorGSB).await;
    let election_id = 7;

    let committee_session =
        get_election_committee_session(&addr, &coordinator_cookie, election_id).await;
    assert_eq!(committee_session["status"], "created");

    let data = include_str!("../../src/eml/tests/eml110b_test.eml.xml");

    let validate_response =
        import_validate_polling_stations(&addr, &coordinator_cookie, election_id, data).await;
    assert_eq!(validate_response.status(), StatusCode::OK);

    let import_response = import_polling_stations(
        &addr,
        &coordinator_cookie,
        election_id,
        "eml110b_test.eml.xml",
        data.into(),
    )
    .await;
    assert_eq!(import_response.status(), StatusCode::FORBIDDEN);
}

#[test(sqlx::test(fixtures(
    path = "../../fixtures",
    scripts("election_6_no_polling_stations", "users")
)))]
async fn test_import_correct_file(pool: SqlitePool) {
    let addr = serve_api(pool).await;
    let coordinator_cookie = login(&addr, CoordinatorGSB).await;
    let election_id = 6;

    let committee_session =
        get_election_committee_session(&addr, &coordinator_cookie, election_id).await;
    assert_eq!(committee_session["status"], "created");

    let data = include_str!("../../src/eml/tests/eml110b_test.eml.xml");

    let validate_response =
        import_validate_polling_stations(&addr, &coordinator_cookie, election_id, data).await;
    assert_eq!(validate_response.status(), StatusCode::OK);
    let body: serde_json::Value = validate_response.json().await.unwrap();
    assert_eq!(body["polling_stations"].as_array().unwrap().len(), 20);

    let import_response = import_polling_stations(
        &addr,
        &coordinator_cookie,
        election_id,
        "eml110b_test.eml.xml",
        data.into(),
    )
    .await;
    assert_eq!(import_response.status(), StatusCode::OK);

    let committee_session =
        get_election_committee_session(&addr, &coordinator_cookie, election_id).await;
    assert_eq!(committee_session["status"], "in_preparation");
}

/// Address, postal code, locality and type of the "Melkweg" polling station in a response body.
fn melkweg_location(body: &serde_json::Value) -> serde_json::Value {
    let ps = body["polling_stations"]
        .as_array()
        .unwrap()
        .iter()
        .find(|ps| ps["name"] == "Melkweg")
        .unwrap();
    serde_json::json!([
        ps["address"],
        ps["postal_code"],
        ps["locality"],
        ps["polling_station_type"],
    ])
}

/// Checks that imported locations reach the API and database, the edge cases are covered by
/// the unit tests in the `eml` module.
#[test(sqlx::test(fixtures(
    path = "../../fixtures",
    scripts("election_6_no_polling_stations", "users")
)))]
async fn test_import_file_with_locations(pool: SqlitePool) {
    let addr = serve_api(pool).await;
    let coordinator_cookie = login(&addr, CoordinatorGSB).await;
    let election_id = 6;
    let data = include_str!("../../src/eml/tests/eml110b_v1_3_1.eml.xml");
    let expected = serde_json::json!([
        "Lijnbaansgracht 234A bis Ingang achterom",
        "1017 PH",
        "Amsterdam",
        "FixedLocation"
    ]);

    let validate_response =
        import_validate_polling_stations(&addr, &coordinator_cookie, election_id, data).await;
    assert_eq!(validate_response.status(), StatusCode::OK);
    let body: serde_json::Value = validate_response.json().await.unwrap();
    assert_eq!(melkweg_location(&body), expected);

    let import_response = import_polling_stations(
        &addr,
        &coordinator_cookie,
        election_id,
        "eml110b_v1_3_1.eml.xml",
        data.into(),
    )
    .await;
    assert_eq!(import_response.status(), StatusCode::OK);

    let url = format!("http://{addr}/api/elections/{election_id}/polling_stations");
    let response = reqwest::Client::new()
        .get(&url)
        .header("cookie", coordinator_cookie)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body: serde_json::Value = response.json().await.unwrap();
    assert_eq!(melkweg_location(&body), expected);
}

async fn check_completed_to_data_entry_on<F, Fut>(
    addr: &SocketAddr,
    action: F,
    expected_status: StatusCode,
) where
    F: FnOnce() -> Fut,
    Fut: Future<Output = Response>,
{
    let coordinator_cookie = login(addr, CoordinatorGSB).await;
    let election_id = 2;

    create_cso_result(addr, 201, election_id).await;
    create_cso_result(addr, 202, election_id).await;

    change_status_committee_session(addr, &coordinator_cookie, election_id, 2, "completed").await;
    let committee_session =
        get_election_committee_session(addr, &coordinator_cookie, election_id).await;
    assert_eq!(committee_session["status"], "completed");

    let status = action().await.status();
    assert_eq!(status, expected_status, "Unexpected response status");

    let coordinator_cookie = login(addr, CoordinatorGSB).await;
    let committee_session =
        get_election_committee_session(addr, &coordinator_cookie, election_id).await;
    assert_eq!(committee_session["status"], "data_entry");
}

#[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2", "users"))))]
async fn test_completed_to_data_entry_on_create(pool: SqlitePool) {
    let addr = serve_api(pool).await;
    check_completed_to_data_entry_on(
        &addr,
        || async {
            create_polling_station(&addr, &login(&addr, CoordinatorGSB).await, 2, 35).await
        },
        StatusCode::CREATED,
    )
    .await;
}

#[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2", "users"))))]
async fn test_completed_to_data_entry_on_update(pool: SqlitePool) {
    let addr = serve_api(pool).await;

    check_completed_to_data_entry_on(
        &addr,
        || async {
            update_polling_station(
                &addr,
                &login(&addr, CoordinatorGSB).await,
                2,
                211,
                serde_json::json!({
                    "name": "Testverandering",
                    "number_of_voters": 2000,
                    "polling_station_type": "Special",
                    "address": "Teststraat 2a",
                    "postal_code": "1234 QY",
                    "locality": "Testdorp",
                }),
            )
            .await
        },
        StatusCode::OK,
    )
    .await;
}

#[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2", "users"))))]
async fn test_completed_to_data_entry_on_delete(pool: SqlitePool) {
    let addr = serve_api(pool).await;
    let election_id = 2;

    check_completed_to_data_entry_on(
        &addr,
        || async {
            delete_polling_station(&addr, &login(&addr, CoordinatorGSB).await, election_id, 212)
                .await
        },
        StatusCode::NO_CONTENT,
    )
    .await;

    // Delete last polling station
    let response =
        delete_polling_station(&addr, &login(&addr, CoordinatorGSB).await, election_id, 211).await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    let committee_session =
        get_election_committee_session(&addr, &login(&addr, CoordinatorGSB).await, election_id)
            .await;
    assert_eq!(committee_session["status"], "created");
}

#[test(sqlx::test(fixtures(
    path = "../../fixtures",
    scripts("election_6_no_polling_stations", "users")
)))]
async fn test_create_creates_empty_data_entry_for_first_session(pool: SqlitePool) {
    let addr = serve_api(pool).await;
    let coordinator_cookie = login(&addr, CoordinatorGSB).await;
    let election_id = 6;

    let response = create_polling_station(&addr, &coordinator_cookie, election_id, 1).await;

    assert_eq!(response.status(), StatusCode::CREATED);
    let body: serde_json::Value = response.json().await.unwrap();
    assert!(
        body["data_entry_id"].is_number(),
        "data_entry_id should be set for first-session polling stations"
    );

    // Check that the election status shows Empty for this polling station
    let statuses = get_statuses(&addr, &coordinator_cookie, election_id).await;
    let polling_station_id = u32::try_from(body["id"].as_u64().unwrap()).unwrap();
    assert_eq!(statuses[&polling_station_id]["status"], "empty");
}

#[test(sqlx::test(fixtures(
    path = "../../fixtures",
    scripts("election_7_four_sessions", "users")
)))]
async fn test_create_does_not_create_data_entry_for_next_session(pool: SqlitePool) {
    let addr = serve_api(pool).await;
    let coordinator_cookie = login(&addr, CoordinatorGSB).await;
    let election_id = 7;

    let response = create_polling_station(&addr, &coordinator_cookie, election_id, 99).await;

    assert_eq!(response.status(), StatusCode::CREATED);
    let body: serde_json::Value = response.json().await.unwrap();
    assert!(
        body["data_entry_id"].is_null(),
        "data_entry_id should not be set for next-session polling stations"
    );
}

#[test(sqlx::test(fixtures(
    path = "../../fixtures",
    scripts("election_6_no_polling_stations", "users")
)))]
async fn test_import_creates_empty_data_entries_for_first_session(pool: SqlitePool) {
    let addr = serve_api(pool).await;
    let coordinator_cookie = login(&addr, CoordinatorGSB).await;
    let election_id = 6;

    let data = include_str!("../../src/eml/tests/eml110b_test.eml.xml");

    let import_response = import_polling_stations(
        &addr,
        &coordinator_cookie,
        election_id,
        "eml110b_test.eml.xml",
        data.into(),
    )
    .await;
    assert_eq!(import_response.status(), StatusCode::OK);

    let body: serde_json::Value = import_response.json().await.unwrap();
    let polling_stations = body["polling_stations"].as_array().unwrap();
    assert!(!polling_stations.is_empty());
    for ps in polling_stations {
        assert!(
            ps["data_entry_id"].is_number(),
            "data_entry_id should be set for all first-session imported polling stations"
        );
    }
}

#[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_11_dso", "users"))))]
async fn test_export_works(pool: SqlitePool) {
    let addr = serve_api(pool).await;
    let cookie = login(&addr, CoordinatorGSB).await;
    let election_id = 11;

    let url = format!("http://{addr}/api/elections/{election_id}/polling_stations/export");
    let prefix = "abacus-exporteren_stemgebieden-algemeen_bestuur_van_het_waterschap_s-lansbregen_2026-eml_110b_stembureaus-";

    let bytes = download_zip_assert(&cookie, &url, prefix).await;
    let archive = ZipFileReader::new(bytes).await.unwrap();
    assert_eq!(archive.file().entries().len(), 1);

    let entry = read_zip_entry(
        &archive,
        0,
        "Stembureaus_AB2026_sLansbregen_Heemdamseburg.eml.xml",
    )
    .await;
    let xml = String::from_utf8(entry).unwrap();

    let (_, polling_stations) =
        polling_stations_from_eml_str(&xml, CommitteeCategory::GSB).unwrap();
    assert_eq!(polling_stations.len(), 2);
    assert!(polling_stations.iter().any(|ps| ps.name == "Op Rolletjes"));
    assert!(polling_stations.iter().any(|ps| ps.name == "Testplek"));

    // EML requires at least one digit for `number_of_voters` (fixture has NULL -> check for default value 0).
    let ps = polling_stations
        .iter()
        .find(|ps| ps.name == "Op Rolletjes")
        .unwrap();
    assert_eq!(ps.number_of_voters, Some(0));

    // Address, postal code, locality and type from the database are exported
    assert_eq!(ps.address, "Rijksweg A12 1");
    assert_eq!(ps.postal_code, "1234 YQ");
    assert_eq!(ps.locality, "Heemdamseburg");
    assert_eq!(ps.polling_station_type, Some(PollingStationType::Mobile));
}

#[test(sqlx::test(fixtures(
    path = "../../fixtures",
    scripts("election_6_no_polling_stations", "users")
)))]
async fn test_export_without_polling_stations_fails(pool: SqlitePool) {
    let addr = serve_api(pool).await;
    let coordinator_cookie = login(&addr, CoordinatorGSB).await;
    let election_id = 6;

    // The frontend does not display an export button to the user when there are no polling stations.
    let response = export_polling_stations(&addr, &coordinator_cookie, election_id).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2", "users"))))]
async fn test_export_not_allowed_for_typist(pool: SqlitePool) {
    let addr = serve_api(pool).await;
    let typist_cookie = login(&addr, TypistGSB).await;
    let election_id = 2;

    let response = export_polling_stations(&addr, &typist_cookie, election_id).await;
    assert_eq!(
        response.status(),
        StatusCode::FORBIDDEN,
        "Unexpected response status"
    );
}
