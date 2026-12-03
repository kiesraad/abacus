use std::collections::HashMap;

use chrono::{DateTime, Local};

use crate::domain::{
    committee_session::CommitteeSession,
    data_entry::{DataEntrySource, DataEntrySourceNumber},
    election::ElectionWithPoliticalGroups,
    investigation::PollingStationInvestigation,
    polling_station::PollingStation,
    results::Results,
    tabulation::ElectionTotals,
};

#[derive(Debug)]
pub struct ResultsInputData {
    pub committee_session: CommitteeSession,
    pub election: ElectionWithPoliticalGroups,
    pub polling_stations: Vec<PollingStation>,
    pub investigations: Vec<PollingStationInvestigation>,
    pub results: Vec<(DataEntrySource, Results)>,
    pub previous_results: HashMap<DataEntrySourceNumber, (DataEntrySource, Results)>,
    pub totals: ElectionTotals,
    pub previous_totals: Option<ElectionTotals>,
    pub previous_committee_session: Option<CommitteeSession>,
    pub created_at: DateTime<Local>,
}
