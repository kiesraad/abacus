#![cfg(test)]

use async_zip::base::read::mem::ZipFileReader;
use axum::http::StatusCode;
use sqlx::SqlitePool;
use test_log::test;

use crate::{
    shared::{FixtureUser::*, login},
    utils::serve_api,
};

#[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_11_dso", "users"))))]
async fn test_election_n_10_1_download(pool: SqlitePool) {
    let addr = serve_api(pool).await;
    let coordinator_cookie = login(&addr, CoordinatorGSB).await;

    let url = format!("http://{addr}/api/elections/11/download_n_10_1");
    let response = reqwest::Client::new()
        .get(&url)
        .header("cookie", coordinator_cookie)
        .send()
        .await
        .unwrap();
    let content_disposition = response.headers().get("Content-Disposition");
    let content_type = response.headers().get("Content-Type");

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(content_type.unwrap(), "application/zip");

    let content_disposition_string = content_disposition.unwrap().to_str().unwrap();
    assert_eq!(&content_disposition_string[..21], "attachment; filename=");
    assert_eq!(
        &content_disposition_string[21..],
        "\"AB2026_sLansbregen_n_10_1.zip\""
    );

    let bytes = response.bytes().await.unwrap();
    assert!(bytes.len() > 1024);

    let archive = ZipFileReader::new(bytes.to_vec()).await.unwrap();

    let reader = archive.reader_with_entry(0).await.unwrap();
    assert_eq!(
        reader.entry().filename().as_str().unwrap(),
        "Model_N_10_1_AB2026_Stembureau_33.pdf"
    );
    assert!(reader.entry().uncompressed_size() > 1024);

    let reader = archive.reader_with_entry(1).await.unwrap();
    assert_eq!(
        reader.entry().filename().as_str().unwrap(),
        "Model_N_10_1_AB2026_Stembureau_34.pdf"
    );
    assert!(reader.entry().uncompressed_size() > 1024);
}

#[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_11_dso", "users"))))]
async fn test_election_n_10_1_inlegvel_download(pool: SqlitePool) {
    let addr = serve_api(pool).await;
    let coordinator_cookie = login(&addr, CoordinatorGSB).await;

    let url = format!("http://{addr}/api/elections/11/download_n_10_1_inlegvel");
    let response = reqwest::Client::new()
        .get(&url)
        .header("cookie", coordinator_cookie)
        .send()
        .await
        .unwrap();
    let content_disposition = response.headers().get("Content-Disposition");
    let content_type = response.headers().get("Content-Type");

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(content_type.unwrap(), "application/zip");

    let content_disposition_string = content_disposition.unwrap().to_str().unwrap();
    assert_eq!(&content_disposition_string[..21], "attachment; filename=");
    assert_eq!(
        &content_disposition_string[21..],
        "\"AB2026_sLansbregen_n_10_1_Inlegvel.zip\""
    );

    let bytes = response.bytes().await.unwrap();
    assert!(bytes.len() > 1024);

    let archive = ZipFileReader::new(bytes.to_vec()).await.unwrap();

    let reader = archive.reader_with_entry(0).await.unwrap();
    assert_eq!(
        reader.entry().filename().as_str().unwrap(),
        "Model_N_10_1_Inlegvel_AB2026_Stembureau_33.pdf"
    );
    assert!(reader.entry().uncompressed_size() > 1024);

    let reader = archive.reader_with_entry(1).await.unwrap();
    assert_eq!(
        reader.entry().filename().as_str().unwrap(),
        "Model_N_10_1_Inlegvel_AB2026_Stembureau_34.pdf"
    );
    assert!(reader.entry().uncompressed_size() > 1024);
}

#[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2", "users"))))]
async fn test_election_n_10_2_download(pool: SqlitePool) {
    let addr = serve_api(pool).await;
    let coordinator_cookie = login(&addr, CoordinatorGSB).await;

    let url = format!("http://{addr}/api/elections/2/download_n_10_2");
    let response = reqwest::Client::new()
        .get(&url)
        .header("cookie", coordinator_cookie)
        .send()
        .await
        .unwrap();
    let content_disposition = response.headers().get("Content-Disposition");
    let content_type = response.headers().get("Content-Type");

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(content_type.unwrap(), "application/zip");

    let content_disposition_string = content_disposition.unwrap().to_str().unwrap();
    assert_eq!(&content_disposition_string[..21], "attachment; filename=");
    assert_eq!(
        &content_disposition_string[21..],
        "\"GR2024_Heemdamseburg_n_10_2.zip\""
    );

    let bytes = response.bytes().await.unwrap();
    assert!(bytes.len() > 1024);

    let archive = ZipFileReader::new(bytes.to_vec()).await.unwrap();

    let reader = archive.reader_with_entry(0).await.unwrap();
    assert_eq!(
        reader.entry().filename().as_str().unwrap(),
        "Model_N_10_2_GR2024_Stembureau_33.pdf"
    );
    assert!(reader.entry().uncompressed_size() > 1024);

    let reader = archive.reader_with_entry(1).await.unwrap();
    assert_eq!(
        reader.entry().filename().as_str().unwrap(),
        "Model_N_10_2_GR2024_Stembureau_34.pdf"
    );
    assert!(reader.entry().uncompressed_size() > 1024);
}

#[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_16_nbsb", "users"))))]
async fn test_election_n_29_1_download(pool: SqlitePool) {
    let addr = serve_api(pool).await;
    let coordinator_cookie = login(&addr, CoordinatorNBSB).await;

    let url = format!("http://{addr}/api/elections/16/download_n_29_1");
    let response = reqwest::Client::new()
        .get(&url)
        .header("cookie", coordinator_cookie)
        .send()
        .await
        .unwrap();
    let content_disposition = response.headers().get("Content-Disposition");
    let content_type = response.headers().get("Content-Type");

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(content_type.unwrap(), "application/zip");

    let content_disposition_string = content_disposition.unwrap().to_str().unwrap();
    assert_eq!(&content_disposition_string[..21], "attachment; filename=");
    assert_eq!(&content_disposition_string[21..], "\"TK2025_n_29_1.zip\"");

    let bytes = response.bytes().await.unwrap();
    assert!(bytes.len() > 1024);

    let archive = ZipFileReader::new(bytes.to_vec()).await.unwrap();

    let reader = archive.reader_with_entry(0).await.unwrap();
    assert_eq!(
        reader.entry().filename().as_str().unwrap(),
        "Model_N_29_1_TK2025_Stembureau_1/Model_N_29_1_TK2025_Stembureau_1.pdf"
    );
    assert!(reader.entry().uncompressed_size() > 1024);

    let reader = archive.reader_with_entry(1).await.unwrap();
    assert_eq!(
        reader.entry().filename().as_str().unwrap(),
        "Model_N_29_1_TK2025_Stembureau_1/Model_N_29_1_TK2025_Stembureau_1_Bijlage_1.pdf"
    );
    assert!(reader.entry().uncompressed_size() > 1024);

    let reader = archive.reader_with_entry(2).await.unwrap();
    assert_eq!(
        reader.entry().filename().as_str().unwrap(),
        "Model_N_29_1_TK2025_Stembureau_2/Model_N_29_1_TK2025_Stembureau_2.pdf"
    );
    assert!(reader.entry().uncompressed_size() > 1024);

    let reader = archive.reader_with_entry(3).await.unwrap();
    assert_eq!(
        reader.entry().filename().as_str().unwrap(),
        "Model_N_29_1_TK2025_Stembureau_2/Model_N_29_1_TK2025_Stembureau_2_Bijlage_1.pdf"
    );
    assert!(reader.entry().uncompressed_size() > 1024);
}

#[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_16_nbsb", "users"))))]
async fn test_election_n_29_2_download(pool: SqlitePool) {
    let addr = serve_api(pool).await;
    let coordinator_cookie = login(&addr, CoordinatorNBSB).await;

    let url = format!("http://{addr}/api/elections/16/download_n_29_2");
    let response = reqwest::Client::new()
        .get(&url)
        .header("cookie", coordinator_cookie)
        .send()
        .await
        .unwrap();
    let content_disposition = response.headers().get("Content-Disposition");
    let content_type = response.headers().get("Content-Type");

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(content_type.unwrap(), "application/zip");

    let content_disposition_string = content_disposition.unwrap().to_str().unwrap();
    assert_eq!(&content_disposition_string[..21], "attachment; filename=");
    assert_eq!(&content_disposition_string[21..], "\"TK2025_n_29_2.zip\"");

    let bytes = response.bytes().await.unwrap();
    assert!(bytes.len() > 1024);

    let archive = ZipFileReader::new(bytes.to_vec()).await.unwrap();

    let reader = archive.reader_with_entry(0).await.unwrap();
    assert_eq!(
        reader.entry().filename().as_str().unwrap(),
        "Model_N_29_2_TK2025_Stembureau_1/Model_N_29_2_TK2025_Stembureau_1.pdf"
    );
    assert!(reader.entry().uncompressed_size() > 1024);

    let reader = archive.reader_with_entry(1).await.unwrap();
    assert_eq!(
        reader.entry().filename().as_str().unwrap(),
        "Model_N_29_2_TK2025_Stembureau_1/Model_N_29_2_TK2025_Stembureau_1_Bijlage_1.pdf"
    );
    assert!(reader.entry().uncompressed_size() > 1024);

    let reader = archive.reader_with_entry(2).await.unwrap();
    assert_eq!(
        reader.entry().filename().as_str().unwrap(),
        "Model_N_29_2_TK2025_Stembureau_1/Model_N_29_2_TK2025_Stembureau_1_Bijlage_2.pdf"
    );
    assert!(reader.entry().uncompressed_size() > 1024);

    let reader = archive.reader_with_entry(3).await.unwrap();
    assert_eq!(
        reader.entry().filename().as_str().unwrap(),
        "Model_N_29_2_TK2025_Stembureau_2/Model_N_29_2_TK2025_Stembureau_2.pdf"
    );
    assert!(reader.entry().uncompressed_size() > 1024);

    let reader = archive.reader_with_entry(4).await.unwrap();
    assert_eq!(
        reader.entry().filename().as_str().unwrap(),
        "Model_N_29_2_TK2025_Stembureau_2/Model_N_29_2_TK2025_Stembureau_2_Bijlage_1.pdf"
    );
    assert!(reader.entry().uncompressed_size() > 1024);

    let reader = archive.reader_with_entry(5).await.unwrap();
    assert_eq!(
        reader.entry().filename().as_str().unwrap(),
        "Model_N_29_2_TK2025_Stembureau_2/Model_N_29_2_TK2025_Stembureau_2_Bijlage_2.pdf"
    );
    assert!(reader.entry().uncompressed_size() > 1024);
}

#[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_11_dso", "users"))))]
async fn test_election_na_14_1_versie1_download(pool: SqlitePool) {
    let addr = serve_api(pool).await;
    let coordinator_cookie = login(&addr, CoordinatorGSB).await;

    let url = format!("http://{addr}/api/elections/11/download_na_14_1_versie1");
    let response = reqwest::Client::new()
        .get(&url)
        .header("cookie", coordinator_cookie)
        .send()
        .await
        .unwrap();
    let content_disposition = response.headers().get("Content-Disposition");
    let content_type = response.headers().get("Content-Type");

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(content_type.unwrap(), "application/zip");

    let content_disposition_string = content_disposition.unwrap().to_str().unwrap();
    assert_eq!(&content_disposition_string[..21], "attachment; filename=");
    assert_eq!(
        &content_disposition_string[21..],
        "\"AB2026_sLansbregen_na_14_1_versie1.zip\""
    );

    let bytes = response.bytes().await.unwrap();
    assert!(bytes.len() > 1024);

    let archive = ZipFileReader::new(bytes.to_vec()).await.unwrap();

    let reader = archive.reader_with_entry(0).await.unwrap();
    assert_eq!(
        reader.entry().filename().as_str().unwrap(),
        "Model_Na14-1_versie_1_AB2026_Stembureau_33.pdf"
    );
    assert!(reader.entry().uncompressed_size() > 1024);

    let reader = archive.reader_with_entry(1).await.unwrap();
    assert_eq!(
        reader.entry().filename().as_str().unwrap(),
        "Model_Na14-1_versie_1_AB2026_Stembureau_34.pdf"
    );
    assert!(reader.entry().uncompressed_size() > 1024);
}

#[test(sqlx::test(fixtures(
    path = "../../fixtures",
    scripts("election_12_dso_with_results", "users")
)))]
async fn test_election_na_31_1_inlegvel_download(pool: SqlitePool) {
    let addr = serve_api(pool).await;
    let coordinator_cookie = login(&addr, CoordinatorGSB).await;

    let url = format!("http://{addr}/api/elections/12/download_na_31_1_inlegvel");
    let response = reqwest::Client::new()
        .get(&url)
        .header("cookie", coordinator_cookie)
        .send()
        .await
        .unwrap();
    let content_disposition = response.headers().get("Content-Disposition");
    let content_type = response.headers().get("Content-Type");

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(content_type.unwrap(), "application/pdf");

    let content_disposition_string = content_disposition.unwrap().to_str().unwrap();
    assert_eq!(&content_disposition_string[..21], "attachment; filename=");
    assert_eq!(
        &content_disposition_string[21..],
        "\"Model_Na_31_1_Inlegvel.pdf\""
    );

    let bytes = response.bytes().await.unwrap();
    assert!(bytes.len() > 1024);
}

#[test(sqlx::test(fixtures(path = "../../fixtures", scripts("election_2", "users"))))]
async fn test_election_na_31_2_bijlage1_download(pool: SqlitePool) {
    let addr = serve_api(pool).await;
    let coordinator_cookie = login(&addr, CoordinatorGSB).await;

    let url = format!("http://{addr}/api/elections/2/download_na_31_2_bijlage1");
    let response = reqwest::Client::new()
        .get(&url)
        .header("cookie", coordinator_cookie)
        .send()
        .await
        .unwrap();
    let content_disposition = response.headers().get("Content-Disposition");
    let content_type = response.headers().get("Content-Type");

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(content_type.unwrap(), "application/zip");

    let content_disposition_string = content_disposition.unwrap().to_str().unwrap();
    assert_eq!(&content_disposition_string[..21], "attachment; filename=");
    assert_eq!(
        &content_disposition_string[21..],
        "\"GR2024_Heemdamseburg_na_31_2_bijlage1.zip\""
    );

    let bytes = response.bytes().await.unwrap();
    assert!(bytes.len() > 1024);

    let archive = ZipFileReader::new(bytes.to_vec()).await.unwrap();

    let reader = archive.reader_with_entry(0).await.unwrap();
    assert_eq!(
        reader.entry().filename().as_str().unwrap(),
        "Model_Na31-2_GR2024_Stembureau_33_Bijlage_1.pdf"
    );
    assert!(reader.entry().uncompressed_size() > 1024);

    let reader = archive.reader_with_entry(1).await.unwrap();
    assert_eq!(
        reader.entry().filename().as_str().unwrap(),
        "Model_Na31-2_GR2024_Stembureau_34_Bijlage_1.pdf"
    );
    assert!(reader.entry().uncompressed_size() > 1024);
}

#[test(sqlx::test(fixtures(
    path = "../../fixtures",
    scripts("election_5_with_results", "users")
)))]
async fn test_election_na_31_2_inlegvel_download(pool: SqlitePool) {
    let addr = serve_api(pool).await;
    let coordinator_cookie = login(&addr, CoordinatorGSB).await;

    let url = format!("http://{addr}/api/elections/5/download_na_31_2_inlegvel");
    let response = reqwest::Client::new()
        .get(&url)
        .header("cookie", coordinator_cookie)
        .send()
        .await
        .unwrap();
    let content_disposition = response.headers().get("Content-Disposition");
    let content_type = response.headers().get("Content-Type");

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(content_type.unwrap(), "application/pdf");

    let content_disposition_string = content_disposition.unwrap().to_str().unwrap();
    assert_eq!(&content_disposition_string[..21], "attachment; filename=");
    assert_eq!(
        &content_disposition_string[21..],
        "\"Model_Na_31_2_Inlegvel.pdf\""
    );

    let bytes = response.bytes().await.unwrap();
    assert!(bytes.len() > 1024);
}
