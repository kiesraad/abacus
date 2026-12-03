use apportionment::{ApportionmentDetails, ApportionmentOutput};
use chrono::{DateTime, Local};
use eml_nl::io::EMLWrite;
use pdf_gen::generate_pdf;
use sqlx::{SqliteConnection, SqlitePool};

use crate::{
    APIError, SqlitePoolExt,
    api::{
        apportionment::{
            ApportionmentApiError, ApportionmentInputData, map_candidate_nomination,
            map_seat_assignment,
        },
        report::ReportApiError,
    },
    domain::{
        committee_session::{CommitteeSessionError, CommitteeSessionId},
        committee_session_status::CommitteeSessionStatus,
        election::CommitteeCategory,
        file::FileType,
        models::{
            ModelP22_2Bijlage1Input, ModelP22_2Input, PdfFileModel, ToPdfFileModel,
            apportionment_footnotes::ApportionmentFootnotes, election_totals::ElectionTotalsCSB,
            enriched_candidate_nomination::EnrichedCandidateNomination,
            enriched_seat_assignment::EnrichedSeatAssignment, votes_table::VotesTables,
        },
        report::{
            DEFAULT_DATE_TIME_FORMAT,
            csb::{CsbFiles, CsbGeneratedFiles},
            input::ResultsInputData,
        },
        results::political_group_candidate_votes::PoliticalGroupCandidateVotes,
    },
    eml::EmlHash,
    infra::audit_log::AuditService,
    repository::{
        committee_session_repo, data_entry_repo::are_results_complete_for_committee_session,
        file_repo,
    },
    service::{get_apportionment_state, report::file_saver::FileSaver},
};

async fn generate_and_save_files_csb_election(
    conn: &mut SqliteConnection,
    audit_service: &AuditService,
    committee_session_id: CommitteeSessionId,
) -> Result<CsbFiles, APIError> {
    let csb_input = ResultsInputCSB::new(conn, committee_session_id, Local::now()).await?;
    let input_data = &csb_input.data;

    let (_, state) = get_apportionment_state(conn, input_data.election.id).await?;

    let mut saver = FileSaver {
        conn,
        audit_service,
        input: input_data,
    };

    let apportionment_input = ApportionmentInputData::new(
        input_data.election.number_of_seats,
        &input_data.totals.political_group_votes,
        state.get_deceased_candidates(),
        state.get_lists_drawn(),
        state.get_candidates_drawn(),
    );
    let ApportionmentOutput::Completed(apportionment_result) =
        apportionment::process(&apportionment_input)?
    else {
        return Err(ApportionmentApiError::ApportionmentNotCompleted.into());
    };

    let generated_files = csb_input.generate_csb_files(&apportionment_result).await?;

    let results_eml = saver.save(generated_files.results_eml).await?;
    let total_counts_eml = saver.save(generated_files.total_counts_eml).await?;
    let results_pdf = saver.save(generated_files.results_pdf).await?;
    let attachment_pdf = saver.save(generated_files.attachment_pdf).await?;
    let csv_counts = saver.save(generated_files.csv_counts).await?;

    Ok(CsbFiles {
        results_eml: Some(results_eml),
        results_pdf: Some(results_pdf),
        attachment_pdf: Some(attachment_pdf),
        total_counts_eml: Some(total_counts_eml),
        csv_counts: Some(csv_counts),
    })
}

async fn get_existing_csb_files(
    conn: &mut SqliteConnection,
    committee_session_id: CommitteeSessionId,
) -> Result<CsbFiles, APIError> {
    use crate::domain::file::FileType::*;
    Ok(CsbFiles {
        results_eml: file_repo::get_for_session(conn, committee_session_id, CsbResultsEml).await?,
        results_pdf: file_repo::get_for_session(conn, committee_session_id, CsbResultsPdf).await?,
        attachment_pdf: file_repo::get_for_session(conn, committee_session_id, CsbAttachmentPdf)
            .await?,
        total_counts_eml: file_repo::get_for_session(conn, committee_session_id, CsbTotalCountsEml)
            .await?,
        csv_counts: file_repo::get_for_session(conn, committee_session_id, CsbCsvCounts).await?,
    })
}

pub async fn get_files_csb_election(
    pool: &SqlitePool,
    audit_service: AuditService,
    committee_session_id: CommitteeSessionId,
) -> Result<CsbFiles, APIError> {
    let mut conn = pool.acquire().await?;
    let committee_session = committee_session_repo::get(&mut conn, committee_session_id).await?;

    // Only generate files if the committee session is completed and has all the data needed
    if committee_session.status != CommitteeSessionStatus::Completed
        || committee_session.start_date_time.is_none()
        || !are_results_complete_for_committee_session(&mut conn, committee_session.id).await?
    {
        return Err(CommitteeSessionError::InvalidCommitteeSessionStatus.into());
    }

    let (_, state) = get_apportionment_state(&mut conn, committee_session.election_id).await?;
    if !state.is_finalised() {
        return Err(ReportApiError::ApportionmentStateNotFinalised.into());
    }

    // Check if files exist, if so, get files from database
    let mut files = get_existing_csb_files(&mut conn, committee_session.id).await?;
    drop(conn);

    // If one of the files doesn't exist, generate all and save them to the database
    if files.needs_generation() {
        let mut tx = pool.begin_immediate().await?;
        files = generate_and_save_files_csb_election(&mut tx, &audit_service, committee_session.id)
            .await?;
        tx.commit().await?;
    }

    Ok(files)
}

#[derive(Debug)]
pub struct ResultsInputCSB {
    pub data: ResultsInputData,
}

impl ResultsInputCSB {
    pub async fn new(
        conn: &mut SqliteConnection,
        committee_session_id: CommitteeSessionId,
        created_at: DateTime<Local>,
    ) -> Result<Self, APIError> {
        let data = ResultsInputData::new(conn, committee_session_id, created_at).await?;
        if data.election.committee_category != CommitteeCategory::CSB {
            return Err(APIError::DataIntegrityError(
                "Generating CSB files can only be done for CSB elections".to_string(),
            ));
        }

        Ok(Self { data })
    }

    pub async fn generate_csb_files(
        &self,
        apportionment_result: &ApportionmentDetails<'_, PoliticalGroupCandidateVotes>,
    ) -> Result<CsbGeneratedFiles, APIError> {
        let data = &self.data;
        let creation_date_time = data.created_at.format(DEFAULT_DATE_TIME_FORMAT).to_string();

        let xml_results_data = data.election.as_result_eml(
            None,
            data.created_at,
            &apportionment_result.candidate_nomination,
        )?;
        let xml_results_string = xml_results_data.write_eml_root_str(true, true)?;
        let xml_results_bytes = xml_results_string.as_bytes();
        let xml_results_hash: String = EmlHash::from(xml_results_bytes).into();

        let results_eml =
            data.generated_file(FileType::CsbResultsEml, xml_results_bytes.to_vec())?;

        let xml_counts = data.as_xml()?;
        let xml_counts_string = xml_counts.write_eml_root_str(true, true)?;
        let xml_counts_bytes = xml_counts_string.as_bytes();

        let csv_counts_string = xml_counts.as_osv4_3_csv(&data.election, true, false)?;
        let csv_counts = data.generated_file(
            FileType::CsbCsvCounts,
            csv_counts_string.as_bytes().to_vec(),
        )?;

        let total_counts_eml =
            data.generated_file(FileType::CsbTotalCountsEml, xml_counts_bytes.to_vec())?;

        let results_pdf_model = self.get_p22_2_pdf_file(
            apportionment_result,
            xml_results_hash.clone(),
            creation_date_time.clone(),
            FileType::CsbResultsPdf.filename(&data.committee_session, &data.election)?,
        )?;
        let results_pdf_content = generate_pdf(results_pdf_model).await?.buffer;
        let results_pdf = data.generated_file(FileType::CsbResultsPdf, results_pdf_content)?;

        let attachment_pdf_model = self.get_p22_2_attachment_1_pdf_file(
            xml_results_hash,
            creation_date_time,
            FileType::CsbAttachmentPdf.filename(&data.committee_session, &data.election)?,
        )?;
        let attachment_pdf_content = generate_pdf(attachment_pdf_model).await?.buffer;
        let attachment_pdf =
            data.generated_file(FileType::CsbAttachmentPdf, attachment_pdf_content)?;

        Ok(CsbGeneratedFiles {
            results_eml,
            total_counts_eml,
            results_pdf,
            attachment_pdf,
            csv_counts,
        })
    }

    fn get_p22_2_pdf_file(
        &self,
        apportionment_result: &ApportionmentDetails<'_, PoliticalGroupCandidateVotes>,
        hash: String,
        creation_date_time: String,
        filename: String,
    ) -> Result<PdfFileModel, APIError> {
        let data = &self.data;

        let totals_csb = ElectionTotalsCSB::new(&data.totals, &data.election.political_groups)?;
        let seat_assignment = map_seat_assignment(&apportionment_result.seat_assignment);
        let enriched_seat_assignment = EnrichedSeatAssignment::new(
            data.election.number_of_seats,
            &totals_csb,
            &seat_assignment,
        )?;
        let candidate_nomination = map_candidate_nomination(
            &apportionment_result.candidate_nomination,
            &data.election.political_groups.clone(),
        );
        let enriched_candidate_nomination =
            EnrichedCandidateNomination::new(&data.election, &candidate_nomination)?;
        let footnotes =
            ApportionmentFootnotes::new(&data.election.political_groups, &seat_assignment.steps)?;
        let pdf_file: PdfFileModel = ModelP22_2Input {
            committee_session: data.committee_session.clone(),
            election: data.election.clone().into(),
            summary: totals_csb,
            footnotes,
            seat_assignment: enriched_seat_assignment,
            candidate_nomination: enriched_candidate_nomination,
            hash,
            creation_date_time,
        }
        .to_pdf_file_model(filename);
        Ok(pdf_file)
    }

    fn get_p22_2_attachment_1_pdf_file(
        &self,
        hash: String,
        creation_date_time: String,
        filename: String,
    ) -> Result<PdfFileModel, APIError> {
        let data = &self.data;

        let votes_tables = VotesTables::new(&data.election, &data.totals)?;
        let pdf_file = ModelP22_2Bijlage1Input {
            election: data.election.clone().into(),
            votes_tables,
            hash,
            creation_date_time,
        }
        .to_pdf_file_model(filename);
        Ok(pdf_file)
    }
}

#[cfg(test)]
mod tests {

    use chrono::NaiveDateTime;
    use test_log::test;

    use super::*;
    use crate::{
        domain::{election::ElectionId, file::FileId},
        error::assert_delegated,
        infra::audit_log::list_event_names,
        repository::committee_session_repo::change_status,
        service::update_apportionment_state,
    };

    #[test(sqlx::test(fixtures(
        path = "../../../fixtures",
        scripts("election_8_csb_with_results")
    )))]
    async fn test_error_get_files_csb_election_not_in_valid_state(pool: SqlitePool) {
        let mut conn = pool.acquire().await.unwrap();
        let audit_service = AuditService::new(None, None);

        let error =
            get_files_csb_election(&pool, audit_service.clone(), CommitteeSessionId::from(801))
                .await
                .expect_err("committee session should not be completed");
        assert_delegated(error, &CommitteeSessionError::InvalidCommitteeSessionStatus);

        // Change committee session status to completed
        change_status(
            &mut conn,
            CommitteeSessionId::from(801),
            CommitteeSessionStatus::Completed,
        )
        .await
        .unwrap();

        let error =
            get_files_csb_election(&pool, audit_service.clone(), CommitteeSessionId::from(801))
                .await
                .expect_err("committee session details should be missing");
        assert_delegated(error, &CommitteeSessionError::InvalidCommitteeSessionStatus);

        // Change committee session details
        committee_session_repo::update(
            &mut conn,
            CommitteeSessionId::from(801),
            "Juinen".to_string(),
            NaiveDateTime::parse_from_str("2026-03-19T09:15", "%Y-%m-%dT%H:%M").unwrap(),
        )
        .await
        .unwrap();

        let error =
            get_files_csb_election(&pool, audit_service.clone(), CommitteeSessionId::from(801))
                .await
                .expect_err("apportionment state should not be finalised");
        assert_delegated(error, &ReportApiError::ApportionmentStateNotFinalised);

        // Finalise apportionment state
        update_apportionment_state(&mut conn, &audit_service, ElectionId::from(8), |state| {
            state.finalise()
        })
        .await
        .unwrap();

        let result =
            get_files_csb_election(&pool, audit_service.clone(), CommitteeSessionId::from(801))
                .await;
        assert!(result.is_ok());
    }

    #[test(sqlx::test(fixtures(
        path = "../../../fixtures",
        scripts("election_8_csb_with_results")
    )))]
    async fn test_get_files_csb_election(pool: SqlitePool) {
        let mut conn = pool.acquire().await.unwrap();
        let audit_service = AuditService::new(None, None);

        // Change committee session status to completed
        change_status(
            &mut conn,
            CommitteeSessionId::from(801),
            CommitteeSessionStatus::Completed,
        )
        .await
        .unwrap();

        // Change committee session details
        committee_session_repo::update(
            &mut conn,
            CommitteeSessionId::from(801),
            "Juinen".to_string(),
            NaiveDateTime::parse_from_str("2026-03-19T09:15", "%Y-%m-%dT%H:%M").unwrap(),
        )
        .await
        .unwrap();

        // Finalise apportionment state
        update_apportionment_state(&mut conn, &audit_service, ElectionId::from(8), |state| {
            state.finalise()
        })
        .await
        .unwrap();

        // Files should be generated exactly once
        for _ in 1..=2 {
            let files =
                get_files_csb_election(&pool, audit_service.clone(), CommitteeSessionId::from(801))
                    .await
                    .expect("should return files");
            let eml_results = files
                .results_eml
                .expect("should have generated results eml");
            let eml_total_counts = files
                .total_counts_eml
                .expect("should have generated total counts eml");
            let pdf = files.results_pdf.expect("should have generated pdf");
            let attachment_pdf = files
                .attachment_pdf
                .expect("should have generated attachment pdf");
            let csv_counts = files.csv_counts.expect("should have generated csv counts");

            assert_eq!(eml_results.name, "Resultaat_GR2026_Juinen.eml.xml");
            assert_eq!(eml_results.id, FileId::from(1));

            assert_eq!(
                eml_total_counts.name,
                "Totaaltelling_GR2026_Juinen_gemeente_Juinen.eml.xml"
            );
            assert_eq!(eml_total_counts.id, FileId::from(2));

            assert_eq!(pdf.name, "Model_P22-2.pdf");
            assert_eq!(pdf.id, FileId::from(3));

            assert_eq!(attachment_pdf.name, "Model_P22-2_bijlage.pdf");
            assert_eq!(attachment_pdf.id, FileId::from(4));

            assert_eq!(csv_counts.name, "abacus_telling_gr2026_juinen.csv");
            assert_eq!(csv_counts.id, FileId::from(5));

            assert_eq!(
                list_event_names(&mut conn).await.unwrap(),
                [
                    "ApportionmentStateUpdated",
                    "FileCreated",
                    "FileCreated",
                    "FileCreated",
                    "FileCreated",
                    "FileCreated"
                ]
            );
        }
    }
}
