use std::collections::BTreeSet;

use chrono::Utc;
use pdf_gen::generate_pdf;
use test_log::test;
use ttf_parser::{Face, name_id};

use super::sources::load_fonts;
use crate::domain::{
    committee_session::committee_session_fixture,
    election::{
        CommitteeCategory, CommitteeDistrict, ElectionCategory, ElectionDomain, ElectionId,
        ElectionSubCategory, ElectionWithPoliticalGroups, VoteCountingMethod,
        tests::election_fixture,
    },
    models::{
        ModelNa31_2Input, PdfFileModel, PdfModel, ToPdfFileModel, filter_input,
        votes_table::VotesTables,
    },
    polling_station::test_helpers::polling_stations_fixture,
    tabulation::ElectionTotals,
};

#[test(tokio::test)]
async fn it_generates_a_pdf() {
    let election = ElectionWithPoliticalGroups {
        id: ElectionId::from(1),
        name: "Gemeenteraad Heemdamseburg 2025".to_string(),
        official_name: "Gemeenteraad Heemdamseburg 2025".to_string(),
        committee_category: CommitteeCategory::GSB,
        counting_method: Some(VoteCountingMethod::CSO),
        election_id: "GR2025_Heemdamseburg".to_string(),
        location: "Heemdamseburg".to_string(),
        authority_id: "0000".to_string(),
        authority_name: "Heemdamseburg".to_string(),
        authority_region: "Heemdamseburg".to_string(),
        district: CommitteeDistrict::None,
        domain: Some(ElectionDomain {
            id: Some("0000".to_string()),
            name: "Heemdamseburg".to_string(),
        }),
        category: ElectionCategory::Municipal,
        sub_category: ElectionSubCategory::GR2,
        number_of_seats: 29,
        number_of_voters: 25000,
        election_date: Utc::now().date_naive(),
        nomination_date: Utc::now().date_naive(),
        political_groups: vec![],
    };

    let totals = ElectionTotals::zero(&election);
    let content = generate_pdf(
        ModelNa31_2Input {
            summary: (&totals).into(),
            polling_station_investigations: totals.cso_investigations().unwrap().clone(),
            votes_tables: VotesTables::new(&election, &totals).unwrap(),
            committee_session: committee_session_fixture(ElectionId::from(1)),
            election: election.into(),
            polling_stations: vec![],
            hash: "ed36 60eb 017a 0d3a d3ef 72b1 6865 f991 a36a 9f92 72d9 1516 39cd 422b 4756 d161"
                .to_string(),
            creation_date_time: "04-12-2024 12:08".to_string(),
        }
        .to_pdf_file_model("file.pdf".into()),
    )
    .await
    .unwrap();

    assert!(!content.buffer.is_empty());
}

#[test]
fn font_supports_teletex_chars() {
    // Source: Logisch Ontwerp BRP, section 5.1.2 (tables 6 and 7), https://www.rvig.nl/lo-brp
    let charset: Vec<(String, String, String)> = serde_json::from_str(include_str!(
        "../../../templates/inputs/test-teletex-charset.json"
    ))
    .unwrap();
    let teletex_chars: String = charset.into_iter().map(|(ch, _, _)| ch).collect();

    // Includes some non-Teletex characters, such as ĳ, and the input filter's replacement character
    let supported_chars: String = (' '..='~')
        .chain('¡'..='ž')
        .chain(teletex_chars.chars())
        .chain(['\u{fffd}'])
        .collect();
    assert_eq!(
        filter_input::replace_unsupported_glyphs(&supported_chars),
        supported_chars
    );

    let dm_sans_fonts: Vec<(String, Face)> = load_fonts()
        .iter()
        .map(|font| {
            let face = Face::parse(font.0, 0).unwrap();
            let name = face
                .names()
                .into_iter()
                .filter(|name| name.name_id == name_id::POST_SCRIPT_NAME)
                .find_map(|name| name.to_string())
                .unwrap();
            (name, face)
        })
        .filter(|(name, _)| name.starts_with("DMSans-"))
        .collect();
    assert_eq!(dm_sans_fonts.len(), 6);

    // Test that the other variants support all characters in DMSans-Regular
    let (_, regular) = dm_sans_fonts
        .iter()
        .find(|(name, _)| name == "DMSans-Regular")
        .unwrap();
    let mut required_chars: BTreeSet<char> = supported_chars.chars().collect();
    for subtable in regular.tables().cmap.unwrap().subtables {
        if subtable.is_unicode() {
            subtable.codepoints(|codepoint| required_chars.extend(char::from_u32(codepoint)));
        }
    }
    let missing: Vec<(&str, char)> = dm_sans_fonts
        .iter()
        .flat_map(|(name, face)| {
            required_chars
                .iter()
                .filter(|&&ch| face.glyph_index(ch).is_none())
                .map(|&ch| (name.as_str(), ch))
        })
        .collect();
    assert_eq!(missing, vec![]);
}

#[test(tokio::test)]
async fn it_generates_a_pdf_with_teletex_chars() {
    let content = generate_pdf(PdfFileModel {
        file_name: "file.pdf".into(),
        model: PdfModel::TestTeletexCharset(),
    })
    .await
    .unwrap();

    assert!(!content.buffer.is_empty());
}

#[test(tokio::test)]
async fn it_generates_a_pdf_with_unsupported_chars() {
    let content = generate_pdf(PdfFileModel {
        file_name: "file.pdf".into(),
        model: PdfModel::TestUnsupportedChars(),
    })
    .await
    .unwrap();

    assert!(!content.buffer.is_empty());
}

#[test(tokio::test)]
async fn it_generates_a_pdf_with_polling_stations() {
    let election = election_fixture(ElectionCategory::Municipal, CommitteeCategory::GSB, &[2, 3]);
    let committee_session = committee_session_fixture(election.id);
    let totals = ElectionTotals::tabulate(&election, &[]).unwrap();

    let content = generate_pdf(
        ModelNa31_2Input {
            votes_tables: VotesTables::new(&election, &totals).unwrap(),
            summary: (&totals).into(),
            polling_station_investigations: totals.cso_investigations().unwrap().clone(),
            polling_stations: polling_stations_fixture(&[100, 200, 300]),
            committee_session,
            election: election.into(),
            hash: "ed36 60eb 017a 0d3a d3ef 72b1 6865 f991 a36a 9f92 72d9 1516 39cd 422b 4756 d161"
                .to_string(),
            creation_date_time: "04-12-2024 12:08".to_string(),
        }
        .to_pdf_file_model("file.pdf".into()),
    )
    .await
    .unwrap();

    assert!(!content.buffer.is_empty());
}
