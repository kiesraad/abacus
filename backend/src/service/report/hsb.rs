use chrono::{DateTime, Local};
use eml_nl::io::EMLWrite;
use eml_signature::SigningKeyPair;
use sqlx::SqliteConnection;

use crate::{
    APIError,
    domain::{
        committee_session::{CommitteeSessionError, CommitteeSessionId},
        committee_session_status::CommitteeSessionStatus,
        election::CommitteeCategory,
        file::FileType,
        report::{
            hsb::{HsbFiles, HsbGeneratedResultsFiles},
            input::ResultsInputData,
        },
    },
    infra::audit_log::AuditService,
    repository::{
        committee_session_repo, data_entry_repo::are_results_complete_for_committee_session,
        election_repo, file_repo,
    },
    service::{get_signing_keypair, report::file_saver::FileSaver},
};

async fn generate_and_save_files_hsb_election(
    conn: &mut SqliteConnection,
    audit_service: &AuditService,
    committee_session_id: CommitteeSessionId,
    keypair: &SigningKeyPair,
) -> Result<HsbFiles, APIError> {
    let hsb_input = ResultsInputHSB::new(conn, committee_session_id, Local::now()).await?;
    let input_data = &hsb_input.data;

    let mut saver = FileSaver {
        conn,
        audit_service,
        input: input_data,
    };

    let mut files = HsbFiles {
        results_eml: None,
        results_eml_signature: None,
        results_pdf: None,
        results_csv: None,
    };

    let generated_files = hsb_input.generate_hsb_results_files(keypair).await?;

    files.results_eml = Some(saver.save(generated_files.results_eml).await?);
    files.results_eml_signature = Some(saver.save(generated_files.results_eml_signature).await?);
    files.results_csv = Some(saver.save(generated_files.results_csv).await?);
    //files.results_pdf = Some(saver.save(generated_files.results_pdf).await?);

    Ok(files)
}
async fn get_existing_hsb_files(
    conn: &mut SqliteConnection,
    committee_session_id: CommitteeSessionId,
) -> Result<HsbFiles, APIError> {
    use crate::domain::file::FileType::*;
    Ok(HsbFiles {
        results_eml: file_repo::get_for_session(conn, committee_session_id, HsbResultsEml).await?,
        results_eml_signature: file_repo::get_for_session(
            conn,
            committee_session_id,
            HsbResultsEmlSignature,
        )
        .await?,
        results_pdf: file_repo::get_for_session(conn, committee_session_id, HsbResultsPdf).await?,
        results_csv: file_repo::get_for_session(conn, committee_session_id, HsbCsvCounts).await?,
    })
}

#[cfg_attr(not(test), expect(dead_code, reason = "Will be exposed through API"))]
pub async fn get_files_hsb_election(
    conn: &mut SqliteConnection,
    audit_service: AuditService,
    committee_session_id: CommitteeSessionId,
) -> Result<HsbFiles, APIError> {
    let committee_session = committee_session_repo::get(conn, committee_session_id).await?;

    // Only generate files if the committee session is completed and has all the data needed
    if committee_session.status != CommitteeSessionStatus::Completed
        || committee_session.start_date_time.is_none()
        || !are_results_complete_for_committee_session(conn, committee_session.id).await?
    {
        return Err(CommitteeSessionError::InvalidCommitteeSessionStatus.into());
    }

    // Check if files exist, if so, get files from database
    let mut files = get_existing_hsb_files(conn, committee_session.id).await?;

    // If one of the files doesn't exist, generate all and save them to the database
    if files.needs_generation() {
        let election = election_repo::get(conn, committee_session.election_id).await?;
        let keypair = get_signing_keypair(conn, &audit_service, &election).await?;

        files = generate_and_save_files_hsb_election(
            conn,
            &audit_service,
            committee_session.id,
            &keypair,
        )
        .await?;
    }

    Ok(files)
}

#[derive(Debug)]
pub struct ResultsInputHSB {
    pub data: ResultsInputData,
}

impl ResultsInputHSB {
    pub async fn new(
        conn: &mut SqliteConnection,
        committee_session_id: CommitteeSessionId,
        created_at: DateTime<Local>,
    ) -> Result<Self, APIError> {
        let data = ResultsInputData::new(conn, committee_session_id, created_at).await?;
        if data.election.committee_category != CommitteeCategory::HSB {
            return Err(APIError::DataIntegrityError(
                "Generating HSB files can only be done for HSB elections".to_string(),
            ));
        }

        Ok(Self { data })
    }

    #[expect(
        clippy::unused_async,
        reason = "Will be needed when PDF gen is added back in"
    )]
    pub async fn generate_hsb_results_files(
        &self,
        keypair: &SigningKeyPair,
    ) -> Result<HsbGeneratedResultsFiles, APIError> {
        let data = &self.data;

        let xml = data.as_xml()?;
        let xml_string = xml.write_eml_root_str(true, true)?;
        let xml_bytes = xml_string.as_bytes();
        let csv_string = xml.as_osv4_3_csv(&data.election, true, false)?;

        let signature = keypair
            .sign(xml_bytes)
            .map_err(|e| APIError::DataIntegrityError(e.to_string()))?;

        let results_eml = data.generated_file(FileType::HsbResultsEml, xml_bytes.to_vec())?;
        let results_eml_signature =
            data.generated_file(FileType::HsbResultsEmlSignature, signature.to_der())?;
        let results_csv = data.generated_file(FileType::HsbCsvCounts, csv_string.into_bytes())?;

        Ok(HsbGeneratedResultsFiles {
            results_eml,
            results_eml_signature,
            //results_pdf: todo!(),
            results_csv,
        })
    }
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDateTime;
    use sqlx::SqlitePool;
    use test_log::test;

    use super::*;
    use crate::{error::assert_delegated, repository::committee_session_repo::change_status};

    #[test(sqlx::test(fixtures(
        path = "../../../fixtures",
        scripts("election_15_hsb_tk_with_results", "signing_keypair")
    )))]
    async fn test_get_files_hsb_election_not_completed(pool: SqlitePool) {
        let mut conn = pool.acquire().await.unwrap();
        let audit_service = AuditService::new(None, None);
        let committee_session_id = CommitteeSessionId::from(1501);

        let error = get_files_hsb_election(&mut conn, audit_service.clone(), committee_session_id)
            .await
            .expect_err("Should have failed");
        assert_delegated(error, &CommitteeSessionError::InvalidCommitteeSessionStatus);

        // Change committee session status to completed
        change_status(
            &mut conn,
            committee_session_id,
            CommitteeSessionStatus::Completed,
        )
        .await
        .unwrap();

        let error = get_files_hsb_election(&mut conn, audit_service.clone(), committee_session_id)
            .await
            .expect_err("Should have failed");
        assert_delegated(error, &CommitteeSessionError::InvalidCommitteeSessionStatus);

        // Change committee session details
        committee_session_repo::update(
            &mut conn,
            committee_session_id,
            "Juinen".to_string(),
            NaiveDateTime::parse_from_str("2026-03-19T09:15", "%Y-%m-%dT%H:%M").unwrap(),
        )
        .await
        .unwrap();

        let result = get_files_hsb_election(&mut conn, audit_service.clone(), committee_session_id)
            .await
            .unwrap();

        let eml_text = String::from_utf8(result.results_eml.unwrap().data).unwrap();
        assert!(eml_text.contains(
            r#"<AuthorityIdentifier Id="HSB2">&apos;s-Gravenveen</AuthorityIdentifier>"#
        ));
        assert!(eml_text.contains(
            r#"<ReportingUnitIdentifier Id="0125">Middelgein</ReportingUnitIdentifier>"#
        ));

        let csv_text = String::from_utf8(result.results_csv.unwrap().data).unwrap();
        println!("{}", csv_text);
        assert!(csv_text.contains(r#""Nummer";;"HSB2""#));
        assert!(csv_text.contains(r#""Lijstnummer";"Aanduiding";"Volgnummer";"Naam kandidaat";"Totaal";"Middelgein";"'s-Gravenveen""#));
        assert!(csv_text.contains(r#""Gebiednummer";;;;;"0125";"0126""#));
        assert!(csv_text.contains(r#";"opgeroepenen";;;"200";"100";"100""#));
    }
}
