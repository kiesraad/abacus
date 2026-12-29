use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::{
    bsb_differences_counts::BSBDifferencesCounts, count::Count,
    political_group_candidate_votes::PoliticalGroupCandidateVotes, votes_counts::VotesCounts,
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
