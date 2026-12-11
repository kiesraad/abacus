use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::domain::{
    apportionment_state::DeceasedCandidate,
    election::{Candidate, CandidateGender, CandidateNumber, PGNumber},
    results::political_group_candidate_votes::{CandidateVotes, PoliticalGroupCandidateVotes},
};

#[derive(Clone, Copy, Debug, Serialize, Deserialize, ToSchema, PartialEq, Eq)]
pub enum ApportionmentWarning {
    AbsoluteMajorityAndListExhaustion,
    NotAllSeatsAssigned,
}

impl From<apportionment::ApportionmentWarning> for ApportionmentWarning {
    fn from(w: apportionment::ApportionmentWarning) -> Self {
        match w {
            apportionment::ApportionmentWarning::AbsoluteMajorityAndListExhaustion => {
                Self::AbsoluteMajorityAndListExhaustion
            }
            apportionment::ApportionmentWarning::NotAllSeatsAssigned => Self::NotAllSeatsAssigned,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, ToSchema, Clone, PartialEq)]
pub struct SeatAssignment {
    pub seats: u32,
    pub full_seats: u32,
    pub residual_seats: u32,
    pub quota: DisplayFraction,
    pub steps: Vec<SeatChangeStep>,
    pub standings: Vec<ListSeatAssignment>,
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema, PartialEq)]
pub struct SeatChangeStep {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub residual_seat_number: Option<u32>,
    pub change: SeatChange,
    pub standings: Vec<ListStanding>,
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema, PartialEq)]
#[serde(deny_unknown_fields, tag = "changed_by")]
pub enum SeatChange {
    HighestAverageAssignment(HighestAverageAssignedSeat),
    UniqueHighestAverageAssignment(HighestAverageAssignedSeat),
    LargestRemainderAssignment(LargestRemainderAssignedSeat),
    AbsoluteMajorityReassignment(AbsoluteMajorityReassignedSeat),
    ListExhaustionRemoval(ListExhaustionRemovedSeat),
}

impl SeatChange {
    /// Returns true if the seat was changed through the largest remainder assignment
    pub fn is_changed_by_largest_remainder_assignment(&self) -> bool {
        matches!(self, Self::LargestRemainderAssignment(_))
    }

    /// Returns true if the seat was changed through the highest average assignment
    pub fn is_changed_by_highest_average_assignment(&self) -> bool {
        matches!(self, Self::HighestAverageAssignment(_))
    }

    /// Returns true if the seat was changed through the unique highest average assignment
    pub fn is_changed_by_unique_highest_average_assignment(&self) -> bool {
        matches!(self, Self::UniqueHighestAverageAssignment(_))
    }

    /// Returns true if the seat was changed through the absolute majority reassignment
    pub fn is_changed_by_absolute_majority_reassignment(&self) -> bool {
        matches!(self, Self::AbsoluteMajorityReassignment(_))
    }

    /// Returns true if the seat was changed through the list exhaustion removal
    pub fn is_changed_by_list_exhaustion_removal(&self) -> bool {
        matches!(self, Self::ListExhaustionRemoval(_))
    }

    pub fn drawn_lots(&self) -> Option<&ListDrawingLotsVariant> {
        match self {
            Self::HighestAverageAssignment(highest_average_assigned_seat) => {
                highest_average_assigned_seat.drawing_lots.as_ref()
            }
            Self::UniqueHighestAverageAssignment(unique_highest_average_assigned_seat) => {
                unique_highest_average_assigned_seat.drawing_lots.as_ref()
            }
            Self::LargestRemainderAssignment(largest_remainder_assigned_seat) => {
                largest_remainder_assigned_seat.drawing_lots.as_ref()
            }
            Self::AbsoluteMajorityReassignment(absolute_majority_reassigned_seat) => {
                absolute_majority_reassigned_seat.drawing_lots.as_ref()
            }
            Self::ListExhaustionRemoval(_) => None,
        }
    }

    pub fn list_number_assigned(&self) -> PGNumber {
        match self {
            Self::HighestAverageAssignment(highest_average_assigned_seat) => {
                highest_average_assigned_seat.selected_list_number
            }
            Self::UniqueHighestAverageAssignment(unique_highest_average_assigned_seat) => {
                unique_highest_average_assigned_seat.selected_list_number
            }
            Self::LargestRemainderAssignment(largest_remainder_assigned_seat) => {
                largest_remainder_assigned_seat.selected_list_number
            }
            Self::AbsoluteMajorityReassignment(absolute_majority_reassigned_seat) => {
                absolute_majority_reassigned_seat.list_assigned_seat
            }
            Self::ListExhaustionRemoval(_) => unreachable!(),
        }
    }

    pub fn list_number_retracted(&self) -> PGNumber {
        match self {
            Self::HighestAverageAssignment(_)
            | Self::UniqueHighestAverageAssignment(_)
            | Self::LargestRemainderAssignment(_) => unreachable!(),
            Self::AbsoluteMajorityReassignment(absolute_majority_reassigned_seat) => {
                absolute_majority_reassigned_seat.list_retracted_seat
            }
            Self::ListExhaustionRemoval(list_exhaustion_removed_seat) => {
                list_exhaustion_removed_seat.list_retracted_seat
            }
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema, PartialEq)]
#[cfg_attr(test, derive(Default))]
pub struct HighestAverageAssignedSeat {
    pub selected_list_number: PGNumber,
    pub list_options: Vec<PGNumber>,
    pub list_assigned: Vec<PGNumber>,
    pub list_exhausted: Vec<PGNumber>,
    pub votes_per_seat: DisplayFraction,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub drawing_lots: Option<ListDrawingLotsVariant>,
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema, PartialEq)]
#[cfg_attr(test, derive(Default))]
pub struct LargestRemainderAssignedSeat {
    pub selected_list_number: PGNumber,
    pub list_options: Vec<PGNumber>,
    pub list_assigned: Vec<PGNumber>,
    pub remainder_votes: DisplayFraction,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub drawing_lots: Option<ListDrawingLotsVariant>,
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema, PartialEq)]
pub struct AbsoluteMajorityReassignedSeat {
    pub list_retracted_seat: PGNumber,
    pub list_assigned_seat: PGNumber,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub drawing_lots: Option<ListDrawingLotsVariant>,
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema, PartialEq)]
pub struct ListExhaustionRemovedSeat {
    pub list_retracted_seat: PGNumber,
    pub full_seat: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema, PartialEq)]
pub struct ListStanding {
    pub list_number: PGNumber,
    pub votes_cast: u64,
    pub remainder_votes: DisplayFraction,
    pub meets_remainder_threshold: bool,
    pub next_votes_per_seat: DisplayFraction,
    pub full_seats: u32,
    pub residual_seats: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema, PartialEq)]
pub struct ListSeatAssignment {
    pub list_number: PGNumber,
    pub votes_cast: u64,
    pub remainder_votes: DisplayFraction,
    pub meets_remainder_threshold: bool,
    pub full_seats: u32,
    pub residual_seats: u32,
    pub total_seats: u32,
}

#[derive(Debug, Serialize, Deserialize, ToSchema, PartialEq)]
pub struct CandidateNomination {
    pub preference_threshold: PreferenceThreshold,
    pub chosen_candidates: Vec<ChosenCandidate>,
    pub list_candidate_nomination: Vec<ListCandidateNomination>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema, PartialEq)]
pub struct PreferenceThreshold {
    pub percentage: u64,
    pub number_of_votes: DisplayFraction,
}

#[derive(Debug, Serialize, Deserialize, ToSchema, PartialEq)]
pub struct ListCandidateNomination {
    pub list_number: PGNumber,
    pub list_name: String,
    pub list_seats: u32,
    pub preferential_candidate_nomination: Vec<CandidateVotes>,
    pub other_candidate_nomination: Vec<CandidateVotes>,
    pub updated_candidate_ranking: Vec<Candidate>,
}

impl From<&apportionment::SeatChange<PGNumber>> for SeatChange {
    fn from(change: &apportionment::SeatChange<PGNumber>) -> Self {
        use apportionment::SeatChange::*;

        let as_highest_avg =
            |c: &apportionment::HighestAverageAssignedSeat<PGNumber>| HighestAverageAssignedSeat {
                selected_list_number: c.selected_list_number,
                list_options: c.list_options.clone(),
                list_assigned: c.list_assigned.clone(),
                list_exhausted: c.list_exhausted.clone(),
                votes_per_seat: DisplayFraction::from(c.votes_per_seat),
                drawing_lots: c.drawing_lots.clone().map(Into::into),
            };

        match change {
            HighestAverageAssignment(c) => SeatChange::HighestAverageAssignment(as_highest_avg(c)),
            UniqueHighestAverageAssignment(c) => {
                SeatChange::UniqueHighestAverageAssignment(as_highest_avg(c))
            }
            LargestRemainderAssignment(c) => {
                SeatChange::LargestRemainderAssignment(LargestRemainderAssignedSeat {
                    selected_list_number: c.selected_list_number,
                    list_options: c.list_options.clone(),
                    list_assigned: c.list_assigned.clone(),
                    remainder_votes: DisplayFraction::from(c.remainder_votes),
                    drawing_lots: c.drawing_lots.clone().map(Into::into),
                })
            }
            AbsoluteMajorityReassignment(c) => {
                SeatChange::AbsoluteMajorityReassignment(AbsoluteMajorityReassignedSeat {
                    list_retracted_seat: c.list_retracted_seat,
                    list_assigned_seat: c.list_assigned_seat,
                    drawing_lots: c.drawing_lots.clone().map(Into::into),
                })
            }
            ListExhaustionRemoval(c) => {
                SeatChange::ListExhaustionRemoval(ListExhaustionRemovedSeat {
                    list_retracted_seat: c.list_retracted_seat,
                    full_seat: c.full_seat,
                })
            }
        }
    }
}

impl From<&apportionment::SeatChangeStep<PGNumber>> for SeatChangeStep {
    fn from(step: &apportionment::SeatChangeStep<PGNumber>) -> Self {
        SeatChangeStep {
            residual_seat_number: step.residual_seat_number,
            change: (&step.change).into(),
            standings: step
                .standings
                .iter()
                .map(|standing| ListStanding {
                    list_number: standing.list_number(),
                    votes_cast: standing.votes_cast(),
                    remainder_votes: DisplayFraction::from(standing.remainder_votes()),
                    meets_remainder_threshold: standing.meets_remainder_threshold(),
                    next_votes_per_seat: DisplayFraction::from(standing.next_votes_per_seat()),
                    full_seats: standing.full_seats(),
                    residual_seats: standing.residual_seats(),
                })
                .collect(),
        }
    }
}

/// Fraction with the integer part split out for display purposes
#[derive(Clone, Copy, Debug, Serialize, Deserialize, ToSchema, PartialEq)]
#[cfg_attr(test, derive(Default))]
pub struct DisplayFraction {
    pub integer: u64,
    pub numerator: u64,
    pub denominator: u64,
}

impl From<apportionment::Fraction> for DisplayFraction {
    fn from(fraction: apportionment::Fraction) -> Self {
        let remainder = fraction.fractional_part();
        Self {
            integer: fraction.integer_part(),
            numerator: remainder.numerator,
            denominator: remainder.denominator,
        }
    }
}

impl From<DisplayFraction> for apportionment::Fraction {
    fn from(display_fraction: DisplayFraction) -> Self {
        let numerator =
            display_fraction.integer * display_fraction.denominator + display_fraction.numerator;
        Self {
            numerator,
            denominator: display_fraction.denominator,
        }
    }
}

/// Chosen candidate
#[derive(Clone, Debug, Serialize, Deserialize, ToSchema, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ChosenCandidate {
    #[schema(value_type = u32)]
    pub number: CandidateNumber,
    pub initials: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub first_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub last_name_prefix: Option<String>,
    pub last_name: String,
    pub locality: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub country_code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub gender: Option<CandidateGender>,
    pub list_number: PGNumber,
    pub list_name: String,
}

impl ChosenCandidate {
    pub fn new(candidate: Candidate, list_number: PGNumber, list_name: String) -> Self {
        Self {
            number: candidate.number,
            initials: candidate.initials,
            first_name: candidate.first_name,
            last_name_prefix: candidate.last_name_prefix,
            last_name: candidate.last_name,
            locality: candidate.locality,
            country_code: candidate.country_code,
            gender: candidate.gender,
            list_number,
            list_name,
        }
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize, ToSchema)]
#[serde(tag = "variant")]
pub enum ListDrawingLotsVariant {
    /// Draw lots for assigning a highest average residual seat
    HighestAverageResidualSeat(HighestAverageResidualSeatDrawingLots),
    /// Draw lots for assigning a largest remainder residual seat
    LargestRemainderResidualSeat(LargestRemainderResidualSeatDrawingLots),
    /// Draw lots for retracting a seat to be reassigned because of absolute majority (P9),
    /// retracted seat was from a highest average assignment
    AbsoluteMajorityHighestAverage(AbsoluteMajorityDrawingLots),
    /// Draw lots for retracting a seat to be reassigned because of absolute majority (P9),
    /// retracted seat was from a largest remainder assignment
    AbsoluteMajorityLargestRemainder(AbsoluteMajorityDrawingLots),
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(Default))]
pub struct HighestAverageResidualSeatDrawingLots {
    pub max_average: DisplayFraction,
    pub residual_seat_numbers: Vec<u32>,
    pub options: Vec<PGNumber>,
    pub list_averages: Vec<ListAverage>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize, ToSchema)]
pub struct ListAverage {
    pub pg_number: PGNumber,
    pub average: DisplayFraction,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(Default))]
pub struct LargestRemainderResidualSeatDrawingLots {
    pub max_remainder: DisplayFraction,
    pub residual_seat_numbers: Vec<u32>,
    pub options: Vec<PGNumber>,
    pub list_remainders: Vec<ListRemainder>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize, ToSchema)]
pub struct ListRemainder {
    pub pg_number: PGNumber,
    pub remainder: DisplayFraction,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(Default))]
pub struct AbsoluteMajorityDrawingLots {
    /// The list where the reassigned residual seat will go to
    pub assign_to: PGNumber,
    /// The list options where the residual seat should come from
    pub options: Vec<PGNumber>,
}

/// The list that has been drawn plus information to assert the correct drawing
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize, ToSchema)]
pub struct ListDrawn {
    /// The type of seat assignment or retraction that lots need to be drawn for
    pub variant: ListDrawingLotsVariant,
    /// The list that the lot was drawn for
    pub drawn: PGNumber,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize, ToSchema)]
pub struct CandidateDrawingLotsVariant {
    /// The list the candidate needs to be drawn from
    pub list: PGNumber,
    /// The total number of seats for the list
    pub total_seats: u32,
    /// The number of votes, equal for these candidates
    pub number_of_votes: u32,
    /// The seat numbers that the candidates can be drawn for
    pub seat_numbers: Vec<u32>,
    /// The candidates that lots are drawn for
    pub options: Vec<CandidateNumber>,
}

/// The candidate that has been drawn plus information to assert the correct drawing
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize, ToSchema)]
pub struct CandidateDrawn {
    /// The type and information for drawing lots
    pub variant: CandidateDrawingLotsVariant,
    /// The candidate that the lot was drawn for
    pub drawn: CandidateNumber,
}

#[derive(Clone, Debug)]
pub struct ApportionmentInputData<'a> {
    pub number_of_seats: u32,
    pub list_votes: &'a [PoliticalGroupCandidateVotes],
    pub deceased_candidates: HashMap<PGNumber, HashSet<CandidateNumber>>,
    pub lists_drawn: &'a [ListDrawn],
    pub candidates_drawn: &'a [CandidateDrawn],
}

impl<'a> ApportionmentInputData<'a> {
    pub fn new(
        number_of_seats: u32,
        list_votes: &'a [PoliticalGroupCandidateVotes],
        deceased_candidates: &[DeceasedCandidate],
        lists_drawn: &'a [ListDrawn],
        candidates_drawn: &'a [CandidateDrawn],
    ) -> Self {
        let mut grouped: HashMap<PGNumber, HashSet<CandidateNumber>> = HashMap::new();

        for dc in deceased_candidates {
            grouped
                .entry(dc.pg_number)
                .or_default()
                .insert(dc.candidate_number);
        }

        Self {
            number_of_seats,
            list_votes,
            deceased_candidates: grouped,
            lists_drawn,
            candidates_drawn,
        }
    }
}

impl<'a> apportionment::ApportionmentInput for ApportionmentInputData<'a> {
    type List = PoliticalGroupCandidateVotes;
    type ListDrawn = ListDrawn;
    type CandidateDrawn = CandidateDrawn;

    fn number_of_seats(&self) -> u32 {
        self.number_of_seats
    }

    fn list_votes(&self) -> &[Self::List] {
        self.list_votes
    }

    fn deceased_candidates(&self) -> &HashMap<PGNumber, HashSet<CandidateNumber>> {
        &self.deceased_candidates
    }

    fn lists_drawn(&self) -> impl Iterator<Item = &ListDrawn> {
        self.lists_drawn.iter()
    }

    fn candidates_drawn(&self) -> impl Iterator<Item = &CandidateDrawn> {
        self.candidates_drawn.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_from_display_fraction_for_fraction() {
        let fraction: apportionment::Fraction = DisplayFraction {
            integer: 1,
            numerator: 2,
            denominator: 3,
        }
        .into();

        assert_eq!(
            fraction,
            apportionment::Fraction {
                numerator: 5,
                denominator: 3,
            }
        )
    }

    #[test]
    fn test_from_fraction_for_display_fraction() {
        let display_fraction: DisplayFraction = apportionment::Fraction {
            numerator: 5,
            denominator: 3,
        }
        .into();

        assert_eq!(
            display_fraction,
            DisplayFraction {
                integer: 1,
                numerator: 2,
                denominator: 3,
            }
        )
    }
}
