use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::{
    count::Count,
    political_group_total_votes::{EnrichedPoliticalGroupTotalVotes, PoliticalGroupTotalVotes},
};
use crate::domain::{
    compare::Compare,
    election::{CommitteeCategory, ElectionWithPoliticalGroups},
    field_path::FieldPath,
    validate::{DataError, Validate, ValidationResult, ValidationResultCode, ValidationResults},
};

/// Votes counts, part of the results.
/// Following the fields in Model CSO Na 31-2 Bijlage 1.
#[derive(Serialize, Deserialize, ToSchema, Clone, Debug, Default, PartialEq, Eq, Hash)]
#[serde(deny_unknown_fields)]
pub struct VotesCounts {
    /// Total votes per list
    pub political_group_total_votes: Vec<PoliticalGroupTotalVotes>,
    /// Total number of valid votes on candidates
    /// ("Totaal stemmen op kandidaten")
    #[schema(value_type = u32)]
    pub total_votes_candidates_count: Count,
    /// Number of blank votes ("Blanco stembiljetten")
    #[schema(value_type = u32)]
    pub blank_votes_count: Count,
    /// Number of invalid votes ("Ongeldige stembiljetten")
    #[schema(value_type = u32)]
    pub invalid_votes_count: Count,
    /// Total number of votes cast ("Totaal uitgebrachte stemmen")
    #[schema(value_type = u32)]
    pub total_votes_cast_count: Count,
}

/// Enriched votes counts, part of the results.
/// Following the fields in Model CSO Na 31-2 Bijlage 1.
#[derive(Serialize, Deserialize, ToSchema, Clone, Debug, Default, PartialEq, Eq, Hash)]
#[serde(deny_unknown_fields)]
pub struct EnrichedVotesCounts {
    /// Total votes per list
    pub political_group_total_votes: Vec<EnrichedPoliticalGroupTotalVotes>,
    /// Total number of valid votes on candidates
    /// ("Totaal stemmen op kandidaten")
    #[schema(value_type = u32)]
    pub total_votes_candidates_count: Count,
    /// Number of blank votes ("Blanco stembiljetten")
    #[schema(value_type = u32)]
    pub blank_votes_count: Count,
    /// Number of invalid votes ("Ongeldige stembiljetten")
    #[schema(value_type = u32)]
    pub invalid_votes_count: Count,
    /// Total number of votes cast ("Totaal uitgebrachte stemmen")
    #[schema(value_type = u32)]
    pub total_votes_cast_count: Count,
}

impl Compare for VotesCounts {
    fn compare(&self, first_entry: &Self, different_fields: &mut Vec<String>, path: &FieldPath) {
        self.political_group_total_votes.compare(
            &first_entry.political_group_total_votes,
            different_fields,
            &path.field("political_group_total_votes"),
        );

        // compare all counts
        self.total_votes_candidates_count.compare(
            &first_entry.total_votes_candidates_count,
            different_fields,
            &path.field("total_votes_candidates_count"),
        );
        self.blank_votes_count.compare(
            &first_entry.blank_votes_count,
            different_fields,
            &path.field("blank_votes_count"),
        );
        self.invalid_votes_count.compare(
            &first_entry.invalid_votes_count,
            different_fields,
            &path.field("invalid_votes_count"),
        );
        self.total_votes_cast_count.compare(
            &first_entry.total_votes_cast_count,
            different_fields,
            &path.field("total_votes_cast_count"),
        );
    }
}

impl VotesCounts {
    fn validate_votes_counts_errors(
        &self,
        validation_results: &mut ValidationResults,
        path: &FieldPath,
    ) {
        let political_group_total_votes_sum: u64 = self
            .political_group_total_votes
            .iter()
            .map(|pgv| pgv.total as u64)
            .sum::<u64>();

        if political_group_total_votes_sum != 0 && self.total_votes_candidates_count == 0 {
            validation_results.errors.push(ValidationResult {
                fields: vec![path.field("total_votes_candidates_count").to_string()],
                code: ValidationResultCode::F204,
                context: None,
            });
        } else {
            if political_group_total_votes_sum != self.total_votes_candidates_count as u64 {
                let mut fields: Vec<String> = self
                    .political_group_total_votes
                    .iter()
                    .enumerate()
                    .map(|(i, _)| {
                        path.field("political_group_total_votes")
                            .index(i)
                            .field("total")
                            .to_string()
                    })
                    .collect();
                fields.push(path.field("total_votes_candidates_count").to_string());

                validation_results.errors.push(ValidationResult {
                    fields,
                    code: ValidationResultCode::F202,
                    context: None,
                });
            }

            if self.total_votes_candidates_count + self.blank_votes_count + self.invalid_votes_count
                != self.total_votes_cast_count
            {
                validation_results.errors.push(ValidationResult {
                    fields: vec![
                        path.field("total_votes_candidates_count").to_string(),
                        path.field("blank_votes_count").to_string(),
                        path.field("invalid_votes_count").to_string(),
                        path.field("total_votes_cast_count").to_string(),
                    ],
                    code: ValidationResultCode::F203,
                    context: None,
                });
            }
        }
    }

    fn validate_votes_counts_warnings(
        &self,
        election: &ElectionWithPoliticalGroups,
        validation_results: &mut ValidationResults,
        path: &FieldPath,
    ) {
        if election.committee_category == CommitteeCategory::GSB
            || election.committee_category == CommitteeCategory::NBSB
        {
            if above_percentage_threshold(self.blank_votes_count, self.total_votes_cast_count, 3) {
                validation_results.warnings.push(ValidationResult {
                    fields: vec![path.field("blank_votes_count").to_string()],
                    code: ValidationResultCode::W201,
                    context: None,
                });
            }

            if above_percentage_threshold(self.invalid_votes_count, self.total_votes_cast_count, 3)
            {
                validation_results.warnings.push(ValidationResult {
                    fields: vec![path.field("invalid_votes_count").to_string()],
                    code: ValidationResultCode::W202,
                    context: None,
                });
            }
        }

        if self.total_votes_cast_count == 0 {
            validation_results.warnings.push(ValidationResult {
                fields: vec![path.field("total_votes_cast_count").to_string()],
                code: ValidationResultCode::W204,
                context: None,
            });
        }
    }
}

/// Validate that a value is equal to or above a certain percentage threshold of the total,
/// using only integers to avoid floating point arithmetic issues.
/// The threshold is calculated as the percentage of the total, rounded up.
/// For example, if the total is 101 and the percentage is 10, the threshold is 11.
fn above_percentage_threshold(value: u32, total: u32, percentage: u8) -> bool {
    if value == 0 && total == 0 {
        false
    } else {
        let threshold = (total as u64 * percentage as u64).div_ceil(100);
        value as u64 >= threshold
    }
}

impl Validate for VotesCounts {
    fn validate(
        &self,
        election: &ElectionWithPoliticalGroups,
        path: &FieldPath,
    ) -> Result<ValidationResults, DataError> {
        let mut validation_results = ValidationResults::default();
        // validate all counts
        validation_results.join(
            self.political_group_total_votes
                .validate(election, &path.field("political_group_total_votes"))?,
        );
        validation_results.join(
            self.total_votes_candidates_count
                .validate(election, &path.field("total_votes_candidates_count"))?,
        );
        validation_results.join(
            self.blank_votes_count
                .validate(election, &path.field("blank_votes_count"))?,
        );
        validation_results.join(
            self.invalid_votes_count
                .validate(election, &path.field("invalid_votes_count"))?,
        );
        validation_results.join(
            self.total_votes_cast_count
                .validate(election, &path.field("total_votes_cast_count"))?,
        );

        self.validate_votes_counts_errors(&mut validation_results, path);

        self.validate_votes_counts_warnings(election, &mut validation_results, path);

        Ok(validation_results)
    }
}

#[cfg(test)]
mod tests {
    use strum::VariantArray;
    use test_log::test;

    use super::*;
    use crate::domain::election::{
        CommitteeCategory::*, ElectionCategory, PGNumber, tests::election_fixture,
    };

    fn validate(
        committee_category: CommitteeCategory,
        political_group_total_votes: &[u32],
        total_votes_candidates_count: u32,
        blank_votes_count: u32,
        invalid_votes_count: u32,
        total_votes_cast_count: u32,
    ) -> Result<ValidationResults, DataError> {
        let votes_counts = VotesCounts {
            political_group_total_votes: political_group_total_votes
                .iter()
                .enumerate()
                .map(|(i, &total)| PoliticalGroupTotalVotes {
                    number: PGNumber::try_from(i + 1).unwrap(),
                    total,
                })
                .collect(),
            total_votes_candidates_count,
            blank_votes_count,
            invalid_votes_count,
            total_votes_cast_count,
        };

        votes_counts.validate(
            &election_fixture(ElectionCategory::Municipal, committee_category, &[1, 1, 1]),
            &"votes_counts".into(),
        )
    }

    /// GSB CSO, GSB DSO, NBSB, HSB, CSB | F.202: 'Aantal kiezers en stemmen': (Als F.204 niet getoond wordt) E.1 t/m E.n tellen niet op naar E
    #[test]
    fn test_f202() -> Result<(), DataError> {
        let validation_results = validate(GSB, &[50, 30, 20], 100, 0, 0, 100)?;
        assert!(validation_results.errors.is_empty());

        let f202 = vec![ValidationResult {
            code: ValidationResultCode::F202,
            fields: vec![
                "votes_counts.political_group_total_votes.0.total".into(),
                "votes_counts.political_group_total_votes.1.total".into(),
                "votes_counts.political_group_total_votes.2.total".into(),
                "votes_counts.total_votes_candidates_count".into(),
            ],
            context: None,
        }];

        // Applies for GSB, NBSB, HSB and CSB
        for category in CommitteeCategory::VARIANTS {
            let validation_results = validate(*category, &[49, 30, 20], 100, 0, 0, 100)?;
            assert_eq!(validation_results.errors, f202);
        }

        Ok(())
    }

    /// GSB CSO, GSB DSO, NBSB, HSB, CSB | F.203: 'Aantal kiezers en stemmen': (Als F.204 niet getoond wordt) stemmen op kandidaten + blanco stemmen + ongeldige stemmen <> totaal aantal uitgebrachte stemmen
    #[test]
    fn test_f203() -> Result<(), DataError> {
        let validation_results = validate(GSB, &[50, 30, 20], 100, 1, 2, 103)?;
        assert!(validation_results.errors.is_empty());

        let f203 = vec![ValidationResult {
            code: ValidationResultCode::F203,
            fields: vec![
                "votes_counts.total_votes_candidates_count".into(),
                "votes_counts.blank_votes_count".into(),
                "votes_counts.invalid_votes_count".into(),
                "votes_counts.total_votes_cast_count".into(),
            ],
            context: None,
        }];

        // Applies for GSB, NBSB, HSB and CSB
        for category in CommitteeCategory::VARIANTS {
            let validation_results = validate(*category, &[50, 30, 20], 100, 1, 2, 104)?;
            assert_eq!(validation_results.errors, f203);
        }

        Ok(())
    }

    /// GSB CSO, GSB DSO, NBSB, HSB, CSB | F.204: 'Aantal kiezers en stemmen': De som van lijsttotalen (E.1 t/m E.n) is groter dan 0 en E = leeg of 0
    #[test]
    fn test_f204() -> Result<(), DataError> {
        // No error
        let validation_results = validate(GSB, &[50, 30, 20], 100, 1, 2, 103)?;
        assert!(validation_results.errors.is_empty());

        let f204 = vec![ValidationResult {
            code: ValidationResultCode::F204,
            fields: vec!["votes_counts.total_votes_candidates_count".into()],
            context: None,
        }];

        // Applies for GSB, NBSB, HSB and CSB
        // Error: sum of political group totals is 100, but total votes on candidates is 0
        // F.202/F.203 errors should not be triggered, since F.204 takes precedence
        for category in CommitteeCategory::VARIANTS {
            let validation_results = validate(*category, &[50, 30, 20], 0, 1, 2, 103)?;
            assert_eq!(validation_results.errors, f204);
        }

        Ok(())
    }

    /// GSB CSO, GSB DSO, NBSB | W.201: 'Aantal kiezers en stemmen': Aantal blanco stemmen is groter dan of gelijk aan 3% van het totaal aantal uitgebrachte stemmen
    #[test]
    fn test_w201() -> Result<(), DataError> {
        for category in [GSB, NBSB] {
            // < 3% of blank votes
            let mut validation_results = validate(category, &[40, 20, 11], 98, 2, 0, 100)?;
            assert!(validation_results.warnings.is_empty());

            // == 3% of blank votes
            validation_results = validate(category, &[40, 20, 10], 97, 3, 0, 100)?;
            assert_eq!(
                validation_results.warnings,
                [ValidationResult {
                    code: ValidationResultCode::W201,
                    fields: vec!["votes_counts.blank_votes_count".into()],
                    context: None,
                }],
            );

            // > 3% of blank votes
            validation_results = validate(category, &[40, 20, 9], 96, 4, 0, 100)?;
            assert_eq!(
                validation_results.warnings,
                [ValidationResult {
                    code: ValidationResultCode::W201,
                    fields: vec!["votes_counts.blank_votes_count".into()],
                    context: None,
                }],
            );
        }

        // Not applicable for HSB and CSB
        for category in [HSB, CSB] {
            let validation_results = validate(category, &[40, 20, 9], 96, 4, 0, 100)?;
            assert!(validation_results.warnings.is_empty());
        }

        Ok(())
    }

    /// GSB CSO, GSB DSO, NBSB | W.202: 'Aantal kiezers en stemmen': Aantal ongeldige stemmen is groter dan of gelijk aan 3% van het totaal aantal uitgebrachte stemmen
    #[test]
    fn test_w202() -> Result<(), DataError> {
        for category in [GSB, NBSB] {
            // < 3% of invalid votes
            let mut validation_results = validate(category, &[40, 20, 11], 98, 0, 2, 100)?;
            assert!(validation_results.warnings.is_empty());

            // == 3% of invalid votes
            validation_results = validate(category, &[40, 20, 10], 97, 0, 3, 100)?;
            assert_eq!(
                validation_results.warnings,
                [ValidationResult {
                    code: ValidationResultCode::W202,
                    fields: vec!["votes_counts.invalid_votes_count".into()],
                    context: None,
                }],
            );

            // > 3% of invalid votes
            validation_results = validate(category, &[40, 20, 9], 96, 0, 4, 100)?;
            assert_eq!(
                validation_results.warnings,
                [ValidationResult {
                    code: ValidationResultCode::W202,
                    fields: vec!["votes_counts.invalid_votes_count".into()],
                    context: None,
                }],
            );
        }

        // Not applicable for HSB and CSB
        for category in [HSB, CSB] {
            let validation_results = validate(category, &[40, 20, 9], 96, 0, 4, 100)?;
            assert!(validation_results.warnings.is_empty());
        }

        Ok(())
    }

    /// GSB CSO, GSB DSO, NBSB, HSB, CSB | W.204: 'Aantal kiezers en stemmen': Totaal aantal uitgebrachte stemmen leeg of 0
    #[test]
    fn test_w204() -> Result<(), DataError> {
        let validation_results = validate(GSB, &[50, 30, 20], 100, 0, 0, 100)?;
        assert!(validation_results.warnings.is_empty());

        let w204 = vec![ValidationResult {
            code: ValidationResultCode::W204,
            fields: vec!["votes_counts.total_votes_cast_count".into()],
            context: None,
        }];

        // Applies for GSB, NBSB, HSB and CSB
        for category in CommitteeCategory::VARIANTS {
            let validation_results = validate(*category, &[0, 0, 0], 0, 0, 0, 0)?;
            assert_eq!(validation_results.warnings, w204);
        }

        Ok(())
    }

    #[test]
    fn test_multiple() -> Result<(), DataError> {
        let expect_errors = vec![
            ValidationResult {
                code: ValidationResultCode::F202,
                fields: vec![
                    "votes_counts.political_group_total_votes.0.total".into(),
                    "votes_counts.political_group_total_votes.1.total".into(),
                    "votes_counts.political_group_total_votes.2.total".into(),
                    "votes_counts.total_votes_candidates_count".into(),
                ],
                context: None,
            },
            ValidationResult {
                code: ValidationResultCode::F203,
                fields: vec![
                    "votes_counts.total_votes_candidates_count".into(),
                    "votes_counts.blank_votes_count".into(),
                    "votes_counts.invalid_votes_count".into(),
                    "votes_counts.total_votes_cast_count".into(),
                ],
                context: None,
            },
        ];

        for category in [GSB, NBSB] {
            let validation_results = validate(category, &[50, 30, 20], 99, 10, 10, 0)?;
            assert_eq!(validation_results.errors, expect_errors);
            assert_eq!(
                validation_results.warnings,
                [
                    ValidationResult {
                        code: ValidationResultCode::W201,
                        fields: vec!["votes_counts.blank_votes_count".into()],
                        context: None,
                    },
                    ValidationResult {
                        code: ValidationResultCode::W202,
                        fields: vec!["votes_counts.invalid_votes_count".into()],
                        context: None,
                    },
                    ValidationResult {
                        code: ValidationResultCode::W204,
                        fields: vec!["votes_counts.total_votes_cast_count".into()],
                        context: None,
                    }
                ],
            );
        }

        // HSB and CSB do not have W.201/W.202 warnings
        for category in [HSB, CSB] {
            let validation_results = validate(category, &[50, 30, 20], 99, 10, 10, 0)?;
            assert_eq!(validation_results.errors, expect_errors);
            assert_eq!(
                validation_results.warnings,
                [ValidationResult {
                    code: ValidationResultCode::W204,
                    fields: vec!["votes_counts.total_votes_cast_count".into()],
                    context: None,
                }],
            );
        }

        Ok(())
    }

    /// Tests the above_percentage_threshold function with various input combinations.
    #[test]
    fn test_above_percentage_threshold() {
        // Below
        assert!(!above_percentage_threshold(10, 101, 10));
        assert!(!above_percentage_threshold(9, 100, 10));
        assert!(!above_percentage_threshold(0, 0, 10));

        // Equal
        assert!(above_percentage_threshold(10, 100, 10));

        // Above
        assert!(above_percentage_threshold(11, 101, 10));
        assert!(above_percentage_threshold(10, 0, 10));
    }
}
