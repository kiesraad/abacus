use chrono::{DateTime, Utc};

use crate::domain::{
    committee_session::CommitteeSession,
    file::{File, GeneratedFile},
};

/// Generated GSB results files for a specific committee session
pub struct GsbGeneratedResultsFiles {
    pub results_eml: GeneratedFile,
    pub results_eml_signature: GeneratedFile,
    pub results_pdf: GeneratedFile,
    pub results_csv: GeneratedFile,
}

#[derive(Debug)]
pub struct GsbFiles {
    pub results_eml: Option<File>,
    pub results_eml_signature: Option<File>,
    pub results_pdf: Option<File>,
    pub overview_pdf: Option<File>,
    pub results_csv: Option<File>,
}

impl GsbFiles {
    pub fn created_at(&self) -> DateTime<Utc> {
        self.results_eml
            .as_ref()
            .or(self.results_eml_signature.as_ref())
            .or(self.results_pdf.as_ref())
            .or(self.overview_pdf.as_ref())
            .or(self.results_csv.as_ref())
            .map(|f| f.created_at)
            .expect("At least one file should be present")
    }

    /// Results files (signed EML, CSV and results PDF) are only stored for the first committee session, or a next session with corrections.
    pub fn stores_results(committee_session: &CommitteeSession, corrections: bool) -> bool {
        !committee_session.is_next_session() || corrections
    }

    pub fn needs_generation(
        &self,
        committee_session: &CommitteeSession,
        corrections: bool,
    ) -> bool {
        let results_missing = self.results_eml.is_none()
            || self.results_eml_signature.is_none()
            || self.results_pdf.is_none()
            || self.results_csv.is_none();
        let overview_missing = committee_session.is_next_session() && self.overview_pdf.is_none();

        (Self::stores_results(committee_session, corrections) && results_missing)
            || overview_missing
    }
}
