use chrono::{DateTime, Local};
use sqlx::SqliteConnection;

use crate::{
    APIError,
    domain::{
        committee_session::{CommitteeSessionError, CommitteeSessionId},
        committee_session_status::CommitteeSessionStatus,
        election::CommitteeCategory,
        report::{
            hsb::{HsbFiles, HsbGeneratedResultsFiles},
            input::ResultsInputData,
        },
    },
    infra::audit_log::AuditService,
    repository::{
        committee_session_repo, data_entry_repo::are_results_complete_for_committee_session,
        file_repo,
    },
    service::report::file_saver::FileSaver,
};

async fn generate_and_save_files_hsb_election(
    conn: &mut SqliteConnection,
    audit_service: &AuditService,
    committee_session_id: CommitteeSessionId,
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

    let generated_files = hsb_input.generate_hsb_results_files().await?;

    files.results_eml = Some(saver.save(generated_files.results_eml).await?);
    files.results_eml_signature = Some(saver.save(generated_files.results_eml_signature).await?);
    files.results_csv = Some(saver.save(generated_files.results_csv).await?);
    files.results_pdf = Some(saver.save(generated_files.results_pdf).await?);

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

#[expect(dead_code, reason = "Will be exposed through API")]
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
        files = generate_and_save_files_hsb_election(conn, &audit_service, committee_session.id)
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

    pub async fn generate_hsb_results_files(&self) -> Result<HsbGeneratedResultsFiles, APIError> {
        todo!()
    }
}
