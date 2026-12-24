/// Typst template smoke tests
///
/// These tests generate PDFs using random data for all Typst templates as defined in `PdfModel`.
/// The generated PDFs are checked to a minimum size to ensure that the generation was successful.
/// The tests cover various edge cases by varying the number of parties, candidates,
/// string lengths, and the presence of optional fields.
use apportionment::ApportionmentOutput;
use chrono::{DateTime, Local, NaiveDate, NaiveDateTime, Utc};
use pdf_gen::generate_pdf;
use rand::{RngExt, seq::IndexedRandom};
use strum::VariantArray;
use test_log::test;

use crate::{
    api::apportionment::ApportionmentInputData,
    domain::{
        committee_session::{CommitteeSession, CommitteeSessionId},
        committee_session_status::CommitteeSessionStatus,
        data_entry::{DataEntryId, DataEntrySource, DataEntrySourceNumber},
        election::{
            Candidate, CandidateGender, CandidateNumber, CommitteeCategory, CommitteeDistrict,
            ElectionCategory, ElectionDomain, ElectionId, ElectionSubCategory,
            ElectionWithPoliticalGroups, PGNumber, PoliticalGroup,
            RegionCategory::ElectoralDistrict, RegionDetails, RegionKey, VoteCountingMethod,
        },
        investigation::PollingStationInvestigation,
        models::{
            ModelN10_1InlegvelInput, ModelN10_1Input, ModelN10_2Input, ModelN29_1Bijlage1Input,
            ModelN29_1Input, ModelN29_2Bijlage1Input, ModelN29_2Bijlage2Input, ModelN29_2Input,
            ModelNa14_1Versie1Input, ModelNa14_1Versie2Input, ModelNa14_2Bijlage1Input,
            ModelNa14_2Input, ModelNa31_1InlegvelInput, ModelNa31_1Input, ModelNa31_2Bijlage1Input,
            ModelNa31_2InlegvelInput, ModelNa31_2Input, ModelO7Input, ModelP2aInput,
            ModelP22_2Bijlage1Input, ModelP22_2Input, PdfFileModel, PdfModel,
            apportionment_footnotes::ApportionmentFootnotes,
            election_totals::ElectionTotalsCSB,
            enriched_candidate_nomination::EnrichedCandidateNomination,
            enriched_seat_assignment::EnrichedSeatAssignment,
            votes_table::{
                CandidatesTables, VotesTables, VotesTablesWithOnlyPreviousVotes,
                VotesTablesWithPreviousVotes,
            },
        },
        polling_station::{
            PollingStation, PollingStationFirstSession, PollingStationForSession, PollingStationId,
            PollingStationType,
        },
        report::DEFAULT_DATE_TIME_FORMAT,
        results::{
            common_polling_station_results::CommonPollingStationResults,
            differences_counts::{
                DifferenceCountsCompareVotesCastAdmittedVoters, DifferencesCounts,
            },
            political_group_candidate_votes::{CandidateVotes, PoliticalGroupCandidateVotes},
            political_group_total_votes::{
                EnrichedPoliticalGroupTotalVotes, PoliticalGroupTotalVotes,
            },
            voters_counts::VotersCounts,
            votes_counts::{EnrichedVotesCounts, VotesCounts},
            yes_no::YesNo,
        },
        sub_committee::{SubCommitteeFirstSession, SubCommitteeId, SubCommitteeNumber},
        tabulation::{
            CSOInvestigations, CommitteeSpecificTotals, DSOInvestigations, DifferencesTotals,
            ElectionTotals, GSBTotals, SumCount,
        },
    },
    service::{map_candidate_nomination, map_seat_assignment},
};

fn random_string(rng: &mut impl RngExt, length: usize) -> String {
    rng.sample_iter(&rand::distr::Alphanumeric)
        .take(length)
        .map(char::from)
        .collect()
}

fn random_value<T: Copy>(rng: &mut impl RngExt, variants: &[T]) -> T {
    *variants.choose(rng).unwrap()
}

fn random_date_time(rng: &mut impl RngExt) -> DateTime<Local> {
    let now = Local::now().timestamp();
    let about_ten_years = 10 * 365 * 24 * 60 * 60;
    let date_range = now - about_ten_years..now + about_ten_years;
    let secs = rng.random_range(date_range);

    DateTime::<Utc>::from_timestamp(secs, 0)
        .unwrap()
        .with_timezone(&Local)
}

fn random_date(rng: &mut impl RngExt) -> NaiveDate {
    random_date_time(rng).date_naive()
}

fn random_naive_date_time(rng: &mut impl RngExt) -> NaiveDateTime {
    random_date_time(rng).naive_local()
}

fn random_option<T>(rng: &mut impl RngExt, value: T, none_where_possible: bool) -> Option<T> {
    if none_where_possible {
        return None;
    }

    if rng.random_bool(0.5) {
        Some(value)
    } else {
        None
    }
}

fn random_string_option(
    rng: &mut impl RngExt,
    string_length: usize,
    none_where_possible: bool,
) -> Option<String> {
    if none_where_possible {
        return None;
    }

    let value = random_string(rng, string_length);

    random_option(rng, value, none_where_possible)
}

fn random_yes_no(rng: &mut impl RngExt) -> YesNo {
    match rng.random_range(0..4) {
        0 => YesNo::default(),
        1 => YesNo::both(),
        2 => YesNo::yes(),
        _ => YesNo::no(),
    }
}

#[expect(clippy::too_many_arguments)]
fn random_election(
    rng: &mut impl RngExt,
    category: ElectionCategory,
    committee_category: CommitteeCategory,
    counting_method: Option<VoteCountingMethod>,
    parties: u32,
    candidates: u32,
    string_length: usize,
    none_where_possible: bool,
) -> ElectionWithPoliticalGroups {
    let number_of_seats = rng.random_range(9..45);
    let name = random_string(rng, string_length);
    let random_domain = ElectionDomain {
        id: random_string_option(rng, string_length, none_where_possible),
        name: random_string(rng, string_length),
    };

    // For Provincial GSB elections, randomize between PS1 and PS2
    // Determine from category otherwise
    let sub_category = match (category, committee_category) {
        (ElectionCategory::Provincial, CommitteeCategory::GSB) if rng.random_bool(0.5) => {
            ElectionSubCategory::PS2
        }
        _ => category.sub_category(number_of_seats),
    };

    ElectionWithPoliticalGroups {
        id: ElectionId::from(rng.random_range(0..5)),
        name: name.clone(),
        official_name: name,
        committee_category,
        counting_method,
        election_id: random_string(rng, string_length),
        location: random_string(rng, string_length),
        authority_id: random_string(rng, string_length),
        authority_name: random_string(rng, string_length),
        authority_region: random_string(rng, string_length),
        district: random_committee_district(rng, sub_category, string_length),
        domain: random_option(rng, random_domain, none_where_possible),
        category,
        sub_category,
        number_of_seats,
        number_of_voters: rng.random_range(0..=10_000),
        election_date: random_date(rng),
        nomination_date: random_date(rng),
        political_groups: random_political_groups(
            rng,
            parties,
            candidates,
            string_length,
            none_where_possible,
        ),
    }
}

fn random_committee_district(
    rng: &mut impl RngExt,
    sub_category: ElectionSubCategory,
    string_length: usize,
) -> CommitteeDistrict {
    match sub_category {
        ElectionSubCategory::PS2 => CommitteeDistrict::Specific(RegionDetails {
            name: random_string(rng, string_length),
            key: RegionKey {
                category: ElectoralDistrict,
                number: Some(rng.random_range(1..=19)),
            },
            roman_numerals: rng.random_bool(0.5),
            frisian_export_allowed: rng.random_bool(0.5),
            superior_region_key: None,
        }),
        ElectionSubCategory::TK => CommitteeDistrict::Specific(RegionDetails {
            name: random_string(rng, string_length),
            key: RegionKey {
                category: ElectoralDistrict,
                number: Some(rng.random_range(1..=20)),
            },
            roman_numerals: false,
            frisian_export_allowed: rng.random_bool(0.5),
            superior_region_key: None,
        }),
        ElectionSubCategory::AB1
        | ElectionSubCategory::AB2
        | ElectionSubCategory::GR1
        | ElectionSubCategory::GR2
        | ElectionSubCategory::PS1 => CommitteeDistrict::None,
    }
}

fn random_political_groups(
    rng: &mut impl RngExt,
    parties: u32,
    candidates: u32,
    string_length: usize,
    none_where_possible: bool,
) -> Vec<PoliticalGroup> {
    (0..parties)
        .map(|party_index| {
            let name = random_string(rng, string_length);
            PoliticalGroup {
                number: PGNumber::from(party_index + 1),
                name: name.clone(),
                registered_name: name,
                candidates: (0..candidates)
                    .map(|candidate_index| {
                        let gender = random_value(
                            rng,
                            &[
                                CandidateGender::Male,
                                CandidateGender::Female,
                                CandidateGender::X,
                            ],
                        );

                        Candidate {
                            number: CandidateNumber::from(candidate_index + 1),
                            initials: random_string(rng, string_length),
                            first_name: random_string_option(
                                rng,
                                string_length,
                                none_where_possible,
                            ),
                            last_name_prefix: random_string_option(
                                rng,
                                string_length,
                                none_where_possible,
                            ),
                            last_name: random_string(rng, string_length),
                            locality: random_string(rng, string_length),
                            country_code: random_string_option(
                                rng,
                                string_length,
                                none_where_possible,
                            ),
                            gender: random_option(rng, gender, none_where_possible),
                        }
                    })
                    .collect(),
            }
        })
        .collect()
}

fn random_polling_station(
    rng: &mut impl RngExt,
    string_length: usize,
    none_where_possible: bool,
) -> PollingStation {
    let number_of_voters = rng.random_range(0..=1000);
    let polling_station_type = random_value(
        rng,
        &[
            PollingStationType::FixedLocation,
            PollingStationType::Special,
            PollingStationType::Mobile,
        ],
    );

    PollingStation {
        id: PollingStationId::from(rng.random_range(9910..9915)),
        name: random_string(rng, string_length),
        number: rng.random_range(0..5),
        number_of_voters: random_option(rng, number_of_voters, none_where_possible),
        polling_station_type: random_option(rng, polling_station_type, none_where_possible),
        address: random_string(rng, string_length),
        postal_code: random_string(rng, string_length),
        locality: random_string(rng, string_length),
    }
}

fn random_postal_polling_station(rng: &mut impl RngExt, string_length: usize) -> PollingStation {
    PollingStation {
        id: PollingStationId::from(rng.random_range(9910..9915)),
        name: random_string(rng, string_length),
        number: rng.random_range(0..5),
        number_of_voters: None,
        polling_station_type: None,
        address: "".to_string(),
        postal_code: "".to_string(),
        locality: "".to_string(),
    }
}

fn random_polling_stations(
    rng: &mut impl RngExt,
    string_length: usize,
    none_where_possible: bool,
) -> Vec<PollingStation> {
    let polling_station_count = rng.random_range(1..=5);
    (0..polling_station_count)
        .map(|_| random_polling_station(rng, string_length, none_where_possible))
        .collect()
}

fn ps_as_first_data_entry_sources(polling_stations: &[PollingStation]) -> Vec<DataEntrySource> {
    polling_stations
        .iter()
        .map(|polling_station| {
            DataEntrySource::PollingStation(PollingStationForSession::First(
                PollingStationFirstSession {
                    committee_session_id: CommitteeSessionId::from(0), // dummy value
                    polling_station: polling_station.clone(),
                    data_entry_id: DataEntryId::from(0), // dummy value
                },
            ))
        })
        .collect()
}

fn random_gsb_sub_committee_data_entry_sources(
    rng: &mut impl RngExt,
    string_length: usize,
    election_category: ElectionCategory,
) -> Vec<DataEntrySource> {
    let count = match election_category {
        ElectionCategory::Municipal => 1,
        ElectionCategory::Provincial
        | ElectionCategory::WaterAuthority
        | ElectionCategory::HouseOfRepresentatives => rng.random_range(1..=5),
    };
    (0..count)
        .map(|n| {
            let number = 31 + n;
            let name = random_string(rng, string_length);
            DataEntrySource::SubCommittee(SubCommitteeFirstSession {
                committee_session_id: CommitteeSessionId::from(0),
                id: SubCommitteeId::from(n as u32),
                number: SubCommitteeNumber::from(number as u32),
                name: name.clone(),
                category: CommitteeCategory::GSB,
                authority_id: format!("{number:0>4}"),
                authority_name: name,
                data_entry_id: DataEntryId::from(0),
            })
        })
        .collect()
}

fn random_committee_session(
    rng: &mut impl RngExt,
    election_id: ElectionId,
    string_length: usize,
) -> CommitteeSession {
    CommitteeSession {
        id: CommitteeSessionId::from(rng.random_range(0..5)),
        number: rng.random_range(1..=2),
        election_id,
        location: random_string(rng, string_length),
        // a start_date_time is required for our typst models, this is validated in the code
        start_date_time: Some(random_naive_date_time(rng)),
        status: random_value(
            rng,
            &[
                CommitteeSessionStatus::Created,
                CommitteeSessionStatus::InPreparation,
                CommitteeSessionStatus::DataEntry,
                CommitteeSessionStatus::Paused,
                CommitteeSessionStatus::Completed,
            ],
        ),
    }
}

fn random_result(
    rng: &mut impl RngExt,
    election: &ElectionWithPoliticalGroups,
) -> CommonPollingStationResults {
    CommonPollingStationResults {
        voters_counts: VotersCounts {
            poll_card_count: rng.random_range(0..500),
            proxy_certificate_count: rng.random_range(0..500),
            voter_card_count: Some(rng.random_range(0..500)),
            total_admitted_voters_count: rng.random_range(0..500),
        },
        votes_counts: VotesCounts {
            political_group_total_votes: election
                .political_groups
                .iter()
                .map(|group| PoliticalGroupTotalVotes {
                    number: group.number,
                    total: rng.random_range(0..500),
                })
                .collect(),
            total_votes_candidates_count: rng.random_range(0..500),
            blank_votes_count: rng.random_range(0..500),
            invalid_votes_count: rng.random_range(0..500),
            total_votes_cast_count: rng.random_range(0..500),
        },
        differences_counts: DifferencesCounts {
            compare_votes_cast_admitted_voters: DifferenceCountsCompareVotesCastAdmittedVoters {
                admitted_voters_equal_votes_cast: rng.random_bool(0.5),
                votes_cast_greater_than_admitted_voters: rng.random_bool(0.5),
                votes_cast_smaller_than_admitted_voters: rng.random_bool(0.5),
            },
            more_ballots_count: rng.random_range(0..500),
            fewer_ballots_count: rng.random_range(0..500),
            difference_completely_accounted_for: random_yes_no(rng),
        },
        political_group_votes: election
            .political_groups
            .iter()
            .map(|group| {
                let candidate_votes = group
                    .candidates
                    .iter()
                    .map(|candidate| CandidateVotes {
                        number: candidate.number,
                        votes: rng.random_range(0..500),
                    })
                    .collect::<Vec<CandidateVotes>>();

                PoliticalGroupCandidateVotes {
                    number: group.number,
                    total: candidate_votes.iter().map(|cv| cv.votes).sum(),
                    candidate_votes,
                }
            })
            .collect(),
    }
}

fn random_csb_result(
    rng: &mut impl RngExt,
    election: &ElectionWithPoliticalGroups,
    data_sources: &[DataEntrySource],
    string_length: usize,
) -> ElectionTotalsCSB {
    ElectionTotalsCSB {
        number_of_voters: rng.random_range(3000..5000),
        voters_counts: VotersCounts {
            poll_card_count: rng.random_range(0..500),
            proxy_certificate_count: rng.random_range(0..500),
            voter_card_count: Some(rng.random_range(0..500)),
            total_admitted_voters_count: rng.random_range(0..500),
        },
        votes_counts: EnrichedVotesCounts {
            political_group_total_votes: election
                .political_groups
                .iter()
                .map(|group| EnrichedPoliticalGroupTotalVotes {
                    name: random_string(rng, string_length),
                    number: group.number,
                    total: rng.random_range(0..500),
                })
                .collect(),
            total_votes_candidates_count: rng.random_range(0..500),
            blank_votes_count: rng.random_range(0..500),
            invalid_votes_count: rng.random_range(0..500),
            total_votes_cast_count: rng.random_range(0..500),
        },
        differences_counts: DifferencesTotals {
            more_ballots_count: SumCount {
                count: rng.random_range(0..500),
                data_entry_sources: random_station_subset(rng, data_sources),
            },
            fewer_ballots_count: SumCount {
                count: rng.random_range(0..500),
                data_entry_sources: random_station_subset(rng, data_sources),
            },
        },
    }
}

fn random_station_subset(
    rng: &mut impl RngExt,
    data_sources: &[DataEntrySource],
) -> Vec<DataEntrySourceNumber> {
    data_sources
        .iter()
        .filter(|_| rng.random_bool(0.5))
        .map(|source| source.number())
        .collect()
}

fn random_sum_count(rng: &mut impl RngExt, data_sources: &[DataEntrySource]) -> SumCount {
    SumCount {
        count: rng.random_range(0..500),
        data_entry_sources: random_station_subset(rng, data_sources),
    }
}

fn random_election_totals_gsb_cso(
    rng: &mut impl RngExt,
    election: &ElectionWithPoliticalGroups,
    data_sources: &[DataEntrySource],
) -> ElectionTotals {
    let result = random_result(rng, election);
    let data_source_num = |n| match n {
        DataEntrySourceNumber::PollingStation(i) => i,
        DataEntrySourceNumber::SubCommittee(i) => i,
    };

    ElectionTotals {
        voters_counts: result.voters_counts,
        votes_counts: result.votes_counts,
        differences_counts: DifferencesTotals {
            more_ballots_count: random_sum_count(rng, data_sources),
            fewer_ballots_count: random_sum_count(rng, data_sources),
        },
        political_group_votes: result.political_group_votes,
        committee_specific: CommitteeSpecificTotals::GSB(GSBTotals::CSO(CSOInvestigations {
            admitted_voters_recounted: random_station_subset(rng, data_sources)
                .into_iter()
                .map(data_source_num)
                .collect(),
            investigated_other_reason: random_station_subset(rng, data_sources)
                .into_iter()
                .map(data_source_num)
                .collect(),
            ballots_recounted: random_station_subset(rng, data_sources)
                .into_iter()
                .map(data_source_num)
                .collect(),
        })),
    }
}

fn random_election_totals_gsb_dso(
    rng: &mut impl RngExt,
    election: &ElectionWithPoliticalGroups,
    data_sources: &[DataEntrySource],
) -> ElectionTotals {
    let result = random_result(rng, election);
    let data_source_num = |n| match n {
        DataEntrySourceNumber::PollingStation(i) => i,
        DataEntrySourceNumber::SubCommittee(i) => i,
    };

    ElectionTotals {
        voters_counts: result.voters_counts,
        votes_counts: result.votes_counts,
        differences_counts: DifferencesTotals {
            more_ballots_count: random_sum_count(rng, data_sources),
            fewer_ballots_count: random_sum_count(rng, data_sources),
        },
        political_group_votes: result.political_group_votes,
        committee_specific: CommitteeSpecificTotals::GSB(GSBTotals::DSO(DSOInvestigations {
            unaccounted_difference: random_station_subset(rng, data_sources)
                .into_iter()
                .map(data_source_num)
                .collect(),
            other_error: random_station_subset(rng, data_sources)
                .into_iter()
                .map(data_source_num)
                .collect(),
            corrected_results: random_station_subset(rng, data_sources)
                .into_iter()
                .map(data_source_num)
                .collect(),
        })),
    }
}

fn random_election_totals_hsb(
    rng: &mut impl RngExt,
    election: &ElectionWithPoliticalGroups,
    data_sources: &[DataEntrySource],
) -> ElectionTotals {
    let results = random_result(rng, election);
    ElectionTotals {
        voters_counts: results.voters_counts,
        votes_counts: results.votes_counts,
        differences_counts: DifferencesTotals {
            more_ballots_count: random_sum_count(rng, data_sources),
            fewer_ballots_count: random_sum_count(rng, data_sources),
        },
        political_group_votes: results.political_group_votes,
        committee_specific: CommitteeSpecificTotals::HSB {
            number_of_voters: rng.random_range(0..=10_000),
        },
    }
}

fn random_election_totals_csb(
    rng: &mut impl RngExt,
    election: &ElectionWithPoliticalGroups,
    data_sources: &[DataEntrySource],
    string_length: usize,
) -> ElectionTotalsCSB {
    let result = random_csb_result(rng, election, data_sources, string_length);
    ElectionTotalsCSB {
        number_of_voters: result.number_of_voters,
        voters_counts: result.voters_counts,
        votes_counts: result.votes_counts,
        differences_counts: DifferencesTotals {
            more_ballots_count: random_sum_count(rng, data_sources),
            fewer_ballots_count: random_sum_count(rng, data_sources),
        },
    }
}

fn random_investigation(
    rng: &mut impl RngExt,
    polling_station: &PollingStation,
    string_length: usize,
    none_where_possible: bool,
) -> PollingStationInvestigation {
    let corrected_result = rng.random_bool(0.5);

    PollingStationInvestigation {
        polling_station_id: polling_station.id,
        reason: random_string(rng, string_length),
        findings: random_string_option(rng, string_length, none_where_possible),
        corrected_results: random_option(rng, corrected_result, none_where_possible),
        data_entry_id: None,
    }
}

fn random_finished_investigation(
    rng: &mut impl RngExt,
    polling_station: &PollingStation,
    string_length: usize,
) -> PollingStationInvestigation {
    let corrected_results = rng.random_bool(0.5);

    PollingStationInvestigation {
        polling_station_id: polling_station.id,
        reason: random_string(rng, string_length),
        findings: Some(random_string(rng, string_length)),
        corrected_results: Some(corrected_results),
        data_entry_id: None,
    }
}

/// Edge values for (parties, candidates, string_length, none_where_possible)
const EDGE_VALUES: [(u32, u32, usize, bool); 6] = [
    (10, 10, 10, false),
    (0, 0, 10, false),
    (0, 10, 10, false),
    (1, 1, 10, true),
    (1, 1, 0, false),
    (1, 1, 0, true),
];

/// Minimum PDF size to consider the generated PDF valid
const MIN_PDF_SIZE: usize = 15_000;

async fn test_pdf(model: PdfModel) {
    let input = model.as_input_path_str();
    let result = match generate_pdf(PdfFileModel::new("file.pdf".to_string(), model)).await {
        Ok(r) => r,
        Err(e) => panic!("Error generating PDF for {input}: {e:?}"),
    };
    let len = result.buffer.len();
    assert!(
        result.buffer.len() > MIN_PDF_SIZE,
        "Incorrect PDF file size for {input}: {len}"
    );
}

#[test(tokio::test)]
async fn test_n_10_1() {
    use rand::SeedableRng;
    let mut rng = rand::rngs::StdRng::seed_from_u64(791397299);

    for election_category in ElectionCategory::VARIANTS {
        for (parties, candidates, string_length, none_where_possible) in EDGE_VALUES {
            let election = random_election(
                &mut rng,
                *election_category,
                CommitteeCategory::GSB,
                Some(VoteCountingMethod::DSO),
                parties,
                candidates,
                string_length,
                none_where_possible,
            );
            let polling_station =
                random_polling_station(&mut rng, string_length, none_where_possible);

            let model = PdfModel::ModelN10_1(Box::new(ModelN10_1Input {
                candidates_tables: CandidatesTables::new(&election).unwrap(),
                election: election.into(),
                polling_station,
            }));

            test_pdf(model).await;
        }
    }
}

#[test(tokio::test)]
async fn test_n_10_1_inlegvel() {
    use rand::SeedableRng;
    let mut rng = rand::rngs::StdRng::seed_from_u64(791397299);

    for election_category in ElectionCategory::VARIANTS {
        for (parties, candidates, string_length, none_where_possible) in EDGE_VALUES {
            let election = random_election(
                &mut rng,
                *election_category,
                CommitteeCategory::GSB,
                Some(VoteCountingMethod::DSO),
                parties,
                candidates,
                string_length,
                none_where_possible,
            );
            let polling_station =
                random_polling_station(&mut rng, string_length, none_where_possible);

            let model = PdfModel::ModelN10_1Inlegvel(Box::new(ModelN10_1InlegvelInput {
                election: election.into(),
                polling_station,
            }));

            test_pdf(model).await;
        }
    }
}

#[test(tokio::test)]
async fn test_n_10_2() {
    use rand::SeedableRng;
    let mut rng = rand::rngs::StdRng::seed_from_u64(791397299);

    for election_category in ElectionCategory::VARIANTS {
        for (parties, candidates, string_length, none_where_possible) in EDGE_VALUES {
            let election = random_election(
                &mut rng,
                *election_category,
                CommitteeCategory::GSB,
                Some(VoteCountingMethod::CSO),
                parties,
                candidates,
                string_length,
                none_where_possible,
            );
            let polling_station =
                random_polling_station(&mut rng, string_length, none_where_possible);

            let model = PdfModel::ModelN10_2(Box::new(ModelN10_2Input {
                election,
                polling_station,
            }));

            test_pdf(model).await;
        }
    }
}

#[test(tokio::test)]
async fn test_n_29_1() {
    use rand::SeedableRng;
    let mut rng = rand::rngs::StdRng::seed_from_u64(791397299);

    for (parties, candidates, string_length, none_where_possible) in EDGE_VALUES {
        let election = random_election(
            &mut rng,
            ElectionCategory::HouseOfRepresentatives,
            CommitteeCategory::NBSB,
            None,
            parties,
            candidates,
            string_length,
            none_where_possible,
        );
        let polling_station = random_postal_polling_station(&mut rng, string_length);

        let model = PdfModel::ModelN29_1(Box::new(ModelN29_1Input {
            election: election.into(),
            polling_station,
        }));

        test_pdf(model).await;
    }
}

#[test(tokio::test)]
async fn test_n_29_1_bijlage_1() {
    use rand::SeedableRng;
    let mut rng = rand::rngs::StdRng::seed_from_u64(791397299);

    for (parties, candidates, string_length, none_where_possible) in EDGE_VALUES {
        let election = random_election(
            &mut rng,
            ElectionCategory::HouseOfRepresentatives,
            CommitteeCategory::NBSB,
            None,
            parties,
            candidates,
            string_length,
            none_where_possible,
        );
        let polling_station = random_postal_polling_station(&mut rng, string_length);

        let model = PdfModel::ModelN29_1Bijlage1(Box::new(ModelN29_1Bijlage1Input {
            election: election.into(),
            polling_station,
        }));

        test_pdf(model).await;
    }
}

#[test(tokio::test)]
async fn test_n_29_2() {
    use rand::SeedableRng;
    let mut rng = rand::rngs::StdRng::seed_from_u64(791397299);

    for (parties, candidates, string_length, none_where_possible) in EDGE_VALUES {
        let election = random_election(
            &mut rng,
            ElectionCategory::HouseOfRepresentatives,
            CommitteeCategory::NBSB,
            None,
            parties,
            candidates,
            string_length,
            none_where_possible,
        );
        let polling_station = random_postal_polling_station(&mut rng, string_length);

        let model = PdfModel::ModelN29_2(Box::new(ModelN29_2Input {
            candidates_tables: CandidatesTables::new(&election).unwrap(),
            election: election.into(),
            polling_station,
        }));

        test_pdf(model).await;
    }
}

#[test(tokio::test)]
async fn test_n_29_2_bijlage_1() {
    use rand::SeedableRng;
    let mut rng = rand::rngs::StdRng::seed_from_u64(791397299);

    for (parties, candidates, string_length, none_where_possible) in EDGE_VALUES {
        let election = random_election(
            &mut rng,
            ElectionCategory::HouseOfRepresentatives,
            CommitteeCategory::NBSB,
            None,
            parties,
            candidates,
            string_length,
            none_where_possible,
        );
        let polling_station = random_postal_polling_station(&mut rng, string_length);

        let model = PdfModel::ModelN29_2Bijlage1(Box::new(ModelN29_2Bijlage1Input {
            election: election.into(),
            polling_station,
        }));

        test_pdf(model).await;
    }
}

#[test(tokio::test)]
async fn test_n_29_2_bijlage_2() {
    use rand::SeedableRng;
    let mut rng = rand::rngs::StdRng::seed_from_u64(791397299);

    for (parties, candidates, string_length, none_where_possible) in EDGE_VALUES {
        let election = random_election(
            &mut rng,
            ElectionCategory::HouseOfRepresentatives,
            CommitteeCategory::NBSB,
            None,
            parties,
            candidates,
            string_length,
            none_where_possible,
        );
        let polling_station = random_postal_polling_station(&mut rng, string_length);

        let model = PdfModel::ModelN29_2Bijlage2(Box::new(ModelN29_2Bijlage2Input {
            election: election.into(),
            polling_station,
        }));

        test_pdf(model).await;
    }
}

#[test(tokio::test)]
async fn test_na_14_1_versie_1() {
    use rand::SeedableRng;
    let mut rng = rand::rngs::StdRng::seed_from_u64(791397299);

    for election_category in ElectionCategory::VARIANTS {
        for (parties, candidates, string_length, none_where_possible) in EDGE_VALUES {
            let election = random_election(
                &mut rng,
                *election_category,
                CommitteeCategory::GSB,
                Some(VoteCountingMethod::DSO),
                parties,
                candidates,
                string_length,
                none_where_possible,
            );
            let polling_station =
                random_polling_station(&mut rng, string_length, none_where_possible);
            let committee_session = random_committee_session(&mut rng, election.id, string_length);

            let model = PdfModel::ModelNa14_1Versie1(Box::new(ModelNa14_1Versie1Input {
                candidates_tables: CandidatesTables::new(&election).unwrap(),
                committee_session,
                election: election.into(),
                polling_station,
            }));

            test_pdf(model).await;
        }
    }
}

#[test(tokio::test)]
async fn test_na_14_1_versie_2() {
    use rand::SeedableRng;
    let mut rng = rand::rngs::StdRng::seed_from_u64(791397299);

    for election_category in ElectionCategory::VARIANTS {
        for (parties, candidates, string_length, none_where_possible) in EDGE_VALUES {
            let election = random_election(
                &mut rng,
                *election_category,
                CommitteeCategory::GSB,
                Some(VoteCountingMethod::DSO),
                parties,
                candidates,
                string_length,
                none_where_possible,
            );
            let polling_station =
                random_polling_station(&mut rng, string_length, none_where_possible);
            let committee_session = random_committee_session(&mut rng, election.id, string_length);
            let investigation = random_investigation(
                &mut rng,
                &polling_station,
                string_length,
                none_where_possible,
            );
            let previous_results = random_result(&mut rng, &election);

            let model = PdfModel::ModelNa14_1Versie2(Box::new(ModelNa14_1Versie2Input {
                votes_tables: VotesTablesWithOnlyPreviousVotes::new(&election, &previous_results)
                    .unwrap(),
                previous_results: previous_results.into(),
                committee_session,
                election: election.into(),
                polling_station,
                investigation,
            }));

            test_pdf(model).await;
        }
    }
}

#[test(tokio::test)]
async fn test_na_14_2() {
    use rand::SeedableRng;
    let mut rng = rand::rngs::StdRng::seed_from_u64(791397299);

    for election_category in ElectionCategory::VARIANTS {
        for (parties, candidates, string_length, none_where_possible) in EDGE_VALUES {
            let election = random_election(
                &mut rng,
                *election_category,
                CommitteeCategory::GSB,
                Some(VoteCountingMethod::CSO),
                parties,
                candidates,
                string_length,
                none_where_possible,
            );
            let committee_session = random_committee_session(&mut rng, election.id, string_length);
            let previous_committee_session =
                random_committee_session(&mut rng, election.id, string_length);
            let polling_stations =
                random_polling_stations(&mut rng, string_length, none_where_possible);
            let data_sources = ps_as_first_data_entry_sources(&polling_stations);
            let previous_totals =
                random_election_totals_gsb_cso(&mut rng, &election, &data_sources);
            let totals = random_election_totals_gsb_cso(&mut rng, &election, &data_sources);

            let hash = random_string(&mut rng, 64);
            let creation_date_time = random_date_time(&mut rng)
                .format(DEFAULT_DATE_TIME_FORMAT)
                .to_string();

            let model = PdfModel::ModelNa14_2(Box::new(ModelNa14_2Input {
                votes_tables: VotesTablesWithPreviousVotes::new(
                    &election,
                    &totals,
                    &previous_totals,
                )
                .unwrap(),
                election: election.into(),
                previous_summary: (&previous_totals).into(),
                summary: (&totals).into(),
                committee_session,
                previous_committee_session,
                hash,
                creation_date_time,
            }));

            test_pdf(model).await;
        }
    }
}

#[test(tokio::test)]
async fn test_na_14_2_bijlage_1() {
    use rand::SeedableRng;
    let mut rng = rand::rngs::StdRng::seed_from_u64(791397299);

    for election_category in ElectionCategory::VARIANTS {
        for (parties, candidates, string_length, none_where_possible) in EDGE_VALUES {
            let election = random_election(
                &mut rng,
                *election_category,
                CommitteeCategory::GSB,
                Some(VoteCountingMethod::CSO),
                parties,
                candidates,
                string_length,
                none_where_possible,
            );
            let polling_station =
                random_polling_station(&mut rng, string_length, none_where_possible);
            let investigation = random_investigation(
                &mut rng,
                &polling_station,
                string_length,
                none_where_possible,
            );
            let previous_results = random_result(&mut rng, &election);

            let model = PdfModel::ModelNa14_2Bijlage1(Box::new(ModelNa14_2Bijlage1Input {
                votes_tables: VotesTablesWithOnlyPreviousVotes::new(&election, &previous_results)
                    .unwrap(),
                previous_results: previous_results.into(),
                election: election.into(),
                polling_station,
                investigation,
            }));

            test_pdf(model).await;
        }
    }
}

#[test(tokio::test)]
async fn test_na_31_1() {
    use rand::SeedableRng;
    let mut rng = rand::rngs::StdRng::seed_from_u64(791397299);

    for election_category in ElectionCategory::VARIANTS {
        for (parties, candidates, string_length, none_where_possible) in EDGE_VALUES {
            let election = random_election(
                &mut rng,
                *election_category,
                CommitteeCategory::GSB,
                Some(VoteCountingMethod::DSO),
                parties,
                candidates,
                string_length,
                none_where_possible,
            );
            let committee_session = random_committee_session(&mut rng, election.id, string_length);
            let polling_stations =
                random_polling_stations(&mut rng, string_length, none_where_possible);
            let data_sources = ps_as_first_data_entry_sources(&polling_stations);
            let totals = random_election_totals_gsb_dso(&mut rng, &election, &data_sources);
            let hash = random_string(&mut rng, 64);
            let creation_date_time = random_date_time(&mut rng)
                .format(DEFAULT_DATE_TIME_FORMAT)
                .to_string();

            let model = PdfModel::ModelNa31_1(Box::new(ModelNa31_1Input {
                votes_tables: VotesTables::new(&election, &totals).unwrap(),
                committee_session,
                election: election.into(),
                summary: (&totals).into(),
                polling_stations,
                polling_station_investigations: totals.dso_investigations().unwrap().clone(),
                hash,
                creation_date_time,
            }));

            test_pdf(model).await;
        }
    }
}

#[test(tokio::test)]
async fn test_na_31_1_inlegvel() {
    use rand::SeedableRng;
    let mut rng = rand::rngs::StdRng::seed_from_u64(791397299);

    for election_category in ElectionCategory::VARIANTS {
        for (parties, candidates, string_length, none_where_possible) in EDGE_VALUES {
            let election = random_election(
                &mut rng,
                *election_category,
                CommitteeCategory::GSB,
                Some(VoteCountingMethod::DSO),
                parties,
                candidates,
                string_length,
                none_where_possible,
            );

            let model = PdfModel::ModelNa31_1Inlegvel(Box::new(ModelNa31_1InlegvelInput {
                election: election.into(),
            }));

            test_pdf(model).await;
        }
    }
}

#[test(tokio::test)]
async fn test_na_31_2() {
    use rand::SeedableRng;
    let mut rng = rand::rngs::StdRng::seed_from_u64(791397299);

    for election_category in ElectionCategory::VARIANTS {
        for (parties, candidates, string_length, none_where_possible) in EDGE_VALUES {
            let election = random_election(
                &mut rng,
                *election_category,
                CommitteeCategory::GSB,
                Some(VoteCountingMethod::CSO),
                parties,
                candidates,
                string_length,
                none_where_possible,
            );
            let committee_session = random_committee_session(&mut rng, election.id, string_length);
            let polling_stations =
                random_polling_stations(&mut rng, string_length, none_where_possible);
            let data_sources = ps_as_first_data_entry_sources(&polling_stations);
            let totals = random_election_totals_gsb_cso(&mut rng, &election, &data_sources);
            let hash = random_string(&mut rng, 64);
            let creation_date_time = random_date_time(&mut rng)
                .format(DEFAULT_DATE_TIME_FORMAT)
                .to_string();

            let model = PdfModel::ModelNa31_2(Box::new(ModelNa31_2Input {
                votes_tables: VotesTables::new(&election, &totals).unwrap(),
                committee_session,
                election: election.into(),
                summary: (&totals).into(),
                polling_station_investigations: totals.cso_investigations().unwrap().clone(),
                polling_stations,
                hash,
                creation_date_time,
            }));

            test_pdf(model).await;
        }
    }
}

#[test(tokio::test)]
async fn test_na_31_2_bijlage_1() {
    use rand::SeedableRng;
    let mut rng = rand::rngs::StdRng::seed_from_u64(791397299);

    for election_category in ElectionCategory::VARIANTS {
        for (parties, candidates, string_length, none_where_possible) in EDGE_VALUES {
            let election = random_election(
                &mut rng,
                *election_category,
                CommitteeCategory::GSB,
                Some(VoteCountingMethod::CSO),
                parties,
                candidates,
                string_length,
                none_where_possible,
            );
            let polling_station =
                random_polling_station(&mut rng, string_length, none_where_possible);

            let model = PdfModel::ModelNa31_2Bijlage1(Box::new(ModelNa31_2Bijlage1Input {
                candidates_tables: CandidatesTables::new(&election).unwrap(),
                election: election.into(),
                polling_station,
            }));

            test_pdf(model).await;
        }
    }
}

#[test(tokio::test)]
async fn test_na_31_2_inlegvel() {
    use rand::SeedableRng;
    let mut rng = rand::rngs::StdRng::seed_from_u64(791397299);

    for election_category in ElectionCategory::VARIANTS {
        for (parties, candidates, string_length, none_where_possible) in EDGE_VALUES {
            let election = random_election(
                &mut rng,
                *election_category,
                CommitteeCategory::GSB,
                Some(VoteCountingMethod::CSO),
                parties,
                candidates,
                string_length,
                none_where_possible,
            );

            let model = PdfModel::ModelNa31_2Inlegvel(Box::new(ModelNa31_2InlegvelInput {
                election: election.into(),
            }));

            test_pdf(model).await;
        }
    }
}

#[test(tokio::test)]
async fn test_o_7() {
    use rand::SeedableRng;
    let mut rng = rand::rngs::StdRng::seed_from_u64(791397299);

    for (parties, candidates, string_length, none_where_possible) in EDGE_VALUES {
        let election = random_election(
            &mut rng,
            ElectionCategory::HouseOfRepresentatives,
            CommitteeCategory::HSB,
            None,
            parties,
            candidates,
            string_length,
            none_where_possible,
        );
        let committee_session = random_committee_session(&mut rng, election.id, string_length);
        let data_sources =
            random_gsb_sub_committee_data_entry_sources(&mut rng, string_length, election.category);
        let totals = random_election_totals_hsb(&mut rng, &election, &data_sources);
        let hash = random_string(&mut rng, 64);
        let creation_date_time = random_date_time(&mut rng)
            .format(DEFAULT_DATE_TIME_FORMAT)
            .to_string();

        let model = PdfModel::ModelO7(Box::new(ModelO7Input {
            votes_tables: VotesTables::new(&election, &totals).unwrap(),
            committee_session,
            election: election.into(),
            summary: (&totals).into(),
            hash,
            creation_date_time,
        }));

        test_pdf(model).await;
    }
}

#[test(tokio::test)]
async fn test_p_2a() {
    use rand::SeedableRng;
    let mut rng = rand::rngs::StdRng::seed_from_u64(791397299);

    for election_category in ElectionCategory::VARIANTS {
        for (parties, candidates, string_length, none_where_possible) in EDGE_VALUES {
            let election = random_election(
                &mut rng,
                *election_category,
                CommitteeCategory::GSB,
                None,
                parties,
                candidates,
                string_length,
                none_where_possible,
            );
            let committee_session = random_committee_session(&mut rng, election.id, string_length);
            let polling_stations =
                random_polling_stations(&mut rng, string_length, none_where_possible);

            let mut investigations = polling_stations
                .iter()
                .map(|polling_station| {
                    (
                        polling_station.clone(),
                        random_finished_investigation(&mut rng, polling_station, string_length),
                    )
                })
                .collect::<Vec<_>>();
            investigations.retain(|_| rng.random_bool(0.8));

            let model = PdfModel::ModelP2a(Box::new(ModelP2aInput {
                committee_session,
                election: election.into(),
                investigations,
            }));

            test_pdf(model).await;
        }
    }
}

#[test(tokio::test)]
async fn test_p_22_2() {
    use rand::SeedableRng;
    // Seed determined by a fair dice roll on random.org
    let mut rng = rand::rngs::StdRng::seed_from_u64(791397299);

    // We only test with values that have a possible apportionment outcome
    let (parties, candidates, string_length, none_where_possible) = (10, 10, 10, false);

    for election_category in [
        ElectionCategory::Municipal,
        ElectionCategory::WaterAuthority,
    ] {
        let election = random_election(
            &mut rng,
            election_category,
            CommitteeCategory::CSB,
            None,
            parties,
            candidates,
            string_length,
            none_where_possible,
        );
        let committee_session = random_committee_session(&mut rng, election.id, string_length);
        let data_sources =
            random_gsb_sub_committee_data_entry_sources(&mut rng, string_length, election_category);
        let totals_gsb = random_election_totals_gsb_cso(&mut rng, &election, &data_sources);
        let totals_csb =
            random_election_totals_csb(&mut rng, &election, &data_sources, string_length);

        let apportionment_input = ApportionmentInputData::new(
            election.number_of_seats,
            &totals_gsb.political_group_votes,
            &[],
            &[],
            &[],
        );
        let apportionment_result = apportionment::process(&apportionment_input);
        let Ok(ApportionmentOutput::Completed(apportionment)) = apportionment_result else {
            panic!("should be Completed");
        };

        let seat_assignment = map_seat_assignment(&apportionment.seat_assignment);
        let enriched_seat_assignment =
            EnrichedSeatAssignment::new(election.number_of_seats, &totals_csb, &seat_assignment)
                .unwrap();
        let candidate_nomination = map_candidate_nomination(
            &apportionment.candidate_nomination,
            &election.political_groups,
        );
        let enriched_candidate_nomination =
            EnrichedCandidateNomination::new(&election, &candidate_nomination).unwrap();
        let footnotes =
            ApportionmentFootnotes::new(&election.political_groups, &seat_assignment.steps)
                .unwrap();

        let hash = random_string(&mut rng, 64);
        let creation_date_time = random_date_time(&mut rng)
            .format(DEFAULT_DATE_TIME_FORMAT)
            .to_string();

        let model = PdfModel::ModelP22_2(Box::new(ModelP22_2Input {
            committee_session,
            election: election.into(),
            summary: totals_csb,
            footnotes,
            seat_assignment: enriched_seat_assignment,
            candidate_nomination: enriched_candidate_nomination,
            hash,
            creation_date_time,
        }));

        test_pdf(model).await;
    }
}

/// Regression test for #3669, "number must be positive" error from Typst.
/// This reproduces the issue with a large council GR election and zero votes cast.
#[test(tokio::test)]
async fn test_p_22_2_no_votes_cast_regression_3669() {
    use rand::SeedableRng;
    let mut rng = rand::rngs::StdRng::seed_from_u64(791397299);

    let (parties, candidates, string_length, none_where_possible) = (10, 10, 10, false);

    let mut election = random_election(
        &mut rng,
        ElectionCategory::Municipal,
        CommitteeCategory::CSB,
        None,
        parties,
        candidates,
        string_length,
        none_where_possible,
    );
    // Use large council so residual seats are distributed via the highest-averages method
    election.number_of_seats = 29;
    election.sub_category = ElectionSubCategory::GR2;

    let committee_session = random_committee_session(&mut rng, election.id, string_length);
    let data_sources =
        random_gsb_sub_committee_data_entry_sources(&mut rng, string_length, election.category);
    let totals_csb = random_election_totals_csb(&mut rng, &election, &data_sources, string_length);

    // Zero votes cast on any candidate/list
    let political_group_votes: Vec<PoliticalGroupCandidateVotes> = election
        .political_groups
        .iter()
        .map(|group| PoliticalGroupCandidateVotes {
            number: group.number,
            total: 0,
            candidate_votes: group
                .candidates
                .iter()
                .map(|candidate| CandidateVotes {
                    number: candidate.number,
                    votes: 0,
                })
                .collect(),
        })
        .collect();

    let apportionment_input = ApportionmentInputData::new(
        election.number_of_seats,
        &political_group_votes,
        &[],
        &[],
        &[],
    );
    let apportionment_result = apportionment::process(&apportionment_input);
    let Ok(ApportionmentOutput::Completed(apportionment)) = apportionment_result else {
        panic!("apportionment should be Completed");
    };

    let seat_assignment = map_seat_assignment(&apportionment.seat_assignment);
    assert!(
        seat_assignment.steps.is_empty(),
        "expected no seat assignment steps when zero votes are cast"
    );

    let enriched_seat_assignment =
        EnrichedSeatAssignment::new(election.number_of_seats, &totals_csb, &seat_assignment)
            .unwrap();
    let candidate_nomination = map_candidate_nomination(
        &apportionment.candidate_nomination,
        &election.political_groups,
    );
    let enriched_candidate_nomination =
        EnrichedCandidateNomination::new(&election, &candidate_nomination).unwrap();
    let footnotes =
        ApportionmentFootnotes::new(&election.political_groups, &seat_assignment.steps).unwrap();

    let hash = random_string(&mut rng, 64);
    let creation_date_time = random_date_time(&mut rng)
        .format(DEFAULT_DATE_TIME_FORMAT)
        .to_string();

    let model = PdfModel::ModelP22_2(Box::new(ModelP22_2Input {
        committee_session,
        election: election.into(),
        summary: totals_csb,
        footnotes,
        seat_assignment: enriched_seat_assignment,
        candidate_nomination: enriched_candidate_nomination,
        hash,
        creation_date_time,
    }));

    test_pdf(model).await;
}

#[test(tokio::test)]
async fn test_p_22_2_bijlage_1() {
    use rand::SeedableRng;
    let mut rng = rand::rngs::StdRng::seed_from_u64(791397299);

    for election_category in [
        ElectionCategory::Municipal,
        ElectionCategory::WaterAuthority,
    ] {
        for (parties, candidates, string_length, none_where_possible) in EDGE_VALUES {
            let election = random_election(
                &mut rng,
                election_category,
                CommitteeCategory::CSB,
                None,
                parties,
                candidates,
                string_length,
                none_where_possible,
            );
            let polling_stations =
                random_polling_stations(&mut rng, string_length, none_where_possible);
            let data_sources = ps_as_first_data_entry_sources(&polling_stations);
            let totals_gsb = random_election_totals_gsb_cso(&mut rng, &election, &data_sources);
            let votes_tables = VotesTables::new(&election, &totals_gsb).unwrap();
            let hash = random_string(&mut rng, 64);
            let creation_date_time = random_date_time(&mut rng)
                .format(DEFAULT_DATE_TIME_FORMAT)
                .to_string();

            let model = PdfModel::ModelP22_2Bijlage1(Box::new(ModelP22_2Bijlage1Input {
                election: election.into(),
                votes_tables,
                hash,
                creation_date_time,
            }));

            test_pdf(model).await;
        }
    }
}
