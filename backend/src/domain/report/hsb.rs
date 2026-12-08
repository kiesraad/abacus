use chrono::{DateTime, Utc};

use crate::domain::file::{File, GeneratedFile};

pub struct HsbGeneratedResultsFiles {
    pub results_eml: GeneratedFile,
    pub results_eml_signature: GeneratedFile,
    // pub results_pdf: GeneratedFile,
    pub results_csv: GeneratedFile,
}

#[derive(Debug)]
pub struct HsbFiles {
    pub results_eml: Option<File>,
    pub results_eml_signature: Option<File>,
    pub results_pdf: Option<File>,
    pub results_csv: Option<File>,
}

impl HsbFiles {
    pub fn created_at(&self) -> DateTime<Utc> {
        self.results_eml
            .as_ref()
            .or(self.results_eml_signature.as_ref())
            .or(self.results_pdf.as_ref())
            .or(self.results_csv.as_ref())
            .map(|f| f.created_at)
            .expect("At least one file should be present")
    }

    pub fn needs_generation(&self) -> bool {
        self.results_eml.is_none()
            || self.results_eml_signature.is_none()
            || self.results_pdf.is_none()
            || self.results_csv.is_none()
    }
}
