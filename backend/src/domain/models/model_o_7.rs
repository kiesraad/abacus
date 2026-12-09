use serde::{Deserialize, Serialize};

use crate::domain::{
    committee_session::CommitteeSession,
    election::Election,
    models::{
        PdfFileModel, PdfModel, ToPdfFileModel, election_totals::ElectionTotalsWithoutVotes,
        votes_table::VotesTables,
    },
};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModelO7Input {
    pub committee_session: CommitteeSession,
    pub election: Election,
    pub summary: ElectionTotalsWithoutVotes,
    pub hash: String,
    pub creation_date_time: String,
    pub votes_tables: VotesTables,
}

impl ToPdfFileModel for ModelO7Input {
    fn to_pdf_file_model(self, file_name: String) -> PdfFileModel {
        PdfFileModel::new(file_name, PdfModel::ModelO7(Box::new(self)))
    }
}

#[cfg(test)]
mod tests {
    use std::{fs::File, io::BufReader};

    use super::*;

    #[test]
    fn test_main_json_variations_match_struct() {
        let reader = BufReader::new(File::open("templates/inputs/model-o-7.json").unwrap());
        serde_json::from_reader::<_, ModelO7Input>(reader)
            .expect("model-o-7.json should deserialize to struct ModelO7Input");
    }
}
