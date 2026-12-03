use chrono::{DateTime, Local};
use eml_nl::io::EMLWrite;
use eml_signature::SigningKeyPair;
use pdf_gen::generate_pdf;
use sqlx::SqliteConnection;

use crate::{
    APIError,
    domain::{
        committee_session::{CommitteeSession, CommitteeSessionError, CommitteeSessionId},
        committee_session_status::CommitteeSessionStatus,
        election::{CommitteeCategory, VoteCountingMethod},
        file::{FileType, GeneratedFile},
        models::{
            ModelNa14_2Input, ModelNa31_1Input, ModelNa31_2Input, ModelP2aInput, PdfFileModel,
            ToPdfFileModel,
            votes_table::{VotesTables, VotesTablesWithPreviousVotes},
        },
        report::{
            DEFAULT_DATE_TIME_FORMAT,
            gsb::{GsbFiles, GsbGeneratedResultsFiles},
            input::ResultsInputData,
        },
        tabulation::ElectionTotals,
    },
    eml::EmlHash,
    infra::audit_log::AuditService,
    repository::{
        committee_session_repo, data_entry_repo::are_results_complete_for_committee_session,
        election_repo, file_repo,
    },
    service::{
        get_signing_keypair, list_polling_stations_for_session, report::file_saver::FileSaver,
    },
};

/// Generate and save the GSB files of a committee session, signing the EML with the keypair
async fn generate_and_save_files_gsb_election(
    conn: &mut SqliteConnection,
    audit_service: &AuditService,
    committee_session_id: CommitteeSessionId,
    corrections: bool,
    keypair: &SigningKeyPair,
) -> Result<GsbFiles, APIError> {
    let gsb_input = ResultsInputGSB::new(conn, committee_session_id, Local::now()).await?;
    let input_data = &gsb_input.data;

    let mut saver = FileSaver {
        conn,
        audit_service,
        input: input_data,
    };

    let mut files = GsbFiles {
        results_eml: None,
        results_eml_signature: None,
        results_pdf: None,
        overview_pdf: None,
        results_csv: None,
    };

    // For the first session, or if there are corrections, we store the signed EML, CSV and
    // results PDF. For next sessions without corrections, we don't store these.
    if GsbFiles::stores_results(&input_data.committee_session, corrections) {
        let generated_files = gsb_input.generate_gsb_results_files(keypair).await?;

        files.results_eml = Some(saver.save(generated_files.results_eml).await?);
        files.results_eml_signature =
            Some(saver.save(generated_files.results_eml_signature).await?);
        files.results_csv = Some(saver.save(generated_files.results_csv).await?);
        files.results_pdf = Some(saver.save(generated_files.results_pdf).await?);
    }

    // Only generated for next sessions
    let overview_pdf = gsb_input.generate_gsb_overview_pdf().await?;
    if let Some(overview_pdf) = overview_pdf {
        files.overview_pdf = Some(saver.save(overview_pdf).await?)
    }

    Ok(files)
}

async fn get_existing_gsb_files(
    conn: &mut SqliteConnection,
    committee_session_id: CommitteeSessionId,
) -> Result<GsbFiles, APIError> {
    use crate::domain::file::FileType::*;
    Ok(GsbFiles {
        results_eml: file_repo::get_for_session(conn, committee_session_id, GsbResultsEml).await?,
        results_eml_signature: file_repo::get_for_session(
            conn,
            committee_session_id,
            GsbResultsEmlSignature,
        )
        .await?,
        results_pdf: file_repo::get_for_session(conn, committee_session_id, GsbResultsPdf).await?,
        overview_pdf: file_repo::get_for_session(conn, committee_session_id, GsbOverviewPdf)
            .await?,
        results_csv: file_repo::get_for_session(conn, committee_session_id, GsbCsvCounts).await?,
    })
}

pub async fn get_files_gsb_election(
    conn: &mut SqliteConnection,
    audit_service: AuditService,
    committee_session_id: CommitteeSessionId,
) -> Result<GsbFiles, APIError> {
    let committee_session = committee_session_repo::get(conn, committee_session_id).await?;
    let session_pss = list_polling_stations_for_session(conn, &committee_session).await?;
    let corrections = session_pss.has_corrections();

    // Only generate files if the committee session is completed and has all the data needed
    if committee_session.status != CommitteeSessionStatus::Completed
        || committee_session.start_date_time.is_none()
        || !are_results_complete_for_committee_session(conn, committee_session.id).await?
    {
        return Err(CommitteeSessionError::InvalidCommitteeSessionStatus.into());
    }

    // Check if files exist, if so, get files from database
    let mut files = get_existing_gsb_files(conn, committee_session.id).await?;

    // If one of the files doesn't exist, generate all and save them to the database
    if files.needs_generation(&committee_session, corrections) {
        let election = election_repo::get(conn, committee_session.election_id).await?;
        let keypair = get_signing_keypair(conn, &audit_service, &election).await?;

        files = generate_and_save_files_gsb_election(
            conn,
            &audit_service,
            committee_session.id,
            corrections,
            &keypair,
        )
        .await?;
    }

    Ok(files)
}

#[derive(Debug)]
pub struct ResultsInputGSB {
    pub data: ResultsInputData,
}

impl ResultsInputGSB {
    pub async fn new(
        conn: &mut SqliteConnection,
        committee_session_id: CommitteeSessionId,
        created_at: DateTime<Local>,
    ) -> Result<Self, APIError> {
        let data = ResultsInputData::new(conn, committee_session_id, created_at).await?;
        if data.election.committee_category != CommitteeCategory::GSB {
            return Err(APIError::DataIntegrityError(
                "Generating GSB files can only be done for GSB elections".to_string(),
            ));
        }

        Ok(Self { data })
    }

    pub async fn generate_gsb_results_files(
        &self,
        keypair: &SigningKeyPair,
    ) -> Result<GsbGeneratedResultsFiles, APIError> {
        let data = &self.data;

        let xml = data.as_xml()?;
        let xml_string = xml.write_eml_root_str(true, true)?;
        let xml_bytes = xml_string.as_bytes();
        let csv_string = xml.as_osv4_3_csv(&data.election, true, false)?;

        let signature = keypair
            .sign(xml_bytes)
            .map_err(|e| APIError::DataIntegrityError(e.to_string()))?;

        let results_eml = data.generated_file(FileType::GsbResultsEml, xml_bytes.to_vec())?;
        let results_eml_signature =
            data.generated_file(FileType::GsbResultsEmlSignature, signature.to_der())?;
        let results_csv = data.generated_file(FileType::GsbCsvCounts, csv_string.into_bytes())?;

        let results_pdf_file_type = FileType::GsbResultsPdf;
        let results_pdf_model = self.get_results_pdf_model(xml_bytes, results_pdf_file_type)?;
        let results_pdf_content = generate_pdf(results_pdf_model).await?.buffer;
        let results_pdf = data.generated_file(results_pdf_file_type, results_pdf_content)?;

        Ok(GsbGeneratedResultsFiles {
            results_eml,
            results_eml_signature,
            results_pdf,
            results_csv,
        })
    }

    /// Generate the overview PDF (Model P 2a), which only exists for next sessions
    pub async fn generate_gsb_overview_pdf(&self) -> Result<Option<GeneratedFile>, APIError> {
        let data = &self.data;

        if !data.committee_session.is_next_session() {
            return Ok(None);
        }

        let pdf_model = self.get_p2a_pdf_file(
            FileType::GsbOverviewPdf.filename(&data.committee_session, &data.election)?,
        );
        let content: Vec<u8> = generate_pdf(pdf_model).await?.buffer;
        Ok(Some(
            data.generated_file(FileType::GsbOverviewPdf, content)?,
        ))
    }

    fn get_results_pdf_model(
        &self,
        xml_bytes: &[u8],
        results_pdf_file_type: FileType,
    ) -> Result<PdfFileModel, APIError> {
        let data = &self.data;
        let creation_date_time = data.created_at.format(DEFAULT_DATE_TIME_FORMAT).to_string();
        let xml_hash = EmlHash::from(xml_bytes).into();

        if data.committee_session.is_next_session() {
            let Some(previous_totals) = &data.previous_totals else {
                return Err(APIError::DataIntegrityError(
                    "Previous totals are required for generating results PDF for next committee sessions"
                        .to_string(),
                ));
            };

            let Some(previous_committee_session) = &data.previous_committee_session else {
                return Err(APIError::DataIntegrityError(
                    "Previous committee session is required for generating results PDF for next committee sessions"
                        .to_string(),
                ));
            };

            Ok(self.get_na14_2_pdf_file(
                previous_totals,
                previous_committee_session,
                xml_hash,
                creation_date_time,
                results_pdf_file_type.filename(&data.committee_session, &data.election)?,
            )?)
        } else {
            match self.data.election.counting_method {
                Some(VoteCountingMethod::CSO) => Ok(self.get_na31_2_pdf_file(
                    xml_hash,
                    creation_date_time,
                    results_pdf_file_type.filename(&data.committee_session, &data.election)?,
                )?),
                Some(VoteCountingMethod::DSO) => Ok(self.get_na31_1_pdf_file(
                    xml_hash,
                    creation_date_time,
                    results_pdf_file_type.filename(&data.committee_session, &data.election)?,
                )?),
                None => Err(APIError::DataIntegrityError(
                    "GSB election needs to have a vote counting method".to_string(),
                )),
            }
        }
    }

    fn get_na14_2_pdf_file(
        &self,
        previous_totals: &ElectionTotals,
        previous_committee_session: &CommitteeSession,
        hash: String,
        creation_date_time: String,
        results_pdf_filename: String,
    ) -> Result<PdfFileModel, APIError> {
        let data = &self.data;

        let pdf_file = ModelNa14_2Input {
            votes_tables: VotesTablesWithPreviousVotes::new(
                &data.election,
                &data.totals,
                previous_totals,
            )?,
            committee_session: data.committee_session.clone(),
            election: data.election.clone().into(),
            summary: (&data.totals).into(),
            previous_summary: previous_totals.into(),
            previous_committee_session: previous_committee_session.clone(),
            hash,
            creation_date_time,
        }
        .to_pdf_file_model(results_pdf_filename);
        Ok(pdf_file)
    }

    fn get_na31_1_pdf_file(
        &self,
        hash: String,
        creation_date_time: String,
        results_pdf_filename: String,
    ) -> Result<PdfFileModel, APIError> {
        let data = &self.data;

        let pdf_file = ModelNa31_1Input {
            votes_tables: VotesTables::new(&data.election, &data.totals)?,
            committee_session: data.committee_session.clone(),
            polling_stations: data.polling_stations.clone(),
            summary: (&data.totals).into(),
            polling_station_investigations: data.totals.dso_investigations()?.clone(),
            election: data.election.clone().into(),
            hash,
            creation_date_time,
        }
        .to_pdf_file_model(results_pdf_filename);
        Ok(pdf_file)
    }

    fn get_na31_2_pdf_file(
        &self,
        hash: String,
        creation_date_time: String,
        results_pdf_filename: String,
    ) -> Result<PdfFileModel, APIError> {
        let data = &self.data;

        let pdf_file = ModelNa31_2Input {
            votes_tables: VotesTables::new(&data.election, &data.totals)?,
            committee_session: data.committee_session.clone(),
            polling_stations: data.polling_stations.clone(),
            summary: (&data.totals).into(),
            polling_station_investigations: data.totals.cso_investigations()?.clone(),
            election: data.election.clone().into(),
            hash,
            creation_date_time,
        }
        .to_pdf_file_model(results_pdf_filename);
        Ok(pdf_file)
    }

    fn get_p2a_pdf_file(&self, overview_filename: String) -> PdfFileModel {
        let data = &self.data;

        ModelP2aInput {
            committee_session: data.committee_session.clone(),
            election: data.election.clone().into(),
            investigations: data
                .investigations
                .iter()
                .map(|inv| {
                    let ps = data
                        .polling_stations
                        .iter()
                        .find(|ps| ps.id == inv.polling_station_id)
                        .cloned()
                        .expect("Polling station for investigation should exist");
                    (ps, inv.clone())
                })
                .collect(),
        }
        .to_pdf_file_model(overview_filename)
    }
}

#[cfg(test)]
mod tests {
    use std::assert_matches;

    use chrono::NaiveDateTime;
    use eml_signature::{Certificate, Signature};
    use sqlx::SqlitePool;
    use test_log::test;

    use super::*;
    use crate::{
        domain::{
            election::ElectionId,
            file::FileId,
            investigation::{InvestigationConcludedWithoutNewResults, InvestigationStatus},
            polling_station::PollingStationId,
        },
        error::assert_delegated,
        infra::audit_log::list_event_names,
        repository::{
            committee_session_repo::change_status, investigation_repo, polling_station_repo,
            signing_keypair_repo,
        },
    };

    #[test(sqlx::test(fixtures(
        path = "../../../fixtures",
        scripts("election_5_with_results", "signing_keypair")
    )))]
    async fn test_error_get_files_gsb_election_not_completed(pool: SqlitePool) {
        let mut conn = pool.acquire().await.unwrap();
        let audit_service = AuditService::new(None, None);

        let error = get_files_gsb_election(
            &mut conn,
            audit_service.clone(),
            CommitteeSessionId::from(6),
        )
        .await
        .expect_err("Should have failed");
        assert_delegated(error, &CommitteeSessionError::InvalidCommitteeSessionStatus);

        // Change committee session status to completed
        change_status(
            &mut conn,
            CommitteeSessionId::from(6),
            CommitteeSessionStatus::Completed,
        )
        .await
        .unwrap();

        let error = get_files_gsb_election(
            &mut conn,
            audit_service.clone(),
            CommitteeSessionId::from(6),
        )
        .await
        .expect_err("Should have failed");
        assert_delegated(error, &CommitteeSessionError::InvalidCommitteeSessionStatus);

        // Change committee session details
        committee_session_repo::update(
            &mut conn,
            CommitteeSessionId::from(6),
            "Juinen".to_string(),
            NaiveDateTime::parse_from_str("2026-03-19T09:15", "%Y-%m-%dT%H:%M").unwrap(),
        )
        .await
        .unwrap();

        let result = get_files_gsb_election(
            &mut conn,
            audit_service.clone(),
            CommitteeSessionId::from(6),
        )
        .await;
        assert_matches!(result, Ok(_));
    }

    #[test(sqlx::test(fixtures(path = "../../../fixtures", scripts("election_5_with_results"))))]
    async fn test_get_files_gsb_cso_election_first_session(pool: SqlitePool) {
        let mut conn = pool.acquire().await.unwrap();
        let audit_service = AuditService::new(None, None);

        // Files should be generated exactly once
        for _ in 1..=2 {
            let files = get_files_gsb_election(
                &mut conn,
                audit_service.clone(),
                CommitteeSessionId::from(5),
            )
            .await
            .expect("should return files");
            let eml = files.results_eml.expect("should have generated eml");
            let signature = files
                .results_eml_signature
                .expect("should have generated signature");
            let csv = files.results_csv.expect("should have generated csv");
            let pdf = files.results_pdf.expect("should have generated pdf");

            assert_eq!(eml.name, "Telling_GR2026_Juinen_gemeente_Juinen.eml.xml");
            assert_eq!(eml.id, FileId::from(1));
            assert_eq!(
                signature.name,
                "Telling_GR2026_Juinen_gemeente_Juinen.eml.xml.signature"
            );
            assert_eq!(signature.id, FileId::from(2));
            assert_eq!(csv.name, "abacus_telling_GR2026_Juinen_gemeente_Juinen.csv");
            assert_eq!(csv.id, FileId::from(3));
            assert_eq!(pdf.name, "Model_Na31-2.pdf");
            assert_eq!(pdf.id, FileId::from(4));
            assert!(files.overview_pdf.is_none());

            // The signature verifies against the stored certificate of the election
            let (certificate, _) =
                signing_keypair_repo::get_keypair(&mut conn, ElectionId::from(5))
                    .await
                    .unwrap()
                    .expect("keypair should have been generated");
            let certificate = Certificate::from_pem(certificate.as_bytes()).unwrap();
            let der_signature = Signature::from_der(&signature.data).unwrap();
            certificate
                .public_key()
                .verify(&eml.data, &der_signature)
                .expect("signature should verify");

            assert_eq!(
                list_event_names(&mut conn).await.unwrap(),
                [
                    "SigningKeypairCreated",
                    "FileCreated",
                    "FileCreated",
                    "FileCreated",
                    "FileCreated"
                ]
            );
        }
    }

    #[test(sqlx::test(fixtures(
        path = "../../../fixtures",
        scripts("election_12_dso_with_results", "signing_keypair")
    )))]
    async fn test_get_files_gsb_dso_election_first_session(pool: SqlitePool) {
        let mut conn = pool.acquire().await.unwrap();
        let audit_service = AuditService::new(None, None);

        // Files should be generated exactly once
        for _ in 1..=2 {
            let files = get_files_gsb_election(
                &mut conn,
                audit_service.clone(),
                CommitteeSessionId::from(12),
            )
            .await
            .expect("should return files");
            let eml = files.results_eml.expect("should have generated eml");
            let signature = files
                .results_eml_signature
                .expect("should have generated signature");
            let csv = files.results_csv.expect("should have generated csv");
            let pdf = files.results_pdf.expect("should have generated pdf");

            assert_eq!(
                eml.name,
                "Telling_AB2026_RivierenPolder_gemeente_Juinen.eml.xml"
            );
            assert_eq!(eml.id, FileId::from(1));
            assert_eq!(
                signature.name,
                "Telling_AB2026_RivierenPolder_gemeente_Juinen.eml.xml.signature"
            );
            assert_eq!(signature.id, FileId::from(2));
            assert_eq!(
                csv.name,
                "abacus_telling_AB2026_RivierenPolder_gemeente_Juinen.csv"
            );
            assert_eq!(csv.id, FileId::from(3));
            assert_eq!(pdf.name, "Model_Na31-1.pdf");
            assert_eq!(pdf.id, FileId::from(4));
            assert!(files.overview_pdf.is_none());

            assert_eq!(
                list_event_names(&mut conn).await.unwrap(),
                ["FileCreated", "FileCreated", "FileCreated", "FileCreated"]
            );
        }
    }
    #[test(sqlx::test(fixtures(
        path = "../../../fixtures",
        scripts("election_7_four_sessions", "signing_keypair")
    )))]
    async fn test_get_files_gsb_election_next_session(pool: SqlitePool) {
        let mut conn = pool.acquire().await.unwrap();
        let audit_service = AuditService::new(None, None);

        // Files should be generated exactly once
        for _ in 1..=2 {
            let files = get_files_gsb_election(
                &mut conn,
                audit_service.clone(),
                CommitteeSessionId::from(703),
            )
            .await
            .expect("should return files");

            let eml = files.results_eml.expect("should have generated eml");
            let signature = files
                .results_eml_signature
                .expect("should have generated signature");
            let csv = files.results_csv.expect("should have generated csv");
            let pdf = files.results_pdf.expect("should have generated pdf");
            let overview = files.overview_pdf.expect("should have generated overview");

            assert_eq!(
                eml.name,
                "Telling_GR2026_GroteStad_gemeente_Grote_Stad.eml.xml"
            );
            assert_eq!(eml.id, FileId::from(1));
            assert_eq!(
                signature.name,
                "Telling_GR2026_GroteStad_gemeente_Grote_Stad.eml.xml.signature"
            );
            assert_eq!(signature.id, FileId::from(2));
            assert_eq!(
                csv.name,
                "abacus_telling_GR2026_GroteStad_gemeente_Grote_Stad.csv"
            );
            assert_eq!(csv.id, FileId::from(3));
            assert_eq!(pdf.name, "Model_Na14-2.pdf");
            assert_eq!(pdf.id, FileId::from(4));
            assert_eq!(overview.name, "Leeg_Model_P2a.pdf");
            assert_eq!(overview.id, FileId::from(5));

            assert_eq!(
                list_event_names(&mut conn).await.unwrap(),
                [
                    "FileCreated",
                    "FileCreated",
                    "FileCreated",
                    "FileCreated",
                    "FileCreated"
                ]
            );
        }
    }
    #[test(sqlx::test(fixtures(
        path = "../../../fixtures",
        scripts("election_7_four_sessions", "signing_keypair")
    )))]
    async fn test_get_files_gsb_election_next_session_without_corrections(pool: SqlitePool) {
        let audit_service = AuditService::new(None, None);
        let mut conn = pool.acquire().await.unwrap();

        // Update investigations, set no corrections (ConcludedWithoutNewResults)
        let status = InvestigationStatus::ConcludedWithoutNewResults(
            InvestigationConcludedWithoutNewResults {
                reason: "reason".into(),
                findings: "findings".into(),
            },
        );
        polling_station_repo::unlink_data_entry(&mut conn, PollingStationId::from(721))
            .await
            .unwrap();
        investigation_repo::save(&mut conn, PollingStationId::from(721), &status)
            .await
            .unwrap();
        polling_station_repo::unlink_data_entry(&mut conn, PollingStationId::from(732))
            .await
            .unwrap();
        investigation_repo::save(&mut conn, PollingStationId::from(732), &status)
            .await
            .unwrap();

        // File should be generated exactly once
        for _ in 1..=2 {
            let files = get_files_gsb_election(
                &mut conn,
                audit_service.clone(),
                CommitteeSessionId::from(703),
            )
            .await
            .expect("should return files");

            // No EML and no model PDF should be generated at all
            assert_eq!(files.results_eml, None);
            assert_eq!(files.results_pdf, None);
            let overview = files.overview_pdf.expect("should have generated overview");

            assert_eq!(overview.name, "Leeg_Model_P2a.pdf");
            assert_eq!(overview.id, FileId::from(1));

            assert_eq!(list_event_names(&mut conn).await.unwrap(), ["FileCreated"]);
        }
    }
}
