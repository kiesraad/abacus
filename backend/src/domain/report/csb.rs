use chrono::{DateTime, Utc};

use crate::domain::file::{File, GeneratedFile};

pub struct CsbGeneratedFiles {
    pub results_eml: GeneratedFile,
    pub total_counts_eml: GeneratedFile,
    pub results_pdf: GeneratedFile,
    pub attachment_pdf: GeneratedFile,
    pub csv_counts: GeneratedFile,
}

#[derive(Debug)]
pub struct CsbFiles {
    pub results_eml: Option<File>,
    pub total_counts_eml: Option<File>,
    pub results_pdf: Option<File>,
    pub attachment_pdf: Option<File>,
    pub csv_counts: Option<File>,
}

impl CsbFiles {
    pub fn created_at(&self) -> DateTime<Utc> {
        self.results_eml
            .as_ref()
            .or(self.results_pdf.as_ref())
            .or(self.attachment_pdf.as_ref())
            .or(self.total_counts_eml.as_ref())
            .or(self.csv_counts.as_ref())
            .map(|f| f.created_at)
            .expect("At least one file should be present")
    }

    pub fn needs_generation(&self) -> bool {
        self.results_eml.is_none()
            || self.total_counts_eml.is_none()
            || self.results_pdf.is_none()
            || self.attachment_pdf.is_none()
            || self.csv_counts.is_none()
    }
}
