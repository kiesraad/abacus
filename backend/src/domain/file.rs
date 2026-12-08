use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, Type};
use utoipa::ToSchema;

use crate::domain::{
    committee_session::{CommitteeSession, CommitteeSessionId},
    election::{
        ElectionCategory, ElectionWithPoliticalGroups, InvalidElectionError, VoteCountingMethod,
    },
    filename::slugify,
    identifier::id,
};

id!(FileId);

/// File type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema, Type)]
#[serde(rename_all = "snake_case")]
#[sqlx(rename_all = "snake_case")]
pub enum FileType {
    /// GSB results EML (510b)
    GsbResultsEml,
    /// Signature of the GSB results EML
    GsbResultsEmlSignature,
    /// GSB results PDF (Model Na 31-1 (DSO) or Na 31-2 (CSO) for first session, Model Na 14-2 for next session)
    GsbResultsPdf,
    /// GSB overview PDF for next session (Model P 2a)
    GsbOverviewPdf,
    /// GSB CSV counts file
    GsbCsvCounts,
    /// HSB results EML (510c)
    HsbResultsEml,
    /// Signature of the HSB results EML
    HsbResultsEmlSignature,
    /// HSB results PDF (Model O 7)
    HsbResultsPdf,
    /// HSB CSV counts file
    HsbCsvCounts,
    /// CSB results EML (520)
    CsbResultsEml,
    /// CSB total counts EML (510d)
    CsbTotalCountsEml,
    /// CSB results PDF (Model P 22-2)
    CsbResultsPdf,
    /// CSB attachment PDF (Model P 22-2 Bijlage 1)
    CsbAttachmentPdf,
    /// CSB CSV counts file
    CsbCsvCounts,
}

impl FileType {
    pub fn mime_type(&self) -> &'static str {
        use FileType::*;

        match self {
            CsbCsvCounts | HsbCsvCounts | GsbCsvCounts => "text/csv",
            GsbResultsEml | HsbResultsEml | CsbResultsEml | CsbTotalCountsEml => "text/xml",
            GsbResultsEmlSignature | HsbResultsEmlSignature => "application/pkcs7-signature",
            GsbResultsPdf | GsbOverviewPdf | HsbResultsPdf | CsbResultsPdf | CsbAttachmentPdf => {
                "application/pdf"
            }
        }
    }

    #[expect(clippy::too_many_lines, reason = "Match on enum takes many lines")]
    pub fn filename(
        &self,
        committee_session: &CommitteeSession,
        election: &ElectionWithPoliticalGroups,
    ) -> Result<String, InvalidElectionError> {
        use FileType::*;

        let filename = match self {
            GsbResultsEml => {
                format!(
                    "Telling_{}_{}_{}.eml.xml",
                    election.election_id,
                    election.region_category(),
                    slugify(&election.authority_region)
                )
            }
            GsbResultsEmlSignature => {
                format!(
                    "{}.signature",
                    GsbResultsEml.filename(committee_session, election)?
                )
            }
            GsbResultsPdf => {
                if committee_session.is_next_session() {
                    "Model_Na14-2.pdf".to_string()
                } else {
                    match election.counting_method {
                        Some(VoteCountingMethod::CSO) => "Model_Na31-2.pdf".to_string(),
                        Some(VoteCountingMethod::DSO) => "Model_Na31-1.pdf".to_string(),
                        None => {
                            return Err(InvalidElectionError(
                                "GSB election needs to have a vote counting method".to_string(),
                            ));
                        }
                    }
                }
            }
            GsbOverviewPdf => "Leeg_Model_P2a.pdf".to_string(),
            GsbCsvCounts => {
                format!(
                    "abacus_telling_{}_{}_{}.csv",
                    election.election_id,
                    election.region_category(),
                    slugify(&election.authority_region)
                )
            }
            HsbResultsEml => format!(
                "Telling_{}_{}_{}.eml.xml",
                election.election_id,
                election.region_category(),
                slugify(&election.authority_region)
            ),
            HsbResultsEmlSignature => format!(
                "{}.signature",
                HsbResultsEml.filename(committee_session, election)?
            ),
            HsbResultsPdf => "Model_O7.pdf".to_string(),
            HsbCsvCounts => format!(
                "abacus_telling_{}_{}_{}.csv",
                election.election_id,
                election.region_category(),
                slugify(&election.authority_region)
            ),
            CsbResultsEml => format!("Resultaat_{}.eml.xml", election.election_id),
            CsbTotalCountsEml => match election.category {
                ElectionCategory::HouseOfRepresentatives => {
                    format!("Totaaltelling_{}.eml.xml", election.election_id,)
                }
                ElectionCategory::Municipal
                | ElectionCategory::WaterAuthority
                | ElectionCategory::Provincial => format!(
                    "Totaaltelling_{}_{}_{}.eml.xml",
                    election.election_id,
                    election.region_category(),
                    slugify(&election.authority_region)
                ),
            },
            CsbResultsPdf => "Model_P22-2.pdf".to_string(),
            CsbAttachmentPdf => "Model_P22-2_bijlage.pdf".to_string(),
            CsbCsvCounts => {
                format!("abacus_telling_{}.csv", election.election_id.to_lowercase())
            }
        };
        Ok(filename)
    }
}

pub struct GeneratedFile {
    pub file_type: FileType,
    pub filename: String,
    pub content: Vec<u8>,
}

/// File
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq, ToSchema, Type, FromRow)]
#[serde(deny_unknown_fields)]
pub struct File {
    pub id: FileId,
    pub data: Vec<u8>,
    pub name: String,
    pub mime_type: String,
    #[schema(value_type = String)]
    pub created_at: DateTime<Utc>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub committee_session_id: Option<CommitteeSessionId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub file_type: Option<FileType>,
}
