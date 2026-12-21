use axum::{
    Json,
    extract::FromRequest,
    response::{IntoResponse, Response},
};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use sqlx::Type;
use utoipa::ToSchema;

use crate::{
    APIError,
    domain::{
        committee_session::CommitteeSessionId,
        data_entry::DataEntryId,
        election::{CommitteeCategory, ElectionId, ElectionWithPoliticalGroups, NewElection},
        identifier::id,
        investigation::{InvestigationStatus, PollingStationInvestigation},
    },
};

pub type PollingStationNumber = u32;
id!(PollingStationId);

/// Polling station base entity, linked to an election but
/// independent of the committee session or data entry.
#[derive(Serialize, Deserialize, ToSchema, Debug, Clone)]
#[schema(as = BasePollingStation)]
#[serde(deny_unknown_fields)]
pub struct PollingStation {
    pub id: PollingStationId,
    pub name: String,
    pub number: PollingStationNumber,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub number_of_voters: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub polling_station_type: Option<PollingStationType>,
    pub address: String,
    pub postal_code: String,
    pub locality: String,
}

/// Polling station linked to an election, committee session and (previous) data entry.
#[derive(Serialize, Deserialize, ToSchema, Debug, Clone)]
#[schema(as = PollingStation)]
#[serde(deny_unknown_fields)]
pub struct PollingStationResponse {
    pub id: PollingStationId,
    pub election_id: ElectionId,
    pub committee_session_id: CommitteeSessionId,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub prev_data_entry_id: Option<DataEntryId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub data_entry_id: Option<DataEntryId>,
    pub name: String,
    #[schema(value_type = u32)]
    pub number: PollingStationNumber,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub number_of_voters: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub polling_station_type: Option<PollingStationType>,
    pub address: String,
    pub postal_code: String,
    pub locality: String,
}

impl IntoResponse for PollingStationResponse {
    fn into_response(self) -> Response {
        Json(self).into_response()
    }
}

pub struct PollingStationsElectionIdentifier {
    pub election_id: String,
    pub election_date: NaiveDate,
}

impl PollingStationsElectionIdentifier {
    pub fn matches_election(&self, election: &ElectionWithPoliticalGroups) -> bool {
        self.election_id == election.election_id && self.election_date == election.election_date
    }
    pub fn matches_new_election(&self, election: &NewElection) -> bool {
        self.election_id == election.election_id && self.election_date == election.election_date
    }
}

/// Polling station of a certain [crate::domain::election::Election]
#[derive(Clone, Serialize, Deserialize, ToSchema, Debug, FromRequest)]
#[from_request(via(axum::Json), rejection(APIError))]
#[serde(deny_unknown_fields)]
pub struct PollingStationRequest {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = u32, nullable = false)]
    pub number: Option<PollingStationNumber>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub number_of_voters: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub polling_station_type: Option<PollingStationType>,
    pub address: String,
    pub postal_code: String,
    pub locality: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum PollingStationRequestError {
    NumberRequired,
    NumberNotChangeable,
    TypeNotAllowed,
    NumberOfVotersNotAllowed,
    AddressNotAllowed,
}

impl PollingStationRequest {
    pub fn validate_create(
        &self,
        committee_category: CommitteeCategory,
    ) -> Result<(), PollingStationRequestError> {
        if self.number.is_none() {
            return Err(PollingStationRequestError::NumberRequired);
        }
        self.validate_for(committee_category)
    }

    pub fn validate_update(
        &self,
        committee_category: CommitteeCategory,
        existing: &PollingStationForSession,
    ) -> Result<(), PollingStationRequestError> {
        if self.number.is_some() && existing.prev_data_entry_id().is_some() {
            return Err(PollingStationRequestError::NumberNotChangeable);
        }
        self.validate_for(committee_category)
    }

    fn validate_for(
        &self,
        committee_category: CommitteeCategory,
    ) -> Result<(), PollingStationRequestError> {
        match committee_category {
            CommitteeCategory::NBSB => {
                if self.polling_station_type.is_some() {
                    return Err(PollingStationRequestError::TypeNotAllowed);
                }
                if self.number_of_voters.is_some() {
                    return Err(PollingStationRequestError::NumberOfVotersNotAllowed);
                }
                if !self.address.is_empty()
                    || !self.postal_code.is_empty()
                    || !self.locality.is_empty()
                {
                    return Err(PollingStationRequestError::AddressNotAllowed);
                }
                Ok(())
            }
            CommitteeCategory::GSB | CommitteeCategory::HSB | CommitteeCategory::CSB => Ok(()),
        }
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, ToSchema)]
pub struct PollingStationsRequest {
    pub file_name: String,
    pub polling_stations: String,
}

/// Polling station list response
#[derive(Serialize, Deserialize, ToSchema, Debug)]
#[serde(deny_unknown_fields)]
pub struct PollingStationListResponse {
    pub polling_stations: Vec<PollingStationResponse>,
}

impl IntoResponse for PollingStationListResponse {
    fn into_response(self) -> Response {
        Json(self).into_response()
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, ToSchema)]
pub struct PollingStationFileRequest {
    pub data: String,
}

/// Type of Polling station
#[derive(
    Serialize, Deserialize, strum::Display, ToSchema, Clone, Copy, Debug, PartialEq, Eq, Hash, Type,
)]
#[strum(serialize_all = "lowercase")]
pub enum PollingStationType {
    FixedLocation,
    Special,
    Mobile,
}

/// Polling station in a first committee session.
/// No investigations, no previous data entries.
#[derive(Serialize, Deserialize, ToSchema, Debug, Clone)]
pub struct PollingStationFirstSession {
    pub committee_session_id: CommitteeSessionId,
    #[serde(flatten)]
    pub polling_station: PollingStation,
    pub data_entry_id: DataEntryId,
}

/// Polling station in a next committee session.
/// May have previous data entries and investigation state.
#[derive(Serialize, Deserialize, ToSchema, Debug, Clone)]
pub struct PollingStationNextSession {
    pub committee_session_id: CommitteeSessionId,
    #[serde(flatten)]
    pub polling_station: PollingStation,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub prev_data_entry_id: Option<DataEntryId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub investigation_status: Option<InvestigationStatus>,
}

impl PollingStationNextSession {
    /// Returns true if this polling station was newly added in this session.
    pub fn is_new_polling_station(&self) -> bool {
        self.prev_data_entry_id.is_none()
    }
}

impl PollingStationFirstSession {
    pub fn into_response(self, election_id: ElectionId) -> PollingStationResponse {
        PollingStationResponse {
            id: self.polling_station.id,
            election_id,
            committee_session_id: self.committee_session_id,
            prev_data_entry_id: None,
            data_entry_id: Some(self.data_entry_id),
            name: self.polling_station.name,
            number: self.polling_station.number,
            number_of_voters: self.polling_station.number_of_voters,
            polling_station_type: self.polling_station.polling_station_type,
            address: self.polling_station.address,
            postal_code: self.polling_station.postal_code,
            locality: self.polling_station.locality,
        }
    }
}

impl PollingStationNextSession {
    pub fn into_response(self, election_id: ElectionId) -> PollingStationResponse {
        PollingStationResponse {
            id: self.polling_station.id,
            election_id,
            committee_session_id: self.committee_session_id,
            prev_data_entry_id: self.prev_data_entry_id,
            data_entry_id: self
                .investigation_status
                .as_ref()
                .and_then(|s| s.data_entry_id()),
            name: self.polling_station.name,
            number: self.polling_station.number,
            number_of_voters: self.polling_station.number_of_voters,
            polling_station_type: self.polling_station.polling_station_type,
            address: self.polling_station.address,
            postal_code: self.polling_station.postal_code,
            locality: self.polling_station.locality,
        }
    }
}

/// A single polling station for either a first or next committee session
#[derive(Serialize, Deserialize, ToSchema, Debug, Clone)]
#[serde(tag = "session_type")]
pub enum PollingStationForSession {
    First(PollingStationFirstSession),
    Next(PollingStationNextSession),
}

impl PollingStationForSession {
    pub fn polling_station(&self) -> &PollingStation {
        match self {
            Self::First(ps) => &ps.polling_station,
            Self::Next(ps) => &ps.polling_station,
        }
    }

    pub fn id(&self) -> PollingStationId {
        self.polling_station().id
    }

    pub fn number(&self) -> PollingStationNumber {
        self.polling_station().number
    }

    pub fn committee_session_id(&self) -> CommitteeSessionId {
        match self {
            Self::First(ps) => ps.committee_session_id,
            Self::Next(ps) => ps.committee_session_id,
        }
    }

    pub fn data_entry_id(&self) -> Option<DataEntryId> {
        match self {
            Self::First(ps) => Some(ps.data_entry_id),
            Self::Next(ps) => ps
                .investigation_status
                .as_ref()
                .and_then(|s| s.data_entry_id()),
        }
    }

    pub fn prev_data_entry_id(&self) -> Option<DataEntryId> {
        match self {
            Self::First(_) => None,
            Self::Next(ps) => ps.prev_data_entry_id,
        }
    }

    pub fn into_response(self, election_id: ElectionId) -> PollingStationResponse {
        match self {
            Self::First(ps) => ps.into_response(election_id),
            Self::Next(ps) => ps.into_response(election_id),
        }
    }

    pub fn into_polling_station(self) -> PollingStation {
        match self {
            Self::First(ps) => ps.polling_station,
            Self::Next(ps) => ps.polling_station,
        }
    }
}

/// Polling stations for either a first or next committee session
pub enum PollingStationsForSession {
    First(Vec<PollingStationFirstSession>),
    Next(Vec<PollingStationNextSession>),
}

impl PollingStationsForSession {
    /// Returns investigations derived from investigation_status.
    /// Empty for first sessions (no investigations can exist).
    pub fn investigations(&self) -> Vec<PollingStationInvestigation> {
        match self {
            Self::First(_) => vec![],
            Self::Next(pss) => pss
                .iter()
                .filter_map(|ps| {
                    ps.investigation_status.as_ref().map(|status| {
                        PollingStationInvestigation::from((ps.polling_station.id, status))
                    })
                })
                .collect(),
        }
    }

    /// Returns true if any investigation concluded with new (corrected) results.
    /// Always false for first sessions.
    pub fn has_corrections(&self) -> bool {
        match self {
            Self::First(_) => false,
            Self::Next(pss) => pss.iter().any(|ps| {
                matches!(
                    ps.investigation_status,
                    Some(InvestigationStatus::ConcludedWithNewResults(_))
                )
            }),
        }
    }

    /// Convert into polling station API responses.
    pub fn into_responses(self, election_id: ElectionId) -> Vec<PollingStationResponse> {
        match self {
            Self::First(pss) => pss
                .into_iter()
                .map(|ps| ps.into_response(election_id))
                .collect(),
            Self::Next(pss) => pss
                .into_iter()
                .map(|ps| ps.into_response(election_id))
                .collect(),
        }
    }

    /// Extract the inner polling stations, discarding session metadata.
    pub fn into_polling_stations(self) -> Vec<PollingStation> {
        match self {
            Self::First(pss) => pss.into_iter().map(|ps| ps.polling_station).collect(),
            Self::Next(pss) => pss.into_iter().map(|ps| ps.polling_station).collect(),
        }
    }
}

#[cfg(test)]
pub(crate) mod test_helpers {
    use super::*;

    pub fn polling_station_request() -> PollingStationRequest {
        PollingStationRequest {
            name: "Test station".into(),
            number: Some(42),
            number_of_voters: None,
            polling_station_type: None,
            address: String::new(),
            postal_code: String::new(),
            locality: String::new(),
        }
    }

    /// Fixture for a vector of polling stations. The number of polling stations returned depends
    /// on the length of the `polling_station_voter_count` slice parameter.
    pub fn polling_stations_fixture(polling_station_voter_count: &[u32]) -> Vec<PollingStation> {
        let mut polling_stations = Vec::new();
        for (i, voter_count) in polling_station_voter_count.iter().enumerate() {
            let idx = i + 1;
            polling_stations.push(PollingStation {
                id: PollingStationId::from(u32::try_from(idx).unwrap()),
                name: format!("Testplek {idx}"),
                number: u32::try_from(idx).unwrap() + 30,
                number_of_voters: Some(*voter_count),
                polling_station_type: Some(PollingStationType::Special),
                address: "Teststraat 2a".to_string(),
                postal_code: "1234 QY".to_string(),
                locality: "Testdorp".to_string(),
            });
        }
        polling_stations
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::election::{
        ElectionCategory,
        tests::{election_fixture, new_election_fixture},
    };

    #[test]
    fn test_polling_station_number_validation() {
        let mut request = test_helpers::polling_station_request();
        request.number = None;
        let existing = |prev_data_entry_id| {
            PollingStationForSession::Next(PollingStationNextSession {
                committee_session_id: CommitteeSessionId::from(2),
                polling_station: test_helpers::polling_stations_fixture(&[100]).remove(0),
                prev_data_entry_id,
                investigation_status: None,
            })
        };
        let linked = existing(Some(DataEntryId::from(1)));

        assert_eq!(
            request.validate_create(CommitteeCategory::GSB),
            Err(PollingStationRequestError::NumberRequired)
        );
        assert_eq!(
            request.validate_update(CommitteeCategory::GSB, &linked),
            Ok(())
        );

        request.number = Some(42);
        assert_eq!(request.validate_create(CommitteeCategory::GSB), Ok(()));
        assert_eq!(
            request.validate_update(CommitteeCategory::GSB, &existing(None)),
            Ok(())
        );
        assert_eq!(
            request.validate_update(CommitteeCategory::GSB, &linked),
            Err(PollingStationRequestError::NumberNotChangeable)
        );
    }

    #[test]
    fn test_postal_polling_station_fields() {
        let mut request = test_helpers::polling_station_request();
        assert_eq!(request.validate_for(CommitteeCategory::NBSB), Ok(()));

        request.polling_station_type = Some(PollingStationType::FixedLocation);
        assert_eq!(
            request.validate_for(CommitteeCategory::NBSB),
            Err(PollingStationRequestError::TypeNotAllowed)
        );
        assert_eq!(request.validate_for(CommitteeCategory::GSB), Ok(()));

        request.polling_station_type = None;
        request.number_of_voters = Some(0);
        assert_eq!(
            request.validate_for(CommitteeCategory::NBSB),
            Err(PollingStationRequestError::NumberOfVotersNotAllowed)
        );
        assert_eq!(request.validate_for(CommitteeCategory::GSB), Ok(()));
    }

    #[test]
    fn test_postal_polling_station_rejects_each_address_field() {
        for (address, postal_code, locality) in [
            ("Teststraat 1", "", ""),
            ("", "1234 AB", ""),
            ("", "", "Willemstad"),
        ] {
            let request = PollingStationRequest {
                address: address.into(),
                postal_code: postal_code.into(),
                locality: locality.into(),
                ..test_helpers::polling_station_request()
            };
            assert_eq!(
                request.validate_for(CommitteeCategory::NBSB),
                Err(PollingStationRequestError::AddressNotAllowed)
            );
            assert_eq!(request.validate_for(CommitteeCategory::GSB), Ok(()));
        }
    }

    fn date(s: &str) -> NaiveDate {
        NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
    }

    #[test]
    fn test_polling_stations_election_identifier_matches_election() {
        let ps_identifier = PollingStationsElectionIdentifier {
            election_id: "GR_2024".to_string(),
            election_date: date("2024-03-27"),
        };

        let mut election =
            election_fixture(ElectionCategory::Municipal, CommitteeCategory::GSB, &[2, 3]);

        for (election_id, election_date, expect_match) in [
            ("GR_2024", date("2024-03-27"), true),
            ("GR_2028", date("2024-03-27"), false),
            ("GR_2024", date("2028-03-27"), false),
        ] {
            election.election_id = election_id.to_string();
            election.election_date = election_date;

            assert_eq!(
                ps_identifier.matches_election(&election),
                expect_match,
                "failed for {election_id}, {election_date}",
            );
        }
    }

    #[test]
    fn test_polling_stations_election_identifier_matches_new_election() {
        let ps_identifier = PollingStationsElectionIdentifier {
            election_id: "GR_2024".to_string(),
            election_date: date("2024-03-27"),
        };

        for (election_id, election_date, expect_match) in [
            ("GR_2024", "2024-03-27", true),
            ("GR_2028", "2024-03-27", false),
            ("GR_2024", "2028-03-27", false),
        ] {
            let new_election = new_election_fixture()
                .with_election_id(election_id)
                .with_election_date(election_date);

            assert_eq!(
                ps_identifier.matches_new_election(&new_election),
                expect_match,
                "failed for {election_id}, {election_date}",
            );
        }
    }
}
