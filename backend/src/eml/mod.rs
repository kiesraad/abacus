use std::{collections::HashMap, num::NonZeroU64, str::FromStr as _};

pub mod committees;
mod count;
mod error;
pub mod hash;

use apportionment::CandidateNominationDetails;
use chrono::{DateTime, Local};
use eml_nl::{
    EMLError, EMLVersion,
    common::{
        AuthorityIdentifier, ContestIdentifier, ElectionTree, ManagingAuthority, PersonName,
        QualifyingAddress, ReportingUnitIdentifier,
    },
    documents::{
        candidate_lists::{
            CandidateLists, CandidateListsAffiliation, CandidateListsCandidate,
            CandidateListsContest,
        },
        election_count::{
            AffiliationSelection, CountType, ElectionCount, ElectionCountContest,
            ElectionCountContestBuilder, ElectionCountSelection, InvestigationReason,
            RejectedVotesReason, ReportingUnitVotes, ReportingUnitVotesBuilder,
            UncountedVotesReason,
        },
        election_definition::{ElectionDefinition, ElectionDefinitionRegisteredParty},
        election_result::{
            ElectionResult, ElectionResultContest, ElectionResultSelection, RankingType, YesNoType,
        },
        polling_stations::{Location, PollingPlace, PollingStations, PollingStationsContest},
    },
    io::{EMLParsingMode, EMLRead as _},
    utils::{
        AffiliationId, AffiliationType, AuthorityId, CandidateId, ElectionDomainId, ElectionId,
        Gender, GenderAnnex, ReportingUnitIdentifierId, StringValue, StringValueData,
        VotingChannelType, VotingMethod,
    },
};
pub use error::EMLImportError;
pub use hash::{EmlHash, EmlHashChunks, RedactedEmlHash};

use crate::{
    domain::{
        committee_session::CommitteeSession,
        data_entry::{DataEntrySource, DataEntrySourceNumber},
        election::{
            Candidate, CandidateGender, CandidateNumber, CommitteeCategory, CommitteeDistrict,
            ElectionCategory, ElectionDomain, ElectionWithPoliticalGroups, NewElection, PGNumber,
            RegionKey, RegisteredPoliticalGroup, VoteCountingMethod,
        },
        report::input::ResultsInputData,
        results::political_group_candidate_votes::PoliticalGroupCandidateVotes,
        tabulation::{CommitteeSpecificTotals, ElectionTotals},
    },
    eml::committees::ElectionTreeDetails,
};

const WATER_AUTHORITY_PREFIX: &str = "Algemeen bestuur van het ";
const HOUSE_OF_REPRESENTATIVES_POSTFIX: &str = "der Staten-Generaal ";

/// Return exactly one contest.
fn single_contest<T>(contests: &[T]) -> Result<&T, EMLImportError> {
    match contests {
        [contest] => Ok(contest),
        _ => Err(EMLImportError::InvalidNumberOfContests {
            found: contests.len(),
        }),
    }
}

fn max_votes(max_votes: &StringValue<NonZeroU64>) -> u32 {
    match max_votes.copied_value() {
        // If max_votes is too large we fall back to zero
        Ok(v) => v.get().try_into().unwrap_or(0u32),
        // If max_votes is not present or an invalid value we fall back to zero
        Err(_) => 0u32,
    }
}

/// Format the EML election name for Abacus
///
/// For water authority, the prefix is removed and the first letter capitalized
/// For house of representatives, the postfix is removed
fn format_election_name(name: &str, category: crate::domain::election::ElectionCategory) -> String {
    let name = name.trim();

    match category {
        crate::domain::election::ElectionCategory::Municipal
        | crate::domain::election::ElectionCategory::Provincial => name.to_string(),
        crate::domain::election::ElectionCategory::WaterAuthority => {
            let mut chars = match name.get(..WATER_AUTHORITY_PREFIX.len()) {
                Some(start) if start.eq_ignore_ascii_case(WATER_AUTHORITY_PREFIX) => {
                    &name[WATER_AUTHORITY_PREFIX.len()..]
                }
                _ => name,
            }
            .chars();
            match chars.next() {
                Some(first) => first.to_uppercase().chain(chars).collect(),
                None => String::new(),
            }
        }
        crate::domain::election::ElectionCategory::HouseOfRepresentatives => {
            let updated_name = name.replace(HOUSE_OF_REPRESENTATIVES_POSTFIX, "");
            updated_name.to_string()
        }
    }
}

impl From<CandidateGender> for GenderAnnex {
    fn from(candidate_gender: CandidateGender) -> Self {
        match candidate_gender {
            CandidateGender::Male => Self::Male,
            CandidateGender::Female => Self::Female,
            CandidateGender::X => Self::Other,
        }
    }
}

/// Maps Gender or GenderAnnex to a CandidateGender
/// Uses `gender_annex` when available, falls back to gender otherwise
fn candidate_gender(
    gender: &Option<StringValue<Gender>>,
    gender_annex: &Option<StringValue<GenderAnnex>>,
) -> Result<Option<CandidateGender>, EMLImportError> {
    // First try to find a `GenderAnnex`
    Ok(match &gender_annex {
        Some(gender_annex) => {
            let gender_annex = gender_annex.copied_value()?;
            match gender_annex {
                GenderAnnex::Male => Some(CandidateGender::Male),
                GenderAnnex::Female => Some(CandidateGender::Female),
                GenderAnnex::Other => Some(CandidateGender::X),
            }
        }
        None => {
            // If `GenderAnnex` is not found, fall back to `Gender`
            match &gender {
                None => None,
                Some(gender) => {
                    let gender = gender.copied_value()?;
                    match gender {
                        Gender::Male => Some(CandidateGender::Male),
                        Gender::Female => Some(CandidateGender::Female),
                        Gender::Unknown => None,
                    }
                }
            }
        }
    })
}

impl NewElection {
    fn get_category_or_err(
        category: eml_nl::utils::ElectionCategory,
    ) -> Result<crate::domain::election::ElectionCategory, EMLImportError> {
        use eml_nl::utils::ElectionCategory as Eml;

        use crate::domain::election::ElectionCategory as Domain;
        let category = match category {
            Eml::AB => Domain::WaterAuthority,
            Eml::GR => Domain::Municipal,
            Eml::PS => Domain::Provincial,
            Eml::TK => Domain::HouseOfRepresentatives,
            _ => return Err(EMLImportError::LimitedElectionsSupported),
        };
        Ok(category)
    }

    fn get_sub_category_or_err(
        sub_category: eml_nl::utils::ElectionSubcategory,
    ) -> Result<crate::domain::election::ElectionSubCategory, EMLImportError> {
        use eml_nl::utils::ElectionSubcategory as Eml;

        use crate::domain::election::ElectionSubCategory as Domain;
        let sub_category = match sub_category {
            Eml::AB2 => Domain::AB2,
            Eml::GR1 => Domain::GR1,
            Eml::GR2 => Domain::GR2,
            Eml::PS1 => Domain::PS1,
            Eml::PS2 => Domain::PS2,
            Eml::TK => Domain::TK,
            _ => return Err(EMLImportError::LimitedElectionsSupported),
        };
        Ok(sub_category)
    }

    pub fn from_eml_str(
        election_definition_data: &str,
        selected_committee: Option<(CommitteeCategory, Option<RegionKey>)>,
        fallback_to_csb: bool,
    ) -> Result<(Self, ElectionTreeDetails), EMLImportError> {
        // attempt to parse in strict mode (we don't expect any errors in this EML)
        let definition =
            ElectionDefinition::parse_eml(election_definition_data, EMLParsingMode::Strict).ok()?;
        Self::from_eml(&definition, selected_committee, fallback_to_csb)
    }

    #[expect(clippy::too_many_lines)]
    pub fn from_eml(
        definition: &ElectionDefinition,
        selected_committee: Option<(CommitteeCategory, Option<RegionKey>)>,
        fallback_to_csb: bool,
    ) -> Result<(Self, ElectionTreeDetails), EMLImportError> {
        // extract common information
        let election = &definition.election_event.election;
        let identifier = &election.identifier;
        let category = Self::get_category_or_err(identifier.category.copied_value()?)?;
        let sub_category = Self::get_sub_category_or_err(identifier.subcategory.copied_value()?)?;
        let election_date = identifier.election_date.copied_value()?.date;
        let nomination_date = identifier.nomination_date.copied_value()?.date;
        let election_tree_details = ElectionTreeDetails::from_definition(definition)?;

        // we need the number of seats and it must be a valid u32
        let number_of_seats = election
            .number_of_seats
            .copied_value()?
            .try_into()
            .map_err(|_| EMLImportError::NumberOfSeatsNotInRange)?;

        // typically number of voters is not available in the EML, but it could
        // be so we try and extract it anyway
        let number_of_voters = max_votes(&election.contest.max_votes);

        // only require an election domain if the category requires one
        if category.has_election_domain() && identifier.domain.is_none() {
            return Err(EMLImportError::MissingElectionDomain);
        }

        // extract initial listing of political groups
        let political_groups = election
            .registered_parties
            .iter()
            .enumerate()
            .map(|(idx, rp)| {
                Ok(RegisteredPoliticalGroup {
                    // temporary group number, actual group numbers will be imported from candidate list
                    number: PGNumber::from(
                        u32::try_from(idx + 1).or(Err(EMLImportError::TooManyPoliticalGroups))?,
                    ),
                    registered_name: rp.registered_appellation.to_string(),
                    candidates: vec![],
                })
            })
            .collect::<Result<Vec<RegisteredPoliticalGroup>, EMLImportError>>()?;

        // find the selected committee, falling back to the CSB if none is selected
        let selected_committee = if let Some(selected) = selected_committee {
            let c = election_tree_details.get_committee(selected.0, selected.1);
            if fallback_to_csb {
                c.unwrap_or(&election_tree_details.csb)
            } else {
                c.ok_or(EMLImportError::UnknownCommittee)?
            }
        } else {
            &election_tree_details.csb
        };

        Ok((
            Self {
                name: format_election_name(&identifier.name, category),
                official_name: identifier.name.to_string(),
                committee_category: selected_committee.category,
                counting_method: None,
                election_id: identifier.id.raw().into_owned(),
                location: selected_committee.location(),
                authority_id: selected_committee.managing_authority_id.clone(),
                authority_name: selected_committee.managing_authority_name(),
                authority_region: selected_committee.responsible_region.name.clone(),
                district: selected_committee.district.clone(),
                domain: identifier
                    .domain
                    .as_ref()
                    .map(ElectionDomain::from_eml_domain)
                    .transpose()?,
                category,
                sub_category,
                number_of_seats,
                number_of_voters,
                election_date,
                nomination_date,
                political_groups,
            },
            election_tree_details,
        ))
    }

    pub fn add_candidates_from_eml_str(
        &mut self,
        candidate_list_data: &str,
        district_region: &CommitteeDistrict,
    ) -> Result<(), EMLImportError> {
        let candidate_list =
            CandidateLists::parse_eml(candidate_list_data, EMLParsingMode::Strict).ok()?;

        self.add_candidates_from_eml(&candidate_list, district_region)
    }

    pub fn add_candidates_from_eml(
        &mut self,
        candidate_lists: &CandidateLists,
        district_region: &CommitteeDistrict,
    ) -> Result<(), EMLImportError> {
        let election = &candidate_lists.candidate_list.election;
        let identifier = &election.identifier;
        let election_id = identifier.id.cloned_value()?;
        let election_date = identifier.election_date.copied_value()?.date;
        let election_domain = identifier
            .domain
            .as_ref()
            .map(ElectionDomain::from_eml_domain)
            .transpose()?;

        if self.domain != election_domain {
            return Err(EMLImportError::MismatchElectionDomain);
        }

        if self.election_id != election_id.to_raw_value().as_ref() {
            return Err(EMLImportError::MismatchElection);
        }

        if self.election_date != election_date {
            return Err(EMLImportError::MismatchElection);
        }

        let contest = single_contest(&election.contests)?;

        // check that contest id is the same as the region number
        let contest_id = contest.identifier.id.cloned_value()?;
        match (district_region, &contest_id) {
            // Only allow none-district if the election district is none
            (CommitteeDistrict::None, c) if c.is_geen() => {}
            // If the district region is all, allow any contest id (except geen)
            (CommitteeDistrict::All, c) if !c.is_geen() => {}
            // Otherwise, the contest id must match the district number
            (CommitteeDistrict::Specific(_), _)
                if district_region.as_contest_id()? == contest_id => {}
            _ => {
                return Err(EMLImportError::InvalidDistrict);
            }
        }

        // extract initial listing of political groups with candidates
        let mut previous_pg_number = PGNumber::from(0);
        self.political_groups = contest
            .affiliations
            .iter()
            .map(|aff| {
                let pg = RegisteredPoliticalGroup::from_candidates_list_affiliation(aff)?;
                if pg.number <= previous_pg_number {
                    return Err(EMLImportError::PoliticalGroupNumbersNotIncreasing {
                        expected_larger_than: previous_pg_number,
                        found: pg.number,
                    });
                }

                previous_pg_number = pg.number;
                Ok(pg)
            })
            .collect::<Result<Vec<RegisteredPoliticalGroup>, EMLImportError>>()?;
        Ok(())
    }

    pub fn is_supported_by_committee_category(
        &self,
        committee_category: CommitteeCategory,
    ) -> bool {
        match committee_category {
            CommitteeCategory::GSB => true,
            CommitteeCategory::HSB | CommitteeCategory::NBSB => {
                // PS should be added here for the HSB once supported
                matches!(self.category, ElectionCategory::HouseOfRepresentatives)
            }
            // PS & TK CSB support will be implemented later
            CommitteeCategory::CSB => matches!(
                self.category,
                ElectionCategory::Municipal | ElectionCategory::WaterAuthority,
            ),
        }
    }
}

impl RegisteredPoliticalGroup {
    pub fn from_candidates_list_affiliation(
        aff: &CandidateListsAffiliation,
    ) -> Result<Self, EMLImportError> {
        let identifier = &aff.identifier;
        let pg_number = identifier
            .id
            .copied_value()?
            .value()
            .get()
            .try_into()
            .map(|v: u32| PGNumber::from(v))
            .or(Err(EMLImportError::TooManyPoliticalGroups))?;

        let pg_name = identifier.registered_name.clone().unwrap_or_default();

        let mut previous_can_number = CandidateNumber::from(0);
        Ok(RegisteredPoliticalGroup {
            number: pg_number,
            registered_name: pg_name.to_string(),
            candidates: aff
                .candidates
                .iter()
                .map(|can| {
                    let candidate = Candidate::from_candidate_lists_candidate(can)?;

                    if candidate.number <= previous_can_number {
                        return Err(EMLImportError::CandidateNumbersNotIncreasing {
                            political_group_number: pg_number,
                            expected_larger_than: previous_can_number,
                            found: candidate.number,
                        });
                    }

                    previous_can_number = candidate.number;
                    Ok(candidate)
                })
                .collect::<Result<Vec<Candidate>, EMLImportError>>()?,
        })
    }
}

impl Candidate {
    pub fn from_candidate_lists_candidate(
        can: &CandidateListsCandidate,
    ) -> Result<Self, EMLImportError> {
        Ok(Candidate {
            number: can
                .identifier
                .id
                .copied_value()?
                .value()
                .get()
                .try_into()
                .map(|v: u32| CandidateNumber::from(v))
                .or(Err(EMLImportError::InvalidCandidate))?,
            initials: can
                .full_name
                .as_ref()
                .and_then(|n| n.person_name.get_initials())
                .unwrap_or_default()
                .to_string(),
            first_name: can
                .full_name
                .as_ref()
                .and_then(|n| n.person_name.get_first_name())
                .map(str::to_string),
            last_name_prefix: can
                .full_name
                .as_ref()
                .and_then(|n| n.person_name.get_name_prefix())
                .map(str::to_string),
            last_name: can
                .full_name
                .as_ref()
                .map(|n| n.person_name.get_last_name().to_string())
                .ok_or(EMLImportError::MissingLastName)?,
            locality: can
                .qualifying_address
                .as_ref()
                .map(|qa| qa.locality().locality_name().to_string())
                .unwrap_or_default(),
            country_code: can
                .qualifying_address
                .as_ref()
                .and_then(|qa| qa.country_name_code())
                .map(|code| code.value.to_string()),
            gender: candidate_gender(&can.gender, &can.gender_annex)?,
        })
    }

    fn as_candidate_lists_candidate(&self) -> Result<CandidateListsCandidate, EMLError> {
        let mut candidate_list_candidate = CandidateListsCandidate::builder()
            .identifier(CandidateId::from_str(
                &self.number.as_internal_u32().to_string(),
            )?)
            .full_name(
                PersonName::new(self.last_name.clone())
                    .with_first_name_option(self.first_name.clone())
                    .with_initials_option(if self.initials.is_empty() {
                        None
                    } else {
                        Some(self.initials.clone())
                    })
                    .with_name_prefix_option(self.last_name_prefix.clone()),
            )
            .qualifying_address(QualifyingAddress::new(
                &self.locality[..],
                self.country_code.as_deref(),
            ));

        if let Some(candidate_gender) = self.gender {
            candidate_list_candidate = candidate_list_candidate.gender_annex(candidate_gender);
        };

        candidate_list_candidate.build()
    }
}

impl ElectionDomain {
    /// Create an Abacus `ElectionDomain` from an EML `ElectionDomain`.
    pub fn from_eml_domain(domain: &eml_nl::common::ElectionDomain) -> Result<Self, EMLError> {
        Ok(Self {
            id: domain
                .id
                .as_ref()
                .map(|id| id.cloned_value())
                .transpose()?
                .map(|v| v.to_raw_value().to_string()),
            name: domain.name.to_string(),
        })
    }

    /// Create an EML `ElectionDomain` from this Abacus `ElectionDomain`.
    pub fn to_eml_domain(&self) -> Result<eml_nl::common::ElectionDomain, EMLError> {
        Ok(eml_nl::common::ElectionDomain::new(
            self.id.as_ref().map(ElectionDomainId::new).transpose()?,
            self.name.clone(),
        ))
    }
}

pub struct CountResultsData<'a> {
    pub results: &'a [(DataEntrySource, crate::domain::results::Results)],
    pub previous_results:
        &'a HashMap<DataEntrySourceNumber, (DataEntrySource, crate::domain::results::Results)>,
    pub totals: &'a ElectionTotals,
    pub previous_totals: Option<&'a ElectionTotals>,
}

impl<'a> CountResultsData<'a> {
    /// Create a `CountResultsData` from each of the components.
    pub fn new(
        results: &'a [(DataEntrySource, crate::domain::results::Results)],
        previous_results: &'a HashMap<
            DataEntrySourceNumber,
            (DataEntrySource, crate::domain::results::Results),
        >,
        totals: &'a ElectionTotals,
        previous_totals: Option<&'a ElectionTotals>,
    ) -> Self {
        Self {
            results,
            previous_results,
            totals,
            previous_totals,
        }
    }

    /// Create a `CountResultsData` from a `ResultsInputData` reference.
    pub fn from_results_input_data(results_input: &'a ResultsInputData) -> Self {
        Self::new(
            &results_input.results,
            &results_input.previous_results,
            &results_input.totals,
            results_input.previous_totals.as_ref(),
        )
    }
}

impl ElectionWithPoliticalGroups {
    /// Get the EML election category for this election.
    pub fn get_eml_category(&self) -> eml_nl::utils::ElectionCategory {
        use eml_nl::utils::ElectionCategory as Eml;

        use crate::domain::election::ElectionCategory as Domain;
        match self.category {
            Domain::Municipal => Eml::GR,
            Domain::Provincial => Eml::PS,
            Domain::WaterAuthority => Eml::AB,
            Domain::HouseOfRepresentatives => Eml::TK,
        }
    }

    /// Get the EML election sub category for this election.
    pub fn get_eml_sub_category(&self) -> eml_nl::utils::ElectionSubcategory {
        use eml_nl::utils::ElectionSubcategory as Eml;

        use crate::domain::election::ElectionSubCategory as Domain;
        match self.sub_category {
            Domain::AB1 => Eml::AB1,
            Domain::AB2 => Eml::AB2,
            Domain::GR1 => Eml::GR1,
            Domain::GR2 => Eml::GR2,
            Domain::PS1 => Eml::PS1,
            Domain::PS2 => Eml::PS2,
            Domain::TK => Eml::TK,
        }
    }

    /// Get the preference threshold for this election, which is used in the EML definition.
    pub fn get_eml_preference_threshold(&self) -> u64 {
        use crate::domain::election::ElectionSubCategory as Domain;
        match self.sub_category {
            Domain::GR1 => 50,
            Domain::GR2 | Domain::PS1 | Domain::PS2 | Domain::AB1 | Domain::AB2 | Domain::TK => 25,
        }
    }

    /// Create a prefilled builder that allows construction of election
    /// identifiers for different EML documents.
    pub fn get_eml_election_identifier_builder(
        &self,
    ) -> Result<eml_nl::documents::ElectionIdentifierBuilder, EMLError> {
        let mut builder = eml_nl::documents::ElectionIdentifierBuilder::new()
            .id(ElectionId::new(&self.election_id)?)
            .name(self.official_name.clone())
            .election_date(self.election_date)
            .nomination_date(self.nomination_date)
            .category(self.get_eml_category())
            .subcategory(self.get_eml_sub_category());

        if let Some(domain) = &self.domain {
            builder = builder.domain(domain.to_eml_domain()?);
        }

        Ok(builder)
    }

    pub fn as_candidates_eml(
        &self,
        transaction_id: Option<u64>,
        timestamp: Option<DateTime<Local>>,
    ) -> Result<CandidateLists, EMLError> {
        let timestamp = timestamp.unwrap_or_else(Local::now);

        CandidateLists::builder()
            .version(EMLVersion::V1_3_1)
            .transaction_id(transaction_id.unwrap_or(1))
            .managing_authority(ManagingAuthority::new(
                AuthorityIdentifier::new(AuthorityId::new(self.authority_id.clone())?)
                    .with_name(self.authority_name.clone()),
            ))
            .issue_date(timestamp.date_naive())
            .creation_date_time(timestamp)
            .election_identifier(
                self.get_eml_election_identifier_builder()?
                    .build_for_candidate_lists()?,
            )
            .contests([CandidateListsContest::builder()
                .identifier(ContestIdentifier::geen())
                .affiliations(
                    self.political_groups
                        .iter()
                        .map(|pg| {
                            CandidateListsAffiliation::builder()
                                .affiliation_type(AffiliationType::StandAloneList)
                                .registered_name(pg.registered_name.clone())
                                .publish_gender(true)
                                .id(AffiliationId::from_str(
                                    &pg.number.as_internal_u32().to_string(),
                                )?)
                                .candidates(
                                    pg.candidates
                                        .iter()
                                        .map(|can| can.as_candidate_lists_candidate())
                                        .collect::<Result<Vec<_>, EMLError>>()?,
                                )
                                .build()
                        })
                        .collect::<Result<Vec<_>, EMLError>>()?,
                )
                .build()?])
            .build()
    }

    pub fn as_definition_eml(
        &self,
        transaction_id: Option<u64>,
        timestamp: Option<DateTime<Local>>,
    ) -> Result<ElectionDefinition, EMLError> {
        let timestamp = timestamp.unwrap_or_else(Local::now);

        ElectionDefinition::builder()
            .version(EMLVersion::V1_3_1)
            .transaction_id(transaction_id.unwrap_or(1))
            .managing_authority(ManagingAuthority::new(
                AuthorityIdentifier::new(AuthorityId::new(&self.authority_id)?)
                    .with_name(self.authority_name.clone()),
            ))
            .issue_date(timestamp.date_naive())
            .creation_date_time(timestamp)
            .election_identifier(
                self.get_eml_election_identifier_builder()?
                    .build_for_definition()?,
            )
            .number_of_seats(self.number_of_seats)
            .contest_identifier(ContestIdentifier::geen())
            .election_tree(ElectionTree::new(vec![]))
            .max_votes(
                NonZeroU64::new(self.number_of_voters as u64)
                    .ok_or(EMLError::custom("number of voters must be greater than 0"))?,
            )
            .preference_threshold(self.get_eml_preference_threshold())
            .voting_method(VotingMethod::SPV)
            .registered_parties(
                self.political_groups
                    .iter()
                    .map(|pg| {
                        Ok(ElectionDefinitionRegisteredParty::new(
                            pg.registered_name.clone(),
                        ))
                    })
                    .collect::<Result<Vec<_>, EMLError>>()?,
            )
            .build()
    }

    pub fn as_polling_stations_eml(
        &self,
        polling_stations: &[crate::domain::polling_station::PollingStation],
        transaction_id: Option<u64>,
        timestamp: Option<DateTime<Local>>,
    ) -> Result<PollingStations, EMLError> {
        let timestamp = timestamp.unwrap_or_else(Local::now);

        let channel = voting_channel_for(self.committee_category);
        PollingStations::builder()
            .version(EMLVersion::V1_3_1)
            .transaction_id(transaction_id.unwrap_or(1))
            .managing_authority(ManagingAuthority::new(
                AuthorityIdentifier::new(AuthorityId::new(&self.authority_id)?)
                    .with_name(self.authority_name.clone()),
            ))
            .issue_date(timestamp.date_naive())
            .creation_date_time(timestamp)
            .election_identifier(
                self.get_eml_election_identifier_builder()?
                    .build_for_polling_stations()?,
            )
            .contests([PollingStationsContest::builder()
                .max_votes(
                    NonZeroU64::new(self.number_of_voters as u64)
                        .ok_or(EMLError::custom("number of voters must be greater than 0"))?,
                )
                .voting_method(VotingMethod::SPV)
                .reporting_unit(ReportingUnitIdentifier::new(
                    ReportingUnitIdentifierId::new(&self.authority_id)?,
                    self.authority_name.clone(),
                ))
                .polling_places(
                    polling_stations
                        .iter()
                        .map(|ps| {
                            let builder = PollingPlace::builder()
                                .channel(channel)
                                // LocalityName is the polling station name
                                .locality_name(&ps.name[..])
                                .polling_station_id(u64::from(ps.number));
                            if channel == VotingChannelType::Postal {
                                return builder.polling_station_data("0").build();
                            }

                            let mut polling_place = builder
                                .postal_code(&ps.postal_code[..])
                                // In Abacus number_of_voters on PollingStation is optional,
                                // but EML requires at least one digit, hence the default value.
                                .polling_station_data(
                                    ps.number_of_voters
                                        .map(|n| n.to_string())
                                        .unwrap_or_else(|| "0".to_string()),
                                )
                                .reporting_unit_type_option(
                                    ps.polling_station_type
                                        .map(|t| t.as_eml_reporting_unit_type()),
                                )
                                .build()?;
                            polling_place
                                .physical_location
                                .address
                                .locations
                                .push(polling_station_location(ps));
                            Ok(polling_place)
                        })
                        .collect::<Result<Vec<_>, EMLError>>()?,
                )
                .build()?])
            .build()
    }

    pub fn as_count_eml(
        &self,
        transaction_id: Option<u64>,
        committee_session: &CommitteeSession,
        data: &CountResultsData,
        timestamp: DateTime<Local>,
    ) -> Result<ElectionCount, EMLError> {
        let mut builder = ElectionCount::builder()
            .version(EMLVersion::V1_3_1)
            .transaction_id(transaction_id.unwrap_or(1))
            .managing_authority(ManagingAuthority::new(
                AuthorityIdentifier::new(AuthorityId::new(self.authority_id.clone())?)
                    .with_name(self.authority_name.clone()),
            ))
            .creation_date_time(timestamp)
            .election_identifier(
                self.get_eml_election_identifier_builder()?
                    .build_for_count()?,
            )
            .count_type(match self.committee_category {
                // NBSB EML_NL 510b has count type municipal with authority 9010
                CommitteeCategory::GSB | CommitteeCategory::NBSB => CountType::Municipal,
                CommitteeCategory::HSB => CountType::District,
                CommitteeCategory::CSB => CountType::Central,
            })
            .phase(if committee_session.is_next_session() {
                eml_nl::common::PhaseCode::Corrigendum
            } else {
                eml_nl::common::PhaseCode::FirstSession
            })
            .contests([self.as_eml_count_contest(committee_session, data)?]);
        match self.counting_method {
            Some(VoteCountingMethod::CSO) => {
                builder = builder.counting_method(eml_nl::common::CountingMethodCode::CSO)
            }
            Some(VoteCountingMethod::DSO) => {
                builder = builder.counting_method(eml_nl::common::CountingMethodCode::DSO)
            }
            _ => {}
        }
        builder.build()
    }

    fn as_eml_count_contest(
        &self,
        committee_session: &CommitteeSession,
        data: &CountResultsData,
    ) -> Result<ElectionCountContest, EMLError> {
        let mut builder = ElectionCountContest::builder()
            .identifier(self.district.as_contest_identifier()?)
            .total_votes_selections(self.as_eml_count_selections(
                &data.totals.political_group_votes,
                data.previous_totals.map(|pt| &pt.political_group_votes[..]),
            )?);

        builder = self.add_totals(builder, data);
        builder = self.add_previous_totals(builder, data);

        // Do not include reporting unit votes if this is the CSB for a Municipal election
        if !(self.committee_category == CommitteeCategory::CSB
            && self.category == crate::domain::election::ElectionCategory::Municipal)
        {
            builder = builder.reporting_unit_votes(
                data.results
                    .iter()
                    .map(|(data_source, source_results)| {
                        let source_previous_results = data
                            .previous_results
                            .get(&data_source.number())
                            .map(|(source, results)| (source, results));
                        self.as_eml_reporting_unit_votes(
                            committee_session,
                            data_source,
                            source_results,
                            source_previous_results,
                            &data.totals.committee_specific,
                        )
                    })
                    .collect::<Result<Vec<_>, EMLError>>()?,
            );
        }

        builder.build()
    }

    fn add_totals(
        &self,
        mut builder: ElectionCountContestBuilder,
        data: &CountResultsData,
    ) -> ElectionCountContestBuilder {
        builder = builder
            .total_eligible_voter_count(self.get_eligible_voter_count(data.totals))
            .total_candidate_votes_count(data.totals.votes_counts.total_votes_candidates_count)
            .total_rejected_votes(
                RejectedVotesReason::Blank,
                data.totals.votes_counts.blank_votes_count,
            )
            .total_rejected_votes(
                RejectedVotesReason::Invalid,
                data.totals.votes_counts.invalid_votes_count,
            )
            .total_uncounted_votes(
                UncountedVotesReason::ValidPollCards,
                data.totals.voters_counts.poll_card_count,
            )
            .total_uncounted_votes(
                UncountedVotesReason::ValidProxyCertificates,
                data.totals.voters_counts.proxy_certificate_count,
            )
            .total_uncounted_votes(
                UncountedVotesReason::AdmittedVoters,
                data.totals.voters_counts.total_admitted_voters_count,
            )
            .total_uncounted_votes(
                UncountedVotesReason::MoreBallotsCounted,
                data.totals.differences_counts.more_ballots_count.count,
            )
            .total_uncounted_votes(
                UncountedVotesReason::FewerBallotsCounted,
                data.totals.differences_counts.fewer_ballots_count.count,
            );

        if let Some(voter_card_count) = data.totals.voters_counts.voter_card_count {
            builder = builder
                .total_uncounted_votes(UncountedVotesReason::ValidVoterCards, voter_card_count);
        }

        builder
    }

    fn add_previous_totals(
        &self,
        mut builder: ElectionCountContestBuilder,
        data: &CountResultsData,
    ) -> ElectionCountContestBuilder {
        if let Some(previous_totals) = data.previous_totals {
            if let Some(voter_card_count) = previous_totals.voters_counts.voter_card_count {
                builder = builder.previous_total_uncounted_votes(
                    UncountedVotesReason::ValidVoterCards,
                    voter_card_count,
                );
            }

            builder = builder
                .previous_total_eligible_voter_count(self.get_eligible_voter_count(previous_totals))
                .previous_total_candidate_votes_count(
                    previous_totals.votes_counts.total_votes_candidates_count,
                )
                .previous_total_rejected_votes(
                    RejectedVotesReason::Blank,
                    previous_totals.votes_counts.blank_votes_count,
                )
                .previous_total_rejected_votes(
                    RejectedVotesReason::Invalid,
                    previous_totals.votes_counts.invalid_votes_count,
                )
                .previous_total_uncounted_votes(
                    UncountedVotesReason::ValidPollCards,
                    previous_totals.voters_counts.poll_card_count,
                )
                .previous_total_uncounted_votes(
                    UncountedVotesReason::ValidProxyCertificates,
                    previous_totals.voters_counts.proxy_certificate_count,
                )
                .previous_total_uncounted_votes(
                    UncountedVotesReason::AdmittedVoters,
                    previous_totals.voters_counts.total_admitted_voters_count,
                )
                .previous_total_uncounted_votes(
                    UncountedVotesReason::MoreBallotsCounted,
                    previous_totals.differences_counts.more_ballots_count.count,
                )
                .previous_total_uncounted_votes(
                    UncountedVotesReason::FewerBallotsCounted,
                    previous_totals.differences_counts.fewer_ballots_count.count,
                );
        }

        builder
    }

    /// Depending on the context of the totals coming from GSB or from HSB/CSB, the number of voters source is different.
    fn get_eligible_voter_count(&self, totals: &ElectionTotals) -> u32 {
        match totals.committee_specific {
            CommitteeSpecificTotals::HSB { number_of_voters }
            | CommitteeSpecificTotals::CSB { number_of_voters } => number_of_voters,
            CommitteeSpecificTotals::GSB(_) => self.number_of_voters,
        }
    }

    fn as_eml_count_selections(
        &self,
        votes: &[PoliticalGroupCandidateVotes],
        previous_votes: Option<&[PoliticalGroupCandidateVotes]>,
    ) -> Result<Vec<ElectionCountSelection>, EMLError> {
        let mut selections = vec![];

        for pg in votes {
            let epg = self.political_groups.iter().find(|p| p.number == pg.number);
            let previous_pg = previous_votes.and_then(|pv| {
                pv.iter()
                    .find(|previous_pg| previous_pg.number == pg.number)
            });

            selections.push(
                ElectionCountSelection::builder()
                    .affiliation(AffiliationSelection::new(
                        AffiliationId::from_str(&pg.number.as_internal_u32().to_string())?,
                        epg.map(|p| p.registered_name.as_str()).unwrap_or(""),
                    ))
                    .valid_votes(pg.total)
                    .previous_valid_votes_option(previous_pg.map(|pg| pg.total))
                    .build()?,
            );

            for can in &pg.candidate_votes {
                let previous_can = previous_pg.and_then(|p| {
                    p.candidate_votes
                        .iter()
                        .find(|prev_can| prev_can.number == can.number)
                });
                selections.push(
                    ElectionCountSelection::builder()
                        .candidate(CandidateId::from_str(
                            &can.number.as_internal_u32().to_string(),
                        )?)
                        .valid_votes(can.votes)
                        .previous_valid_votes_option(previous_can.map(|pc| pc.votes))
                        .build()?,
                );
            }
        }

        Ok(selections)
    }

    fn as_eml_reporting_unit_votes(
        &self,
        committee_session: &CommitteeSession,
        data_source: &DataEntrySource,
        results: &crate::domain::results::Results,
        previous_results: Option<(&DataEntrySource, &crate::domain::results::Results)>,
        committee_specific_totals: &CommitteeSpecificTotals,
    ) -> Result<ReportingUnitVotes, EMLError> {
        let mut builder = ReportingUnitVotes::builder()
            .identifier(ReportingUnitIdentifier::new(
                ReportingUnitIdentifierId::new(
                    data_source.eml_reporting_unit_identifier_number(&self.authority_id),
                )?,
                data_source.eml_reporting_unit_identifier_name(),
            ))
            .reporting_unit_type_option(match data_source {
                DataEntrySource::PollingStation(ps) => ps
                    .polling_station()
                    .polling_station_type
                    .map(|t| t.as_eml_reporting_unit_type()),
                _ => None,
            })
            .selections(self.as_eml_count_selections(
                results.political_group_votes(),
                previous_results.map(|pr| pr.1.political_group_votes()),
            )?);

        builder = self.add_unit_votes(builder, data_source, results);
        builder = self.add_unit_previous(builder, previous_results);

        builder = add_reporting_unit_investigations(
            builder,
            committee_session,
            data_source,
            committee_specific_totals,
        );
        builder.build()
    }

    fn add_unit_votes(
        &self,
        mut builder: ReportingUnitVotesBuilder,
        data_source: &DataEntrySource,
        results: &crate::domain::results::Results,
    ) -> ReportingUnitVotesBuilder {
        builder = builder
            .eligible_voter_count(match results {
                crate::domain::results::Results::DSOFirstSession(_)
                | crate::domain::results::Results::DSONextSession(_)
                | crate::domain::results::Results::CSOFirstSession(_)
                | crate::domain::results::Results::CSONextSession(_) => {
                    data_source.eml_eligible_voter_count().unwrap_or(0)
                }
                crate::domain::results::Results::GSB(gsb_results) => gsb_results.number_of_voters,
                crate::domain::results::Results::BSB(_) => {
                    unreachable!("BSB has no `number_of_voters`")
                }
            })
            .candidate_votes_count(results.votes_counts().total_votes_candidates_count)
            .rejected_votes(
                RejectedVotesReason::Blank,
                results.votes_counts().blank_votes_count,
            )
            .rejected_votes(
                RejectedVotesReason::Invalid,
                results.votes_counts().invalid_votes_count,
            )
            .uncounted_votes(
                UncountedVotesReason::ValidPollCards,
                results.voters_counts().poll_card_count,
            )
            .uncounted_votes(
                UncountedVotesReason::ValidProxyCertificates,
                results.voters_counts().proxy_certificate_count,
            )
            .uncounted_votes(
                UncountedVotesReason::AdmittedVoters,
                results.voters_counts().total_admitted_voters_count,
            )
            .uncounted_votes(
                UncountedVotesReason::MoreBallotsCounted,
                *results.differences_counts().more_ballots_count,
            )
            .uncounted_votes(
                UncountedVotesReason::FewerBallotsCounted,
                *results.differences_counts().fewer_ballots_count,
            );

        if let Some(voter_card_count) = results.voters_counts().voter_card_count {
            builder =
                builder.uncounted_votes(UncountedVotesReason::ValidVoterCards, voter_card_count);
        }

        builder
    }

    fn add_unit_previous(
        &self,
        mut builder: ReportingUnitVotesBuilder,
        results: Option<(&DataEntrySource, &crate::domain::results::Results)>,
    ) -> ReportingUnitVotesBuilder {
        if let Some((previous_data_source, previous_results)) = results {
            builder = builder
                .previous_eligible_voter_count(match previous_results {
                    crate::domain::results::Results::DSOFirstSession(_)
                    | crate::domain::results::Results::DSONextSession(_)
                    | crate::domain::results::Results::CSOFirstSession(_)
                    | crate::domain::results::Results::CSONextSession(_) => {
                        previous_data_source.eml_eligible_voter_count().unwrap_or(0)
                    }
                    crate::domain::results::Results::GSB(gsb_results) => {
                        gsb_results.number_of_voters
                    }
                    crate::domain::results::Results::BSB(_) => {
                        unreachable!("BSB has no `number_of_voters`")
                    }
                })
                .previous_candidate_votes_count(
                    previous_results.votes_counts().total_votes_candidates_count,
                )
                .previous_rejected_votes(
                    RejectedVotesReason::Blank,
                    previous_results.votes_counts().blank_votes_count,
                )
                .previous_rejected_votes(
                    RejectedVotesReason::Invalid,
                    previous_results.votes_counts().invalid_votes_count,
                )
                .previous_uncounted_votes(
                    UncountedVotesReason::ValidPollCards,
                    previous_results.voters_counts().poll_card_count,
                )
                .previous_uncounted_votes(
                    UncountedVotesReason::ValidProxyCertificates,
                    previous_results.voters_counts().proxy_certificate_count,
                )
                .previous_uncounted_votes(
                    UncountedVotesReason::AdmittedVoters,
                    previous_results.voters_counts().total_admitted_voters_count,
                )
                .previous_uncounted_votes(
                    UncountedVotesReason::MoreBallotsCounted,
                    *previous_results.differences_counts().more_ballots_count,
                )
                .previous_uncounted_votes(
                    UncountedVotesReason::FewerBallotsCounted,
                    *previous_results.differences_counts().fewer_ballots_count,
                );

            if let Some(voter_card_count) = previous_results.voters_counts().voter_card_count {
                builder = builder.previous_uncounted_votes(
                    UncountedVotesReason::ValidVoterCards,
                    voter_card_count,
                );
            }
        }
        builder
    }

    pub fn as_result_eml(
        &self,
        transaction_id: Option<u64>,
        timestamp: DateTime<Local>,
        nominations: &CandidateNominationDetails<PoliticalGroupCandidateVotes>,
    ) -> Result<ElectionResult, EMLError> {
        if self.committee_category != CommitteeCategory::CSB {
            return Err(EMLError::custom(
                "ElectionResult EML is only supported for CSB elections",
            ));
        }
        ElectionResult::builder()
            .version(EMLVersion::V1_3_1)
            .transaction_id(transaction_id.unwrap_or(1))
            .managing_authority(ManagingAuthority::new(
                AuthorityIdentifier::new(AuthorityId::new(self.authority_id.clone())?)
                    .with_name(self.authority_name.clone()),
            ))
            .creation_date_time(timestamp)
            .election_identifier(
                self.get_eml_election_identifier_builder()?
                    .build_for_result()?,
            )
            .contests([self.as_eml_result_contest(nominations)?])
            .build()
    }

    #[expect(clippy::excessive_nesting)]
    fn as_eml_result_contest(
        &self,
        nominations: &CandidateNominationDetails<PoliticalGroupCandidateVotes>,
    ) -> Result<ElectionResultContest, EMLError> {
        let mut selections = vec![];
        for pg in &self.political_groups {
            let pg_nominations = nominations
                .list_candidate_nomination
                .iter()
                .find(|lcn| lcn.list_number == pg.number && lcn.list_seats > 0);

            if let Some(pg_nominations) = pg_nominations {
                selections.push(
                    ElectionResultSelection::builder()
                        .affiliation(
                            eml_nl::documents::election_result::AffiliationSelection::new(
                                AffiliationId::from_str(&pg.number.as_internal_u32().to_string())?,
                                pg.registered_name.clone(),
                            ),
                        )
                        .elected(YesNoType::new(true))
                        .build()?,
                );

                for (idx, can_num) in pg_nominations
                    .nominated_candidate_ranking()
                    .iter()
                    .enumerate()
                {
                    let position = idx + 1;
                    let candidate = pg
                        .candidates
                        .iter()
                        .find(|c| c.number == *can_num)
                        .ok_or_else(|| {
                            EMLError::custom(format!(
                                "Candidate {} not found in political group {}",
                                can_num.as_internal_u32(),
                                pg.number.as_internal_u32()
                            ))
                        })?;
                    let preferentially_selected = pg_nominations
                        .preferential_candidate_nomination
                        .iter()
                        .any(|&cv| cv.number == *can_num);
                    selections.push(build_candidate_result(
                        candidate,
                        position,
                        preferentially_selected,
                    )?);
                }
            }
        }
        Ok(ElectionResultContest::new(
            ContestIdentifier::geen(),
            selections,
        ))
    }
}

fn build_candidate_result(
    can: &Candidate,
    position: usize,
    preferentially_selected: bool,
) -> Result<ElectionResultSelection, EMLError> {
    ElectionResultSelection::builder()
        .candidate({
            let mut builder = eml_nl::documents::election_result::CandidateSelection::builder()
                .identifier(CandidateId::from_str(&position.to_string())?)
                .name(
                    PersonName::new(can.last_name.clone())
                        .with_first_name_option(can.first_name.clone())
                        .with_initials_option(if can.initials.is_empty() {
                            None
                        } else {
                            Some(can.initials.clone())
                        })
                        .with_name_prefix_option(can.last_name_prefix.clone()),
                );

            if let Some(gender) = can.gender {
                builder = builder.gender_annex(gender);
            }

            builder = builder.locality_name(can.locality.clone());
            if let Some(country_code) = &can.country_code {
                builder = builder.country_name_code(country_code.clone());
            }

            builder.build()?
        })
        .elected(YesNoType::new(true))
        .ranking(if preferentially_selected {
            RankingType::First
        } else {
            RankingType::Second
        })
        .build()
}

fn add_reporting_unit_investigations(
    mut builder: ReportingUnitVotesBuilder,
    committee_session: &CommitteeSession,
    data_source: &DataEntrySource,
    committee_specific_totals: &CommitteeSpecificTotals,
) -> ReportingUnitVotesBuilder {
    use crate::domain::tabulation::{CommitteeSpecificTotals, GSBTotals};

    if !committee_session.is_next_session() {
        match committee_specific_totals {
            CommitteeSpecificTotals::GSB(GSBTotals::DSO(investigations)) => {
                let DataEntrySourceNumber::PollingStation(ref number) = data_source.number() else {
                    unreachable!()
                };
                builder = builder
                    .investigation(
                        InvestigationReason::UnexplainedDifference,
                        investigations.unaccounted_difference.contains(number),
                    )
                    .investigation(
                        InvestigationReason::OtherError,
                        investigations.other_error.contains(number),
                    )
                    .investigation(
                        InvestigationReason::ResultCorrected,
                        investigations.corrected_results.contains(number),
                    )
            }
            CommitteeSpecificTotals::GSB(GSBTotals::CSO(investigations)) => {
                let DataEntrySourceNumber::PollingStation(ref number) = data_source.number() else {
                    unreachable!()
                };
                builder = builder
                    .investigation(
                        InvestigationReason::OtherReason,
                        investigations.investigated_other_reason.contains(number),
                    )
                    .investigation(
                        InvestigationReason::PartiallyRecountedBallots,
                        investigations.ballots_recounted.contains(number),
                    )
                    .investigation(
                        InvestigationReason::AdmittedVotersReestablished,
                        investigations.admitted_voters_recounted.contains(number),
                    )
            }
            CommitteeSpecificTotals::HSB { .. } | CommitteeSpecificTotals::CSB { .. } => {
                // HSB and CSB totals have no investigations
            }
        }
    };

    builder
}

pub fn parse_polling_stations_eml_str(
    polling_stations_data: &str,
) -> Result<PollingStations, EMLImportError> {
    Ok(PollingStations::parse_eml(polling_stations_data, EMLParsingMode::StrictFallback).ok()?)
}

/// The voting channel of the polling stations of a committee (postal for NBSB,
/// polling otherwise).
fn voting_channel_for(committee_category: CommitteeCategory) -> VotingChannelType {
    match committee_category {
        CommitteeCategory::NBSB => VotingChannelType::Postal,
        CommitteeCategory::GSB | CommitteeCategory::HSB | CommitteeCategory::CSB => {
            VotingChannelType::Polling
        }
    }
}

pub fn polling_stations_from_eml_str(
    polling_stations_data: &str,
    committee_category: CommitteeCategory,
) -> Result<
    (
        crate::domain::polling_station::PollingStationsElectionIdentifier,
        Vec<crate::domain::polling_station::PollingStationRequest>,
    ),
    EMLImportError,
> {
    let polling_stations = parse_polling_stations_eml_str(polling_stations_data)?;
    Ok((
        election_identifier_from_eml(&polling_stations)?,
        polling_stations_from_eml(&polling_stations, committee_category)?,
    ))
}

pub fn election_identifier_from_eml(
    polling_stations: &PollingStations,
) -> Result<crate::domain::polling_station::PollingStationsElectionIdentifier, EMLImportError> {
    let identifier = &polling_stations.election_event.election.identifier;
    Ok(
        crate::domain::polling_station::PollingStationsElectionIdentifier {
            election_id: identifier.id.cloned_value()?.value().to_owned(),
            election_date: identifier.election_date.copied_value()?.date,
        },
    )
}

/// Read polling stations from a polling stations EML (110b).
pub fn polling_stations_from_eml(
    polling_stations: &PollingStations,
    committee_category: CommitteeCategory,
) -> Result<Vec<crate::domain::polling_station::PollingStationRequest>, EMLImportError> {
    let contest = single_contest(&polling_stations.election_event.election.contests)?;

    if contest.polling_places.is_empty() {
        return Err(EMLImportError::MissingPollingStations);
    }
    let expected_channel = voting_channel_for(committee_category);
    contest
        .polling_places
        .iter()
        .map(|place| polling_station_from_eml(place, expected_channel))
        .collect()
}

fn polling_station_from_eml(
    place: &PollingPlace,
    expected_channel: VotingChannelType,
) -> Result<crate::domain::polling_station::PollingStationRequest, EMLImportError> {
    if place.channel.copied_value()? != expected_channel {
        return Err(EMLImportError::PollingStationChannelMismatch);
    }
    let physical_location = &place.physical_location;
    let pspl = &physical_location.polling_station;
    let locality = &physical_location.address.locality;
    let name = locality.locality_name.name.to_string();
    let number = Some(
        pspl.id
            .copied_value()?
            .value()
            .try_into()
            .map_err(|_| EMLImportError::NumberOfPollingStationsNotInRange)?,
    );
    if expected_channel == VotingChannelType::Postal {
        return Ok(crate::domain::polling_station::PollingStationRequest {
            name,
            number,
            number_of_voters: None,
            polling_station_type: None,
            address: String::new(),
            postal_code: String::new(),
            locality: String::new(),
        });
    }

    // Only the first EML 1.3 location is used
    let location = physical_location.address.locations.first();
    Ok(crate::domain::polling_station::PollingStationRequest {
        name,
        number,
        number_of_voters: pspl.data.parse::<u32>().ok(),
        polling_station_type: physical_location
            .reporting_unit_type
            .as_ref()
            .map(|t| t.copied_value())
            .transpose()?
            .map(crate::domain::polling_station::PollingStationType::from_eml_reporting_unit_type),
        address: location.map(location_address).unwrap_or_default(),
        // A postal code in the location takes precedence over the legacy postal code
        postal_code: match location.and_then(|l| l.postal_code.as_ref()) {
            Some(postal_code) => postal_code.raw().trim().to_string(),
            None => locality
                .postal_code
                .as_ref()
                .map(|pc| &pc.number.number[..])
                .unwrap_or("")
                .to_string(),
        },
        locality: location
            .and_then(|l| l.city.as_deref())
            .unwrap_or("")
            .trim()
            .to_string(),
    })
}

/// Formats the address of an EML location as e.g. `Street 12A bis Ingang achterom`.
fn location_address(location: &Location) -> String {
    let number = location.number.as_ref().map(|n| n.raw());
    let house_number = format!(
        "{}{}",
        number.as_deref().unwrap_or("").trim(),
        location.letter.as_deref().unwrap_or("").trim()
    );
    [
        location.street_name.as_deref(),
        Some(&house_number[..]),
        location.number_addition.as_deref(),
        location.additional_address_information.as_deref(),
    ]
    .into_iter()
    .flatten()
    .map(str::trim)
    .filter(|part| !part.is_empty())
    .collect::<Vec<_>>()
    .join(" ")
}

/// Builds the EML location of a polling station. Abacus stores the address as free text,
/// so it is exported as additional address information instead of being split into parts.
fn polling_station_location(ps: &crate::domain::polling_station::PollingStation) -> Location {
    let non_empty = |s: &str| (!s.is_empty()).then(|| s.to_string());
    let mut location = Location::new()
        .with_additional_address_information_option(non_empty(&ps.address))
        .with_city_option(non_empty(&ps.locality));
    // The postal code is not validated in Abacus, so it is exported verbatim.
    location.postal_code = non_empty(&ps.postal_code).map(StringValue::from_raw);
    location
}

pub fn number_of_voters_from_polling_stations_eml(
    polling_stations: &PollingStations,
) -> Result<u32, EMLImportError> {
    let contest = single_contest(&polling_stations.election_event.election.contests)?;

    Ok(max_votes(&contest.max_votes))
}

impl crate::domain::polling_station::PollingStationType {
    /// Converts this polling station type to the corresponding EML reporting unit type.
    pub fn as_eml_reporting_unit_type(&self) -> eml_nl::utils::ReportingUnitType {
        match self {
            crate::domain::polling_station::PollingStationType::FixedLocation => {
                eml_nl::utils::ReportingUnitType::FixedLocation
            }
            crate::domain::polling_station::PollingStationType::Special => {
                eml_nl::utils::ReportingUnitType::Special
            }
            crate::domain::polling_station::PollingStationType::Mobile => {
                eml_nl::utils::ReportingUnitType::Mobile
            }
        }
    }

    /// Converts an EML reporting unit type to the corresponding polling station type.
    pub fn from_eml_reporting_unit_type(
        reporting_unit_type: eml_nl::utils::ReportingUnitType,
    ) -> Self {
        match reporting_unit_type {
            eml_nl::utils::ReportingUnitType::FixedLocation => {
                crate::domain::polling_station::PollingStationType::FixedLocation
            }
            eml_nl::utils::ReportingUnitType::Special => {
                crate::domain::polling_station::PollingStationType::Special
            }
            eml_nl::utils::ReportingUnitType::Mobile => {
                crate::domain::polling_station::PollingStationType::Mobile
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::assert_matches;

    use apportionment::Fraction;
    use eml_nl::{
        EMLErrorKind, documents::election_result::ElectionResultSelectionType, io::EMLWrite as _,
        utils::StringValue,
    };

    use super::*;
    use crate::domain::{
        committee_session::{CommitteeSessionId, committee_session_fixture},
        data_entry::{DataEntryId, DataEntrySource},
        election::{ElectionCategory, tests::election_fixture},
        polling_station::{
            PollingStationFirstSession, PollingStationForSession, PollingStationType,
            test_helpers::polling_stations_fixture,
        },
        results::{
            Results, count::Count, political_group_candidate_votes::CandidateVotes,
            tests::example_results,
        },
    };

    #[test]
    fn test_candidates_require_single_contest() {
        let (mut election, _) =
            NewElection::from_eml_str(include_str!("tests/eml110a_test.eml.xml"), None, false)
                .unwrap();
        let mut candidates = CandidateLists::parse_eml(
            include_str!("tests/eml230b_test.eml.xml"),
            EMLParsingMode::Strict,
        )
        .unwrap();
        let contests = &mut candidates.candidate_list.election.contests;
        contests.push(contests[0].clone());
        assert_matches!(
            election.add_candidates_from_eml(&candidates, &CommitteeDistrict::None),
            Err(EMLImportError::InvalidNumberOfContests { found: 2 })
        );

        candidates.candidate_list.election.contests.clear();
        assert_matches!(
            election.add_candidates_from_eml(&candidates, &CommitteeDistrict::None),
            Err(EMLImportError::InvalidNumberOfContests { found: 0 })
        );
    }

    #[test]
    fn test_polling_stations_require_single_contest() {
        let mut polling_stations =
            parse_polling_stations_eml_str(include_str!("tests/eml110b_test.eml.xml")).unwrap();
        let contests = &mut polling_stations.election_event.election.contests;
        contests.push(contests[0].clone());
        assert_matches!(
            polling_stations_from_eml(&polling_stations, CommitteeCategory::GSB),
            Err(EMLImportError::InvalidNumberOfContests { found: 2 })
        );
        assert_matches!(
            number_of_voters_from_polling_stations_eml(&polling_stations),
            Err(EMLImportError::InvalidNumberOfContests { found: 2 })
        );

        polling_stations.election_event.election.contests.clear();
        assert_matches!(
            polling_stations_from_eml(&polling_stations, CommitteeCategory::GSB),
            Err(EMLImportError::InvalidNumberOfContests { found: 0 })
        );
        assert_matches!(
            number_of_voters_from_polling_stations_eml(&polling_stations),
            Err(EMLImportError::InvalidNumberOfContests { found: 0 })
        );
    }

    fn source_and_results_gsb(voter_card_count: Option<Count>) -> (DataEntrySource, Results) {
        let mut results = example_results();
        if let Some(vcc) = voter_card_count {
            results.votes_counts_mut().invalid_votes_count += vcc;
            results.votes_counts_mut().total_votes_cast_count += vcc;
            results.voters_counts_mut().voter_card_count = Some(vcc);
            results.voters_counts_mut().total_admitted_voters_count += vcc;
        }

        (
            DataEntrySource::PollingStation(PollingStationForSession::First(
                PollingStationFirstSession {
                    committee_session_id: CommitteeSessionId::from(0),
                    polling_station: polling_stations_fixture(&[100]).remove(0),
                    data_entry_id: DataEntryId::from(0),
                },
            )),
            results,
        )
    }

    #[test]
    fn test_election_validate_missing_election_domain() {
        let data =
            include_str!("../eml/tests/eml110a_invalid_election_missing_election_domain.eml.xml");
        let res = NewElection::from_eml_str(data, None, false).unwrap_err();
        assert_matches!(res, EMLImportError::MissingElectionDomain)
    }

    #[test]
    fn test_invalid_election_limited_elections_supported() {
        let data = include_str!(
            "../eml/tests/eml110a_invalid_election_limited_elections_supported.eml.xml"
        );
        let res = NewElection::from_eml_str(data, None, false).unwrap_err();
        dbg!(&res);
        assert_matches!(res, EMLImportError::LimitedElectionsSupported);
    }

    #[test]
    fn test_invalid_election_category_and_sub_category_do_not_match() {
        let data = include_str!(
            "tests/eml110a_invalid_election_category_and_sub_category_mismatch.eml.xml"
        );
        let res = NewElection::from_eml_str(data, None, false).unwrap_err();
        dbg!(&res);
        assert_matches!(res, EMLImportError::EMLError(e) if matches!(e.kind(), EMLErrorKind::InvalidElectionSubcategory));
    }

    #[test]
    fn test_election_committee_fallback_works() {
        let data = include_str!("tests/definitions/Verkiezingsdefinitie_PS2023_Gelderland.eml.xml");
        let res =
            NewElection::from_eml_str(data, Some((CommitteeCategory::GSB, None)), true).unwrap();
        assert_eq!(res.0.authority_id, "CSB");

        let res = NewElection::from_eml_str(data, Some((CommitteeCategory::GSB, None)), false)
            .unwrap_err();
        assert_matches!(res, EMLImportError::UnknownCommittee);
    }

    #[test]
    fn test_format_election_name() {
        assert_eq!(
            format_election_name(
                "Algemeen bestuur van het waterschap Juinen 2023",
                ElectionCategory::WaterAuthority
            ),
            "Waterschap Juinen 2023"
        );
        assert_eq!(
            format_election_name(
                "   algemeen Bestuur van Het Wetterskip Juinen 2023",
                ElectionCategory::WaterAuthority
            ),
            "Wetterskip Juinen 2023"
        );
        assert_eq!(
            format_election_name(
                "Algemeen bestuur van het hoogheemraadschap van Juinen 2023",
                ElectionCategory::WaterAuthority
            ),
            "Hoogheemraadschap van Juinen 2023"
        );
        assert_eq!(
            format_election_name("waterschap Juinen 2023", ElectionCategory::WaterAuthority),
            "Waterschap Juinen 2023"
        );
        assert_eq!(
            format_election_name(
                "Algemeen bestuur van het gemeente 2023",
                ElectionCategory::Municipal
            ),
            "Algemeen bestuur van het gemeente 2023"
        );
        assert_eq!(
            format_election_name(
                "Provinciale Staten Juinen 2023",
                ElectionCategory::Provincial
            ),
            "Provinciale Staten Juinen 2023"
        );
        assert_eq!(
            format_election_name(
                "Tweede Kamer der Staten-Generaal 2025",
                ElectionCategory::HouseOfRepresentatives
            ),
            "Tweede Kamer 2025"
        )
    }

    #[test]
    fn test_eml_reporting_unit_type_conversion() {
        use eml_nl::utils::ReportingUnitType;

        assert_eq!(
            PollingStationType::FixedLocation.as_eml_reporting_unit_type(),
            ReportingUnitType::FixedLocation
        );
        assert_eq!(
            PollingStationType::Special.as_eml_reporting_unit_type(),
            ReportingUnitType::Special
        );
        assert_eq!(
            PollingStationType::Mobile.as_eml_reporting_unit_type(),
            ReportingUnitType::Mobile
        );

        assert_eq!(
            PollingStationType::from_eml_reporting_unit_type(ReportingUnitType::FixedLocation),
            PollingStationType::FixedLocation
        );
        assert_eq!(
            PollingStationType::from_eml_reporting_unit_type(ReportingUnitType::Special),
            PollingStationType::Special
        );
        assert_eq!(
            PollingStationType::from_eml_reporting_unit_type(ReportingUnitType::Mobile),
            PollingStationType::Mobile
        );
    }

    #[test]
    fn test_water_authority_election_name_from_eml() {
        let data = include_str!("tests/definitions/Verkiezingsdefinitie_AB2023_Limburg.eml.xml");
        let (election, _) =
            NewElection::from_eml_str(data, Some((CommitteeCategory::GSB, None)), true).unwrap();
        assert_eq!(election.name, "Waterschap Limburg 2023");
    }

    #[test]
    fn test_provincial_election_selected_gsb() {
        let data = include_str!("tests/definitions/Verkiezingsdefinitie_PS2023_Limburg.eml.xml");
        let region = RegionKey {
            category: crate::domain::election::RegionCategory::Municipality,
            number: Some(983),
        };
        let (election, _) =
            NewElection::from_eml_str(data, Some((CommitteeCategory::GSB, Some(region))), false)
                .unwrap();
        assert_eq!(election.name, "Provinciale Staten Limburg 2023");
        assert_eq!(election.location, "Venlo");
        assert_eq!(election.authority_id, "0983");
        assert_eq!(election.district.region_details().unwrap().name, "Venlo");
    }

    #[test]
    fn test_get_eml_election_identifier_builder_election_name() {
        let mut election = election_fixture(
            ElectionCategory::WaterAuthority,
            CommitteeCategory::GSB,
            &[0],
        );
        election.official_name = "Algemeen bestuur van het waterschap Juinen 2023".to_string();
        election.name = "Waterschap Juinen 2023".to_string();
        let builder = election.get_eml_election_identifier_builder().unwrap();
        let election_definition = builder.build_for_definition().unwrap();
        assert_eq!(election_definition.name.to_string(), election.official_name);
    }

    #[test]
    fn test_as_count_eml_csb() {
        let election = election_fixture(ElectionCategory::Municipal, CommitteeCategory::CSB, &[0]);
        let committee_session = committee_session_fixture(election.id);
        let totals = ElectionTotals::tabulate(&election, &[]).unwrap();

        let eml_count = election
            .as_count_eml(
                None,
                &committee_session,
                &CountResultsData::new(&[], &HashMap::new(), &totals, None),
                Local::now(),
            )
            .unwrap();
        assert_eq!(
            eml_count
                .managing_authority
                .authority_identifier
                .id
                .cloned_value()
                .unwrap()
                .value(),
            "CSB"
        );
    }

    #[test]
    fn test_as_count_eml_gsb() {
        let election = election_fixture(ElectionCategory::Municipal, CommitteeCategory::GSB, &[0]);
        let committee_session = committee_session_fixture(election.id);
        let totals = ElectionTotals::tabulate(&election, &[]).unwrap();

        let eml_count = election
            .as_count_eml(
                None,
                &committee_session,
                &CountResultsData::new(&[], &HashMap::new(), &totals, None),
                Local::now(),
            )
            .unwrap();
        assert_eq!(
            eml_count
                .managing_authority
                .authority_identifier
                .id
                .cloned_value()
                .unwrap()
                .value(),
            "0000"
        );

        assert_eq!(
            eml_count
                .count
                .counting_method
                .unwrap()
                .copied_value()
                .unwrap(),
            eml_nl::common::CountingMethodCode::CSO
        );

        assert_eq!(
            eml_count.count.phase.unwrap().copied_value().unwrap(),
            eml_nl::common::PhaseCode::FirstSession
        );
    }

    #[test]
    fn test_as_eml_result() {
        let election = election_fixture(ElectionCategory::Municipal, CommitteeCategory::CSB, &[2]);
        let cv1 = CandidateVotes {
            number: CandidateNumber::from(1),
            votes: 400,
        };
        let cv2 = CandidateVotes {
            number: CandidateNumber::from(2),
            votes: 600,
        };
        let details = CandidateNominationDetails {
            preference_threshold: apportionment::PreferenceThreshold {
                percentage: 25,
                number_of_votes: Fraction::new(1000, 1),
            },
            chosen_candidates: vec![
                apportionment::Candidate {
                    list_number: PGNumber::from(1),
                    candidate_number: CandidateNumber::from(2),
                },
                apportionment::Candidate {
                    list_number: PGNumber::from(1),
                    candidate_number: CandidateNumber::from(1),
                },
            ],
            list_candidate_nomination: vec![apportionment::ListCandidateNomination {
                list_number: PGNumber::from(1),
                list_seats: 2,
                preferential_candidate_nomination: vec![&cv2, &cv1],
                other_candidate_nomination: vec![],
                candidate_ranking: apportionment::CandidateRanking::Updated(vec![
                    CandidateNumber::from(2),
                    CandidateNumber::from(1),
                ]),
            }],
        };

        let eml_result = election
            .as_result_eml(None, Local::now(), &details)
            .unwrap();
        let auth_id = eml_result.managing_authority.authority_identifier.id;
        assert_eq!(auth_id.cloned_value().unwrap().value(), "CSB");

        let contests = &eml_result.result.election.contests;
        let selections = &contests.first().unwrap().selections;

        // check that the first selection (i.e. first affiliation) has no ranking
        assert!(selections.first().unwrap().ranking.is_none());

        // check that the second selection (i.e. first selected candidate) has CandidateId 1 even though it is candidate number 2
        let first_can = selections.get(1).unwrap();
        let ElectionResultSelectionType::Candidate(first_can_sel) = &first_can.selection_type
        else {
            panic!("Expected selection to be a candidate");
        };
        assert_eq!(first_can_sel.identifier.id.raw().as_ref(), "1");

        // check that the third selection (i.e. second selected candidate) has CandidateId 2 even though it is candidate number 1
        let second_can = selections.get(2).unwrap();
        let ElectionResultSelectionType::Candidate(second_can_sel) = &second_can.selection_type
        else {
            panic!("Expected selection to be a candidate");
        };
        assert_eq!(second_can_sel.identifier.id.raw().as_ref(), "2");
    }

    #[test]
    fn test_as_eml_count_contest() {
        // CSB elections take the eligible voter count from the totals
        let election = election_fixture(ElectionCategory::Municipal, CommitteeCategory::CSB, &[2]);
        let committee_session = committee_session_fixture(election.id);
        let mut totals = ElectionTotals::tabulate(&election, &[]).unwrap();
        totals.committee_specific = CommitteeSpecificTotals::CSB {
            number_of_voters: 1001,
        };

        let result_csb = election
            .as_eml_count_contest(
                &committee_session,
                &CountResultsData::new(&[], &HashMap::new(), &totals, None),
            )
            .unwrap();
        let total_votes_csb = result_csb.total_votes.unwrap();
        assert_eq!(
            total_votes_csb.eligible_voter_count,
            StringValue::from_value(1001u64)
        );
        assert!(
            !total_votes_csb
                .uncounted_votes
                .contains_key(&UncountedVotesReason::ValidVoterCards)
        );
        assert!(result_csb.reporting_unit_votes.is_empty());

        // GSB elections take the eligible voter count from the election (default number_of_voters=1000)
        let election = election_fixture(ElectionCategory::Municipal, CommitteeCategory::GSB, &[2]);
        let committee_session = committee_session_fixture(election.id);
        let totals = ElectionTotals::tabulate(&election, &[]).unwrap();
        let result_gsb = election
            .as_eml_count_contest(
                &committee_session,
                &CountResultsData::new(
                    &[source_and_results_gsb(None)],
                    &HashMap::new(),
                    &totals,
                    None,
                ),
            )
            .unwrap();

        let total_votes_gsb = result_gsb.total_votes.unwrap();
        assert_eq!(
            total_votes_gsb.eligible_voter_count,
            StringValue::from_value(1000u64)
        );

        assert_eq!(
            total_votes_gsb
                .uncounted_votes
                .get(&UncountedVotesReason::ValidVoterCards),
            None
        );
        assert!(
            !result_gsb
                .reporting_unit_votes
                .first()
                .unwrap()
                .uncounted_votes
                .contains_key(&UncountedVotesReason::ValidVoterCards)
        );
    }

    #[test]
    fn test_as_eml_count_contest_with_voter_cards() {
        let election = election_fixture(ElectionCategory::Municipal, CommitteeCategory::GSB, &[2]);
        let committee_session = committee_session_fixture(election.id);
        let mut totals = ElectionTotals::tabulate(&election, &[]).unwrap();
        totals.voters_counts.voter_card_count = Some(42);

        let result = election
            .as_eml_count_contest(
                &committee_session,
                &CountResultsData::new(
                    &[source_and_results_gsb(Some(17))],
                    &HashMap::new(),
                    &totals,
                    None,
                ),
            )
            .unwrap();

        assert_eq!(
            result
                .total_votes
                .unwrap()
                .uncounted_votes
                .get(&UncountedVotesReason::ValidVoterCards),
            Some(&StringValue::from_value(42u64))
        );
        assert_eq!(
            result
                .reporting_unit_votes
                .first()
                .unwrap()
                .uncounted_votes
                .get(&UncountedVotesReason::ValidVoterCards),
            Some(&StringValue::from_value(17u64))
        );
    }

    #[test]
    fn test_as_eml_count_contest_with_previous_values() {
        let election = election_fixture(
            ElectionCategory::WaterAuthority,
            CommitteeCategory::GSB,
            &[2, 2],
        );
        let committee_session = committee_session_fixture(election.id);
        let (prev_source, prev_results) = source_and_results_gsb(Some(17));
        let (new_source, new_results) = source_and_results_gsb(Some(42));
        let totals =
            ElectionTotals::tabulate(&election, &[(new_source.clone(), new_results.clone())])
                .unwrap();
        let prev_totals =
            ElectionTotals::tabulate(&election, &[(prev_source.clone(), prev_results.clone())])
                .unwrap();

        let result = election
            .as_eml_count_contest(
                &committee_session,
                &CountResultsData::new(
                    &[(new_source, new_results)],
                    &HashMap::from([(prev_source.number(), (prev_source, prev_results))]),
                    &totals,
                    Some(&prev_totals),
                ),
            )
            .unwrap();

        assert_eq!(
            result
                .total_votes
                .as_ref()
                .unwrap()
                .uncounted_votes
                .get(&UncountedVotesReason::ValidVoterCards),
            Some(&StringValue::from_value(42u64))
        );
        assert_eq!(
            result
                .total_votes
                .as_ref()
                .unwrap()
                .previous_uncounted_votes
                .get(&UncountedVotesReason::ValidVoterCards),
            Some(&StringValue::from_value(17u64))
        );
        assert_eq!(
            result
                .reporting_unit_votes
                .first()
                .unwrap()
                .uncounted_votes
                .get(&UncountedVotesReason::ValidVoterCards),
            Some(&StringValue::from_value(42u64))
        );
        assert_eq!(
            result
                .reporting_unit_votes
                .first()
                .unwrap()
                .previous_uncounted_votes
                .get(&UncountedVotesReason::ValidVoterCards),
            Some(&StringValue::from_value(17u64))
        );
    }

    #[test]
    fn test_max_votes_extraction() {
        assert_eq!(max_votes(&StringValue::Raw("0".into())), 0);
        assert_eq!(max_votes(&StringValue::Raw("-1".into())), 0);
        assert_eq!(max_votes(&StringValue::Raw("not-a-number".into())), 0);
        assert_eq!(max_votes(&StringValue::Raw("100".into())), 100);
        assert_eq!(
            max_votes(&StringValue::Parsed(NonZeroU64::new(10).unwrap())),
            10
        );
        assert_eq!(
            max_votes(&StringValue::Parsed(NonZeroU64::new(u64::MAX).unwrap())),
            0
        );
        assert_eq!(
            max_votes(&StringValue::Parsed(
                NonZeroU64::new((u32::MAX as u64) + 1).unwrap()
            )),
            0
        );
        assert_eq!(
            max_votes(&StringValue::Parsed(
                NonZeroU64::new(u32::MAX as u64).unwrap()
            )),
            u32::MAX
        );
    }

    #[test]
    fn test_as_polling_stations_eml() {
        let election = election_fixture(ElectionCategory::Municipal, CommitteeCategory::GSB, &[0]);
        let mut polling_stations = polling_stations_fixture(&[1000, 2000]);

        // Override first ps: in Abacus the number of voters is optional, in EML it is not.
        polling_stations[0].number_of_voters = None;

        let eml = election
            .as_polling_stations_eml(&polling_stations, None, None)
            .unwrap();

        let first = &eml.election_event.election.contests[0].polling_places[0].physical_location;

        // Locality name is the polling station name, not the physical location (Testdorp).
        assert_eq!(&first.address.locality.locality_name.name[..], "Testplek 1");

        // The polling station id is the polling station number, not the database id (1)
        assert_eq!(first.polling_station.id.raw(), "31");

        // `number_of_voters: None` results in "0" (optional in Abacus, not in EML, so we expect the default value).
        assert_eq!(&first.polling_station.data[..], "0");

        let second = &eml.election_event.election.contests[0].polling_places[1].physical_location;
        assert_eq!(
            &second.address.locality.locality_name.name[..],
            "Testplek 2"
        );
        assert_eq!(second.polling_station.id.raw(), "32");
        assert_eq!(&second.polling_station.data[..], "2000");
    }

    /// Address, postal code, locality and type of the imported polling stations.
    fn imported_locations(xml: &str) -> Vec<(String, String, String, Option<PollingStationType>)> {
        locations(
            polling_stations_from_eml_str(xml, CommitteeCategory::GSB)
                .unwrap()
                .1,
        )
    }

    fn locations(
        polling_stations: Vec<crate::domain::polling_station::PollingStationRequest>,
    ) -> Vec<(String, String, String, Option<PollingStationType>)> {
        polling_stations
            .into_iter()
            .map(|ps| {
                (
                    ps.address,
                    ps.postal_code,
                    ps.locality,
                    ps.polling_station_type,
                )
            })
            .collect()
    }

    fn location(
        address: &str,
        postal_code: &str,
        locality: &str,
        polling_station_type: Option<PollingStationType>,
    ) -> (String, String, String, Option<PollingStationType>) {
        (
            address.to_string(),
            postal_code.to_string(),
            locality.to_string(),
            polling_station_type,
        )
    }

    #[test]
    fn test_polling_stations_from_legacy_eml() {
        let (_, polling_stations) = polling_stations_from_eml_str(
            include_str!("./tests/eml110b_test.eml.xml"),
            CommitteeCategory::GSB,
        )
        .unwrap();

        assert_eq!(polling_stations.len(), 20);
        let first = &polling_stations[0];
        assert_eq!(first.name, "Stadhuis");
        assert_eq!(first.number, Some(1));
        assert_eq!(first.number_of_voters, Some(1273));
        assert_eq!(first.polling_station_type, None);
        assert_eq!(first.address, "");
        assert_eq!(first.postal_code, "1011 PN");
        assert_eq!(first.locality, "");
    }

    #[test]
    fn test_polling_stations_from_eml_with_locations() {
        let (_, polling_stations) = polling_stations_from_eml_str(
            include_str!("./tests/eml110b_v1_3_1.eml.xml"),
            CommitteeCategory::GSB,
        )
        .unwrap();

        // The name still comes from the legacy locality name.
        assert_eq!(
            polling_stations
                .iter()
                .map(|ps| ps.name.as_str())
                .collect::<Vec<_>>(),
            [
                "Stadhuis",
                "Melkweg",
                "Op Rolletjes",
                "Ziekenhuis",
                "Bibliotheek",
                "Sporthal",
                "Buurthuis"
            ]
        );

        assert_eq!(
            locations(polling_stations),
            [
                // Legacy address only
                location("", "1011 PN", "", None),
                // Structured address combined with additional information,
                // the location postal code overrides the legacy postal code
                location(
                    "Lijnbaansgracht 234A bis Ingang achterom",
                    "1017 PH",
                    "Amsterdam",
                    Some(PollingStationType::FixedLocation),
                ),
                // Additional address information only, legacy postal code fallback
                location(
                    "Parkeerplaats bij de Rijksweg A12, 1",
                    "1234 YQ",
                    "Heemdamseburg",
                    Some(PollingStationType::Mobile),
                ),
                // Later locations do not fill in missing fields
                location("Hoofdweg", "", "", Some(PollingStationType::Special)),
                // An empty location postal code overrides the legacy postal code
                location("Kerkstraat 3", "", "", None),
                // Malformed values are imported verbatim
                location("Sportlaan 12-14", "1234ab", "", None),
                // Surrounding whitespace is trimmed, whitespace-only parts are skipped
                location("5 Achteringang", "1234 AB", "Juinen", None),
            ]
        );
    }

    #[test]
    fn test_polling_stations_from_eml_empty() {
        let eml = include_str!("./tests/eml110b_test.eml.xml");
        let mut polling_stations = parse_polling_stations_eml_str(eml).unwrap();

        polling_stations.election_event.election.contests[0]
            .polling_places
            .clear();

        let result = polling_stations_from_eml(&polling_stations, CommitteeCategory::GSB);
        assert_matches!(result, Err(EMLImportError::MissingPollingStations));
    }

    #[test]
    fn test_as_polling_stations_eml_location() {
        let election = election_fixture(ElectionCategory::Municipal, CommitteeCategory::GSB, &[0]);
        let mut polling_stations = polling_stations_fixture(&[1000, 2000, 3000]);
        polling_stations[1].polling_station_type = Some(PollingStationType::FixedLocation);
        polling_stations[2].polling_station_type = Some(PollingStationType::Mobile);
        polling_stations[2].address = "".to_string();
        polling_stations[2].locality = "".to_string();
        polling_stations[2].postal_code = "".to_string();

        let eml = election
            .as_polling_stations_eml(&polling_stations, None, None)
            .unwrap();
        let polling_places = &eml.election_event.election.contests[0].polling_places;

        assert_eq!(
            polling_places[0].channel.copied_value().unwrap(),
            VotingChannelType::Polling
        );
        let first = &polling_places[0].physical_location;
        // Legacy fields are preserved
        assert_eq!(&first.address.locality.locality_name.name[..], "Testplek 1");
        assert_eq!(
            &first
                .address
                .locality
                .postal_code
                .as_ref()
                .unwrap()
                .number
                .number[..],
            "1234 QY"
        );
        assert_eq!(first.reporting_unit_type.as_ref().unwrap().raw(), "Special");
        // Exactly one location, with only the address, postal code and locality set
        assert_eq!(
            first.address.locations,
            [Location {
                postal_code: Some(StringValue::from_raw("1234 QY")),
                city: Some("Testdorp".into()),
                additional_address_information: Some("Teststraat 2a".into()),
                ..Location::new()
            }]
        );

        assert_eq!(
            polling_places[1]
                .physical_location
                .reporting_unit_type
                .as_ref()
                .unwrap()
                .raw(),
            "FixedLocation"
        );

        // Empty fields are omitted
        let third = &polling_places[2].physical_location;
        assert_eq!(third.reporting_unit_type.as_ref().unwrap().raw(), "Mobile");
        assert_eq!(third.address.locations, [Location::new()]);
    }

    #[test]
    fn test_as_polling_stations_eml_without_type() {
        let election = election_fixture(ElectionCategory::Municipal, CommitteeCategory::GSB, &[0]);
        let mut polling_stations = polling_stations_fixture(&[1000]);
        polling_stations[0].polling_station_type = None;

        let eml = election
            .as_polling_stations_eml(&polling_stations, None, None)
            .unwrap();

        let first = &eml.election_event.election.contests[0].polling_places[0].physical_location;
        assert!(first.reporting_unit_type.is_none());
    }

    #[test]
    fn test_polling_stations_from_nbsb_eml() {
        let eml = include_str!("./tests/eml110b_TK_NBSB.eml.xml");
        let (_, polling_stations) =
            polling_stations_from_eml_str(eml, CommitteeCategory::NBSB).unwrap();

        assert_eq!(
            polling_stations
                .iter()
                .map(|ps| (ps.number, ps.name.as_str()))
                .collect::<Vec<_>>(),
            [
                (Some(1), "Land Aruba te Oranjestad"),
                (Some(2), "Land Curaçao te Willemstad"),
                (Some(3), "Land Sint Maarten te Philipsburg"),
                (Some(4), "Land Nederland te Den Haag"),
            ]
        );

        assert!(
            polling_stations
                .iter()
                .all(|ps| ps.number_of_voters.is_none() && ps.polling_station_type.is_none())
        );
    }

    #[test]
    fn test_postal_import_ignores_legacy_and_structured_addresses() {
        let xml = include_str!("./tests/eml110b_v1_3_1.eml.xml")
            .replace(r#"Channel="polling""#, r#"Channel="postal""#);
        let (_, stations) = polling_stations_from_eml_str(&xml, CommitteeCategory::NBSB).unwrap();

        assert_eq!(stations[0].name, "Stadhuis");
        for station in stations {
            assert!(station.address.is_empty());
            assert!(station.postal_code.is_empty());
            assert!(station.locality.is_empty());
            assert!(station.number_of_voters.is_none());
            assert!(station.polling_station_type.is_none());
        }
    }

    #[test]
    fn test_polling_stations_from_eml_channel_mismatch() {
        let postal = include_str!("./tests/eml110b_TK_NBSB.eml.xml");
        assert_matches!(
            polling_stations_from_eml_str(postal, CommitteeCategory::GSB).err(),
            Some(EMLImportError::PollingStationChannelMismatch)
        );

        let mixed = postal.replacen(r#"Channel="postal""#, r#"Channel="polling""#, 1);
        assert_ne!(mixed, postal);
        assert_matches!(
            polling_stations_from_eml_str(&mixed, CommitteeCategory::GSB).err(),
            Some(EMLImportError::PollingStationChannelMismatch)
        );

        let polling = include_str!("./tests/eml110b_test.eml.xml");
        assert_matches!(
            polling_stations_from_eml_str(polling, CommitteeCategory::NBSB).err(),
            Some(EMLImportError::PollingStationChannelMismatch)
        );
    }

    #[test]
    fn test_as_polling_stations_eml_roundtrip_nbsb() {
        let election = election_fixture(
            ElectionCategory::HouseOfRepresentatives,
            CommitteeCategory::NBSB,
            &[0],
        );
        let polling_stations = polling_stations_fixture(&[100]);

        let eml = election
            .as_polling_stations_eml(&polling_stations, None, None)
            .unwrap();
        let place = &eml.election_event.election.contests[0].polling_places[0];
        assert_eq!(
            place.channel.copied_value().unwrap(),
            VotingChannelType::Postal
        );
        let physical = &place.physical_location;
        assert_eq!(&physical.polling_station.data[..], "0");
        assert!(physical.reporting_unit_type.is_none());
        assert!(physical.address.locality.postal_code.is_none());
        assert!(physical.address.locations.is_empty());

        let xml = eml.write_eml_root_str(true, true).unwrap();
        let (_, imported) = polling_stations_from_eml_str(&xml, CommitteeCategory::NBSB).unwrap();
        assert_eq!(imported.len(), 1);
        assert_eq!(imported[0].number, Some(polling_stations[0].number));
        assert_eq!(imported[0].name, polling_stations[0].name);
        assert_eq!(imported[0].number_of_voters, None);
        assert_eq!(imported[0].polling_station_type, None);
    }

    #[test]
    fn test_as_polling_stations_eml_roundtrip() {
        let election = election_fixture(ElectionCategory::Municipal, CommitteeCategory::GSB, &[0]);
        let mut polling_stations = polling_stations_fixture(&[1000, 2000, 3000, 4000]);
        polling_stations[0].address =
            "Lijnbaansgracht 234A bis, ingang <achterom> & \"zij\"".into();
        polling_stations[0].locality = "'s-Hertogenbosch".into();
        polling_stations[0].postal_code = "1017 PH".into();
        polling_stations[1].polling_station_type = Some(PollingStationType::FixedLocation);
        polling_stations[2].polling_station_type = Some(PollingStationType::Mobile);
        polling_stations[3].polling_station_type = None;

        let xml = election
            .as_polling_stations_eml(&polling_stations, None, None)
            .unwrap()
            .write_eml_root_str(true, true)
            .unwrap();

        // Valid data can be parsed strictly
        PollingStations::parse_eml(&xml, EMLParsingMode::Strict)
            .ok()
            .unwrap();

        assert_eq!(
            imported_locations(&xml),
            [
                location(
                    "Lijnbaansgracht 234A bis, ingang <achterom> & \"zij\"",
                    "1017 PH",
                    "'s-Hertogenbosch",
                    Some(PollingStationType::Special),
                ),
                location(
                    "Teststraat 2a",
                    "1234 QY",
                    "Testdorp",
                    Some(PollingStationType::FixedLocation),
                ),
                location(
                    "Teststraat 2a",
                    "1234 QY",
                    "Testdorp",
                    Some(PollingStationType::Mobile),
                ),
                location("Teststraat 2a", "1234 QY", "Testdorp", None),
            ]
        );
    }

    #[test]
    fn test_as_polling_stations_eml_roundtrip_malformed_postal_code() {
        let election = election_fixture(ElectionCategory::Municipal, CommitteeCategory::GSB, &[0]);
        let mut polling_stations = polling_stations_fixture(&[1000]);
        polling_stations[0].postal_code = "1234qy".into();

        let xml = election
            .as_polling_stations_eml(&polling_stations, None, None)
            .unwrap()
            .write_eml_root_str(true, true)
            .unwrap();

        // The malformed postal code is exported verbatim, so strict parsing fails
        assert!(
            PollingStations::parse_eml(&xml, EMLParsingMode::Strict)
                .ok()
                .is_err()
        );

        // The fallback parser used for imports preserves it
        assert_eq!(imported_locations(&xml)[0].1, "1234qy");
    }

    #[test]
    fn test_candidate_gender() {
        let cases = [
            // Happy path
            (Some(Gender::Male), None, Some(CandidateGender::Male)),
            (Some(Gender::Female), None, Some(CandidateGender::Female)),
            (Some(Gender::Unknown), None, None),
            (None, Some(GenderAnnex::Male), Some(CandidateGender::Male)),
            (
                None,
                Some(GenderAnnex::Female),
                Some(CandidateGender::Female),
            ),
            (None, Some(GenderAnnex::Other), Some(CandidateGender::X)),
            (None, None, None),
            // Prefer GenderAnnex
            (
                Some(Gender::Male),
                Some(GenderAnnex::Female),
                Some(CandidateGender::Female),
            ),
            (
                Some(Gender::Unknown),
                Some(GenderAnnex::Male),
                Some(CandidateGender::Male),
            ),
            (
                Some(Gender::Female),
                Some(GenderAnnex::Other),
                Some(CandidateGender::X),
            ),
        ];

        for (gender, gender_annex, expected) in cases {
            let gender = gender.map(StringValue::from_value);
            let gender_annex = gender_annex.map(StringValue::from_value);
            let actual = candidate_gender(&gender, &gender_annex).unwrap();
            assert_eq!(expected, actual);
        }
    }
}
