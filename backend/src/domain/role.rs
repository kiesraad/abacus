use serde::{Deserialize, Serialize};
use sqlx::Type;
use utoipa::ToSchema;

use crate::domain::election::CommitteeCategory;

#[derive(
    Serialize,
    Deserialize,
    strum::Display,
    strum::EnumString,
    strum::VariantArray,
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    Hash,
    ToSchema,
    Type,
)]
#[serde(rename_all = "snake_case")]
#[strum(serialize_all = "snake_case")]
#[sqlx(rename_all = "snake_case")]
pub enum Role {
    Administrator,
    #[serde(rename = "coordinator_gsb")]
    CoordinatorGSB,
    #[serde(rename = "coordinator_hsb")]
    CoordinatorHSB,
    #[serde(rename = "coordinator_csb")]
    CoordinatorCSB,
    #[serde(rename = "coordinator_nbsb")]
    CoordinatorNBSB,
    #[serde(rename = "typist_gsb")]
    TypistGSB,
    #[serde(rename = "typist_hsb")]
    TypistHSB,
    #[serde(rename = "typist_csb")]
    TypistCSB,
    #[serde(rename = "typist_nbsb")]
    TypistNBSB,
}

pub struct RoleNotAuthorizedError;

impl Role {
    pub(crate) fn is_administrator(self) -> bool {
        matches!(self, Self::Administrator)
    }

    pub(crate) fn is_coordinator(self) -> bool {
        matches!(
            self,
            Self::CoordinatorGSB
                | Self::CoordinatorHSB
                | Self::CoordinatorCSB
                | Self::CoordinatorNBSB
        )
    }

    pub(crate) fn is_typist(self) -> bool {
        matches!(
            self,
            Self::TypistGSB | Self::TypistHSB | Self::TypistCSB | Self::TypistNBSB
        )
    }

    pub fn manages(&self, other: &Role) -> bool {
        matches!(
            (self, other),
            (Self::Administrator, _)
                | (Self::CoordinatorCSB, Self::TypistCSB)
                | (Self::CoordinatorHSB, Self::TypistHSB)
                | (Self::CoordinatorGSB, Self::TypistGSB)
                | (Self::CoordinatorNBSB, Self::TypistNBSB)
        )
    }

    pub fn is_authorized(&self, category: CommitteeCategory) -> Result<(), RoleNotAuthorizedError> {
        (self.is_administrator()
            || match category {
                CommitteeCategory::GSB => matches!(self, Self::CoordinatorGSB | Self::TypistGSB),
                CommitteeCategory::HSB => matches!(self, Self::CoordinatorHSB | Self::TypistHSB),
                CommitteeCategory::CSB => matches!(self, Self::CoordinatorCSB | Self::TypistCSB),
                CommitteeCategory::NBSB => matches!(self, Self::CoordinatorNBSB | Self::TypistNBSB),
            })
        .then_some(())
        .ok_or(RoleNotAuthorizedError)
    }
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use strum::VariantArray;
    use test_log::test;

    use super::*;

    const EXPECTED_NAMES: [&str; 9] = [
        "administrator",
        "coordinator_gsb",
        "coordinator_hsb",
        "coordinator_csb",
        "coordinator_nbsb",
        "typist_gsb",
        "typist_hsb",
        "typist_csb",
        "typist_nbsb",
    ];

    #[test]
    fn from_to_string_snake_case() {
        for str in EXPECTED_NAMES {
            let role = Role::from_str(str).unwrap_or_else(|_| panic!("Could not parse {}", str));
            assert_eq!(role.to_string(), str);
        }
    }

    #[test]
    fn serde_snake_case() {
        for str in EXPECTED_NAMES {
            let quoted = format!("\"{str}\"");
            let role: Role = serde_json::from_str(&quoted).unwrap();
            assert_eq!(serde_json::to_string(&role).unwrap(), quoted);
        }
    }

    #[test]
    fn is_exactly_one() {
        for role in Role::VARIANTS {
            match (
                role.is_administrator(),
                role.is_coordinator(),
                role.is_typist(),
            ) {
                (true, false, false) | (false, true, false) | (false, false, true) => {}
                _ => panic!("Expected exactly one is_* == true for {}", role),
            }
        }
    }

    #[test]
    fn administrator_manages_all_roles() {
        for role in Role::VARIANTS {
            assert!(Role::Administrator.manages(role));
        }
    }

    #[test]
    fn all_coordinators_manage_exactly_one_typist_role() {
        let coordinators = Role::VARIANTS.iter().filter(|role| role.is_coordinator());
        for coordinator in coordinators {
            let manages: Vec<_> = Role::VARIANTS
                .iter()
                .filter(|role| coordinator.manages(role))
                .collect();

            assert_eq!(manages.len(), 1);
            assert!(manages[0].is_typist());
        }
    }

    #[test]
    fn admin_is_authorized_for_all_categories() {
        let categories = CommitteeCategory::VARIANTS
            .iter()
            .filter(|category| Role::Administrator.is_authorized(**category).is_ok())
            .collect::<Vec<_>>();
        assert_eq!(categories.len(), CommitteeCategory::VARIANTS.len());
    }

    #[test]
    fn non_admin_is_authorized_for_one_category() {
        let roles = Role::VARIANTS
            .iter()
            .filter(|role| !role.is_administrator());
        for role in roles {
            let categories = CommitteeCategory::VARIANTS
                .iter()
                .filter(|category| role.is_authorized(**category).is_ok())
                .collect::<Vec<_>>();

            assert_eq!(
                categories.len(),
                1,
                "Role {role:?} should be authorized for one category"
            );
        }
    }
}
