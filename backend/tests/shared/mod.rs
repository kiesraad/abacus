#![cfg(test)]

use std::{collections::BTreeMap, net::SocketAddr};

use abacus::domain::election::{CommitteeCategory, VoteCountingMethod};
use axum::http::{HeaderValue, StatusCode};
use hyper::header::CONTENT_TYPE;
use reqwest::{
    Response,
    multipart::{Form, Part},
};
use serde::Serialize;

pub fn differences_counts_zero() -> serde_json::Value {
    serde_json::json!({
        "more_ballots_count": 0,
        "fewer_ballots_count": 0,
        "compare_votes_cast_admitted_voters": {
            "admitted_voters_equal_votes_cast": true,
            "votes_cast_greater_than_admitted_voters": false,
            "votes_cast_smaller_than_admitted_voters": false,
        },
        "difference_completely_accounted_for": {"yes": false, "no": false},
    })
}

pub fn gsb_differences_counts_zero() -> serde_json::Value {
    serde_json::json!({
        "more_ballots_count": 0,
        "fewer_ballots_count": 0,
    })
}

pub fn bsb_differences_counts_zero() -> serde_json::Value {
    serde_json::json!({
        "more_ballots_count": 0,
        "fewer_ballots_count": 0,
        "compare_votes_cast_admitted_voters": {
            "admitted_voters_equal_votes_cast": true,
            "votes_cast_greater_than_admitted_voters": false,
            "votes_cast_smaller_than_admitted_voters": false,
        },
    })
}

pub fn political_group_votes_from_test_data_auto(
    number: u32,
    candidate_votes: &[u32],
) -> serde_json::Value {
    serde_json::json!({
    "number": number,
    "total": candidate_votes.iter().sum::<u32>(),
    "candidate_votes": candidate_votes
        .iter()
        .enumerate()
        .map(|(i, votes)| serde_json::json!({
            "number": i + 1,
            "votes": *votes,
        }))
        .collect::<Vec<serde_json::Value>>(),
    })
}

/// Example CSO data entry for an election with two parties with two candidates.
pub fn example_cso_data_entry(client_state: Option<&str>) -> serde_json::Value {
    serde_json::json!({
        "progress": 60,
        "data": {
            "model": "CSOFirstSession",
            "extra_investigation": {
              "extra_investigation_done": { "yes": false, "no": true },
              "ballots_recounted_extra_investigation": { "yes": false, "no": false },
            },
            "counting_differences_polling_station": {
                "difference_ballots_per_list": {"yes": false, "no": true},
                "difference_ballots_voters_completely_accounted_for": {"yes": true, "no": false},
            },
            "voters_counts": {
                "poll_card_count": 102,
                "proxy_certificate_count": 2,
                "total_admitted_voters_count": 104,
            },
            "votes_counts": {
                "political_group_total_votes": [
                    {
                        "number": 1,
                        "total": 60,
                    },
                    {
                        "number": 2,
                        "total": 42,
                    },
                ],
                "total_votes_candidates_count": 102,
                "blank_votes_count": 1,
                "invalid_votes_count": 1,
                "total_votes_cast_count": 104,
            },
            "differences_counts": differences_counts_zero(),
            "political_group_votes": [
                political_group_votes_from_test_data_auto(1, &[40, 20]),
                political_group_votes_from_test_data_auto(2, &[30, 12]),
            ],
        },
        "client_state": client_state,
    })
}

/// Example DSO data entry for an election with two parties with two candidates.
pub fn example_dso_data_entry(client_state: Option<&str>) -> serde_json::Value {
    serde_json::json!({
        "progress": 60,
        "data": {
            "model": "DSOFirstSession",
            "about_report": {
                "corrigendum_present": "TwoDocuments",
                "checks_and_corrections_present": "PagePresent"
            },
            "checks_and_corrections": {
                "reason_investigation_own_initiative": {
                    "unaccounted_difference": true,
                    "other_error": true
                },
                "corrected_results_own_initiative": { "yes": true, "no": false },
                "corrected_results_csb_request": { "yes": false, "no": false }
            },
            "voters_counts": {
                "poll_card_count": 101,
                "proxy_certificate_count": 2,
                "voter_card_count": 1,
                "total_admitted_voters_count": 104,
            },
            "votes_counts": {
                "political_group_total_votes": [
                    {
                        "number": 1,
                        "total": 60,
                    },
                    {
                        "number": 2,
                        "total": 42,
                    },
                ],
                "total_votes_candidates_count": 102,
                "blank_votes_count": 1,
                "invalid_votes_count": 1,
                "total_votes_cast_count": 104,
            },
            "differences_counts": differences_counts_zero(),
            "political_group_votes": [
                political_group_votes_from_test_data_auto(1, &[40, 20]),
                political_group_votes_from_test_data_auto(2, &[30, 12]),
            ],
        },
        "client_state": client_state,
    })
}

/// Example BSB data entry for an election with two parties with two candidates.
pub fn example_bsb_data_entry(client_state: Option<&str>) -> serde_json::Value {
    serde_json::json!({
        "progress": 60,
        "data": {
            "model": "BSB",
            "total_admitted_voters_count": 104,
            "votes_counts": {
                "political_group_total_votes": [
                    {
                        "number": 1,
                        "total": 60,
                    },
                    {
                        "number": 2,
                        "total": 42,
                    },
                ],
                "total_votes_candidates_count": 102,
                "blank_votes_count": 1,
                "invalid_votes_count": 1,
                "total_votes_cast_count": 104,
            },
            "differences_counts": bsb_differences_counts_zero(),
            "political_group_votes": [
                political_group_votes_from_test_data_auto(1, &[40, 20]),
                political_group_votes_from_test_data_auto(2, &[30, 12]),
            ],
        },
        "client_state": client_state,
    })
}

pub fn example_gsb_data_entry(client_state: Option<&str>) -> serde_json::Value {
    serde_json::json!({
        "progress": 60,
        "data": {
            "model": "GSB",
            "number_of_voters": 2000,
            "voters_counts": {
                "poll_card_count": 102,
                "proxy_certificate_count": 2,
                "total_admitted_voters_count": 104,
            },
            "votes_counts": {
                "political_group_total_votes": [
                    {
                        "number": 1,
                        "total": 60,
                    },
                    {
                        "number": 2,
                        "total": 42,
                    },
                ],
                "total_votes_candidates_count": 102,
                "blank_votes_count": 1,
                "invalid_votes_count": 1,
                "total_votes_cast_count": 104,
            },
            "differences_counts": gsb_differences_counts_zero(),
            "political_group_votes": [
                political_group_votes_from_test_data_auto(1, &[40, 20]),
                political_group_votes_from_test_data_auto(2, &[30, 12]),
            ],
        },
        "client_state": client_state,
    })
}

pub async fn create_polling_station(
    addr: &SocketAddr,
    cookie: &HeaderValue,
    election_id: u32,
    number: u32,
) -> Response {
    let url = format!("http://{addr}/api/elections/{election_id}/polling_stations");
    reqwest::Client::new()
        .post(&url)
        .header("cookie", cookie)
        .header("Content-Type", "application/json")
        .json(&&serde_json::json!({
            "name": "Test polling station",
            "number": number,
            "number_of_voters": 123,
            "polling_station_type": "FixedLocation",
            "address": "Teststraat 1",
            "postal_code": "1234 AB",
            "locality": "Testdorp",
        }))
        .send()
        .await
        .unwrap()
}

/// Claim a first or second data entry
pub async fn claim_data_entry(
    addr: &SocketAddr,
    cookie: &HeaderValue,
    data_entry_id: u32,
    entry_number: u32,
) {
    let url = format!("http://{addr}/api/data_entries/{data_entry_id}/{entry_number}/claim");
    let res = reqwest::Client::new()
        .post(&url)
        .header("cookie", cookie)
        .send()
        .await
        .unwrap();

    assert_eq!(res.status(), StatusCode::OK, "{:?}", res.text().await);
}

pub async fn save_data_entry(
    addr: &SocketAddr,
    cookie: &HeaderValue,
    data_entry_id: u32,
    entry_number: u32,
    data_entry: serde_json::Value,
) -> Response {
    let url = format!("http://{addr}/api/data_entries/{data_entry_id}/{entry_number}");
    let res = reqwest::Client::new()
        .post(&url)
        .header("cookie", cookie)
        .json(&data_entry)
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK, "{:?}", res.text().await);
    res
}

/// Finalise the data entry
pub async fn finalise_data_entry(
    addr: &SocketAddr,
    cookie: &HeaderValue,
    data_entry_id: u32,
    entry_number: u32,
) -> Response {
    let url = format!("http://{addr}/api/data_entries/{data_entry_id}/{entry_number}/finalise");
    let res = reqwest::Client::new()
        .post(&url)
        .header("cookie", cookie)
        .send()
        .await
        .unwrap();

    assert_eq!(res.status(), StatusCode::OK, "{:?}", res.text().await);
    res
}

pub async fn complete_data_entry(
    addr: &SocketAddr,
    cookie: &HeaderValue,
    data_entry_id: u32,
    entry_number: u32,
    data_entry: serde_json::Value,
) -> Response {
    claim_data_entry(addr, cookie, data_entry_id, entry_number).await;
    save_data_entry(addr, cookie, data_entry_id, entry_number, data_entry).await;
    finalise_data_entry(addr, cookie, data_entry_id, entry_number).await
}

async fn check_data_entry_status_is_definitive(
    addr: &SocketAddr,
    cookie: &HeaderValue,
    data_entry_id: u32,
    election_id: u32,
) {
    // check that data entry status for this data entry is now Definitive
    let url = format!("http://{addr}/api/elections/{election_id}/status");
    let response = reqwest::Client::new()
        .get(&url)
        .header("cookie", cookie)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body: serde_json::Value = response.json().await.unwrap();
    let statuses = body["statuses"].as_array().unwrap();
    assert_eq!(
        statuses
            .iter()
            .find(|s| s["data_entry_id"] == data_entry_id)
            .unwrap()["status"],
        "definitive"
    );
}

pub async fn create_investigation(addr: &SocketAddr, polling_station_id: u32) -> Response {
    let url = format!("http://{addr}/api/polling_stations/{polling_station_id}/investigation");
    let coordinator_cookie = login(addr, FixtureUser::CoordinatorGSB).await;
    reqwest::Client::new()
        .post(&url)
        .header("cookie", coordinator_cookie)
        .header("Content-Type", "application/json")
        .json(&serde_json::json!({
            "reason": "Test reason"
        }))
        .send()
        .await
        .unwrap()
}

pub async fn update_investigation(
    addr: &SocketAddr,
    polling_station_id: u32,
    body: Option<serde_json::Value>,
) -> Response {
    let coordinator_cookie = login(addr, FixtureUser::CoordinatorGSB).await;
    let body = body.unwrap_or(serde_json::json!({
        "reason": "Updated reason",
        "findings": "updated test findings",
        "corrected_results": true
    }));
    let url = format!("http://{addr}/api/polling_stations/{polling_station_id}/investigation");
    reqwest::Client::new()
        .put(&url)
        .header("cookie", coordinator_cookie)
        .header("Content-Type", "application/json")
        .json(&body)
        .send()
        .await
        .unwrap()
}

pub async fn create_any_result(
    addr: &SocketAddr,
    data_entry_id: u32,
    election_id: u32,
    committee_category: CommitteeCategory,
    counting_method: Option<VoteCountingMethod>,
) {
    let typist_cookie = login(
        addr,
        match committee_category {
            CommitteeCategory::GSB => FixtureUser::TypistGSB,
            CommitteeCategory::HSB => FixtureUser::TypistHSB,
            CommitteeCategory::CSB => FixtureUser::TypistCSB,
            CommitteeCategory::NBSB => FixtureUser::TypistNBSB,
        },
    )
    .await;
    complete_data_entry(
        addr,
        &typist_cookie,
        data_entry_id,
        1,
        match committee_category {
            CommitteeCategory::GSB => match counting_method {
                Some(VoteCountingMethod::CSO) => example_cso_data_entry(None),
                Some(VoteCountingMethod::DSO) => example_dso_data_entry(None),
                None => panic!("Invalid election {election_id:?}"),
            },
            CommitteeCategory::CSB | CommitteeCategory::HSB => example_gsb_data_entry(None),
            CommitteeCategory::NBSB => example_bsb_data_entry(None),
        },
    )
    .await;
    let typist2_cookie = login(
        addr,
        match committee_category {
            CommitteeCategory::GSB => FixtureUser::Typist2GSB,
            CommitteeCategory::HSB => FixtureUser::Typist2HSB,
            CommitteeCategory::CSB => FixtureUser::Typist2CSB,
            CommitteeCategory::NBSB => FixtureUser::Typist2NBSB,
        },
    )
    .await;
    complete_data_entry(
        addr,
        &typist2_cookie,
        data_entry_id,
        2,
        match committee_category {
            CommitteeCategory::GSB => match counting_method {
                Some(VoteCountingMethod::CSO) => example_cso_data_entry(None),
                Some(VoteCountingMethod::DSO) => example_dso_data_entry(None),
                None => panic!("Invalid election {election_id:?}"),
            },
            CommitteeCategory::CSB | CommitteeCategory::HSB => example_gsb_data_entry(None),
            CommitteeCategory::NBSB => example_bsb_data_entry(None),
        },
    )
    .await;
    check_data_entry_status_is_definitive(addr, &typist2_cookie, data_entry_id, election_id).await;
}

pub async fn create_cso_result(addr: &SocketAddr, data_entry_id: u32, election_id: u32) {
    create_any_result(
        addr,
        data_entry_id,
        election_id,
        CommitteeCategory::GSB,
        Some(VoteCountingMethod::CSO),
    )
    .await;
}

pub async fn create_dso_result(addr: &SocketAddr, data_entry_id: u32, election_id: u32) {
    create_any_result(
        addr,
        data_entry_id,
        election_id,
        CommitteeCategory::GSB,
        Some(VoteCountingMethod::DSO),
    )
    .await;
}

// pub async fn create_bsb_result(addr: &SocketAddr, data_entry_id: u32, election_id: u32) {
//     create_any_result(
//         addr,
//         data_entry_id,
//         election_id,
//         CommitteeCategory::NBSB,
//         None,
//     )
//     .await;
// }

pub async fn create_gsb_result(addr: &SocketAddr, data_entry_id: u32, election_id: u32) {
    create_any_result(
        addr,
        data_entry_id,
        election_id,
        CommitteeCategory::CSB,
        None,
    )
    .await;
}

pub async fn create_any_result_with_non_example_data_entry(
    addr: &SocketAddr,
    data_entry_id: u32,
    election_id: u32,
    data_entry: serde_json::Value,
    committee_category: CommitteeCategory,
) {
    let typist_cookie = login(
        addr,
        match committee_category {
            CommitteeCategory::GSB => FixtureUser::TypistGSB,
            CommitteeCategory::HSB => FixtureUser::TypistHSB,
            CommitteeCategory::CSB => FixtureUser::TypistCSB,
            CommitteeCategory::NBSB => FixtureUser::TypistNBSB,
        },
    )
    .await;
    complete_data_entry(addr, &typist_cookie, data_entry_id, 1, data_entry.clone()).await;
    let typist2_cookie = login(
        addr,
        match committee_category {
            CommitteeCategory::GSB => FixtureUser::Typist2GSB,
            CommitteeCategory::HSB => FixtureUser::Typist2HSB,
            CommitteeCategory::CSB => FixtureUser::Typist2CSB,
            CommitteeCategory::NBSB => FixtureUser::Typist2NBSB,
        },
    )
    .await;
    complete_data_entry(addr, &typist2_cookie, data_entry_id, 2, data_entry).await;
    check_data_entry_status_is_definitive(addr, &typist2_cookie, data_entry_id, election_id).await;
}

pub async fn create_cso_result_with_non_example_data_entry(
    addr: &SocketAddr,
    data_entry_id: u32,
    election_id: u32,
    data_entry: serde_json::Value,
) {
    create_any_result_with_non_example_data_entry(
        addr,
        data_entry_id,
        election_id,
        data_entry,
        CommitteeCategory::GSB,
    )
    .await;
}

pub async fn create_gsb_result_with_non_example_data_entry(
    addr: &SocketAddr,
    data_entry_id: u32,
    election_id: u32,
    data_entry: serde_json::Value,
) {
    create_any_result_with_non_example_data_entry(
        addr,
        data_entry_id,
        election_id,
        data_entry,
        CommitteeCategory::CSB,
    )
    .await;
}

pub async fn post_election_import(
    addr: &SocketAddr,
    cookie: &HeaderValue,
    body: serde_json::Value,
) -> Response {
    reqwest::Client::new()
        .post(format!("http://{addr}/api/elections/import"))
        .header("cookie", cookie)
        .json(&body)
        .send()
        .await
        .unwrap()
}

pub async fn post_election_import_validate(
    addr: &SocketAddr,
    cookie: &HeaderValue,
    body: serde_json::Value,
) -> Response {
    reqwest::Client::new()
        .post(format!("http://{addr}/api/elections/import/validate"))
        .header("cookie", cookie)
        .json(&body)
        .send()
        .await
        .unwrap()
}

pub async fn get_election_details(
    addr: &SocketAddr,
    cookie: &HeaderValue,
    election_id: u32,
) -> serde_json::Value {
    let url = format!("http://{addr}/api/elections/{election_id}");
    let response = reqwest::Client::new()
        .get(&url)
        .header("cookie", cookie)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    response.json().await.unwrap()
}

pub async fn get_investigations(
    addr: &SocketAddr,
    cookie: &HeaderValue,
    election_id: u32,
    session_id: u32,
) -> serde_json::Value {
    let url = format!(
        "http://{addr}/api/elections/{election_id}/committee_sessions/{session_id}/investigations"
    );
    let response = reqwest::Client::new()
        .get(&url)
        .header("cookie", cookie)
        .send()
        .await
        .unwrap();
    assert_eq!(&response.status(), &StatusCode::OK);

    let body: serde_json::Value = response.json().await.unwrap();
    body["investigations"].clone()
}

pub async fn get_election_committee_session(
    addr: &SocketAddr,
    cookie: &HeaderValue,
    election_id: u32,
) -> serde_json::Value {
    let url = format!("http://{addr}/api/elections/{election_id}");
    let response = reqwest::Client::new()
        .get(&url)
        .header("cookie", cookie)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body: serde_json::Value = response.json().await.unwrap();
    body["current_committee_session"].clone()
}

pub async fn update_committee_session_details(
    addr: &SocketAddr,
    cookie: &HeaderValue,
    election_id: u32,
    committee_session_id: u32,
    location: &str,
    start_date: &str,
    start_time: &str,
) {
    let url = format!(
        "http://{addr}/api/elections/{election_id}/committee_sessions/{committee_session_id}"
    );
    let response = reqwest::Client::new()
        .put(&url)
        .header("cookie", cookie)
        .json(&serde_json::json!({
            "location": location,
            "start_date": start_date,
            "start_time": start_time,
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
}

pub async fn change_status_committee_session(
    addr: &SocketAddr,
    cookie: &HeaderValue,
    election_id: u32,
    committee_session_id: u32,
    status: &str,
) {
    let url = format!(
        "http://{addr}/api/elections/{election_id}/committee_sessions/{committee_session_id}/status"
    );
    let response = reqwest::Client::new()
        .put(&url)
        .header("cookie", cookie)
        .json(&serde_json::json!({"status": status }))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
}

pub async fn get_statuses(
    addr: &SocketAddr,
    cookie: &HeaderValue,
    election_id: u32,
) -> BTreeMap<u32, serde_json::Value> {
    let url = format!("http://{addr}/api/elections/{election_id}/status");
    let response = reqwest::Client::new()
        .get(url)
        .header("cookie", cookie)
        .send()
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body: serde_json::Value = response.json().await.unwrap();
    body["statuses"]
        .as_array()
        .unwrap()
        .iter()
        .fold(BTreeMap::new(), |mut acc, entry| {
            acc.insert(
                u32::try_from(entry["source"]["id"].as_u64().unwrap()).unwrap(),
                entry.clone(),
            );
            acc
        })
}

#[derive(Serialize, strum::IntoStaticStr)]
#[serde(untagged)]
#[strum(serialize_all = "snake_case")]
pub enum ApportionmentAction {
    SkipDeceasedCandidates,
    RegisterDeceasedCandidates,
    AddDeceasedCandidate {
        pg_number: u32,
        candidate_number: u32,
    },
    DeleteDeceasedCandidate {
        pg_number: u32,
        candidate_number: u32,
    },
    FinaliseDeceasedCandidates,
    Reset,
}

pub async fn apportionment_state_action(
    addr: &SocketAddr,
    cookie: &HeaderValue,
    election_id: u32,
    action: ApportionmentAction,
) {
    let path: &'static str = (&action).into();
    let body = serde_json::to_value(&action).unwrap();
    let url = format!("http://{addr}/api/elections/{election_id}/apportionment/{path}");
    let mut request = reqwest::Client::new().post(&url).header("cookie", cookie);
    if !body.is_null() {
        request = request.json(&body);
    }
    let response = request.send().await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}

#[derive(Clone, Copy)]
pub enum FixtureUser {
    Admin,
    CoordinatorGSB,
    CoordinatorNBSB,
    CoordinatorHSB,
    CoordinatorCSB,
    TypistGSB,
    Typist2GSB,
    TypistNBSB,
    Typist2NBSB,
    TypistHSB,
    Typist2HSB,
    TypistCSB,
    Typist2CSB,
}

impl FixtureUser {
    fn credentials(self) -> (&'static str, &'static str) {
        match self {
            Self::Admin => ("admin1", "Admin1Password01"),
            Self::CoordinatorGSB => ("coordinator1", "Coordinator1Password01"),
            Self::CoordinatorNBSB => ("coordinator7", "Coordinator7Password07"),
            Self::CoordinatorCSB => ("coordinator3", "Coordinator3Password03"),
            Self::CoordinatorHSB => ("coordinator5", "Coordinator5Password05"),
            Self::TypistGSB => ("typist1", "Typist1Password01"),
            Self::Typist2GSB => ("typist2", "Typist2Password02"),
            Self::TypistNBSB => ("typist7", "Typist7Password07"),
            Self::Typist2NBSB => ("typist8", "Typist8Password08"),
            Self::TypistCSB => ("typist3", "Typist3Password03"),
            Self::Typist2CSB => ("typist4", "Typist4Password04"),
            Self::TypistHSB => ("typist5", "Typist5Password05"),
            Self::Typist2HSB => ("typist6", "Typist6Password06"),
        }
    }
}

/// Calls the login endpoint for a user fixture and returns the session cookie
pub async fn login(addr: &SocketAddr, user: FixtureUser) -> HeaderValue {
    let (username, password) = user.credentials();
    login_with_credentials(addr, username, password).await
}

/// Calls the login endpoint with a username and password
pub async fn login_with_credentials(
    addr: &SocketAddr,
    username: &str,
    password: &str,
) -> HeaderValue {
    let url = format!("http://{addr}/api/login");

    let response = reqwest::Client::new()
        .post(&url)
        .header(CONTENT_TYPE, "application/json")
        .json(&serde_json::json!({
            "username": username,
            "password": password,
        }))
        .send()
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    response.headers().get("set-cookie").cloned().unwrap()
}

/// Sends a POST request with given data as multipart/form-data
pub async fn post_multipart(url: &str, cookie: &HeaderValue, parts: &[(&str, &[u8])]) -> Response {
    let form = parts.iter().fold(Form::new(), |form, (name, value)| {
        form.part(name.to_string(), Part::bytes(value.to_vec()))
    });

    reqwest::Client::new()
        .post(url)
        .header("cookie", cookie)
        .multipart(form)
        .send()
        .await
        .unwrap()
}

pub async fn import_certificate(
    addr: &SocketAddr,
    cookie: &HeaderValue,
    election_id: u32,
    certificate: &str,
) -> Response {
    let url = format!("http://{addr}/api/elections/{election_id}/sub_committee_certificates");

    reqwest::Client::new()
        .post(url)
        .json(&serde_json::json!({
            "data": certificate,
        }))
        .header("cookie", cookie)
        .send()
        .await
        .unwrap()
}
