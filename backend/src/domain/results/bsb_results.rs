use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::domain::results::{
    count::Count, gsb_differences_counts::GSBBSBDifferencesCounts,
    political_group_candidate_votes::PoliticalGroupCandidateVotes, votes_counts::VotesCounts,
};

/// BSBResults, following the fields in Model N 29-2.
///
/// See Model N 29-2 Proces-verbaal van de stemopneming bij een briefstembureau" from
/// [Rijksoverheid](https://www.rijksoverheid.nl/documenten/2023/09/14/model-n-29-2-proces-verbaal-van-de-stemopneming-bij-een-briefstembureau).
#[derive(Serialize, Deserialize, ToSchema, Clone, Debug, Default, PartialEq, Eq, Hash)]
#[serde(deny_unknown_fields)]
pub struct BSBResults {
    /// Number of voters ("Kiesgerechtigden")
    #[schema(value_type = u32)]
    pub number_of_voters: Count,
    /// Total number of admitted voters ("Totaal aantal toegelaten kiezers")
    #[schema(value_type = u32)]
    pub total_admitted_voters_count: Count,
    /// Votes counts ("Aantal getelde stembiljetten")
    pub votes_counts: VotesCounts,
    /// Differences counts ("Verschil tussen het aantal toegelaten kiezers en het aantal getelde stembiljetten")
    pub differences_counts: GSBBSBDifferencesCounts,
    /// Vote counts per list and candidate ("Aantal stemmen per lijst en kandidaat")
    pub political_group_votes: Vec<PoliticalGroupCandidateVotes>,
}
