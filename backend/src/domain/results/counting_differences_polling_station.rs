use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::yes_no::YesNo;
use crate::domain::{
    compare::Compare,
    election::{CommitteeCategory, ElectionWithPoliticalGroups},
    field_path::FieldPath,
    validate::{DataError, Validate, ValidationResult, ValidationResultCode, ValidationResults},
};

/// Counting Differences Polling Station,
/// part of the results ("B1-2 Verschillen met telresultaten van het stembureau")
#[derive(Serialize, Deserialize, ToSchema, Clone, Debug, Default, PartialEq, Eq, Hash)]
#[serde(deny_unknown_fields)]
pub struct CountingDifferencesPollingStation {
    /// Whether the total of admitted voters (D) and the total of votes counted (H) are equal, or the difference was completely accounted for
    /// ("Is in de telresultaten van het stembureau het aantal toegelaten kiezers (D) en het totaal aantal getelde stemmen (H) gelijk OF is er een verschil en is dit verschil volledig verklaard?")
    pub difference_ballots_voters_completely_accounted_for: YesNo,
    /// Whether there was a difference between the total votes per list as determined by the polling station and by the typist
    /// ("Is er een verschil tussen het totaal aantal getelde stembiljetten per lijst zoals eerder vastgesteld door het stembureau en zoals door u geteld op het gemeentelijk stembureau?")
    pub difference_ballots_per_list: YesNo,
}

impl Validate for CountingDifferencesPollingStation {
    fn validate(
        &self,
        election: &ElectionWithPoliticalGroups,
        path: &FieldPath,
    ) -> Result<ValidationResults, DataError> {
        let mut validation_results = ValidationResults::default();
        if election.committee_category == CommitteeCategory::GSB {
            if self
                .difference_ballots_voters_completely_accounted_for
                .is_empty()
                || self.difference_ballots_per_list.is_empty()
            {
                validation_results.errors.push(ValidationResult {
                    fields: vec![path.to_string()],
                    code: ValidationResultCode::F111,
                    context: None,
                });
            }

            if self
                .difference_ballots_voters_completely_accounted_for
                .is_both()
                || self.difference_ballots_per_list.is_both()
            {
                validation_results.errors.push(ValidationResult {
                    fields: vec![path.to_string()],
                    code: ValidationResultCode::F112,
                    context: None,
                });
            }
        }

        Ok(validation_results)
    }
}

impl Compare for CountingDifferencesPollingStation {
    fn compare(&self, first_entry: &Self, different_fields: &mut Vec<String>, path: &FieldPath) {
        self.difference_ballots_voters_completely_accounted_for
            .compare(
                &first_entry.difference_ballots_voters_completely_accounted_for,
                different_fields,
                &path.field("difference_ballots_voters_completely_accounted_for"),
            );

        self.difference_ballots_per_list.compare(
            &first_entry.difference_ballots_per_list,
            different_fields,
            &path.field("difference_ballots_per_list"),
        );
    }
}

#[cfg(test)]
mod tests {
    use test_log::test;

    use super::*;
    use crate::domain::{
        election::{CommitteeCategory, ElectionCategory, tests::election_fixture},
        valid_default::ValidDefault,
    };

    impl ValidDefault for CountingDifferencesPollingStation {
        fn valid_default() -> Self {
            Self {
                difference_ballots_voters_completely_accounted_for: YesNo::yes(),
                difference_ballots_per_list: YesNo::no(),
            }
        }
    }

    fn validate(
        committee_category: CommitteeCategory,
        ballots_voters: YesNo,
        per_list: YesNo,
    ) -> Result<ValidationResults, DataError> {
        let counting_differences_polling_station = CountingDifferencesPollingStation {
            difference_ballots_voters_completely_accounted_for: ballots_voters,
            difference_ballots_per_list: per_list,
        };

        let validation_results = counting_differences_polling_station.validate(
            &election_fixture(ElectionCategory::Municipal, committee_category, &[]),
            &"counting_differences_polling_station".into(),
        )?;

        assert_eq!(validation_results.warnings.len(), 0);
        Ok(validation_results)
    }

    /// GSB CSO | F.111: 'Verschillen met telresultaten van het stembureau': één of beide vragen zijn niet beantwoord
    #[test]
    fn test_f111() -> Result<(), DataError> {
        use CommitteeCategory::*;

        let f111 = ValidationResult {
            code: ValidationResultCode::F111,
            fields: vec!["counting_differences_polling_station".into()],
            context: None,
        };

        let cases = vec![
            (GSB, YesNo::yes(), YesNo::yes(), false),
            (GSB, YesNo::yes(), YesNo::no(), false),
            (GSB, YesNo::default(), YesNo::no(), true),
            (GSB, YesNo::yes(), YesNo::default(), true),
            (GSB, YesNo::default(), YesNo::default(), true),
            (HSB, YesNo::default(), YesNo::no(), false), // Not applicable for HSB
            (CSB, YesNo::default(), YesNo::no(), false), // Not applicable for CSB
        ];

        for (committee_category, ballots_voters, per_list, expect_f111) in cases {
            let result = validate(committee_category, ballots_voters, per_list)?;
            let has_f111 = result.errors.iter().any(|e| e == &f111);
            assert_eq!(
                has_f111, expect_f111,
                "Failed: {committee_category:?}, B1-2.1: {ballots_voters:?}, B1-2.3: {per_list:?}"
            );
        }

        Ok(())
    }

    /// GSB CSO | F.112: 'Verschillen met telresultaten van het stembureau': meerdere antwoorden per vraag
    #[test]
    fn test_f112() -> Result<(), DataError> {
        use CommitteeCategory::*;

        let f112 = ValidationResult {
            code: ValidationResultCode::F112,
            fields: vec!["counting_differences_polling_station".into()],
            context: None,
        };

        let cases = vec![
            (GSB, YesNo::yes(), YesNo::yes(), false),
            (GSB, YesNo::yes(), YesNo::no(), false),
            (GSB, YesNo::both(), YesNo::no(), true),
            (GSB, YesNo::yes(), YesNo::both(), true),
            (GSB, YesNo::both(), YesNo::both(), true),
            (HSB, YesNo::both(), YesNo::no(), false), // Not applicable for HSB
            (CSB, YesNo::both(), YesNo::no(), false), // Not applicable for CSB
        ];

        for (committee_category, ballots_voters, per_list, expect_f112) in cases {
            let result = validate(committee_category, ballots_voters, per_list)?;
            let has_f112 = result.errors.iter().any(|e| e == &f112);
            assert_eq!(
                has_f112, expect_f112,
                "Failed: {committee_category:?}, B1-2.1: {ballots_voters:?}, B1-2.3: {per_list:?}"
            );
        }

        Ok(())
    }

    #[test]
    fn test_multiple_errors() -> Result<(), DataError> {
        let validation_results = validate(CommitteeCategory::GSB, YesNo::both(), YesNo::default())?;
        assert_eq!(
            validation_results.errors,
            [
                ValidationResult {
                    code: ValidationResultCode::F111,
                    fields: vec!["counting_differences_polling_station".into()],
                    context: None,
                },
                ValidationResult {
                    code: ValidationResultCode::F112,
                    fields: vec!["counting_differences_polling_station".into()],
                    context: None,
                }
            ]
        );

        let validation_results = validate(CommitteeCategory::GSB, YesNo::default(), YesNo::both())?;
        assert_eq!(
            validation_results.errors,
            [
                ValidationResult {
                    code: ValidationResultCode::F111,
                    fields: vec!["counting_differences_polling_station".into()],
                    context: None,
                },
                ValidationResult {
                    code: ValidationResultCode::F112,
                    fields: vec!["counting_differences_polling_station".into()],
                    context: None,
                }
            ]
        );

        Ok(())
    }
}
