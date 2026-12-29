use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::{count::Count, yes_no::YesNo};
use crate::domain::{
    compare::Compare,
    election::ElectionWithPoliticalGroups,
    field_path::FieldPath,
    validate::{DataError, Validate, ValidationResult, ValidationResultCode, ValidationResults},
};

/// Differences counts, part of the results.
/// (B1-3.3 "Verschillen tussen aantal kiezers en uitgebrachte stemmen")
#[derive(Serialize, Deserialize, ToSchema, Clone, Debug, Default, PartialEq, Eq, Hash)]
#[serde(deny_unknown_fields)]
pub struct DifferencesCounts {
    /// Whether total of admitted voters and total of votes cast match.
    /// (B1-3.3.1 "Vergelijk D (totaal toegelaten kiezers) en H (totaal uitgebrachte stemmen)")
    pub compare_votes_cast_admitted_voters: DifferenceCountsCompareVotesCastAdmittedVoters,
    /// Number of more counted ballots ("Aantal méér getelde stemmen (bereken: H min D)")
    #[schema(value_type = u32)]
    pub more_ballots_count: Count,
    /// Number of fewer counted ballots ("Aantal minder getelde stemmen (bereken: D min H)")
    #[schema(value_type = u32)]
    pub fewer_ballots_count: Count,
    /// Whether the difference between the total of admitted voters and total of votes cast is explained.
    /// (B1-3.3.2 "Zijn er tijdens de stemming dingen opgeschreven die het bovenstaande verschil tussen D en H volledig verklaren?")
    pub difference_completely_accounted_for: YesNo,
}

/// Compare votes cast admitted voters, part of the differences counts.
#[derive(Serialize, Deserialize, ToSchema, Clone, Debug, Default, PartialEq, Eq, Hash)]
#[serde(deny_unknown_fields)]
pub struct DifferenceCountsCompareVotesCastAdmittedVoters {
    /// Whether total of admitted voters and total of votes cast match.
    /// ("D en H zijn gelijk")
    pub admitted_voters_equal_votes_cast: bool,
    /// Whether total of admitted voters is greater than total of votes cast match.
    /// ("H is groter dan D (meer uitgebrachte stemmen dan toegelaten kiezers)")
    pub votes_cast_greater_than_admitted_voters: bool,
    /// Whether total of admitted voters is less than total of votes cast match.
    /// ("H is kleiner dan D (minder uitgebrachte stemmen dan toegelaten kiezers)")
    pub votes_cast_smaller_than_admitted_voters: bool,
}

impl Compare for DifferencesCounts {
    fn compare(&self, first_entry: &Self, different_fields: &mut Vec<String>, path: &FieldPath) {
        // compare all counts
        self.more_ballots_count.compare(
            &first_entry.more_ballots_count,
            different_fields,
            &path.field("more_ballots_count"),
        );
        self.fewer_ballots_count.compare(
            &first_entry.fewer_ballots_count,
            different_fields,
            &path.field("fewer_ballots_count"),
        );
        self.compare_votes_cast_admitted_voters.compare(
            &first_entry.compare_votes_cast_admitted_voters,
            different_fields,
            &path.field("compare_votes_cast_admitted_voters"),
        );

        self.difference_completely_accounted_for.compare(
            &first_entry.difference_completely_accounted_for,
            different_fields,
            &path.field("difference_completely_accounted_for"),
        );
    }
}

impl Compare for DifferenceCountsCompareVotesCastAdmittedVoters {
    fn compare(&self, first_entry: &Self, different_fields: &mut Vec<String>, path: &FieldPath) {
        self.admitted_voters_equal_votes_cast.compare(
            &first_entry.admitted_voters_equal_votes_cast,
            different_fields,
            &path.field("admitted_voters_equal_votes_cast"),
        );
        self.votes_cast_greater_than_admitted_voters.compare(
            &first_entry.votes_cast_greater_than_admitted_voters,
            different_fields,
            &path.field("votes_cast_greater_than_admitted_voters"),
        );
        self.votes_cast_smaller_than_admitted_voters.compare(
            &first_entry.votes_cast_smaller_than_admitted_voters,
            different_fields,
            &path.field("votes_cast_smaller_than_admitted_voters"),
        );
    }
}

pub fn validate_no_differences(
    more_ballots_count: Count,
    fewer_ballots_count: Count,
    total_voters_count: u32,
    total_votes_count: u32,
    validation_results: &mut ValidationResults,
    path: &FieldPath,
) {
    if total_voters_count == total_votes_count
        && (more_ballots_count != 0 || fewer_ballots_count != 0)
    {
        let mut fields = vec![];
        if more_ballots_count != 0 {
            fields.push(path.field("more_ballots_count").to_string());
        }
        if fewer_ballots_count != 0 {
            fields.push(path.field("fewer_ballots_count").to_string());
        }

        if !fields.is_empty() {
            validation_results.errors.push(ValidationResult {
                fields,
                code: ValidationResultCode::F305,
                context: None,
            });
        }
    }
}

pub fn validate_votes_count_larger_than_voters_count(
    more_ballots_count: Count,
    fewer_ballots_count: Count,
    total_voters_count: u32,
    total_votes_count: u32,
    validation_results: &mut ValidationResults,
    path: &FieldPath,
) {
    if total_votes_count > total_voters_count
        && more_ballots_count != (total_votes_count - total_voters_count)
    {
        validation_results.errors.push(ValidationResult {
            fields: vec![path.field("more_ballots_count").to_string()],
            code: ValidationResultCode::F306,
            context: None,
        });
    }

    if total_votes_count > total_voters_count && fewer_ballots_count != 0 {
        validation_results.errors.push(ValidationResult {
            fields: vec![
                path.field("more_ballots_count").to_string(),
                path.field("fewer_ballots_count").to_string(),
            ],
            code: ValidationResultCode::F307,
            context: None,
        });
    }
}

pub fn validate_votes_count_smaller_than_voters_count(
    more_ballots_count: Count,
    fewer_ballots_count: Count,
    total_voters_count: u32,
    total_votes_count: u32,
    validation_results: &mut ValidationResults,
    path: &FieldPath,
) {
    if total_votes_count < total_voters_count
        && fewer_ballots_count != (total_voters_count - total_votes_count)
    {
        validation_results.errors.push(ValidationResult {
            fields: vec![path.field("fewer_ballots_count").to_string()],
            code: ValidationResultCode::F308,
            context: None,
        });
    }

    if total_votes_count < total_voters_count && more_ballots_count != 0 {
        validation_results.errors.push(ValidationResult {
            fields: vec![
                path.field("more_ballots_count").to_string(),
                path.field("fewer_ballots_count").to_string(),
            ],
            code: ValidationResultCode::F309,
            context: None,
        });
    }
}

impl DifferencesCounts {
    pub fn zero() -> DifferencesCounts {
        DifferencesCounts {
            more_ballots_count: 0,
            fewer_ballots_count: 0,
            difference_completely_accounted_for: Default::default(),
            compare_votes_cast_admitted_voters: DifferenceCountsCompareVotesCastAdmittedVoters {
                admitted_voters_equal_votes_cast: false,
                votes_cast_greater_than_admitted_voters: false,
                votes_cast_smaller_than_admitted_voters: false,
            },
        }
    }

    fn validate_no_differences(
        &self,
        total_voters_count: u32,
        total_votes_count: u32,
        validation_results: &mut ValidationResults,
        path: &FieldPath,
    ) {
        validate_no_differences(
            self.more_ballots_count,
            self.fewer_ballots_count,
            total_voters_count,
            total_votes_count,
            validation_results,
            path,
        );
    }

    fn validate_votes_count_larger_than_voters_count(
        &self,
        total_voters_count: u32,
        total_votes_count: u32,
        validation_results: &mut ValidationResults,
        path: &FieldPath,
    ) {
        validate_votes_count_larger_than_voters_count(
            self.more_ballots_count,
            self.fewer_ballots_count,
            total_voters_count,
            total_votes_count,
            validation_results,
            path,
        );
    }

    fn validate_votes_count_smaller_than_voters_count(
        &self,
        total_voters_count: u32,
        total_votes_count: u32,
        validation_results: &mut ValidationResults,
        path: &FieldPath,
    ) {
        validate_votes_count_smaller_than_voters_count(
            self.more_ballots_count,
            self.fewer_ballots_count,
            total_voters_count,
            total_votes_count,
            validation_results,
            path,
        );
    }

    fn validate_accounted_for(
        &self,
        total_voters_count: u32,
        total_votes_count: u32,
        validation_results: &mut ValidationResults,
        path: &FieldPath,
    ) {
        let accounted_for = &self.difference_completely_accounted_for;
        if (total_voters_count != total_votes_count)
            && (accounted_for.is_empty() || (accounted_for.is_both()))
        {
            validation_results.errors.push(ValidationResult {
                fields: vec![
                    path.field("difference_completely_accounted_for")
                        .to_string(),
                ],
                code: ValidationResultCode::F310,
                context: None,
            });
        }

        if (total_voters_count == total_votes_count) && !accounted_for.is_empty() {
            validation_results.errors.push(ValidationResult {
                fields: vec![
                    path.field("difference_completely_accounted_for")
                        .to_string(),
                ],
                code: ValidationResultCode::F313,
                context: None,
            });
        }
    }
}

impl DifferenceCountsCompareVotesCastAdmittedVoters {
    pub fn validate_differences_checkboxes(
        &self,
        total_voters_count: u32,
        total_votes_count: u32,
        validation_results: &mut ValidationResults,
        path: &FieldPath,
    ) {
        let equal_checked = self.admitted_voters_equal_votes_cast;
        let greater_than_checked = self.votes_cast_greater_than_admitted_voters;
        let smaller_than_checked = self.votes_cast_smaller_than_admitted_voters;

        if equal_checked && (total_voters_count != total_votes_count) {
            validation_results.errors.push(ValidationResult {
                fields: vec![
                    path.field(
                        "compare_votes_cast_admitted_voters.admitted_voters_equal_votes_cast",
                    )
                    .to_string(),
                ],
                code: ValidationResultCode::F301,
                context: None,
            });
        }

        if greater_than_checked && total_votes_count <= total_voters_count {
            validation_results.errors.push(ValidationResult {
                fields: vec![
                    path.field(
                        "compare_votes_cast_admitted_voters.votes_cast_greater_than_admitted_voters",
                    )
                        .to_string(),
                ],
                code: ValidationResultCode::F302,
                context: None,
            });
        }

        if smaller_than_checked && total_votes_count >= total_voters_count {
            validation_results.errors.push(ValidationResult {
                fields: vec![
                    path.field(
                        "compare_votes_cast_admitted_voters.votes_cast_smaller_than_admitted_voters",
                    )
                        .to_string(),
                ],
                code: ValidationResultCode::F303,
                context: None,
            });
        }

        // Check if all or multiple fields are checked or none at all.
        let compare_matches = [equal_checked, greater_than_checked, smaller_than_checked]
            .into_iter()
            .filter(|b| *b)
            .count();

        if compare_matches != 1 {
            validation_results.errors.push(ValidationResult {
                fields: vec![path.field("compare_votes_cast_admitted_voters").to_string()],
                code: ValidationResultCode::F304,
                context: None,
            });
        }
    }
}

pub fn validate_differences_counts(
    differences_counts: &DifferencesCounts,
    total_voters_count: u32,
    total_votes_count: u32,
    validation_results: &mut ValidationResults,
    differences_counts_path: &FieldPath,
) -> Result<(), DataError> {
    differences_counts
        .compare_votes_cast_admitted_voters
        .validate_differences_checkboxes(
            total_voters_count,
            total_votes_count,
            validation_results,
            differences_counts_path,
        );

    differences_counts.validate_no_differences(
        total_voters_count,
        total_votes_count,
        validation_results,
        differences_counts_path,
    );

    differences_counts.validate_votes_count_larger_than_voters_count(
        total_voters_count,
        total_votes_count,
        validation_results,
        differences_counts_path,
    );

    differences_counts.validate_votes_count_smaller_than_voters_count(
        total_voters_count,
        total_votes_count,
        validation_results,
        differences_counts_path,
    );

    differences_counts.validate_accounted_for(
        total_voters_count,
        total_votes_count,
        validation_results,
        differences_counts_path,
    );

    Ok(())
}

impl Validate for DifferencesCounts {
    fn validate(
        &self,
        election: &ElectionWithPoliticalGroups,
        path: &FieldPath,
    ) -> Result<ValidationResults, DataError> {
        // validate all counts
        Ok(self
            .more_ballots_count
            .validate(election, &path.field("more_ballots_count"))?
            .merge(
                self.fewer_ballots_count
                    .validate(election, &path.field("fewer_ballots_count"))?,
            ))
    }
}

#[cfg(test)]
mod tests {
    use test_log::test;

    use super::*;
    use crate::domain::{
        election::PGNumber,
        results::{
            Results, cso_first_session_results::CSOFirstSessionResults,
            next_session_results::NextSessionResults,
            political_group_candidate_votes::PoliticalGroupCandidateVotes,
            political_group_total_votes::PoliticalGroupTotalVotes, voters_counts::VotersCounts,
            votes_counts::VotesCounts,
        },
        valid_default::ValidDefault,
    };

    impl ValidDefault for DifferencesCounts {
        fn valid_default() -> Self {
            Self {
                compare_votes_cast_admitted_voters: {
                    DifferenceCountsCompareVotesCastAdmittedVoters {
                        admitted_voters_equal_votes_cast: true,
                        votes_cast_greater_than_admitted_voters: false,
                        votes_cast_smaller_than_admitted_voters: false,
                    }
                },
                more_ballots_count: 0,
                fewer_ballots_count: 0,
                difference_completely_accounted_for: YesNo::default(),
            }
        }
    }

    /// Tests that results with equal data and no differences counts are correctly identified as equal.
    #[test]
    fn test_equal_no_differences_counts() {
        let mut different_fields: Vec<String> = vec![];
        let first_entry = Results::CSOFirstSession(CSOFirstSessionResults {
            extra_investigation: Default::default(),
            counting_differences_polling_station: Default::default(),
            voters_counts: VotersCounts {
                poll_card_count: 103,
                proxy_certificate_count: 2,
                voter_card_count: None,
                total_admitted_voters_count: 105,
            },
            votes_counts: VotesCounts {
                political_group_total_votes: vec![PoliticalGroupTotalVotes {
                    number: PGNumber::from(1),
                    total: 100,
                }],
                total_votes_candidates_count: 100,
                blank_votes_count: 3,
                invalid_votes_count: 2,
                total_votes_cast_count: 105,
            },
            differences_counts: DifferencesCounts::zero(),
            political_group_votes: vec![PoliticalGroupCandidateVotes::from_test_data_auto(
                PGNumber::from(1),
                &[100],
            )],
        });
        let second_entry = first_entry.clone();
        second_entry.compare(&first_entry, &mut different_fields, &"results".into());
        assert_eq!(different_fields.len(), 0);
    }

    /// Tests that results with equal data and with differences counts are correctly identified as equal.
    #[test]
    fn test_equal_with_differences_counts() {
        let mut different_fields: Vec<String> = vec![];
        let first_entry = Results::CSOFirstSession(CSOFirstSessionResults {
            extra_investigation: Default::default(),
            counting_differences_polling_station: Default::default(),
            voters_counts: VotersCounts {
                poll_card_count: 103,
                proxy_certificate_count: 2,
                voter_card_count: None,
                total_admitted_voters_count: 105,
            },
            votes_counts: VotesCounts {
                political_group_total_votes: vec![PoliticalGroupTotalVotes {
                    number: PGNumber::from(1),
                    total: 100,
                }],
                total_votes_candidates_count: 100,
                blank_votes_count: 1,
                invalid_votes_count: 2,
                total_votes_cast_count: 103,
            },
            differences_counts: DifferencesCounts {
                more_ballots_count: 0,
                fewer_ballots_count: 2,
                difference_completely_accounted_for: Default::default(),
                compare_votes_cast_admitted_voters:
                    DifferenceCountsCompareVotesCastAdmittedVoters {
                        admitted_voters_equal_votes_cast: Default::default(),
                        votes_cast_greater_than_admitted_voters: Default::default(),
                        votes_cast_smaller_than_admitted_voters: Default::default(),
                    },
            },
            political_group_votes: vec![PoliticalGroupCandidateVotes::from_test_data_auto(
                PGNumber::from(1),
                &[100],
            )],
        });
        let second_entry = first_entry.clone();
        second_entry.compare(&first_entry, &mut different_fields, &"results".into());
        assert_eq!(different_fields.len(), 0);
    }

    /// Tests that results with equal data and no differences counts are correctly identified as equal.
    #[test]
    fn test_equal_no_differences_counts_variant() {
        let mut different_fields = vec![];
        let first_entry = Results::CSOFirstSession(CSOFirstSessionResults {
            extra_investigation: Default::default(),
            counting_differences_polling_station: Default::default(),
            voters_counts: VotersCounts {
                poll_card_count: 103,
                proxy_certificate_count: 2,
                voter_card_count: None,
                total_admitted_voters_count: 105,
            },
            votes_counts: VotesCounts {
                political_group_total_votes: vec![PoliticalGroupTotalVotes {
                    number: PGNumber::from(1),
                    total: 100,
                }],
                total_votes_candidates_count: 100,
                blank_votes_count: 2,
                invalid_votes_count: 2,
                total_votes_cast_count: 104,
            },
            differences_counts: DifferencesCounts::zero(),
            political_group_votes: vec![PoliticalGroupCandidateVotes::from_test_data_auto(
                PGNumber::from(1),
                &[100],
            )],
        });
        let second_entry = first_entry.clone();
        second_entry.compare(&first_entry, &mut different_fields, &"results".into());
        assert_eq!(different_fields.len(), 0);
    }

    /// Tests that results with equal data and with differences counts are correctly identified as equal.
    #[test]
    fn test_equal_with_differences_counts_variant() {
        let mut different_fields = vec![];
        let first_entry = Results::CSOFirstSession(CSOFirstSessionResults {
            extra_investigation: Default::default(),
            counting_differences_polling_station: Default::default(),
            voters_counts: VotersCounts {
                poll_card_count: 103,
                proxy_certificate_count: 2,
                voter_card_count: None,
                total_admitted_voters_count: 105,
            },
            votes_counts: VotesCounts {
                political_group_total_votes: vec![PoliticalGroupTotalVotes {
                    number: PGNumber::from(1),
                    total: 100,
                }],
                total_votes_candidates_count: 100,
                blank_votes_count: 2,
                invalid_votes_count: 3,
                total_votes_cast_count: 105,
            },
            differences_counts: DifferencesCounts {
                more_ballots_count: 1,
                fewer_ballots_count: 0,
                compare_votes_cast_admitted_voters:
                    DifferenceCountsCompareVotesCastAdmittedVoters {
                        admitted_voters_equal_votes_cast: Default::default(),
                        votes_cast_greater_than_admitted_voters: Default::default(),
                        votes_cast_smaller_than_admitted_voters: Default::default(),
                    },
                difference_completely_accounted_for: Default::default(),
            },
            political_group_votes: vec![PoliticalGroupCandidateVotes::from_test_data_auto(
                PGNumber::from(1),
                &[100],
            )],
        });
        let second_entry = first_entry.clone();
        second_entry.compare(&first_entry, &mut different_fields, &"results".into());
        assert_eq!(different_fields.len(), 0);
    }

    /// Tests that results with voters count differences are correctly identified as not equal.
    #[test]
    fn test_not_equal_voters_counts_differences() {
        let mut different_fields: Vec<String> = vec![];
        let first_entry = Results::CSOFirstSession(CSOFirstSessionResults {
            extra_investigation: Default::default(),
            counting_differences_polling_station: Default::default(),
            voters_counts: VotersCounts {
                poll_card_count: 100,
                proxy_certificate_count: 2,
                voter_card_count: None,
                total_admitted_voters_count: 105,
            },
            votes_counts: VotesCounts {
                political_group_total_votes: vec![PoliticalGroupTotalVotes {
                    number: PGNumber::from(1),
                    total: 100,
                }],
                total_votes_candidates_count: 100,
                blank_votes_count: 3,
                invalid_votes_count: 2,
                total_votes_cast_count: 105,
            },
            differences_counts: DifferencesCounts::zero(),
            political_group_votes: vec![PoliticalGroupCandidateVotes::from_test_data_auto(
                PGNumber::from(1),
                &[100],
            )],
        });
        let mut second_entry = first_entry.clone();
        second_entry.voters_counts_mut().poll_card_count = 101;
        second_entry.voters_counts_mut().total_admitted_voters_count = 106;
        second_entry.compare(&first_entry, &mut different_fields, &"results".into());
        assert_eq!(different_fields.len(), 2);
        assert_eq!(different_fields[0], "results.voters_counts.poll_card_count");
        assert_eq!(
            different_fields[1],
            "results.voters_counts.total_admitted_voters_count"
        );
    }

    /// Tests that results with differences in differences counts are correctly identified as not equal.
    #[test]
    fn test_not_equal_differences_counts_differences() {
        let mut different_fields: Vec<String> = vec![];
        let first_entry = Results::CSOFirstSession(CSOFirstSessionResults {
            extra_investigation: Default::default(),
            counting_differences_polling_station: Default::default(),
            voters_counts: VotersCounts {
                poll_card_count: 100,
                proxy_certificate_count: 2,
                voter_card_count: None,
                total_admitted_voters_count: 105,
            },
            votes_counts: VotesCounts {
                political_group_total_votes: vec![PoliticalGroupTotalVotes {
                    number: PGNumber::from(1),
                    total: 100,
                }],
                total_votes_candidates_count: 100,
                blank_votes_count: 1,
                invalid_votes_count: 2,
                total_votes_cast_count: 103,
            },
            differences_counts: DifferencesCounts {
                more_ballots_count: 0,
                fewer_ballots_count: 2,
                compare_votes_cast_admitted_voters:
                    DifferenceCountsCompareVotesCastAdmittedVoters {
                        admitted_voters_equal_votes_cast: false,
                        votes_cast_greater_than_admitted_voters: true,
                        votes_cast_smaller_than_admitted_voters: true,
                    },
                difference_completely_accounted_for: Default::default(),
            },
            political_group_votes: vec![PoliticalGroupCandidateVotes::from_test_data_auto(
                PGNumber::from(1),
                &[100],
            )],
        });
        let mut second_entry = first_entry.clone();
        if let Results::CSOFirstSession(ref mut results) = second_entry {
            results.differences_counts = DifferencesCounts {
                more_ballots_count: 0,
                fewer_ballots_count: 2,
                compare_votes_cast_admitted_voters:
                    DifferenceCountsCompareVotesCastAdmittedVoters {
                        admitted_voters_equal_votes_cast: true,
                        votes_cast_greater_than_admitted_voters: false,
                        votes_cast_smaller_than_admitted_voters: false,
                    },
                difference_completely_accounted_for: Default::default(),
            };
        }
        second_entry.compare(&first_entry, &mut different_fields, &"results".into());
        assert_eq!(different_fields.len(), 3);
        assert_eq!(
            different_fields[0],
            "results.differences_counts.compare_votes_cast_admitted_voters.admitted_voters_equal_votes_cast"
        );
        assert_eq!(
            different_fields[1],
            "results.differences_counts.compare_votes_cast_admitted_voters.votes_cast_greater_than_admitted_voters"
        );
        assert_eq!(
            different_fields[2],
            "results.differences_counts.compare_votes_cast_admitted_voters.votes_cast_smaller_than_admitted_voters"
        );
    }

    /// Tests that results with differences in both voters counts and votes counts are correctly identified as not equal.
    #[test]
    fn test_not_equal_voters_counts_and_votes_counts_differences() {
        let mut different_fields = vec![];
        let first_entry = Results::CSOFirstSession(CSOFirstSessionResults {
            extra_investigation: Default::default(),
            counting_differences_polling_station: Default::default(),
            voters_counts: VotersCounts {
                poll_card_count: 103,
                proxy_certificate_count: 2,
                voter_card_count: None,
                total_admitted_voters_count: 105,
            },
            votes_counts: VotesCounts {
                political_group_total_votes: vec![PoliticalGroupTotalVotes {
                    number: PGNumber::from(1),
                    total: 100,
                }],
                total_votes_candidates_count: 100,
                blank_votes_count: 2,
                invalid_votes_count: 2,
                total_votes_cast_count: 104,
            },
            differences_counts: DifferencesCounts::zero(),
            political_group_votes: vec![PoliticalGroupCandidateVotes::from_test_data_auto(
                PGNumber::from(1),
                &[100],
            )],
        });
        let mut second_entry = first_entry.clone();
        *second_entry.voters_counts_mut() = VotersCounts {
            poll_card_count: 101,
            proxy_certificate_count: 1,
            voter_card_count: None,
            total_admitted_voters_count: 102,
        };
        *second_entry.votes_counts_mut() = VotesCounts {
            political_group_total_votes: vec![PoliticalGroupTotalVotes {
                number: PGNumber::from(1),
                total: 101,
            }],
            total_votes_candidates_count: 101,
            blank_votes_count: 1,
            invalid_votes_count: 1,
            total_votes_cast_count: 103,
        };
        second_entry.compare(&first_entry, &mut different_fields, &"results".into());
        assert_eq!(different_fields.len(), 8);
        assert_eq!(different_fields[0], "results.voters_counts.poll_card_count");
        assert_eq!(
            different_fields[1],
            "results.voters_counts.proxy_certificate_count"
        );
        assert_eq!(
            different_fields[2],
            "results.voters_counts.total_admitted_voters_count"
        );
        assert_eq!(
            different_fields[3],
            "results.votes_counts.political_group_total_votes.0.total"
        );
        assert_eq!(
            different_fields[4],
            "results.votes_counts.total_votes_candidates_count"
        );
        assert_eq!(
            different_fields[5],
            "results.votes_counts.blank_votes_count"
        );
        assert_eq!(
            different_fields[6],
            "results.votes_counts.invalid_votes_count"
        );
        assert_eq!(
            different_fields[7],
            "results.votes_counts.total_votes_cast_count"
        );
    }

    /// Tests that results with differences in political group votes are correctly identified as not equal.
    #[test]
    fn test_not_equal_political_group_votes_differences() {
        let mut different_fields = vec![];
        let first_entry = Results::CSONextSession(NextSessionResults {
            voters_counts: VotersCounts {
                poll_card_count: 103,
                proxy_certificate_count: 2,
                voter_card_count: None,
                total_admitted_voters_count: 105,
            },
            votes_counts: VotesCounts {
                political_group_total_votes: vec![
                    PoliticalGroupTotalVotes {
                        number: PGNumber::from(1),
                        total: 100,
                    },
                    PoliticalGroupTotalVotes {
                        number: PGNumber::from(2),
                        total: 0,
                    },
                ],
                total_votes_candidates_count: 100,
                blank_votes_count: 2,
                invalid_votes_count: 3,
                total_votes_cast_count: 105,
            },
            differences_counts: DifferencesCounts {
                more_ballots_count: 1,
                fewer_ballots_count: 0,
                compare_votes_cast_admitted_voters:
                    DifferenceCountsCompareVotesCastAdmittedVoters {
                        admitted_voters_equal_votes_cast: Default::default(),
                        votes_cast_greater_than_admitted_voters: Default::default(),
                        votes_cast_smaller_than_admitted_voters: Default::default(),
                    },
                difference_completely_accounted_for: Default::default(),
            },
            political_group_votes: vec![
                PoliticalGroupCandidateVotes::from_test_data_auto(PGNumber::from(1), &[100, 0]),
                PoliticalGroupCandidateVotes::from_test_data_auto(PGNumber::from(2), &[0]),
            ],
        });
        let mut second_entry = first_entry.clone();
        *second_entry.political_group_votes_mut() = vec![
            PoliticalGroupCandidateVotes::from_test_data_auto(PGNumber::from(1), &[50, 30]),
            PoliticalGroupCandidateVotes::from_test_data_auto(PGNumber::from(2), &[20]),
        ];
        second_entry.compare(&first_entry, &mut different_fields, &"results".into());
        assert_eq!(different_fields.len(), 5);
        assert_eq!(
            different_fields[0],
            "results.political_group_votes.0.candidate_votes.0.votes"
        );
        assert_eq!(
            different_fields[1],
            "results.political_group_votes.0.candidate_votes.1.votes"
        );
        assert_eq!(different_fields[2], "results.political_group_votes.0.total");
        assert_eq!(
            different_fields[3],
            "results.political_group_votes.1.candidate_votes.0.votes"
        );
        assert_eq!(different_fields[4], "results.political_group_votes.1.total");
    }

    fn validate(
        data: &DifferencesCounts,
        total_voters_counts: u32,
        total_votes_counts: u32,
    ) -> Result<ValidationResults, DataError> {
        let mut validation_results = ValidationResults::default();

        validate_differences_counts(
            data,
            total_voters_counts,
            total_votes_counts,
            &mut validation_results,
            &"differences_counts".into(),
        )?;

        Ok(validation_results)
    }

    /// GSB CSO, GSB DSO, NBSB | F.301: "Vergelijk D&H": (Als checkbox D=H is aangevinkt) D<>H
    #[test]
    fn test_f301() -> Result<(), DataError> {
        // D = H checked & D = H
        let mut data = DifferencesCounts::zero();
        data.compare_votes_cast_admitted_voters
            .admitted_voters_equal_votes_cast = true;

        let validation_results = validate(&data, 105, 105)?;

        assert!(validation_results.errors.is_empty());

        // D = H checked & D <> H
        let mut data = DifferencesCounts::zero();
        data.compare_votes_cast_admitted_voters
            .admitted_voters_equal_votes_cast = true;
        data.difference_completely_accounted_for = YesNo::yes();

        let validation_results = validate(&data, 105, 104)?;

        assert_eq!(
            validation_results.errors,
            [ValidationResult {
                code: ValidationResultCode::F301,
                fields: vec![
                    "differences_counts.compare_votes_cast_admitted_voters.admitted_voters_equal_votes_cast".into(),
                ],
                context: None,
            }, ValidationResult {
                code: ValidationResultCode::F308,
                fields: vec![
                    "differences_counts.fewer_ballots_count".into(),
                ],
                context: None,
            }]
        );

        Ok(())
    }

    /// GSB CSO, GSB DSO, NBSB | F.302: "Vergelijk D&H": (Als checkbox H>D is aangevinkt) H<=D
    #[test]
    fn test_f302() -> Result<(), DataError> {
        // H > D checked & H > D
        let mut data = DifferencesCounts::zero();
        data.more_ballots_count = 1;
        data.compare_votes_cast_admitted_voters
            .votes_cast_greater_than_admitted_voters = true;
        data.difference_completely_accounted_for = YesNo::yes();

        let validation_results = validate(&data, 104, 105)?;

        assert!(validation_results.errors.is_empty());

        // H > D checked & H < D
        let mut data = DifferencesCounts::zero();
        data.compare_votes_cast_admitted_voters
            .votes_cast_greater_than_admitted_voters = true;
        data.difference_completely_accounted_for = YesNo::yes();

        let validation_results = validate(&data, 105, 104)?;

        assert_eq!(
            validation_results.errors,
            [ValidationResult {
                code: ValidationResultCode::F302,
                fields: vec![
                    "differences_counts.compare_votes_cast_admitted_voters.votes_cast_greater_than_admitted_voters".into(),
                ],
                context: None,
            }, ValidationResult {
                code: ValidationResultCode::F308,
                fields: vec![
                    "differences_counts.fewer_ballots_count".into(),
                ],
                context: None,
            }]
        );

        // H > D checked & H = D
        let mut data = DifferencesCounts::zero();
        data.compare_votes_cast_admitted_voters
            .votes_cast_greater_than_admitted_voters = true;

        let validation_results = validate(&data, 105, 105)?;

        assert_eq!(
            validation_results.errors,
            [ValidationResult {
                code: ValidationResultCode::F302,
                fields: vec![
                    "differences_counts.compare_votes_cast_admitted_voters.votes_cast_greater_than_admitted_voters".into(),
                ],
                context: None,
            }]
        );

        Ok(())
    }

    /// GSB CSO, GSB DSO, NBSB | F.303: "Vergelijk D&H": (Als checkbox H<D is aangevinkt) H>=D
    #[test]
    fn test_f303() -> Result<(), DataError> {
        // H < D checked & H < D
        let mut data = DifferencesCounts::zero();

        data.fewer_ballots_count = 1;
        data.compare_votes_cast_admitted_voters
            .votes_cast_smaller_than_admitted_voters = true;
        data.difference_completely_accounted_for = YesNo::yes();

        let validation_results = validate(&data, 104, 103)?;

        assert!(validation_results.errors.is_empty());

        // H < D checked & H > D
        let mut data = DifferencesCounts::zero();

        data.compare_votes_cast_admitted_voters
            .votes_cast_smaller_than_admitted_voters = true;
        data.difference_completely_accounted_for = YesNo::yes();

        let validation_results = validate(&data, 103, 104)?;

        assert_eq!(
            validation_results.errors,
            [ValidationResult {
                code: ValidationResultCode::F303,
                fields: vec![
                    "differences_counts.compare_votes_cast_admitted_voters.votes_cast_smaller_than_admitted_voters".into(),
                ],
                context: None,
            },
                ValidationResult {
                    code: ValidationResultCode::F306,
                    fields: vec!["differences_counts.more_ballots_count".into()],
                    context: None,
                }]
        );

        // H < D checked & H = D
        let mut data = DifferencesCounts::zero();

        data.compare_votes_cast_admitted_voters
            .votes_cast_smaller_than_admitted_voters = true;

        let validation_results = validate(&data, 103, 103)?;

        assert_eq!(
            validation_results.errors,
            [ValidationResult {
                code: ValidationResultCode::F303,
                fields: vec![
                    "differences_counts.compare_votes_cast_admitted_voters.votes_cast_smaller_than_admitted_voters".into(),
                ],
                context: None,
            }]
        );

        Ok(())
    }

    /// GSB CSO, GSB DSO, NBSB | F.304: "Vergelijk D&H": Meerdere aangevinkt of geen enkele aangevinkt  
    #[test]
    fn test_f304() -> Result<(), DataError> {
        let f304 = ValidationResult {
            code: ValidationResultCode::F304,
            fields: vec!["differences_counts.compare_votes_cast_admitted_voters".into()],
            context: None,
        };

        // (description, equal, greater, smaller, expect_f304)
        let cases = vec![
            ("none checked", false, false, false, true),
            ("only equal", true, false, false, false),
            ("only greater", false, true, false, false),
            ("only smaller", false, false, true, false),
            ("equal + greater", true, true, false, true),
            ("equal + smaller", true, false, true, true),
            ("greater + smaller", false, true, true, true),
            ("all checked", true, true, true, true),
        ];

        for (description, equal, greater, smaller, expect_f304) in cases {
            let mut data = DifferencesCounts::zero();
            data.compare_votes_cast_admitted_voters
                .admitted_voters_equal_votes_cast = equal;
            data.compare_votes_cast_admitted_voters
                .votes_cast_greater_than_admitted_voters = greater;
            data.compare_votes_cast_admitted_voters
                .votes_cast_smaller_than_admitted_voters = smaller;

            let result = validate(&data, 52, 52)?;
            let has_f304 = result.errors.iter().any(|e| e == &f304);
            assert_eq!(has_f304, expect_f304, "Failed: {description}");
        }

        Ok(())
    }

    /// GSB CSO, GSB DSO, NBSB | F.305: (Als D = H) I en/of J zijn ingevuld
    #[test]
    fn test_f305() -> Result<(), DataError> {
        // (description, H=votes, D=voters, I=more_ballots, J=fewer_ballots, expect_f305, expected_fields)
        type Case = (&'static str, u32, u32, u32, u32, bool, Vec<&'static str>);
        #[rustfmt::skip]
        let cases: Vec<Case> = vec![
            ("H = D, I = 0, J = 0", 52, 52, 0, 0, false, vec![]),
            ("H = D, I > 0, J = 0", 52, 52, 4, 0, true,  vec!["differences_counts.more_ballots_count"]),
            ("H = D, I = 0, J > 0", 52, 52, 0, 4, true,  vec!["differences_counts.fewer_ballots_count"]),
            ("H = D, I > 0, J > 0", 52, 52, 4, 4, true,  vec!["differences_counts.more_ballots_count", "differences_counts.fewer_ballots_count"]),
            ("H > D, I > 0, J = 0", 72, 52, 4, 0, false, vec![]),
            ("H > D, I = 0, J > 0", 72, 52, 0, 4, false, vec![]),
            ("H < D, I > 0, J = 0", 52, 72, 4, 0, false, vec![]),
            ("H < D, I = 0, J > 0", 52, 72, 0, 4, false, vec![]),
        ];

        for (
            description,
            votes,
            voters,
            more_ballots,
            fewer_ballots,
            expect_f305,
            expected_fields,
        ) in cases
        {
            let mut data = DifferencesCounts::zero();
            data.more_ballots_count = more_ballots;
            data.fewer_ballots_count = fewer_ballots;

            let result = validate(&data, voters, votes)?;
            let expected_f305 = ValidationResult {
                code: ValidationResultCode::F305,
                fields: expected_fields.iter().map(|&f| f.into()).collect(),
                context: None,
            };

            let has_f305 = result.errors.iter().any(|e| e == &expected_f305);
            assert_eq!(has_f305, expect_f305, "Failed: {description}");
        }

        Ok(())
    }

    /// GSB CSO, GSB DSO, NBSB | F.306: (Als H > D) I <> H - D
    #[test]
    fn test_f306() -> Result<(), DataError> {
        let f306 = ValidationResult {
            code: ValidationResultCode::F306,
            fields: vec!["differences_counts.more_ballots_count".into()],
            context: None,
        };

        // (description, H=votes, D=voters, I=more_ballots, expect_f306)
        let cases = vec![
            ("H > D, I = H - D", 72, 52, 20, false),
            ("H > D, I < H - D", 72, 52, 4, true),
            ("H > D, I > H - D", 72, 52, 24, true),
            ("H = D, I = H - D", 52, 52, 0, false),
            ("H = D, I > H - D", 52, 52, 4, false),
            ("H < D, I > H - D", 52, 72, 42, false),
        ];

        for (description, votes, voters, more_ballots, expect_f306) in cases {
            let mut data = DifferencesCounts::zero();
            data.more_ballots_count = more_ballots;

            let result = validate(&data, voters, votes)?;
            let has_f306 = result.errors.iter().any(|e| e == &f306);
            assert_eq!(has_f306, expect_f306, "Failed: {description}");
        }

        Ok(())
    }

    /// GSB CSO, GSB DSO, NBSB | F.307: (Als H > D) J is ingevuld
    #[test]
    fn test_f307() -> Result<(), DataError> {
        let f307 = ValidationResult {
            code: ValidationResultCode::F307,
            fields: vec![
                "differences_counts.more_ballots_count".into(),
                "differences_counts.fewer_ballots_count".into(),
            ],
            context: None,
        };

        // (description, H=votes, D=voters, J=fewer_ballots, expect_f307)
        let cases = vec![
            ("H > D, J = 0", 72, 52, 0, false),
            ("H > D, J > 0", 72, 52, 3, true),
            ("H = D, J = 0", 52, 52, 0, false),
            ("H = D, J > 0", 52, 52, 3, false),
            ("H < D, J = 0", 52, 72, 0, false),
            ("H < D, J > 0", 52, 72, 3, false),
        ];

        for (description, votes, voters, fewer_ballots, expect_f307) in cases {
            let mut data = DifferencesCounts::zero();
            data.fewer_ballots_count = fewer_ballots;

            let result = validate(&data, voters, votes)?;
            let has_f307 = result.errors.iter().any(|e| e == &f307);
            assert_eq!(has_f307, expect_f307, "Failed: {description}");
        }

        Ok(())
    }

    /// GSB CSO, GSB DSO, NBSB | F.308: (Als H < D) J <> D - H
    #[test]
    fn test_f308() -> Result<(), DataError> {
        let f308 = ValidationResult {
            code: ValidationResultCode::F308,
            fields: vec!["differences_counts.fewer_ballots_count".into()],
            context: None,
        };

        // (description, H=votes, D=voters, J=fewer_ballots, expect_f308)
        let cases = vec![
            ("H < D, J = D - H", 52, 72, 20, false),
            ("H < D, J < D - H", 52, 72, 4, true),
            ("H < D, J > D - H", 52, 72, 24, true),
            ("H = D, J = D - H", 52, 52, 0, false),
            ("H = D, J > D - H", 52, 52, 4, false),
            ("H > D, J > D - H", 72, 52, 42, false),
        ];

        for (description, votes, voters, fewer_ballots, expect_f308) in cases {
            let mut data = DifferencesCounts::zero();
            data.fewer_ballots_count = fewer_ballots;

            let result = validate(&data, voters, votes)?;
            let has_f308 = result.errors.iter().any(|e| e == &f308);
            assert_eq!(has_f308, expect_f308, "Failed: {description}");
        }

        Ok(())
    }

    /// GSB CSO, GSB DSO, NBSB | F.309: (Als H < D) I is ingevuld
    #[test]
    fn test_f309() -> Result<(), DataError> {
        let f309 = ValidationResult {
            code: ValidationResultCode::F309,
            fields: vec![
                "differences_counts.more_ballots_count".into(),
                "differences_counts.fewer_ballots_count".into(),
            ],
            context: None,
        };

        // (description, H=votes, D=voters, I=more_ballots, expect_f309)
        let cases = vec![
            ("H < D, I = 0", 52, 72, 0, false),
            ("H < D, I > 0", 52, 72, 3, true),
            ("H = D, I = 0", 52, 52, 0, false),
            ("H = D, I > 0", 52, 52, 3, false),
            ("H > D, I = 0", 72, 52, 0, false),
            ("H > D, I > 0", 72, 52, 3, false),
        ];

        for (description, votes, voters, more_ballots, expect_f309) in cases {
            let mut data = DifferencesCounts::zero();
            data.more_ballots_count = more_ballots;

            let result = validate(&data, voters, votes)?;
            let has_f309 = result.errors.iter().any(|e| e == &f309);
            assert_eq!(has_f309, expect_f309, "Failed: {description}");
        }

        Ok(())
    }

    /// GSB CSO, GSB DSO | F.310: (Als D <> H) Verklaring voor verschil niks aangevinkt of zowel 'ja' als 'nee' aangevinkt
    #[test]
    fn test_f310() -> Result<(), DataError> {
        let f310 = ValidationResult {
            code: ValidationResultCode::F310,
            fields: vec!["differences_counts.difference_completely_accounted_for".into()],
            context: None,
        };

        // (description, H=votes, D=voters, accounted_for, expect_f310)
        let cases = vec![
            ("H > D, yes", 72, 52, YesNo::yes(), false),
            ("H > D, no", 72, 52, YesNo::no(), false),
            ("H > D, empty", 72, 52, YesNo::default(), true),
            ("H > D, both", 72, 52, YesNo::both(), true),
            ("H < D, yes", 52, 72, YesNo::yes(), false),
            ("H < D, no", 52, 72, YesNo::no(), false),
            ("H < D, empty", 52, 72, YesNo::default(), true),
            ("H < D, both", 52, 72, YesNo::both(), true),
            ("H = D, yes", 52, 52, YesNo::yes(), false),
            ("H = D, no", 52, 52, YesNo::no(), false),
            ("H = D, empty", 52, 52, YesNo::default(), false),
            ("H = D, both", 52, 52, YesNo::both(), false),
        ];

        for (description, votes, voters, accounted_for, expect_f310) in cases {
            let mut data = DifferencesCounts::zero();
            data.difference_completely_accounted_for = accounted_for;

            let result = validate(&data, voters, votes)?;
            let has_f310 = result.errors.iter().any(|e| e == &f310);
            assert_eq!(has_f310, expect_f310, "Failed: {description}");
        }

        Ok(())
    }

    /// GSB CSO, GSB DSO | F.313: (Als D = H) Verklaring voor verschil 'ja' en/of 'nee' aangevinkt
    #[test]
    fn test_f313() -> Result<(), DataError> {
        let f313 = ValidationResult {
            code: ValidationResultCode::F313,
            fields: vec!["differences_counts.difference_completely_accounted_for".into()],
            context: None,
        };

        // (description, H=votes, D=voters, accounted_for, expect_f313)
        let cases = vec![
            ("H = D, yes", 52, 52, YesNo::yes(), true),
            ("H = D, no", 52, 52, YesNo::no(), true),
            ("H = D, empty", 52, 52, YesNo::default(), false),
            ("H = D, both", 52, 52, YesNo::both(), true),
            ("H > D, yes", 72, 52, YesNo::yes(), false),
            ("H > D, no", 72, 52, YesNo::no(), false),
            ("H > D, empty", 72, 52, YesNo::default(), false),
            ("H > D, both", 72, 52, YesNo::both(), false),
            ("H < D, yes", 52, 72, YesNo::yes(), false),
            ("H < D, no", 52, 72, YesNo::no(), false),
            ("H < D, empty", 52, 72, YesNo::default(), false),
            ("H < D, both", 52, 72, YesNo::both(), false),
        ];

        for (description, votes, voters, accounted_for, expect_f313) in cases {
            let mut data = DifferencesCounts::zero();
            data.difference_completely_accounted_for = accounted_for;

            let result = validate(&data, voters, votes)?;
            assert_eq!(
                result.errors.contains(&f313),
                expect_f313,
                "Failed: {description}"
            );
        }

        Ok(())
    }
}
