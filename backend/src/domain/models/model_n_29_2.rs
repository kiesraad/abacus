use serde::{Deserialize, Serialize};

use crate::domain::{
    election::Election,
    models::{PdfFileModel, PdfModel, ToPdfFileModel, votes_table::CandidatesTables},
    polling_station::PollingStation,
};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModelN29_2Input {
    pub election: Election,
    pub polling_station: PollingStation,
    pub candidates_tables: CandidatesTables,
}

impl ToPdfFileModel for ModelN29_2Input {
    fn to_pdf_file_model(self, file_name: String) -> PdfFileModel {
        PdfFileModel::new(file_name, PdfModel::ModelN29_2(Box::new(self)))
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModelN29_2Bijlage1Input {
    pub election: Election,
    pub polling_station: PollingStation,
}

impl ToPdfFileModel for ModelN29_2Bijlage1Input {
    fn to_pdf_file_model(self, file_name: String) -> PdfFileModel {
        PdfFileModel::new(file_name, PdfModel::ModelN29_2Bijlage1(Box::new(self)))
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModelN29_2Bijlage2Input {
    pub election: Election,
    pub polling_station: PollingStation,
}

impl ToPdfFileModel for ModelN29_2Bijlage2Input {
    fn to_pdf_file_model(self, file_name: String) -> PdfFileModel {
        PdfFileModel::new(file_name, PdfModel::ModelN29_2Bijlage2(Box::new(self)))
    }
}

#[cfg(test)]
mod tests {
    use std::{fs::File, io::BufReader};

    use super::*;

    #[test]
    fn test_json_matches_struct() {
        let reader = BufReader::new(File::open("templates/inputs/model-n-29-2.json").unwrap());
        serde_json::from_reader::<_, ModelN29_2Input>(reader)
            .expect("model-n-29-2.json should deserialize to struct ModelN29_2Input");
    }

    #[test]
    fn test_bijlage_1_json_matches_struct() {
        let reader =
            BufReader::new(File::open("templates/inputs/model-n-29-2-bijlage.json").unwrap());
        serde_json::from_reader::<_, ModelN29_2Bijlage1Input>(reader).expect(
            "model-n-29-2-bijlage.json should deserialize to struct ModelN29_2Bijlage1Input",
        );
    }

    #[test]
    fn test_bijlage_2_json_matches_struct() {
        let reader =
            BufReader::new(File::open("templates/inputs/model-n-29-2-bijlage.json").unwrap());
        serde_json::from_reader::<_, ModelN29_2Bijlage2Input>(reader).expect(
            "model-n-29-2-bijlage.json should deserialize to struct ModelN29_2Bijlage2Input",
        );
    }
}
