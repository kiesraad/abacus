use apportionment;
use serde::Serialize;
use utoipa::ToSchema;

use crate::domain::{
    apportionment::{
        AbsoluteMajorityDrawingLots, ApportionmentWarning, CandidateDrawingLotsVariant,
        CandidateDrawn, CandidateNomination, HighestAverageResidualSeatDrawingLots,
        LargestRemainderResidualSeatDrawingLots, ListAverage, ListDrawingLotsVariant, ListDrawn,
        ListRemainder, SeatAssignment,
    },
    election::{CandidateNumber, PGNumber},
    results::political_group_candidate_votes::{CandidateVotes, PoliticalGroupCandidateVotes},
    tabulation::ElectionTotals,
};

impl apportionment::ListVotes for PoliticalGroupCandidateVotes {
    type Cv = CandidateVotes;
    type ListNumber = PGNumber;

    fn number(&self) -> Self::ListNumber {
        self.number
    }

    fn candidate_votes(&self) -> &[Self::Cv] {
        &self.candidate_votes
    }
}

impl apportionment::CandidateVotes for CandidateVotes {
    type CandidateNumber = CandidateNumber;

    fn number(&self) -> Self::CandidateNumber {
        self.number
    }

    fn votes(&self) -> u32 {
        self.votes
    }
}

impl From<ListDrawingLotsVariant> for apportionment::ListDrawingLotsVariant<PGNumber> {
    fn from(value: ListDrawingLotsVariant) -> Self {
        match value {
            ListDrawingLotsVariant::HighestAverageResidualSeat(
                HighestAverageResidualSeatDrawingLots {
                    max_average,
                    residual_seat_numbers,
                    options,
                    list_averages,
                },
            ) => Self::HighestAverageResidualSeat(
                apportionment::HighestAverageResidualSeatDrawingLots {
                    max_average: max_average.into(),
                    residual_seat_numbers,
                    options,
                    list_averages: list_averages
                        .into_iter()
                        .map(|ListAverage { pg_number, average }| (pg_number, average.into()))
                        .collect(),
                },
            ),
            ListDrawingLotsVariant::LargestRemainderResidualSeat(
                LargestRemainderResidualSeatDrawingLots {
                    max_remainder,
                    residual_seat_numbers,
                    options,
                    list_remainders,
                },
            ) => Self::LargestRemainderResidualSeat(
                apportionment::LargestRemainderResidualSeatDrawingLots {
                    max_remainder: max_remainder.into(),
                    residual_seat_numbers,
                    options,
                    list_remainders: list_remainders
                        .into_iter()
                        .map(
                            |ListRemainder {
                                 pg_number,
                                 remainder,
                             }| (pg_number, remainder.into()),
                        )
                        .collect(),
                },
            ),
            ListDrawingLotsVariant::AbsoluteMajorityHighestAverage(
                AbsoluteMajorityDrawingLots { assign_to, options },
            ) => Self::AbsoluteMajorityHighestAverage(apportionment::AbsoluteMajorityDrawingLots {
                assign_to,
                options,
            }),
            ListDrawingLotsVariant::AbsoluteMajorityLargestRemainder(
                AbsoluteMajorityDrawingLots { assign_to, options },
            ) => {
                Self::AbsoluteMajorityLargestRemainder(apportionment::AbsoluteMajorityDrawingLots {
                    assign_to,
                    options,
                })
            }
        }
    }
}

impl apportionment::ListDrawn<PGNumber> for ListDrawn {
    fn variant(&self) -> apportionment::ListDrawingLotsVariant<PGNumber> {
        self.variant.clone().into()
    }

    fn drawn(&self) -> &PGNumber {
        &self.drawn
    }
}

impl From<CandidateDrawingLotsVariant>
    for apportionment::CandidateDrawingLotsVariant<PGNumber, CandidateNumber>
{
    fn from(
        CandidateDrawingLotsVariant {
            list,
            total_seats,
            number_of_votes,
            seat_numbers,
            options,
        }: CandidateDrawingLotsVariant,
    ) -> Self {
        Self {
            list,
            total_seats,
            number_of_votes,
            seat_numbers,
            options,
        }
    }
}

impl apportionment::CandidateDrawn<PGNumber, CandidateNumber> for CandidateDrawn {
    fn variant(&self) -> apportionment::CandidateDrawingLotsVariant<PGNumber, CandidateNumber> {
        self.variant.clone().into()
    }

    fn drawn(&self) -> &CandidateNumber {
        &self.drawn
    }
}

#[derive(Debug, Serialize, ToSchema, PartialEq)]
pub struct ElectionApportionmentResponse {
    pub seat_assignment: SeatAssignment,
    pub candidate_nomination: CandidateNomination,
    pub election_totals: ElectionTotals,
    pub warnings: Vec<ApportionmentWarning>,
}
