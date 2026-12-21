pub mod apportionment_footnotes;
pub mod election_totals;
pub mod enriched_candidate_nomination;
pub mod enriched_seat_assignment;
pub mod error;
pub mod filter_input;
mod model_n_10_1;
mod model_n_10_2;
mod model_n_29_1;
mod model_n_29_2;
mod model_na_14_1;
mod model_na_14_2;
mod model_na_31_1;
mod model_na_31_2;
mod model_o_7;
mod model_p_22_2;
mod model_p_2a;
pub mod votes_table;

use std::error::Error;

use filter_input::replace_unsupported_glyphs;
pub use model_n_10_1::*;
pub use model_n_10_2::*;
pub use model_n_29_1::*;
pub use model_n_29_2::*;
pub use model_na_14_1::*;
pub use model_na_14_2::*;
pub use model_na_31_1::*;
pub use model_na_31_2::*;
pub use model_o_7::*;
pub use model_p_2a::*;
pub use model_p_22_2::*;

pub trait ToPdfFileModel {
    fn to_pdf_file_model(self, file_name: String) -> PdfFileModel;
}

pub struct PdfFileModel {
    pub file_name: String,
    pub model: PdfModel,
}

impl PdfFileModel {
    pub fn new(file_name: String, model: PdfModel) -> Self {
        Self { file_name, model }
    }
}

/// Defines the available models and what their input parameters are.
pub enum PdfModel {
    ModelN10_1(Box<ModelN10_1Input>),
    ModelN10_1Inlegvel(Box<ModelN10_1InlegvelInput>),
    ModelN10_2(Box<ModelN10_2Input>),
    ModelN29_1(Box<ModelN29_1Input>),
    ModelN29_1Bijlage1(Box<ModelN29_1Bijlage1Input>),
    ModelN29_2(Box<ModelN29_2Input>),
    ModelN29_2Bijlage1(Box<ModelN29_2Bijlage1Input>),
    ModelN29_2Bijlage2(Box<ModelN29_2Bijlage2Input>),
    ModelNa14_1Versie1(Box<ModelNa14_1Versie1Input>),
    ModelNa14_1Versie2(Box<ModelNa14_1Versie2Input>),
    ModelNa14_2(Box<ModelNa14_2Input>),
    ModelNa14_2Bijlage1(Box<ModelNa14_2Bijlage1Input>),
    ModelNa31_1(Box<ModelNa31_1Input>),
    ModelNa31_1Inlegvel(Box<ModelNa31_1InlegvelInput>),
    ModelNa31_2(Box<ModelNa31_2Input>),
    ModelNa31_2Bijlage1(Box<ModelNa31_2Bijlage1Input>),
    ModelNa31_2Inlegvel(Box<ModelNa31_2InlegvelInput>),
    ModelO7(Box<ModelO7Input>),
    ModelP2a(Box<ModelP2aInput>),
    ModelP22_2(Box<ModelP22_2Input>),
    ModelP22_2Bijlage1(Box<ModelP22_2Bijlage1Input>),
    #[cfg(test)]
    TestTeletexCharset(),
    #[cfg(test)]
    TestUnsupportedChars(),
}

impl PdfModel {
    /// Get the name for the input and template
    pub fn as_model_name(&self) -> &'static str {
        match self {
            Self::ModelN10_1(_) => "model-n-10-1",
            Self::ModelN10_1Inlegvel(_) => "model-n-10-1-inlegvel",
            Self::ModelN10_2(_) => "model-n-10-2",
            Self::ModelN29_1(_) => "model-n-29-1",
            Self::ModelN29_1Bijlage1(_) => "model-n-29-1-bijlage-1",
            Self::ModelN29_2(_) => "model-n-29-2",
            Self::ModelN29_2Bijlage1(_) => "model-n-29-2-bijlage-1",
            Self::ModelN29_2Bijlage2(_) => "model-n-29-2-bijlage-2",
            Self::ModelNa14_1Versie1(_) => "model-na-14-1-versie-1",
            Self::ModelNa14_1Versie2(_) => "model-na-14-1-versie-2",
            Self::ModelNa14_2(_) => "model-na-14-2",
            Self::ModelNa14_2Bijlage1(_) => "model-na-14-2-bijlage-1",
            Self::ModelNa31_1(_) => "model-na-31-1",
            Self::ModelNa31_1Inlegvel(_) => "model-na-31-1-inlegvel",
            Self::ModelNa31_2(_) => "model-na-31-2",
            Self::ModelNa31_2Bijlage1(_) => "model-na-31-2-bijlage-1",
            Self::ModelNa31_2Inlegvel(_) => "model-na-31-2-inlegvel",
            Self::ModelO7(_) => "model-o-7",
            Self::ModelP2a(_) => "model-p-2a",
            Self::ModelP22_2(_) => "model-p-22-2",
            Self::ModelP22_2Bijlage1(_) => "model-p-22-2-bijlage-1",
            #[cfg(test)]
            Self::TestTeletexCharset() => "test-teletex-charset",
            #[cfg(test)]
            Self::TestUnsupportedChars() => "test-unsupported-chars",
        }
    }

    /// Get the template path as a static string (e.g., "model-na-31-2.typ")
    pub fn as_template_path_str(&self) -> &'static str {
        match self {
            Self::ModelN10_1(_) => "model-n-10-1.typ",
            Self::ModelN10_1Inlegvel(_) => "model-n-10-1-inlegvel.typ",
            Self::ModelN10_2(_) => "model-n-10-2.typ",
            Self::ModelN29_1(_) => "model-n-29-1.typ",
            Self::ModelN29_1Bijlage1(_) => "model-n-29-1-bijlage-1.typ",
            Self::ModelN29_2(_) => "model-n-29-2.typ",
            Self::ModelN29_2Bijlage1(_) => "model-n-29-2-bijlage-1.typ",
            Self::ModelN29_2Bijlage2(_) => "model-n-29-2-bijlage-2.typ",
            Self::ModelNa14_1Versie1(_) => "model-na-14-1-versie-1.typ",
            Self::ModelNa14_1Versie2(_) => "model-na-14-1-versie-2.typ",
            Self::ModelNa14_2(_) => "model-na-14-2.typ",
            Self::ModelNa14_2Bijlage1(_) => "model-na-14-2-bijlage-1.typ",
            Self::ModelNa31_1(_) => "model-na-31-1.typ",
            Self::ModelNa31_1Inlegvel(_) => "model-na-31-1-inlegvel.typ",
            Self::ModelNa31_2(_) => "model-na-31-2.typ",
            Self::ModelNa31_2Bijlage1(_) => "model-na-31-2-bijlage-1.typ",
            Self::ModelNa31_2Inlegvel(_) => "model-na-31-2-inlegvel.typ",
            Self::ModelO7(_) => "model-o-7.typ",
            Self::ModelP2a(_) => "model-p-2a.typ",
            Self::ModelP22_2(_) => "model-p-22-2.typ",
            Self::ModelP22_2Bijlage1(_) => "model-p-22-2-bijlage-1.typ",
            #[cfg(test)]
            Self::TestTeletexCharset() => "test-teletex-charset.typ",
            #[cfg(test)]
            Self::TestUnsupportedChars() => "test-unsupported-chars.typ",
        }
    }

    /// Get the input path as a static string (e.g., "inputs/model-n-10-2-variations/model-n-10-2-GR.json")
    pub fn as_input_path_str(&self) -> &'static str {
        match self {
            Self::ModelN10_1(_) => "inputs/model-n-10-1-variations/model-n-10-1-GR.json",
            Self::ModelN10_1Inlegvel(_) => "inputs/model-n-10-1-inlegvel.json",
            Self::ModelN10_2(_) => "inputs/model-n-10-2-variations/model-n-10-2-GR.json",
            Self::ModelN29_1(_) => "inputs/model-n-29-1.json",
            Self::ModelN29_1Bijlage1(_) => "inputs/model-n-29-1.json",
            Self::ModelN29_2(_) => "inputs/model-n-29-2.json",
            Self::ModelN29_2Bijlage1(_) => "inputs/model-n-29-2-bijlage.json",
            Self::ModelN29_2Bijlage2(_) => "inputs/model-n-29-2-bijlage.json",
            Self::ModelNa14_1Versie1(_) => {
                "inputs/model-na-14-1-versie-1-variations/model-na-14-1-versie-1-GR.json"
            }
            Self::ModelNa14_1Versie2(_) => {
                "inputs/model-na-14-1-versie-2-variations/model-na-14-1-versie-2-GR.json"
            }
            Self::ModelNa14_2(_) => "inputs/model-na-14-2-variations/model-na-14-2-GR.json",
            Self::ModelNa14_2Bijlage1(_) => {
                "inputs/model-na-14-2-bijlage-1-variations/model-na-14-2-bijlage-1-GR.json"
            }
            Self::ModelNa31_1(_) => "inputs/model-na-31-1-variations/model-na-31-1-GR.json",
            Self::ModelNa31_1Inlegvel(_) => "inputs/model-na-31-1-inlegvel.json",
            Self::ModelNa31_2(_) => "inputs/model-na-31-2-variations/model-na-31-2-GR.json",
            Self::ModelNa31_2Bijlage1(_) => {
                "inputs/model-na-31-2-bijlage-1-variations/model-na-31-2-bijlage-1-GR.json"
            }
            Self::ModelNa31_2Inlegvel(_) => "inputs/model-na-31-2-inlegvel.json",
            Self::ModelO7(_) => "inputs/model-o-7.json",
            Self::ModelP2a(_) => "inputs/model-p-2a-variations/model-p-2a-GR.json",
            Self::ModelP22_2(_) => "inputs/model-p-22-2-variations/lt-19-seats-and-p9-and-p10.json",
            Self::ModelP22_2Bijlage1(_) => "inputs/model-p-22-2-bijlage-1.json",
            #[cfg(test)]
            Self::TestTeletexCharset() => "inputs/test-teletex-charset.json",
            #[cfg(test)]
            Self::TestUnsupportedChars() => "inputs/test-unsupported-chars.json",
        }
    }

    /// Get the input, serialized as json
    pub fn get_input(&self) -> String {
        let data = match self {
            Self::ModelN10_1(input) => serde_json::to_string(input),
            Self::ModelN10_1Inlegvel(input) => serde_json::to_string(input),
            Self::ModelN10_2(input) => serde_json::to_string(input),
            Self::ModelN29_1(input) => serde_json::to_string(input),
            Self::ModelN29_1Bijlage1(input) => serde_json::to_string(input),
            Self::ModelN29_2(input) => serde_json::to_string(input),
            Self::ModelN29_2Bijlage1(input) => serde_json::to_string(input),
            Self::ModelN29_2Bijlage2(input) => serde_json::to_string(input),
            Self::ModelNa14_1Versie1(input) => serde_json::to_string(input),
            Self::ModelNa14_1Versie2(input) => serde_json::to_string(input),
            Self::ModelNa14_2(input) => serde_json::to_string(input),
            Self::ModelNa14_2Bijlage1(input) => serde_json::to_string(input),
            Self::ModelNa31_1(input) => serde_json::to_string(input),
            Self::ModelNa31_1Inlegvel(input) => serde_json::to_string(input),
            Self::ModelNa31_2(input) => serde_json::to_string(input),
            Self::ModelNa31_2Bijlage1(input) => serde_json::to_string(input),
            Self::ModelNa31_2Inlegvel(input) => serde_json::to_string(input),
            Self::ModelO7(input) => serde_json::to_string(input),
            Self::ModelP2a(input) => serde_json::to_string(input),
            Self::ModelP22_2(input) => serde_json::to_string(input),
            Self::ModelP22_2Bijlage1(input) => serde_json::to_string(input),
            #[cfg(test)]
            Self::TestTeletexCharset() => {
                Ok(include_str!("../../../templates/inputs/test-teletex-charset.json").to_string())
            }
            #[cfg(test)]
            Self::TestUnsupportedChars() => Ok(include_str!(
                "../../../templates/inputs/test-unsupported-chars.json"
            )
            .to_string()),
        }
        .expect("JSON serialization succeeds because it is derived");

        replace_unsupported_glyphs(&data)
    }

    pub fn from_name_with_input(name: &str, input: &str) -> Result<PdfModel, Box<dyn Error>> {
        use std::io::{Error, ErrorKind};

        match name {
            "model-n-10-1" => Ok(Self::ModelN10_1(serde_json::from_str(input)?)),
            "model-n-10-1-inlegvel" => Ok(Self::ModelN10_1Inlegvel(serde_json::from_str(input)?)),
            "model-n-10-2" => Ok(Self::ModelN10_2(serde_json::from_str(input)?)),
            "model-n-29-1" => Ok(Self::ModelN29_1(serde_json::from_str(input)?)),
            "model-n-29-1-bijlage-1" => Ok(Self::ModelN29_1Bijlage1(serde_json::from_str(input)?)),
            "model-n-29-2" => Ok(Self::ModelN29_2(serde_json::from_str(input)?)),
            "model-n-29-2-bijlage-1" => Ok(Self::ModelN29_2Bijlage1(serde_json::from_str(input)?)),
            "model-n-29-2-bijlage-2" => Ok(Self::ModelN29_2Bijlage2(serde_json::from_str(input)?)),
            "model-na-14-1-versie-1" => Ok(Self::ModelNa14_1Versie1(serde_json::from_str(input)?)),
            "model-na-14-1-versie-2" => Ok(Self::ModelNa14_1Versie2(serde_json::from_str(input)?)),
            "model-na-14-2" => Ok(Self::ModelNa14_2(serde_json::from_str(input)?)),
            "model-na-14-2-bijlage-1" => {
                Ok(Self::ModelNa14_2Bijlage1(serde_json::from_str(input)?))
            }
            "model-na-31-1" => Ok(Self::ModelNa31_1(serde_json::from_str(input)?)),
            "model-na-31-1-inlegvel" => Ok(Self::ModelNa31_1Inlegvel(serde_json::from_str(input)?)),
            "model-na-31-2" => Ok(Self::ModelNa31_2(serde_json::from_str(input)?)),
            "model-na-31-2-bijlage-1" => {
                Ok(Self::ModelNa31_2Bijlage1(serde_json::from_str(input)?))
            }
            "model-na-31-2-inlegvel" => Ok(Self::ModelNa31_2Inlegvel(serde_json::from_str(input)?)),
            "model-o-7" => Ok(Self::ModelO7(serde_json::from_str(input)?)),
            "model-p-2a" => Ok(Self::ModelP2a(serde_json::from_str(input)?)),
            "model-p-22-2" => Ok(Self::ModelP22_2(serde_json::from_str(input)?)),
            "model-p-22-2-bijlage-1" => Ok(Self::ModelP22_2Bijlage1(serde_json::from_str(input)?)),
            _ => Err(Error::new(ErrorKind::InvalidInput, "Unknown model").into()),
        }
    }
}
