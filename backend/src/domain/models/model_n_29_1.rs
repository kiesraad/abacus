use serde::{Deserialize, Serialize};

use crate::domain::{
    election::Election,
    models::{PdfFileModel, PdfModel, ToPdfFileModel},
    polling_station::PollingStation,
};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModelN29_1Input {
    pub election: Election,
    pub polling_station: PollingStation,
}

impl ToPdfFileModel for ModelN29_1Input {
    fn to_pdf_file_model(self, file_name: String) -> PdfFileModel {
        PdfFileModel::new(file_name, PdfModel::ModelN29_1(Box::new(self)))
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModelN29_1Bijlage1Input {
    pub election: Election,
    pub polling_station: PollingStation,
}

impl ToPdfFileModel for ModelN29_1Bijlage1Input {
    fn to_pdf_file_model(self, file_name: String) -> PdfFileModel {
        PdfFileModel::new(file_name, PdfModel::ModelN29_1Bijlage1(Box::new(self)))
    }
}

#[cfg(test)]
mod tests {
    use std::{fs::File, io::BufReader};

    use super::*;

    #[test]
    fn test_json_matches_struct() {
        let reader = BufReader::new(File::open("templates/inputs/model-n-29-1.json").unwrap());
        serde_json::from_reader::<_, ModelN29_1Input>(reader)
            .expect("model-n-29-1.json should deserialize to struct ModelN29_1Input");
    }

    #[test]
    fn test_bijlage_json_matches_struct() {
        let reader = BufReader::new(File::open("templates/inputs/model-n-29-1.json").unwrap());
        serde_json::from_reader::<_, ModelN29_1Bijlage1Input>(reader)
            .expect("model-n-29-1.json should deserialize to struct ModelN29_1Bijlage1Input");
    }
}
