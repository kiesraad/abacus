use chrono::{DateTime, Local};
use eml_nl::{EMLError, documents::election_count::ElectionCount};
use sqlx::SqliteConnection;

use crate::{
    APIError,
    domain::{
        committee_session::CommitteeSessionId,
        election::InvalidElectionError,
        file::{FileType, GeneratedFile},
        report::input::ResultsInputData,
        results::VerifyModels,
        tabulation::ElectionTotals,
    },
    eml::CountResultsData,
    repository::{
        committee_session_repo, committee_session_repo::get_previous_session,
        data_entry_repo::list_results_for_committee_session, election_repo,
    },
    service::list_polling_stations_for_session,
};

impl ResultsInputData {
    pub async fn new(
        conn: &mut SqliteConnection,
        committee_session_id: CommitteeSessionId,
        created_at: DateTime<Local>,
    ) -> Result<Self, APIError> {
        let committee_session = committee_session_repo::get(conn, committee_session_id).await?;
        let election = election_repo::get(conn, committee_session.election_id).await?;
        let session_pss = list_polling_stations_for_session(conn, &committee_session).await?;
        let investigations = session_pss.investigations();
        let polling_stations = session_pss.into_polling_stations();
        let results = list_results_for_committee_session(conn, committee_session.id).await?;
        results.verify_models(&election, &committee_session)?;

        // get the previous committee session if this is not the first session
        let previous_committee_session = if committee_session.is_next_session() {
            get_previous_session(conn, committee_session.id).await?
        } else {
            None
        };

        // get the previous results totals from the previous committee session if it exists
        let (previous_totals, previous_results) =
            if let Some(previous_committee_session) = &previous_committee_session {
                let previous_results =
                    list_results_for_committee_session(conn, previous_committee_session.id).await?;
                previous_results.verify_models(&election, previous_committee_session)?;
                let previous_totals = ElectionTotals::tabulate(&election, &previous_results)?;
                (Some(previous_totals), previous_results)
            } else {
                (None, vec![])
            };

        let previous_results = previous_results
            .into_iter()
            .map(|(source, results)| (source.number(), (source, results)))
            .collect();

        let totals = ElectionTotals::tabulate(&election, &results)?;

        Ok(ResultsInputData {
            committee_session,
            previous_totals,
            totals,
            created_at,
            election,
            polling_stations,
            investigations,
            results,
            previous_results,
            previous_committee_session,
        })
    }

    pub fn as_xml(&self) -> Result<ElectionCount, EMLError> {
        self.election.as_count_eml(
            None,
            &self.committee_session,
            &CountResultsData::from_results_input_data(self),
            self.created_at,
        )
    }

    pub fn generated_file(
        &self,
        file_type: FileType,
        content: Vec<u8>,
    ) -> Result<GeneratedFile, InvalidElectionError> {
        Ok(GeneratedFile {
            file_type,
            filename: file_type.filename(&self.committee_session, &self.election)?,
            content,
        })
    }
}
