use chrono::{Datelike, Days, NaiveDate, TimeDelta};
use rand::{SeedableRng, rngs::StdRng, seq::IndexedRandom};
use sqlx::{SqliteConnection, SqlitePool};
use tracing::{info, warn};

use crate::{
    SqlitePoolExt,
    domain::{
        committee_session::{CommitteeSession, CommitteeSessionCreateRequest, CommitteeSessionId},
        committee_session_status::CommitteeSessionStatus,
        data_entry::{
            DataEntryId, DataEntryOrigin, DataEntrySource, DataEntryStatus, Definitive,
            FirstEntryFinalised,
        },
        election::{
            self, CandidateGender, CandidateNumber, CommitteeCategory, CommitteeDistrict,
            ElectionCategory, ElectionDomain, ElectionWithPoliticalGroups, NewElection, PGNumber,
            RegionCategory::ElectoralDistrict, RegionDetails, RegionKey, RegisteredPoliticalGroup,
            VoteCountingMethod,
        },
        field_path::FieldPath,
        polling_station::{PollingStation, PollingStationRequest, PollingStationType},
        results::{
            Results, VerifyModels,
            about_report::{AboutReport, ChecksAndCorrectionsPresent, CorrigendumPresent},
            bsb_differences_counts::BSBDifferencesCounts,
            bsb_results::BSBResults,
            checks_and_corrections::{ChecksAndCorrections, ReasonInvestigationOwnInitiative},
            common_polling_station_results::CommonPollingStationResults,
            counting_differences_polling_station::CountingDifferencesPollingStation,
            cso_first_session_results::CSOFirstSessionResults,
            differences_counts::{
                DifferenceCountsCompareVotesCastAdmittedVoters, DifferencesCounts,
            },
            dso_first_session_results::DSOFirstSessionResults,
            extra_investigation::ExtraInvestigation,
            gsb_differences_counts::GSBDifferencesCounts,
            gsb_results::GSBResults,
            political_group_candidate_votes::{CandidateVotes, PoliticalGroupCandidateVotes},
            political_group_total_votes::PoliticalGroupTotalVotes,
            voters_counts::VotersCounts,
            votes_counts::VotesCounts,
            yes_no::YesNo,
        },
        sub_committee::{NewSubCommittee, SubCommitteeFirstSession},
        validate::Validate,
    },
    repository::{
        committee_session_repo,
        data_entry_repo::{self, list_results_for_committee_session},
        election_repo, polling_station_repo,
        user_repo::UserId,
    },
    service::create_sub_committee,
    test_data_gen::{GenerateElectionArgs, RandomRange, error::GenerateError},
};

#[derive(Debug)]
pub struct CreateTestElectionResult {
    pub election: ElectionWithPoliticalGroups,
    pub committee_session: CommitteeSession,
    pub polling_stations: Vec<PollingStation>,
    pub results: Vec<(DataEntrySource, Results)>,
    pub data_entry_completed: bool,
}

/// Generate GSB data entries and return whether data entry is completed
async fn generate_gsb_data_entries(
    conn: &mut SqliteConnection,
    rng: &mut StdRng,
    args: &GenerateElectionArgs,
    committee_session: &CommitteeSession,
    election: &ElectionWithPoliticalGroups,
    polling_stations: &[(PollingStation, DataEntryId)],
) -> Result<bool, GenerateError> {
    committee_session_repo::change_status(
        conn,
        committee_session.id,
        CommitteeSessionStatus::DataEntry,
    )
    .await?;

    let (_, second_entries) =
        generate_gsb_nbsb_data_entry(election, polling_stations, rng, conn, args).await;
    Ok(second_entries == polling_stations.len())
}

/// Generate NBSB data entries and return whether data entry is completed
async fn generate_nbsb_data_entries(
    conn: &mut SqliteConnection,
    rng: &mut StdRng,
    args: &GenerateElectionArgs,
    committee_session: &CommitteeSession,
    election: &ElectionWithPoliticalGroups,
    polling_stations: &[(PollingStation, DataEntryId)],
) -> Result<bool, GenerateError> {
    committee_session_repo::change_status(
        conn,
        committee_session.id,
        CommitteeSessionStatus::DataEntry,
    )
    .await?;

    let (_, second_entries) =
        generate_gsb_nbsb_data_entry(election, polling_stations, rng, conn, args).await;
    Ok(second_entries == polling_stations.len())
}

/// Generate HSB and CSB data entries and return whether data entry is completed
async fn generate_hsb_csb_data_entries(
    conn: &mut SqliteConnection,
    rng: &mut impl rand::RngExt,
    args: &GenerateElectionArgs,
    sub_committee_first_session: SubCommitteeFirstSession,
    election: &ElectionWithPoliticalGroups,
    votes: Option<Vec<Vec<u32>>>,
) -> Result<bool, GenerateError> {
    committee_session_repo::change_status(
        conn,
        sub_committee_first_session.committee_session_id,
        CommitteeSessionStatus::DataEntry,
    )
    .await?;

    let (_, second_entries) = generate_hsb_csb_data_entry(
        election,
        sub_committee_first_session,
        rng,
        conn,
        args,
        votes,
    )
    .await;
    Ok(second_entries > 0)
}

/// Create GSB subcommittees (with data entries if requested) and return whether data entry is completed
async fn generate_gsbs(
    rng: &mut impl rand::RngExt,
    tx: &mut SqliteConnection,
    args: &GenerateElectionArgs,
    committee_session_id: CommitteeSessionId,
    election: &ElectionWithPoliticalGroups,
    votes: Option<Vec<Vec<u32>>>,
) -> Result<bool, GenerateError> {
    // We need at least one GSB
    let gsbs = rng.random_range(args.gsbs.clone()).max(1);
    let mut data_entry_completes = Vec::new();
    for number in 1..=gsbs {
        let name = super::data::locality(rng).to_string();
        data_entry_completes.push(
            generate_hsb_csb_sub_committee(
                tx,
                rng,
                args,
                committee_session_id,
                NewSubCommittee {
                    number,
                    name: name.clone(),
                    category: CommitteeCategory::GSB,
                    authority_id: format!("{:0>4}", number),
                    authority_name: name,
                },
                election,
                votes.clone(),
            )
            .await?,
        );
    }
    Ok(!data_entry_completes.contains(&false))
}

async fn generate_hsb_csb_sub_committee(
    conn: &mut SqliteConnection,
    rng: &mut impl rand::RngExt,
    args: &GenerateElectionArgs,
    committee_session_id: CommitteeSessionId,
    subcommittee: NewSubCommittee,
    election: &ElectionWithPoliticalGroups,
    votes: Option<Vec<Vec<u32>>>,
) -> Result<bool, GenerateError> {
    let sub_committee_first_session =
        create_sub_committee(conn, committee_session_id, subcommittee).await?;

    if args.with_data_entry {
        generate_hsb_csb_data_entries(
            conn,
            rng,
            args,
            sub_committee_first_session,
            election,
            votes,
        )
        .await
    } else {
        Ok(false)
    }
}

/// Generate polling stations and data entries for a GSB election
async fn generate_gsb_election_data(
    rng: &mut StdRng,
    tx: &mut SqliteConnection,
    args: &GenerateElectionArgs,
    committee_session: &mut CommitteeSession,
    election: &ElectionWithPoliticalGroups,
) -> Result<(Vec<PollingStation>, bool), GenerateError> {
    let polling_stations_with_ids = generate_polling_stations(rng, election, tx, args).await;

    if !polling_stations_with_ids.is_empty() {
        *committee_session = committee_session_repo::change_status(
            tx,
            committee_session.id,
            CommitteeSessionStatus::InPreparation,
        )
        .await?;
    }

    let data_entry_completed = if args.with_data_entry && !polling_stations_with_ids.is_empty() {
        generate_gsb_data_entries(
            tx,
            rng,
            args,
            committee_session,
            election,
            &polling_stations_with_ids,
        )
        .await?
    } else {
        false
    };

    let polling_stations = polling_stations_with_ids
        .into_iter()
        .map(|(ps, _)| ps)
        .collect();
    Ok((polling_stations, data_entry_completed))
}

/// Generate polling stations and data entries for an NBSB election
async fn generate_nbsb_election_data(
    rng: &mut StdRng,
    tx: &mut SqliteConnection,
    args: &GenerateElectionArgs,
    committee_session: &mut CommitteeSession,
    election: &ElectionWithPoliticalGroups,
) -> Result<(Vec<PollingStation>, bool), GenerateError> {
    match election.category {
        ElectionCategory::Municipal => Err(GenerateError::unsupported(
            "NBSB voor Gemeenteraadsverkiezing bestaat niet",
        )),
        ElectionCategory::WaterAuthority => Err(GenerateError::unsupported(
            "NBSB voor Waterschapsverkiezing bestaat niet",
        )),
        ElectionCategory::Provincial => Err(GenerateError::unsupported(
            "NBSB voor Provinciale Statenverkiezing bestaat niet",
        )),
        ElectionCategory::HouseOfRepresentatives => {
            let polling_stations_with_ids =
                generate_postal_polling_stations(rng, election, tx).await;

            if !polling_stations_with_ids.is_empty() {
                *committee_session = committee_session_repo::change_status(
                    tx,
                    committee_session.id,
                    CommitteeSessionStatus::InPreparation,
                )
                .await?;
            }

            let data_entry_completed =
                if args.with_data_entry && !polling_stations_with_ids.is_empty() {
                    generate_nbsb_data_entries(
                        tx,
                        rng,
                        args,
                        committee_session,
                        election,
                        &polling_stations_with_ids,
                    )
                    .await?
                } else {
                    false
                };

            let polling_stations = polling_stations_with_ids
                .into_iter()
                .map(|(ps, _)| ps)
                .collect();
            Ok((polling_stations, data_entry_completed))
        }
    }
}

/// Set the committee session status of an HSB or CSB election to match the data entry progress
async fn set_status_from_data_entry(
    tx: &mut SqliteConnection,
    args: &GenerateElectionArgs,
    committee_session: &mut CommitteeSession,
    data_entry_complete: bool,
) -> Result<(), GenerateError> {
    let new_status = match (args.with_data_entry, data_entry_complete) {
        (true, true) => CommitteeSessionStatus::Completed,
        (true, false) => CommitteeSessionStatus::DataEntry,
        (false, _) => CommitteeSessionStatus::InPreparation,
    };

    *committee_session =
        committee_session_repo::change_status(tx, committee_session.id, new_status).await?;
    Ok(())
}

/// Create the GSB subcommittees for an HSB election, optionally with data entries,
/// and set the committee session status to match the data entry progress
async fn generate_hsb_election_data(
    rng: &mut impl rand::RngExt,
    tx: &mut SqliteConnection,
    args: &GenerateElectionArgs,
    committee_session: &mut CommitteeSession,
    election: &ElectionWithPoliticalGroups,
    votes: Option<Vec<Vec<u32>>>,
) -> Result<(Vec<PollingStation>, bool), GenerateError> {
    let data_entry_complete = match election.category {
        ElectionCategory::Municipal => {
            return Err(GenerateError::unsupported(
                "HSB voor Gemeenteraadsverkiezing bestaat niet",
            ));
        }
        ElectionCategory::WaterAuthority => {
            return Err(GenerateError::unsupported(
                "HSB voor Waterschapsverkiezing bestaat niet",
            ));
        }
        ElectionCategory::Provincial => {
            return Err(GenerateError::unsupported(
                "HSB voor Provinciale Statenverkiezing wordt nog niet ondersteund",
            ));
        }
        ElectionCategory::HouseOfRepresentatives => {
            generate_gsbs(rng, tx, args, committee_session.id, election, votes).await?
        }
    };

    set_status_from_data_entry(tx, args, committee_session, data_entry_complete).await?;
    Ok((Vec::new(), data_entry_complete))
}

/// Create the subcommittee(s) for a CSB election, optionally with data entries,
/// and set the committee session status to match the data entry progress
async fn generate_csb_election_data(
    rng: &mut impl rand::RngExt,
    tx: &mut SqliteConnection,
    args: &GenerateElectionArgs,
    committee_session: &mut CommitteeSession,
    election: &ElectionWithPoliticalGroups,
    votes: Option<Vec<Vec<u32>>>,
) -> Result<(Vec<PollingStation>, bool), GenerateError> {
    let data_entry_complete = match election.category {
        ElectionCategory::Municipal => {
            let number = election
                .domain
                .as_ref()
                .expect("Municipal elections should have a domain")
                .id
                .as_ref()
                .expect("Municipal elections should have a domain id")
                .parse()
                .expect("domain_id should be numeric");
            generate_hsb_csb_sub_committee(
                tx,
                rng,
                args,
                committee_session.id,
                NewSubCommittee {
                    number,
                    name: election.location.clone(),
                    category: CommitteeCategory::GSB,
                    authority_id: format!("{:0>4}", number),
                    authority_name: election.location.clone(),
                },
                election,
                votes,
            )
            .await?
        }
        ElectionCategory::WaterAuthority => {
            generate_gsbs(rng, tx, args, committee_session.id, election, votes).await?
        }
        ElectionCategory::Provincial => {
            return Err(GenerateError::unsupported(
                "CSB voor Provinciale Statenverkiezing wordt nog niet ondersteund",
            ));
        }
        ElectionCategory::HouseOfRepresentatives => {
            return Err(GenerateError::unsupported(
                "CSB voor Tweede Kamerverkiezing wordt nog niet ondersteund",
            ));
        }
    };

    set_status_from_data_entry(tx, args, committee_session, data_entry_complete).await?;
    Ok((Vec::new(), data_entry_complete))
}

#[expect(clippy::too_many_lines)]
pub async fn create_test_election(
    args: &GenerateElectionArgs,
    pool: &SqlitePool,
    votes: Option<Vec<Vec<u32>>>,
) -> Result<CreateTestElectionResult, GenerateError> {
    let mut rng = StdRng::from_rng(&mut rand::rng());

    let mut tx = pool.begin_immediate().await?;

    // generate and store the election
    let election =
        election_repo::create(&mut tx, generate_election(&mut rng, args, votes.as_ref())).await?;

    // generate the committee session for the election
    let mut committee_session = committee_session_repo::create(
        &mut tx,
        CommitteeSessionCreateRequest {
            number: 1,
            election_id: election.id,
        },
    )
    .await?;

    let (polling_stations, data_entry_completed) = match args.committee_category {
        CommitteeCategory::GSB => {
            generate_gsb_election_data(&mut rng, &mut tx, args, &mut committee_session, &election)
                .await?
        }
        CommitteeCategory::HSB => {
            generate_hsb_election_data(
                &mut rng,
                &mut tx,
                args,
                &mut committee_session,
                &election,
                votes,
            )
            .await?
        }
        CommitteeCategory::NBSB => {
            generate_nbsb_election_data(&mut rng, &mut tx, args, &mut committee_session, &election)
                .await?
        }
        CommitteeCategory::CSB => {
            generate_csb_election_data(
                &mut rng,
                &mut tx,
                args,
                &mut committee_session,
                &election,
                votes,
            )
            .await?
        }
    };

    info!(
        "Election generated with:\nelection id: {}\nelection name: '{}'\ncommittee category: '{}'\ncounting method: {:?}\nelection category: '{}'",
        election.id,
        election.name,
        election.committee_category,
        election.counting_method,
        election.category,
    );

    let results = if data_entry_completed {
        list_results_for_committee_session(&mut tx, committee_session.id).await?
    } else {
        vec![]
    };
    results
        .verify_models(&election, &committee_session)
        .expect("Results model should match election and committee session");

    tx.commit().await?;

    Ok(CreateTestElectionResult {
        election,
        committee_session,
        polling_stations,
        results,
        data_entry_completed,
    })
}

fn format_election_name(
    rng: &mut impl rand::RngExt,
    election_category: ElectionCategory,
    domain_name: Option<String>,
    year: i32,
) -> String {
    let (election_type, election_locality) = match election_category {
        ElectionCategory::Municipal => ("Gemeenteraad", domain_name),
        ElectionCategory::Provincial => ("Provinciale Staten", domain_name),
        ElectionCategory::WaterAuthority => (
            *["Waterschap", "Hoogheemraadschap"]
                .choose(rng)
                .expect("Missing test data"),
            domain_name,
        ),
        ElectionCategory::HouseOfRepresentatives => ("Tweede Kamer", domain_name),
    };
    if let Some(locality) = election_locality {
        format!("{election_type} {locality} {year}")
    } else {
        format!("{election_type} {year}")
    }
}

/// Generate a random election using the limits from args.
#[expect(clippy::too_many_lines)]
fn generate_election(
    rng: &mut impl rand::RngExt,
    args: &GenerateElectionArgs,
    votes: Option<&Vec<Vec<u32>>>,
) -> NewElection {
    // start by generating the political groups
    let mut political_groups = vec![];
    let num_political_groups = rng.random_range(args.political_groups.clone());
    info!("Generating {num_political_groups} political groups");

    for i in 0..num_political_groups {
        if let Some(v) = votes {
            let candidates_per_group =
                u32::try_from(v.get(i as usize).expect("should exist in votes").len())
                    .expect("length should fit in u32");
            let mut args = args.clone();
            args.candidates_per_group = RandomRange(candidates_per_group..candidates_per_group + 1);
            political_groups.push(generate_political_party(rng, PGNumber::from(i + 1), &args));
        } else {
            political_groups.push(generate_political_party(rng, PGNumber::from(i + 1), args));
        }
    }

    // generate a nomination date, and an election date not too long afterward
    let nomination_date = super::data::date_between(
        rng,
        NaiveDate::from_ymd_opt(2020, 1, 1).expect("Invalid date"),
        NaiveDate::from_ymd_opt(2040, 1, 1).expect("Invalid date"),
    );
    let election_date =
        super::data::date_between(rng, nomination_date, nomination_date + Days::new(63));

    let category = args.election_category.to_eml_code();
    let year = election_date.year();
    let domain = match args.election_category {
        ElectionCategory::Municipal => Some(ElectionDomain {
            id: Some(super::data::domain_id(rng)),
            name: super::data::locality(rng).to_owned(),
        }),
        ElectionCategory::Provincial => Some(ElectionDomain {
            id: None,
            name: super::data::province(rng).to_owned(),
        }),
        ElectionCategory::WaterAuthority => Some(ElectionDomain {
            id: Some(rng.random_range(1..23).to_string()),
            name: super::data::water_authority(rng).to_owned(),
        }),
        ElectionCategory::HouseOfRepresentatives => None,
    };

    let mut official_name = format_election_name(
        rng,
        args.election_category,
        if let Some(domain) = domain.clone() {
            Some(domain.name)
        } else {
            None
        },
        year,
    );
    // use the previous data to generate some identifiers and names
    let name: String = args
        .custom_name
        .clone()
        .unwrap_or_else(|| official_name.clone());
    let election_id = match args.election_category {
        ElectionCategory::HouseOfRepresentatives => format!("{category}{year}"),
        ElectionCategory::Municipal
        | ElectionCategory::Provincial
        | ElectionCategory::WaterAuthority => {
            let cleaned_up_locality = &domain
                .clone()
                .expect("Domain name should exist for non country wide election")
                .name
                .replace(" ", "_")
                .replace("'", "");
            format!("{category}{year}_{cleaned_up_locality}")
        }
    };
    let mut seats_range = args.seats.clone();
    match args.election_category {
        ElectionCategory::Municipal
        | ElectionCategory::Provincial
        | ElectionCategory::HouseOfRepresentatives => {
            official_name =
                official_name.replace("Tweede Kamer", "Tweede Kamer der Staten-Generaal");
        }
        ElectionCategory::WaterAuthority => {
            let mut chars = official_name.chars();
            let lowercased_name = match chars.next() {
                Some(first) => first.to_lowercase().chain(chars).collect(),
                None => String::new(),
            };
            official_name = format!("Algemeen bestuur van het {}", lowercased_name);
            // Water Authority number of seats should be >= 19 and <= 30
            let start = seats_range.0.start.clamp(19, 30);
            let end = seats_range.0.end.clamp(start + 1, 31);
            seats_range = RandomRange(start..end);
        }
    }

    info!("Election has name '{name}'");

    let number_of_seats = match args.election_category {
        ElectionCategory::HouseOfRepresentatives => 150,
        ElectionCategory::Municipal
        | ElectionCategory::Provincial
        | ElectionCategory::WaterAuthority => rng.random_range(seats_range),
    };

    let counting_method = match args.committee_category {
        CommitteeCategory::GSB => Some(args.counting_method.unwrap_or(VoteCountingMethod::CSO)),
        CommitteeCategory::CSB | CommitteeCategory::HSB | CommitteeCategory::NBSB => {
            if args.counting_method.is_some() {
                warn!("ignoring counting method: only applies to committee category GSB");
            }
            None
        }
    };

    let is_municipal = match args.election_category {
        ElectionCategory::Municipal => true,
        ElectionCategory::HouseOfRepresentatives
        | ElectionCategory::Provincial
        | ElectionCategory::WaterAuthority => false,
    };

    let authority_name = if is_municipal || args.committee_category == CommitteeCategory::CSB {
        if let Some(domain) = domain.clone() {
            // municipalities and CSB committees take the authority name from the domain
            domain.name
        } else {
            // except TK CSB committees, because then the authority name is "De Kiesraad"
            "De Kiesraad".to_string()
        }
    } else if args.committee_category == CommitteeCategory::NBSB {
        "NBSB".to_string()
    } else {
        // for GSBs we use another locality
        super::data::locality(rng).to_owned()
    };
    let district_number = rng.random_range(1..=20);
    // and put it all in the struct (generating some additional fields where needed)
    NewElection {
        name: name.clone(),
        official_name,
        committee_category: args.committee_category,
        counting_method,
        authority_id: match args.committee_category {
            CommitteeCategory::CSB => "CSB".to_string(),
            CommitteeCategory::HSB => format!("HSB{}", district_number),
            CommitteeCategory::NBSB => "9010".to_string(),
            CommitteeCategory::GSB => {
                if is_municipal {
                    domain
                        .clone()
                        .expect("Domain should exist for municipal election")
                        .id
                        .as_ref()
                        .expect("Domain ID should exist for municipal election")
                        .clone()
                } else {
                    // GSBs don't take the authority id from their main election unless it is a municipal election
                    super::data::domain_id(rng)
                }
            }
        },
        authority_name: authority_name.clone(),
        authority_region: authority_name.clone(),
        district: match args.election_category {
            ElectionCategory::HouseOfRepresentatives => {
                CommitteeDistrict::Specific(RegionDetails {
                    name: authority_name.clone(),
                    key: RegionKey {
                        category: ElectoralDistrict,
                        number: Some(district_number),
                    },
                    roman_numerals: false,
                    frisian_export_allowed: rng.random_bool(0.5),
                    superior_region_key: None,
                })
            }
            ElectionCategory::Municipal
            | ElectionCategory::Provincial
            | ElectionCategory::WaterAuthority => CommitteeDistrict::None,
        },
        domain,
        election_id,
        location: authority_name,
        category: args.election_category,
        sub_category: args.election_category.sub_category(number_of_seats),
        number_of_seats,
        number_of_voters: if args.committee_category == CommitteeCategory::GSB
            || args.committee_category == CommitteeCategory::NBSB
        {
            rng.random_range(args.voters.clone())
        } else {
            // only relevant for GSB and NBSB, so set to default value for MaxVotes in EML_NL
            1
        },
        election_date,
        nomination_date,
        political_groups,
    }
}

/// Generate a single political party using the limits from args
fn generate_political_party(
    rng: &mut impl rand::RngExt,
    pg_number: PGNumber,
    args: &GenerateElectionArgs,
) -> RegisteredPoliticalGroup {
    let mut candidates = vec![];
    let has_first_name = rng.random_ratio(1, 2);

    for i in 0..rng.random_range(args.candidates_per_group.clone()) {
        // sometimes first names are omitted
        let first_name = if has_first_name {
            Some(super::data::first_name(rng).to_owned())
        } else {
            None
        };

        // initials are required, but if a first name is known, base initials on that
        let initials = super::data::initials(rng, first_name.as_deref());
        let (prefix, last_name) = super::data::last_name(rng);
        candidates.push(election::Candidate {
            number: CandidateNumber::from(i + 1),
            initials,
            first_name,
            last_name_prefix: prefix.map(ToOwned::to_owned),
            last_name: last_name.to_owned(),
            locality: super::data::locality(rng).to_owned(),
            country_code: None,
            gender: [
                CandidateGender::Male,
                CandidateGender::Female,
                CandidateGender::X,
            ]
            .choose(rng)
            .copied(),
        })
    }

    // Include some unnamed political groups.
    let registered_name = if rng.random_ratio(1, 5) {
        String::new()
    } else {
        super::data::political_group_name(rng)
    };

    RegisteredPoliticalGroup {
        number: pg_number,
        registered_name,
        candidates,
    }
}

/// Generate the polling stations for the given election using the limits from args.
/// Returns each polling station together with its data entry id.
async fn generate_polling_stations(
    rng: &mut impl rand::RngExt,
    election: &ElectionWithPoliticalGroups,
    conn: &mut SqliteConnection,
    args: &GenerateElectionArgs,
) -> Vec<(PollingStation, DataEntryId)> {
    let number_of_ps = rng.random_range(args.polling_stations.clone());
    info!("Generating {number_of_ps} polling stations for election");

    let mut polling_stations = vec![];
    let mut remaining_voters = election.number_of_voters;
    for i in 1..=number_of_ps {
        // compute a some somewhat distributed number of voters for each polling station
        let remaining_ps = number_of_ps - i + 1;
        let ps_num_voters = if remaining_ps == 1 {
            remaining_voters
        } else {
            let sample_voters = remaining_voters / remaining_ps;
            #[expect(clippy::cast_possible_truncation)]
            let min_sample_voters = (sample_voters as f64 * 0.9) as u32;
            #[expect(clippy::cast_possible_truncation)]
            let max_sample_voters = (sample_voters as f64 * 1.1) as u32;
            rng.random_range(min_sample_voters..=max_sample_voters)
        };
        remaining_voters -= ps_num_voters;

        let ps_id = polling_station_repo::create(
            conn,
            election.id,
            PollingStationRequest {
                name: super::data::polling_station_name(rng),
                number: Some(i),
                number_of_voters: Some(ps_num_voters),
                polling_station_type: Some(PollingStationType::FixedLocation),
                address: super::data::address(rng),
                postal_code: super::data::postal_code(rng),
                locality: super::data::locality(rng).to_owned(),
            },
        )
        .await
        .expect("Failed to create polling station");
        let data_entry_id = polling_station_repo::create_data_entry(conn, ps_id)
            .await
            .expect("Data entry should be created");
        let ps = polling_station_repo::get(conn, ps_id)
            .await
            .expect("Failed to get polling station");
        polling_stations.push((ps.into_polling_station(), data_entry_id));
    }

    polling_stations
}

async fn generate_postal_polling_stations(
    rng: &mut impl rand::RngExt,
    election: &ElectionWithPoliticalGroups,
    conn: &mut SqliteConnection,
) -> Vec<(PollingStation, DataEntryId)> {
    let number_of_ps: u32 = u32::try_from(super::data::POSTAL_POLLING_STATION_NAMES.len())
        .expect("Conversion should work");
    let mut polling_stations = vec![];
    let mut remaining_voters = election.number_of_voters;
    for i in 1..=number_of_ps {
        // compute a some somewhat distributed number of voters for each polling station
        let remaining_ps = number_of_ps - i + 1;
        let ps_num_voters = if remaining_ps == 1 {
            remaining_voters
        } else {
            let sample_voters = remaining_voters / remaining_ps;
            #[expect(clippy::cast_possible_truncation)]
            let min_sample_voters = (sample_voters as f64 * 0.9) as u32;
            #[expect(clippy::cast_possible_truncation)]
            let max_sample_voters = (sample_voters as f64 * 1.1) as u32;
            rng.random_range(min_sample_voters..=max_sample_voters)
        };
        remaining_voters -= ps_num_voters;

        let ps_id = polling_station_repo::create(
            conn,
            election.id,
            PollingStationRequest {
                name: super::data::postal_polling_station_name(
                    usize::try_from(i - 1).expect("Conversion should work"),
                ),
                number: Some(i),
                number_of_voters: None,
                polling_station_type: None,
                address: "".to_string(),
                postal_code: "".to_string(),
                locality: "".to_string(),
            },
        )
        .await
        .expect("Failed to create postal polling station");
        let data_entry_id = polling_station_repo::create_data_entry(conn, ps_id)
            .await
            .expect("Data entry should be created");
        let ps = polling_station_repo::get(conn, ps_id)
            .await
            .expect("Failed to get postal polling station");
        polling_stations.push((ps.into_polling_station(), data_entry_id));
    }

    polling_stations
}

/// Generate and store data entries for the given election based on arguments
#[expect(clippy::too_many_lines)]
async fn generate_gsb_nbsb_data_entry(
    election: &ElectionWithPoliticalGroups,
    polling_stations: &[(PollingStation, DataEntryId)],
    rng: &mut impl rand::RngExt,
    conn: &mut SqliteConnection,
    args: &GenerateElectionArgs,
) -> (usize, usize) {
    info!(
        "Generating data entries for {} election",
        election.committee_category
    );

    let now = chrono::Utc::now();
    let first_entry_chance = rng.random_range(args.first_data_entry.clone()).min(100);
    let second_entry_chance = rng.random_range(args.second_data_entry.clone()).min(100);

    let group_slope =
        rng.random_range(args.political_group_distribution_slope.clone()) as f64 / 1000.0;
    let group_weights =
        distribute_power_law_weights(rng, election.political_groups.len(), group_slope);

    let mut generated_first_entries = 0;
    let mut generated_second_entries = 0;

    for (ps, data_entry_id) in polling_stations {
        if rng.random_ratio(first_entry_chance, 100) {
            let ts = super::data::datetime_around(rng, now, TimeDelta::hours(-24));

            // extract number of voters from polling station, or generate some approx default
            let voters_available = ps.number_of_voters.unwrap_or_else(|| {
                election.number_of_voters / u32::try_from(polling_stations.len()).expect(
                    "Failed to convert polling station length to u32 for voter count estimation",
                )
            });

            // number of voters that actually came and voted
            let turnout = rng.random_range(args.turnout.clone());
            let number_of_votes = (voters_available * turnout) / 100;

            let candidate_slope =
                rng.random_range(args.candidate_distribution_slope.clone()) as f64 / 1000.0;
            let results = generate_results(
                rng,
                election,
                0,
                number_of_votes,
                &group_weights,
                candidate_slope,
            );

            // Validate the generated results to catch issues early
            let finalised_with_warnings =
                match results.validate(election, &FieldPath::new("data".to_string())) {
                    Ok(vr) => {
                        if vr.has_errors() {
                            panic!(
                                "Generated invalid results for polling station {}: {:?}",
                                ps.number, vr.errors
                            );
                        }
                        vr.has_warnings()
                    }
                    Err(e) => {
                        panic!(
                            "Failed to validate generated results for polling station {}: {}",
                            ps.number, e
                        );
                    }
                };

            let first_entry_user_id: UserId = match election.committee_category {
                CommitteeCategory::GSB => UserId::from(5),
                CommitteeCategory::NBSB => UserId::from(17),
                CommitteeCategory::HSB => {
                    unreachable!("HSB data entries are generated by generate_hsb_csb_data_entry")
                }
                CommitteeCategory::CSB => {
                    unreachable!("CSB data entries are generated by generate_hsb_csb_data_entry")
                }
            };
            if rng.random_ratio(second_entry_chance, 100) {
                let second_entry_user_id: UserId = match election.committee_category {
                    CommitteeCategory::GSB => UserId::from(6),
                    CommitteeCategory::NBSB => UserId::from(18),
                    CommitteeCategory::HSB => {
                        unreachable!(
                            "HSB data entries are generated by generate_hsb_csb_data_entry"
                        )
                    }
                    CommitteeCategory::CSB => {
                        unreachable!(
                            "CSB data entries are generated by generate_hsb_csb_data_entry"
                        )
                    }
                };
                // generate a definitive data entry
                let state = DataEntryStatus::Definitive(Definitive {
                    first_entry_origin: DataEntryOrigin::Typist(first_entry_user_id), // first typist from users in fixtures
                    second_entry_user_id, // second typist from users in fixtures
                    finished_at: ts,
                    finalised_with_warnings,
                    results: results.clone(),
                });

                data_entry_repo::update(conn, *data_entry_id, &state)
                    .await
                    .expect("Could not create definitive data entry");
                generated_second_entries += 1;
            } else {
                // generate only a first data entry
                let state = DataEntryStatus::FirstEntryFinalised(FirstEntryFinalised {
                    first_entry_origin: DataEntryOrigin::Typist(first_entry_user_id), // first typist from users in fixtures
                    finalised_first_entry: results.clone(),
                    first_entry_finished_at: ts,
                    finalised_with_warnings,
                });
                data_entry_repo::update(conn, *data_entry_id, &state)
                    .await
                    .expect("Could not create first data entry");
                generated_first_entries += 1;
            };
        }
    }
    (generated_first_entries, generated_second_entries)
}

/// Generate and store data entries for the given election based on arguments
#[expect(clippy::too_many_lines)]
async fn generate_hsb_csb_data_entry(
    election: &ElectionWithPoliticalGroups,
    sub_committee_first_session: SubCommitteeFirstSession,
    rng: &mut impl rand::RngExt,
    conn: &mut SqliteConnection,
    args: &GenerateElectionArgs,
    votes: Option<Vec<Vec<u32>>>,
) -> (usize, usize) {
    info!(
        "Generating data entries for {} election",
        election.committee_category
    );

    let now = chrono::Utc::now();
    let first_entry_chance = rng.random_range(args.first_data_entry.clone()).min(100);
    let second_entry_chance = rng.random_range(args.second_data_entry.clone()).min(100);

    let group_slope =
        rng.random_range(args.political_group_distribution_slope.clone()) as f64 / 1000.0;
    let group_weights =
        distribute_power_law_weights(rng, election.political_groups.len(), group_slope);

    let mut generated_first_entries = 0;
    let mut generated_second_entries = 0;

    let data_entry_id = sub_committee_first_session.data_entry_id;

    info!("First entry chance: {}", first_entry_chance);
    info!("Second entry chance: {}", second_entry_chance);

    if rng.random_ratio(first_entry_chance, 100) {
        let ts = super::data::datetime_around(rng, now, TimeDelta::hours(-24));

        // number of voters that actually came and voted
        let results = if let Some(v) = votes {
            let total_votes: u32 = v.iter().flatten().sum();
            Results::GSB(generate_gsb_results_from_votes(
                election,
                rng.random_range(total_votes..=total_votes * 2),
                v,
            ))
        } else {
            let turnout = rng.random_range(args.turnout.clone());
            let number_of_voters = rng.random_range(args.voters.clone());
            let number_of_votes = (number_of_voters * turnout) / 100;
            let candidate_slope =
                rng.random_range(args.candidate_distribution_slope.clone()) as f64 / 1000.0;

            generate_results(
                rng,
                election,
                number_of_voters,
                number_of_votes,
                &group_weights,
                candidate_slope,
            )
        };

        // Validate the generated results to catch issues early
        let finalised_with_warnings =
            match results.validate(election, &FieldPath::new("data".to_string())) {
                Ok(vr) => {
                    if vr.has_errors() {
                        panic!(
                            "Generated invalid results for sub committee number {}: {:?}",
                            sub_committee_first_session.number, vr.errors
                        );
                    }
                    vr.has_warnings()
                }
                Err(e) => {
                    panic!(
                        "Failed to validate generated results for sub committee number {}: {}",
                        sub_committee_first_session.number, e
                    );
                }
            };
        let first_entry_user_id: UserId = match election.committee_category {
            CommitteeCategory::CSB => UserId::from(9),
            CommitteeCategory::HSB => UserId::from(13),
            CommitteeCategory::NBSB => {
                unreachable!("NBSB data entries are generated by generate_gsb_nbsb_data_entry")
            }
            CommitteeCategory::GSB => {
                unreachable!("GSB data entries are generated by generate_gsb_nbsb_data_entry")
            }
        };
        if rng.random_ratio(second_entry_chance, 100) {
            let second_entry_user_id: UserId = match election.committee_category {
                CommitteeCategory::CSB => UserId::from(10),
                CommitteeCategory::HSB => UserId::from(14),
                CommitteeCategory::NBSB => {
                    unreachable!("NBSB data entries are generated by generate_gsb_nbsb_data_entry")
                }
                CommitteeCategory::GSB => {
                    unreachable!("GSB data entries are generated by generate_gsb_nbsb_data_entry")
                }
            };
            // generate a definitive data entry
            let state = DataEntryStatus::Definitive(Definitive {
                first_entry_origin: DataEntryOrigin::Typist(first_entry_user_id), // first typist from users in fixtures
                second_entry_user_id, // second typist from users in fixtures
                finished_at: ts,
                finalised_with_warnings,
                results: results.clone(),
            });

            data_entry_repo::update(conn, data_entry_id, &state)
                .await
                .expect("Could not create definitive data entry");
            generated_second_entries += 1;
        } else {
            // generate only a first data entry
            let state = DataEntryStatus::FirstEntryFinalised(FirstEntryFinalised {
                first_entry_origin: DataEntryOrigin::Typist(first_entry_user_id), // first typist from users in fixtures
                finalised_first_entry: results.clone(),
                first_entry_finished_at: ts,
                finalised_with_warnings,
            });
            data_entry_repo::update(conn, data_entry_id, &state)
                .await
                .expect("Could not create first data entry");
            generated_first_entries += 1;
        };
    }
    (generated_first_entries, generated_second_entries)
}

fn generate_results(
    rng: &mut impl rand::RngExt,
    election: &ElectionWithPoliticalGroups,
    number_of_voters: u32,
    number_of_votes: u32,
    group_weights: &[f64],
    candidate_distribution_slope: f64,
) -> Results {
    use CommitteeCategory::*;
    use VoteCountingMethod::*;

    let common = generate_common_results(
        rng,
        election,
        number_of_votes,
        group_weights,
        candidate_distribution_slope,
    );

    match (election.committee_category, election.counting_method) {
        (GSB, Some(CSO)) => Results::CSOFirstSession(CSOFirstSessionResults {
            extra_investigation: generate_extra_investigation(rng),
            counting_differences_polling_station: generate_counting_differences_ps(rng),
            voters_counts: common.voters_counts,
            votes_counts: common.votes_counts,
            differences_counts: common.differences_counts,
            political_group_votes: common.political_group_votes,
        }),
        (GSB, Some(DSO)) => {
            let (about_report, checks_and_corrections) = generate_checks_and_corrections(rng);
            Results::DSOFirstSession(DSOFirstSessionResults {
                about_report,
                checks_and_corrections,
                voters_counts: common.voters_counts,
                votes_counts: common.votes_counts,
                differences_counts: common.differences_counts,
                political_group_votes: common.political_group_votes,
            })
        }
        (NBSB, None) => Results::BSB(BSBResults {
            total_admitted_voters_count: common.voters_counts.total_admitted_voters_count,
            votes_counts: common.votes_counts,
            differences_counts: BSBDifferencesCounts {
                compare_votes_cast_admitted_voters: common
                    .differences_counts
                    .compare_votes_cast_admitted_voters,
                more_ballots_count: common.differences_counts.more_ballots_count,
                fewer_ballots_count: common.differences_counts.fewer_ballots_count,
            },
            political_group_votes: common.political_group_votes,
        }),
        (CSB, None) | (HSB, None) => Results::GSB(GSBResults {
            number_of_voters,
            voters_counts: common.voters_counts,
            votes_counts: common.votes_counts,
            differences_counts: GSBDifferencesCounts {
                more_ballots_count: common.differences_counts.more_ballots_count,
                fewer_ballots_count: common.differences_counts.fewer_ballots_count,
            },
            political_group_votes: common.political_group_votes,
        }),
        _ => {
            unimplemented!(
                "Cannot generate results for committee category {} with counting method {:?}",
                election.committee_category,
                election.counting_method
            );
        }
    }
}

#[expect(clippy::too_many_lines)]
fn generate_common_results(
    rng: &mut impl rand::RngExt,
    election: &ElectionWithPoliticalGroups,
    number_of_votes: u32,
    group_weights: &[f64],
    candidate_distribution_slope: f64,
) -> CommonPollingStationResults {
    // generate a small percentage of blank votes
    #[expect(clippy::cast_possible_truncation)]
    let blank_votes = (number_of_votes as f64 * rng.random_range(0.0..0.02)) as u32;
    let remaining_votes = number_of_votes - blank_votes;

    // generate a small percentage of invalid votes
    #[expect(clippy::cast_possible_truncation)]
    let invalid_votes = (remaining_votes as f64 * rng.random_range(0.0..0.02)) as u32;
    let remaining_votes = remaining_votes - invalid_votes;

    // distribute the remaining votes for this polling station randomly according to a power law distribution
    let pg_votes = distribute_fill_weights(rng, group_weights, remaining_votes, false);

    CommonPollingStationResults {
        voters_counts: VotersCounts {
            poll_card_count: number_of_votes,
            proxy_certificate_count: 0,
            voter_card_count: (!election.category.is_local_election()).then_some(0),
            total_admitted_voters_count: number_of_votes,
        },
        votes_counts: VotesCounts {
            political_group_total_votes: election
                .political_groups
                .iter()
                .zip(pg_votes.clone())
                .map(|(pg, votes)| PoliticalGroupTotalVotes {
                    number: pg.number,
                    total: votes,
                })
                .collect(),
            total_votes_candidates_count: remaining_votes,
            blank_votes_count: blank_votes,
            invalid_votes_count: invalid_votes,
            total_votes_cast_count: number_of_votes,
        },
        differences_counts: DifferencesCounts {
            compare_votes_cast_admitted_voters: DifferenceCountsCompareVotesCastAdmittedVoters {
                admitted_voters_equal_votes_cast: true,
                votes_cast_greater_than_admitted_voters: false,
                votes_cast_smaller_than_admitted_voters: false,
            },
            more_ballots_count: 0,
            fewer_ballots_count: 0,
            difference_completely_accounted_for: Default::default(),
        },
        political_group_votes: election
            .political_groups
            .iter()
            .zip(pg_votes)
            .map(|(pg, votes)| {
                // distribute the votes for this group among candidates, but give the most votes to the first candidate
                let candidate_votes = distribute_power_law(
                    rng,
                    votes,
                    pg.candidates.len(),
                    candidate_distribution_slope,
                    true,
                );
                PoliticalGroupCandidateVotes {
                    number: pg.number,
                    total: votes,
                    candidate_votes: pg
                        .candidates
                        .iter()
                        .zip(candidate_votes)
                        .map(|(candidate, votes)| CandidateVotes {
                            number: candidate.number,
                            votes,
                        })
                        .collect(),
                }
            })
            .collect(),
    }
}

fn generate_extra_investigation(rng: &mut impl rand::RngExt) -> ExtraInvestigation {
    let extra_investigation_options = [
        (85, YesNo::no(), YesNo::default()),
        (8, YesNo::yes(), YesNo::no()),
        (7, YesNo::yes(), YesNo::yes()),
    ];

    let (_, extra_investigation_done, ballots_recounted_extra_investigation) =
        *extra_investigation_options
            .choose_weighted(rng, |(weight, ..)| *weight)
            .expect("Weighted random selection for extra_investigation should never fail");

    ExtraInvestigation {
        extra_investigation_done,
        ballots_recounted_extra_investigation,
    }
}

fn generate_counting_differences_ps(
    rng: &mut impl rand::RngExt,
) -> CountingDifferencesPollingStation {
    CountingDifferencesPollingStation {
        // 90% chance of nothing wrong
        difference_ballots_voters_completely_accounted_for: if rng.random_bool(0.9) {
            YesNo::yes()
        } else {
            YesNo::no()
        },
        difference_ballots_per_list: if rng.random_bool(0.9) {
            YesNo::no()
        } else {
            YesNo::yes()
        },
    }
}

fn generate_checks_and_corrections(
    rng: &mut impl rand::RngExt,
) -> (AboutReport, ChecksAndCorrections) {
    if rng.random_bool(0.2) {
        (
            AboutReport {
                corrigendum_present: Some(CorrigendumPresent::TwoDocuments),
                checks_and_corrections_present: Some(ChecksAndCorrectionsPresent::PagePresent),
            },
            ChecksAndCorrections {
                reason_investigation_own_initiative: ReasonInvestigationOwnInitiative {
                    unaccounted_difference: false,
                    other_error: true,
                },
                corrected_results_own_initiative: YesNo::yes(),
                corrected_results_csb_request: YesNo::default(),
            },
        )
    } else {
        (
            AboutReport {
                corrigendum_present: Some(CorrigendumPresent::OneDocument),
                checks_and_corrections_present: Some(ChecksAndCorrectionsPresent::PageMissing),
            },
            ChecksAndCorrections::default(),
        )
    }
}

fn generate_gsb_results_from_votes(
    election: &ElectionWithPoliticalGroups,
    number_of_voters: u32,
    pg_votes: Vec<Vec<u32>>,
) -> GSBResults {
    let number_of_votes = pg_votes.iter().flatten().sum();

    GSBResults {
        number_of_voters,
        voters_counts: VotersCounts {
            poll_card_count: number_of_votes,
            proxy_certificate_count: 0,
            voter_card_count: (!election.category.is_local_election()).then_some(0),
            total_admitted_voters_count: number_of_votes,
        },
        votes_counts: VotesCounts {
            political_group_total_votes: election
                .political_groups
                .iter()
                .zip(pg_votes.clone())
                .map(|(pg, votes)| PoliticalGroupTotalVotes {
                    number: pg.number,
                    total: votes.iter().sum(),
                })
                .collect(),
            total_votes_candidates_count: number_of_votes,
            blank_votes_count: 0,
            invalid_votes_count: 0,
            total_votes_cast_count: number_of_votes,
        },
        differences_counts: GSBDifferencesCounts {
            more_ballots_count: 0,
            fewer_ballots_count: 0,
        },
        political_group_votes: election
            .political_groups
            .iter()
            .zip(pg_votes)
            .map(|(pg, votes)| {
                let total_votes = votes.iter().sum();
                PoliticalGroupCandidateVotes {
                    number: pg.number,
                    total: total_votes,
                    candidate_votes: votes
                        .iter()
                        .enumerate()
                        .map(|(index, v)| CandidateVotes {
                            number: CandidateNumber::from(
                                u32::try_from(index + 1).expect("index should fit in u32"),
                            ),
                            votes: *v,
                        })
                        .collect(),
                }
            })
            .collect(),
    }
}

/// Generate weights for a power law distribution.
/// The slope determines the shape of the distribution, if the slope is zero,
/// the distribution is uniform. Beyond a slope of 2.0-5.0, the distribution becomes
/// heavily skewed towards a single target.
fn distribute_power_law_weights(
    rng: &mut impl rand::RngExt,
    targets: usize,
    slope: f64,
) -> Vec<f64> {
    // Generate power-law weights: w_i = x_i^-s
    let mut weights: Vec<f64> = (0..targets)
        .map(|_| {
            // generate a uniform random number, avoid 0.0 for division by zero when normalizing
            let x: f64 = rng.random_range(0.000_001..1.0);

            // Calculate weight, using a power law distribution (i.e. we're over)
            1.0 / x.powf(slope)
        })
        .collect();

    // Normalize weights to sum to 1
    let sum: f64 = weights.iter().sum();
    for w in &mut weights {
        *w /= sum;
    }

    weights
}

/// Distribute a number of votes to a set of weighed targets. If the sorted flag is set,
/// the targets are sorted from high to low weight.
fn distribute_fill_weights(
    rng: &mut impl rand::RngExt,
    weights: &[f64],
    votes: u32,
    sorted: bool,
) -> Vec<u32> {
    // Convert weights to integer quantities
    #[expect(clippy::cast_possible_truncation)]
    let mut result: Vec<u32> = weights
        .iter()
        .map(|w| (w * votes as f64).floor() as u32)
        .collect();

    // Fix rounding discrepancy, assign the rest randomly
    let mut remaining = votes - result.iter().sum::<u32>();
    while remaining > 0 {
        let i = rng.random_range(0..weights.len());
        result[i] += 1;
        remaining -= 1;
    }

    if sorted {
        // sort from high to low
        result.sort_by(|a, b| b.cmp(a));
    }

    result
}

/// Distribute the votes to a number of targets using a power law distribution.
/// The slope determines the shape of the distribution, if the slope is zero,
/// the distribution is uniform. Beyond a slope of 2.0-5.0, the distribution becomes
/// heavily skewed towards a single target.
fn distribute_power_law(
    rng: &mut impl rand::RngExt,
    votes: u32,
    targets: usize,
    slope: f64,
    sorted: bool,
) -> Vec<u32> {
    let weights = distribute_power_law_weights(rng, targets, slope);
    distribute_fill_weights(rng, &weights, votes, sorted)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        domain::election::{CommitteeCategory, VoteCountingMethod},
        repository::election_repo,
        test_data_gen::RandomRange,
    };

    fn election(
        committee_category: CommitteeCategory,
        election_category: ElectionCategory,
        counting_method: Option<VoteCountingMethod>,
    ) -> GenerateElectionArgs {
        GenerateElectionArgs {
            custom_name: None,
            committee_category,
            counting_method,
            election_category,
            political_groups: RandomRange(3..4),
            candidates_per_group: RandomRange(3..10),
            polling_stations: RandomRange(3..4),
            voters: RandomRange(100_000..200_000),
            seats: RandomRange(9..45),
            generate_p22_2_variants: false,
            generate_drawing_lots: false,
            with_data_entry: true,
            first_data_entry: RandomRange(100..101),
            second_data_entry: RandomRange(100..101),
            turnout: RandomRange(60..85),
            candidate_distribution_slope: RandomRange(1100..1101),
            political_group_distribution_slope: RandomRange(1100..1101),
            gsbs: RandomRange(5..10),
        }
    }

    #[sqlx::test]
    async fn test_create_test_election(pool: SqlitePool) {
        use CommitteeCategory::*;
        use ElectionCategory::*;
        use VoteCountingMethod::*;

        // TODO: Add NBSB election in issue https://github.com/kiesraad/abacus/issues/4529
        let creation_results = [
            create_test_election(&election(GSB, Municipal, Some(CSO)), &pool, None).await,
            create_test_election(&election(GSB, Municipal, Some(DSO)), &pool, None).await,
            create_test_election(&election(CSB, Municipal, None), &pool, None).await,
            create_test_election(&election(GSB, Provincial, Some(CSO)), &pool, None).await,
            create_test_election(&election(GSB, Provincial, Some(DSO)), &pool, None).await,
            create_test_election(&election(GSB, WaterAuthority, Some(CSO)), &pool, None).await,
            create_test_election(&election(GSB, WaterAuthority, Some(DSO)), &pool, None).await,
            create_test_election(&election(CSB, WaterAuthority, None), &pool, None).await,
            create_test_election(
                &election(GSB, HouseOfRepresentatives, Some(CSO)),
                &pool,
                None,
            )
            .await,
            create_test_election(
                &election(GSB, HouseOfRepresentatives, Some(DSO)),
                &pool,
                None,
            )
            .await,
            //create_test_election(&election(NBSB, HouseOfRepresentatives, None), &pool, None).await,
            create_test_election(&election(HSB, HouseOfRepresentatives, None), &pool, None).await,
        ];

        let mut conn = pool.acquire().await.unwrap();
        let elections = election_repo::list(&mut conn, None).await.unwrap();
        assert_eq!(elections.len(), creation_results.len());

        for result in creation_results {
            let result = result.expect("should have been successful");

            list_results_for_committee_session(&mut conn, result.committee_session.id)
                .await
                .expect("should have generated results in the database")
                .verify_models(&result.election, &result.committee_session)
                .expect("should have correct data entry models");
        }
    }
}
