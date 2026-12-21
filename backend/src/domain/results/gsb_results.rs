use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::{
    count::Count, gsb_differences_counts::GSBBSBDifferencesCounts,
    political_group_candidate_votes::PoliticalGroupCandidateVotes, voters_counts::VotersCounts,
    votes_counts::VotesCounts,
};
use crate::domain::{
    compare::Compare,
    election::ElectionWithPoliticalGroups,
    field_path::FieldPath,
    validate::{
        DataError, Validate, ValidationResult, ValidationResultCode, ValidationResultContext,
        ValidationResults,
    },
};

/// GSBResults, following the fields in Model Na 31-2.
///
/// See "Model Na 31-2. Proces-verbaal van een gemeentelijk stembureau/stembureau voor het openbaar
/// lichaam in een gemeente/openbaar lichaam waar een centrale stemopneming wordt verricht" from
/// [Kiesraad](https://www.kiesraad.nl/documenten/2025/11/27/na-31-2-pv-gsb-cso).
#[derive(Serialize, Deserialize, ToSchema, Clone, Debug, Default, PartialEq, Eq, Hash)]
#[serde(deny_unknown_fields)]
pub struct GSBResults {
    /// Number of voters ("Kiesgerechtigden")
    #[schema(value_type = u32)]
    pub number_of_voters: Count,
    /// Voters counts ("Aantal toegelaten kiezers")
    pub voters_counts: VotersCounts,
    /// Votes counts ("Aantal getelde stembiljetten")
    pub votes_counts: VotesCounts,
    /// Differences counts ("Verschil tussen het aantal toegelaten kiezers en het aantal getelde stembiljetten")
    pub differences_counts: GSBBSBDifferencesCounts,
    /// Vote counts per list and candidate ("Aantal stemmen per lijst en kandidaat")
    pub political_group_votes: Vec<PoliticalGroupCandidateVotes>,
}

impl GSBResults {
    fn validate_political_group_votes_errors(
        &self,
        political_group_candidate_votes: &PoliticalGroupCandidateVotes,
        validation_results: &mut ValidationResults,
        path: &FieldPath,
    ) -> Result<(), DataError> {
        let political_group_total_votes = self
            .votes_counts
            .political_group_total_votes
            .iter()
            .find(|political_group_total_votes| {
                political_group_total_votes.number == political_group_candidate_votes.number
            })
            .ok_or(DataError::new("political group total votes should exist"))?;

        // all candidate votes, cast to u64 to avoid overflow
        let candidate_votes_sum: u64 = political_group_candidate_votes
            .candidate_votes
            .iter()
            .map(|cv| cv.votes as u64)
            .sum::<u64>();

        if (candidate_votes_sum > 0 || political_group_total_votes.total > 0)
            && political_group_candidate_votes.total == 0
        {
            validation_results.errors.push(ValidationResult {
                fields: vec![path.field("total").to_string()],
                code: ValidationResultCode::F401,
                context: Some(ValidationResultContext {
                    political_group_number: Some(political_group_total_votes.number),
                }),
            });
        } else {
            if political_group_candidate_votes.total as u64 != candidate_votes_sum {
                validation_results.errors.push(ValidationResult {
                    fields: vec![path.to_string()],
                    code: ValidationResultCode::F402,
                    context: Some(ValidationResultContext {
                        political_group_number: Some(political_group_candidate_votes.number),
                    }),
                });
            }

            if political_group_candidate_votes.total != political_group_total_votes.total {
                validation_results.errors.push(ValidationResult {
                    fields: vec![path.field("total").to_string()],
                    code: ValidationResultCode::F403,
                    context: Some(ValidationResultContext {
                        political_group_number: Some(political_group_candidate_votes.number),
                    }),
                });
            }
        }

        Ok(())
    }
}

impl Compare for GSBResults {
    fn compare(&self, first_entry: &Self, different_fields: &mut Vec<String>, path: &FieldPath) {
        self.number_of_voters.compare(
            &first_entry.number_of_voters,
            different_fields,
            &path.field("number_of_voters"),
        );

        self.voters_counts.compare(
            &first_entry.voters_counts,
            different_fields,
            &path.field("voters_counts"),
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

impl Validate for GSBResults {
    fn validate(
        &self,
        election: &ElectionWithPoliticalGroups,
        path: &FieldPath,
    ) -> Result<ValidationResults, DataError> {
        let mut validation_results = self
            .number_of_voters
            .validate(election, &path.field("number_of_voters"))?;

        validation_results.join(
            self.voters_counts
                .validate(election, &path.field("voters_counts"))?,
        );

        if self.number_of_voters == 0 {
            validation_results.warnings.push(ValidationResult {
                fields: vec![path.field("number_of_voters").to_string()],
                code: ValidationResultCode::W205,
                context: None,
            });
        } else if self.number_of_voters < self.voters_counts.poll_card_count {
            validation_results.warnings.push(ValidationResult {
                fields: vec![path.field("number_of_voters").to_string()],
                code: ValidationResultCode::W206,
                context: None,
            });
        }

        validation_results.join(
            self.votes_counts
                .validate(election, &path.field("votes_counts"))?,
        );

        validation_results.join(
            self.differences_counts
                .validate(election, &path.field("differences_counts"))?,
        );

        self.differences_counts.validate_sum(
            self.voters_counts.total_admitted_voters_count,
            self.votes_counts.total_votes_cast_count,
            &mut validation_results,
            &path.field("differences_counts"),
        );

        validation_results.join(
            self.political_group_votes
                .validate(election, &path.field("political_group_votes"))?,
        );

        for (i, pgcv) in self.political_group_votes.iter().enumerate() {
            let pgcv_path = path.field("political_group_votes").index(i);
            self.validate_political_group_votes_errors(pgcv, &mut validation_results, &pgcv_path)?;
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
        results::political_group_total_votes::PoliticalGroupTotalVotes,
    };

    fn create_test_data() -> GSBResults {
        GSBResults {
            number_of_voters: 100,
            voters_counts: VotersCounts {
                poll_card_count: 90,
                proxy_certificate_count: 0,
                voter_card_count: None,
                total_admitted_voters_count: 90,
            },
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
            differences_counts: GSBBSBDifferencesCounts::default(),
            political_group_votes: vec![
                PoliticalGroupCandidateVotes::from_test_data_auto(PGNumber::from(1), &[10, 20, 30]),
                PoliticalGroupCandidateVotes::from_test_data_auto(PGNumber::from(2), &[5, 10, 15]),
            ],
        }
    }

    fn validate(data: &GSBResults) -> Result<ValidationResults, DataError> {
        // Run for both HSB/CSB and check if the validation result is equal before returning HSB
        let [hsb, csb] = [CommitteeCategory::HSB, CommitteeCategory::CSB].map(|category| {
            data.validate(
                // Adjust election political group list to the given test data
                &election_fixture(
                    ElectionCategory::Municipal,
                    category,
                    &data
                        .political_group_votes
                        .iter()
                        .map(|pg| u32::try_from(pg.candidate_votes.len()).unwrap())
                        .collect::<Vec<_>>(),
                ),
                &"data".into(),
            )
        });
        assert_eq!(hsb, csb);
        hsb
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

    /// GSB CSO, GSB DSO, HSB, CSB | F.401: 'Kandidaten en lijsttotalen': Er zijn (stemmen op kandidaten of het lijsttotaal van corresponderende E.x is groter dan 0) en het totaal aantal stemmen op een lijst = leeg of 0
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

    /// GSB CSO, GSB DSO, HSB, CSB | F.402: 'Kandidaten en lijsttotalen': (Als F.401 niet getoond wordt) Totaal aantal stemmen op een lijst <> som van aantal stemmen op de kandidaten van die lijst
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

    /// GSB CSO, GSB DSO, HSB, CSB | F.403: 'Kandidaten en lijsttotalen': (Als F.401 niet getoond wordt) Totaal aantal stemmen op een lijst komt niet overeen met het lijsttotaal van corresponderende E.x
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

    /// HSB, CSB | W.205: 'Aantal kiezers en stemmen': Aantal kiesgerechtigden = leeg of 0
    #[test]
    fn test_w205() -> Result<(), DataError> {
        let mut data = create_test_data();

        // No error
        let validation_results = validate(&data)?;
        assert!(validation_results.warnings.is_empty());

        // Error: number_of_voters is 0, expect W.205
        data.number_of_voters = 0;
        let validation_results = validate(&data)?;
        assert_eq!(
            validation_results.warnings,
            [ValidationResult {
                code: ValidationResultCode::W205,
                fields: vec!["data.number_of_voters".into()],
                context: None,
            }],
        );

        Ok(())
    }

    /// HSB, CSB | W.206: 'Aantal kiezers en stemmen': (Als W.205 niet getoond wordt) Aantal kiesgerechtigden is kleiner dan aantal stempassen
    #[test]
    fn test_w206() -> Result<(), DataError> {
        let mut data = create_test_data();
        let expected_w206 = ValidationResult {
            code: ValidationResultCode::W206,
            fields: vec!["data.number_of_voters".into()],
            context: None,
        };

        // (description, Z=number_of_voters, A=poll_card_count, expect_w206)
        type Case = (&'static str, u32, u32, bool);
        let cases: Vec<Case> = vec![
            ("Z > A", 91, 90, false),
            ("Z = A", 90, 90, false),
            ("Z < A", 89, 90, true),
            ("Z < A, Z=0", 0, 90, false), // W.206 should not trigger due to W.205
        ];

        for (description, number_of_voters, poll_card_count, expect_w206) in cases {
            data.number_of_voters = number_of_voters;
            data.voters_counts.poll_card_count = poll_card_count;

            let result = validate(&data)?;

            let has_w206 = result.warnings.iter().any(|e| e == &expected_w206);
            assert_eq!(has_w206, expect_w206, "Failed: {description}");
        }

        Ok(())
    }
}
