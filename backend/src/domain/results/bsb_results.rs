use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::{
    bsb_differences_counts::{BSBDifferencesCounts, validate_bsb_differences_counts},
    common_polling_station_results::validate_political_group_votes_errors,
    common_validation::difference_admitted_voters_count_and_votes_cast_count_above_threshold,
    count::Count,
    political_group_candidate_votes::PoliticalGroupCandidateVotes,
    votes_counts::VotesCounts,
};
use crate::domain::{
    compare::Compare,
    election::ElectionWithPoliticalGroups,
    field_path::FieldPath,
    validate::{DataError, Validate, ValidationResult, ValidationResultCode, ValidationResults},
};

/// BSBResults, following the fields in Model N 29-2.
///
/// See "Model N 29-2 Proces-verbaal van de stemopneming bij een briefstembureau" from
/// [Kiesraad](https://www.kiesraad.nl/documenten/modellen/modellen/briefstembureaus/processen-verbaal-van-briefstembureaus-telling).
#[derive(Serialize, Deserialize, ToSchema, Clone, Debug, Default, PartialEq, Eq, Hash)]
#[serde(deny_unknown_fields)]
pub struct BSBResults {
    /// Total number of admitted voters ("Totaal aantal toegelaten kiezers")
    #[schema(value_type = u32)]
    pub total_admitted_voters_count: Count,
    /// Votes counts ("Aantal getelde stembiljetten")
    pub votes_counts: VotesCounts,
    /// Differences counts ("Verschil tussen het aantal toegelaten kiezers en het aantal getelde stembiljetten")
    pub differences_counts: BSBDifferencesCounts,
    /// Vote counts per list and candidate ("Aantal stemmen per lijst en kandidaat")
    pub political_group_votes: Vec<PoliticalGroupCandidateVotes>,
}

impl Compare for BSBResults {
    fn compare(&self, first_entry: &Self, different_fields: &mut Vec<String>, path: &FieldPath) {
        self.total_admitted_voters_count.compare(
            &first_entry.total_admitted_voters_count,
            different_fields,
            &path.field("total_admitted_voters_count"),
        );

        self.votes_counts.compare(
            &first_entry.votes_counts,
            different_fields,
            &path.field("votes_counts"),
        );

        self.differences_counts.compare(
            &first_entry.differences_counts,
            different_fields,
            &path.field("differences_counts"),
        );

        self.political_group_votes.compare(
            &first_entry.political_group_votes,
            different_fields,
            &path.field("political_group_votes"),
        );
    }
}

impl Validate for BSBResults {
    fn validate(
        &self,
        election: &ElectionWithPoliticalGroups,
        path: &FieldPath,
    ) -> Result<ValidationResults, DataError> {
        let mut validation_results = self
            .total_admitted_voters_count
            .validate(election, &path.field("total_admitted_voters_count"))?;

        let votes_counts_path = path.field("votes_counts");
        validation_results.join(self.votes_counts.validate(election, &votes_counts_path)?);

        if difference_admitted_voters_count_and_votes_cast_count_above_threshold(
            self.total_admitted_voters_count,
            self.votes_counts.total_votes_cast_count,
        ) {
            validation_results.warnings.push(ValidationResult {
                fields: vec![
                    path.field("total_admitted_voters_count").to_string(),
                    votes_counts_path
                        .field("total_votes_cast_count")
                        .to_string(),
                ],
                code: ValidationResultCode::W203,
                context: None,
            });
        }

        validation_results.join(
            self.differences_counts
                .validate(election, &path.field("differences_counts"))?,
        );

        validate_bsb_differences_counts(
            &self.differences_counts,
            self.total_admitted_voters_count,
            self.votes_counts.total_votes_cast_count,
            &mut validation_results,
            &path.field("differences_counts"),
        )?;

        validation_results.join(
            self.political_group_votes
                .validate(election, &path.field("political_group_votes"))?,
        );

        for (i, pgcv) in self.political_group_votes.iter().enumerate() {
            let pgcv_path = path.field("political_group_votes").index(i);
            validate_political_group_votes_errors(
                &self.votes_counts,
                pgcv,
                &mut validation_results,
                &pgcv_path,
            )?;
        }

        Ok(validation_results)
    }
}

#[cfg(test)]
mod tests {
    use test_log::test;

    use super::*;
    use crate::domain::{
        election::{CommitteeCategory, ElectionCategory, PGNumber, tests::election_fixture},
        results::{
            differences_counts::DifferenceCountsCompareVotesCastAdmittedVoters,
            political_group_total_votes::PoliticalGroupTotalVotes,
        },
        validate::ValidationResultContext,
    };

    fn create_test_data() -> BSBResults {
        BSBResults {
            total_admitted_voters_count: 90,
            votes_counts: VotesCounts {
                political_group_total_votes: vec![
                    PoliticalGroupTotalVotes {
                        number: PGNumber::from(1),
                        total: 60,
                    },
                    PoliticalGroupTotalVotes {
                        number: PGNumber::from(2),
                        total: 30,
                    },
                ],
                total_votes_candidates_count: 90,
                blank_votes_count: 0,
                invalid_votes_count: 0,
                total_votes_cast_count: 90,
            },
            differences_counts: BSBDifferencesCounts {
                more_ballots_count: 0,
                fewer_ballots_count: 0,
                compare_votes_cast_admitted_voters:
                    DifferenceCountsCompareVotesCastAdmittedVoters {
                        admitted_voters_equal_votes_cast: true,
                        votes_cast_greater_than_admitted_voters: false,
                        votes_cast_smaller_than_admitted_voters: false,
                    },
            },
            political_group_votes: vec![
                PoliticalGroupCandidateVotes::from_test_data_auto(PGNumber::from(1), &[10, 20, 30]),
                PoliticalGroupCandidateVotes::from_test_data_auto(PGNumber::from(2), &[5, 10, 15]),
            ],
        }
    }

    fn validate(data: &BSBResults) -> Result<ValidationResults, DataError> {
        data.validate(
            // Adjust election political group list to the given test data
            &election_fixture(
                ElectionCategory::HouseOfRepresentatives,
                CommitteeCategory::NBSB,
                &data
                    .political_group_votes
                    .iter()
                    .map(|pg| u32::try_from(pg.candidate_votes.len()).unwrap())
                    .collect::<Vec<_>>(),
            ),
            &"data".into(),
        )
    }

    #[test]
    fn test_default() -> Result<(), DataError> {
        let validation_results = validate(&create_test_data())?;
        assert_eq!(validation_results.errors.len(), 0);
        assert_eq!(validation_results.warnings.len(), 0);
        Ok(())
    }

    #[test]
    fn test_too_high_count() -> Result<(), DataError> {
        let mut data = create_test_data();
        data.differences_counts.fewer_ballots_count = 1_000_000_000;
        data.differences_counts.more_ballots_count = 1_000_000_000;

        let result = validate(&data);
        assert!(result.is_err());
        assert!(result.unwrap_err().message.eq("count out of range"),);

        Ok(())
    }

    /// GSB CSO, GSB DSO, NBSB, HSB, CSB | F.401: 'Kandidaten en lijsttotalen': Er zijn (stemmen op kandidaten of het lijsttotaal van corresponderende E.x is groter dan 0) en het totaal aantal stemmen op een lijst = leeg of 0
    #[test]
    fn test_f401() -> Result<(), DataError> {
        // Only F.401 is triggered.
        // Candidate votes sum > 0 & political group candidates votes total == 0
        let mut data = create_test_data();
        data.political_group_votes[1].total = 0;

        let validation_results = validate(&data)?;
        assert_eq!(
            validation_results.errors,
            [ValidationResult {
                code: ValidationResultCode::F401,
                fields: vec!["data.political_group_votes.1.total".into()],
                context: Some(ValidationResultContext {
                    political_group_number: Some(PGNumber::from(2)),
                }),
            }]
        );

        // Only F.401 is triggered.
        // Political group total votes > 0 & political group candidates votes total == 0
        data.political_group_votes[1].candidate_votes[0].votes = 0;
        data.political_group_votes[1].candidate_votes[1].votes = 0;
        data.political_group_votes[1].candidate_votes[2].votes = 0;
        data.political_group_votes[1].total = 0;

        let validation_results = validate(&data)?;
        assert_eq!(
            validation_results.errors,
            [ValidationResult {
                code: ValidationResultCode::F401,
                fields: vec!["data.political_group_votes.1.total".into()],
                context: Some(ValidationResultContext {
                    political_group_number: Some(PGNumber::from(2)),
                }),
            }]
        );

        // Expect only F.401 (F.401, F.402 and F.403 are triggered)
        data.political_group_votes[1].candidate_votes[0].votes += 10;

        let validation_results = validate(&data)?;
        assert_eq!(
            validation_results.errors,
            [ValidationResult {
                code: ValidationResultCode::F401,
                fields: vec!["data.political_group_votes.1.total".into()],
                context: Some(ValidationResultContext {
                    political_group_number: Some(PGNumber::from(2)),
                }),
            }]
        );

        Ok(())
    }

    #[test]
    fn test_f401_multiple_errors() -> Result<(), DataError> {
        let mut data = create_test_data();
        // Covers multiple errors over different political groups:
        // Following 2 tests check that F.401 is triggered for both political group votes.
        // - Expect F.402 and F.403 for group 1.
        // - Expect only F.401 for group 2 (F.401, F.402 and F.403 are triggered)
        data.political_group_votes[0].candidate_votes[0].votes = 0;
        data.political_group_votes[0].total = 30;
        data.political_group_votes[1].candidate_votes[0].votes = 10;
        data.political_group_votes[1].total = 0;

        let validation_results = validate(&data)?;
        assert_eq!(
            validation_results.errors,
            [
                ValidationResult {
                    code: ValidationResultCode::F402,
                    fields: vec!["data.political_group_votes.0".into()],
                    context: Some(ValidationResultContext {
                        political_group_number: Some(PGNumber::from(1)),
                    }),
                },
                ValidationResult {
                    code: ValidationResultCode::F403,
                    fields: vec!["data.political_group_votes.0.total".into()],
                    context: Some(ValidationResultContext {
                        political_group_number: Some(PGNumber::from(1)),
                    }),
                },
                ValidationResult {
                    code: ValidationResultCode::F401,
                    fields: vec!["data.political_group_votes.1.total".into()],
                    context: Some(ValidationResultContext {
                        political_group_number: Some(PGNumber::from(2)),
                    }),
                }
            ]
        );

        // Covers multiple errors over different political groups:
        // - Expect only F.401 for group 1 (F.401, F.402 and F.403 are triggered)
        // - Expect F.402 for group 2.
        data.political_group_votes[0].candidate_votes[0].votes = 0;
        data.political_group_votes[0].candidate_votes[1].votes = 0;
        data.political_group_votes[0].candidate_votes[2].votes = 0;
        data.political_group_votes[0].total = 0;
        data.political_group_votes[1].candidate_votes[0].votes = 0;
        data.political_group_votes[1].total = 30;

        let validation_results = validate(&data)?;
        assert_eq!(
            validation_results.errors,
            [
                ValidationResult {
                    code: ValidationResultCode::F401,
                    fields: vec!["data.political_group_votes.0.total".into()],
                    context: Some(ValidationResultContext {
                        political_group_number: Some(PGNumber::from(1)),
                    }),
                },
                ValidationResult {
                    code: ValidationResultCode::F402,
                    fields: vec!["data.political_group_votes.1".into()],
                    context: Some(ValidationResultContext {
                        political_group_number: Some(PGNumber::from(2)),
                    }),
                },
            ]
        );

        Ok(())
    }

    /// GSB CSO, GSB DSO, NBSB, HSB, CSB | F.402: 'Kandidaten en lijsttotalen': (Als F.401 niet getoond wordt) Totaal aantal stemmen op een lijst <> som van aantal stemmen op de kandidaten van die lijst
    #[test]
    fn test_f402() -> Result<(), DataError> {
        let mut data = create_test_data();
        data.political_group_votes[1].total = 0;

        // When list total is empty, don't expect F.402, but F.401
        let validation_results = validate(&data)?;
        assert_eq!(
            validation_results.errors,
            [ValidationResult {
                code: ValidationResultCode::F401,
                fields: vec!["data.political_group_votes.1.total".into()],
                context: Some(ValidationResultContext {
                    political_group_number: Some(PGNumber::from(2)),
                }),
            }]
        );

        data.political_group_votes[1].candidate_votes[0].votes = 0;
        data.political_group_votes[1].total = 30;

        // Expect F.402 when list total doesn't match candidate votes
        let validation_results = validate(&data)?;
        assert_eq!(
            validation_results.errors,
            [ValidationResult {
                code: ValidationResultCode::F402,
                fields: vec!["data.political_group_votes.1".into()],
                context: Some(ValidationResultContext {
                    political_group_number: Some(PGNumber::from(2)),
                }),
            }]
        );

        Ok(())
    }

    /// GSB CSO, GSB DSO, NBSB, HSB, CSB | F.403: 'Kandidaten en lijsttotalen': (Als F.401 niet getoond wordt) Totaal aantal stemmen op een lijst komt niet overeen met het lijsttotaal van corresponderende E.x
    #[test]
    fn test_f403() -> Result<(), DataError> {
        let mut data = create_test_data();
        data.political_group_votes[1].candidate_votes[0].votes += 10;
        data.political_group_votes[1].total += 10;
        let validation_results = validate(&data)?;
        assert_eq!(
            validation_results.errors,
            [ValidationResult {
                code: ValidationResultCode::F403,
                fields: vec!["data.political_group_votes.1.total".into()],
                context: Some(ValidationResultContext {
                    political_group_number: Some(PGNumber::from(2)),
                }),
            }],
        );

        // Multiple invalid case
        data.political_group_votes[0].candidate_votes[0].votes += 10;
        data.political_group_votes[0].total += 10;
        let validation_results = validate(&data)?;
        assert_eq!(
            validation_results.errors,
            [
                ValidationResult {
                    code: ValidationResultCode::F403,
                    fields: vec!["data.political_group_votes.0.total".into()],
                    context: Some(ValidationResultContext {
                        political_group_number: Some(PGNumber::from(1)),
                    }),
                },
                ValidationResult {
                    code: ValidationResultCode::F403,
                    fields: vec!["data.political_group_votes.1.total".into()],
                    context: Some(ValidationResultContext {
                        political_group_number: Some(PGNumber::from(2)),
                    }),
                }
            ],
        );

        // When list total is empty, don't expect F.403, but F.401
        data.political_group_votes[1].total = 0;
        let validation_results = validate(&data)?;
        assert_eq!(
            validation_results.errors,
            [
                ValidationResult {
                    code: ValidationResultCode::F403,
                    fields: vec!["data.political_group_votes.0.total".into()],
                    context: Some(ValidationResultContext {
                        political_group_number: Some(PGNumber::from(1)),
                    }),
                },
                ValidationResult {
                    code: ValidationResultCode::F401,
                    fields: vec!["data.political_group_votes.1.total".into()],
                    context: Some(ValidationResultContext {
                        political_group_number: Some(PGNumber::from(2)),
                    }),
                }
            ],
        );

        Ok(())
    }

    /// GSB CSO, GSB DSO, NBSB | W.203: 'Aantal kiezers en stemmen': Verschil tussen totaal aantal toegelaten kiezers en totaal aantal uitgebrachte stemmen is groter dan of gelijk aan 2% en groter dan of gelijk aan 15
    #[test]
    fn test_w203() -> Result<(), DataError> {
        let cases = [
            (101, 100, false),   // < 2%
            (102, 100, true),    // == 2%
            (103, 100, true),    // > 2%
            (1000, 1014, false), // < 15
            (1000, 1015, true),  // == 15
            (1000, 1016, true),  // > 15
            (1016, 1000, true),  // > 15 (reversed)
        ];

        for (admitted_voters, votes_cast, expected) in cases {
            let mut data = create_test_data();
            data.total_admitted_voters_count = admitted_voters;
            data.votes_counts.total_votes_cast_count = votes_cast;

            let validation_results = validate(&data)?;

            if expected {
                assert_eq!(
                    validation_results.warnings,
                    [ValidationResult {
                        code: ValidationResultCode::W203,
                        fields: vec![
                            "data.total_admitted_voters_count".into(),
                            "data.votes_counts.total_votes_cast_count".into(),
                        ],
                        context: None,
                    }],
                    "Warning not found for admitted_voters={admitted_voters}, votes_cast={votes_cast}",
                );
            } else {
                assert!(validation_results.warnings.is_empty());
            }
        }

        Ok(())
    }
}
