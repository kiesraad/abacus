import { pollingStationMockData } from "@/testing/api-mocks/PollingStationMockData";
import type {
  ClaimDataEntryResponse,
  CommonPollingStationResults,
  DataEntryGetDifferencesResponse,
  DataEntryGetResponse,
  DataEntrySource,
  Results,
  SaveDataEntryResponse,
  ValidationResults,
} from "@/types/generated/openapi";
import type { DataEntryModel } from "@/types/types";
import { electionMockData, politicalGroupMockData } from "./ElectionMockData";
import { validationResultMockData } from "./ValidationResultMockData";

export const emptyValidationResults: ValidationResults = {
  errors: [],
  warnings: [],
};

const source = (id: number): DataEntrySource => {
  const { number, name, address, postal_code, locality } = pollingStationMockData.find((p) => p.id === id)!;
  return {
    type: "PollingStation",
    id,
    number,
    name,
    session_type: "First",
    committee_session_id: 1,
    data_entry_id: 1,
    address,
    postal_code,
    locality,
  };
};

export const subCommitteeSource: DataEntrySource = {
  type: "SubCommittee",
  category: "GSB",
  id: 1,
  number: 35,
  name: "Juinen",
  committee_session_id: 1,
  data_entry_id: 1,
  authority_id: "0035",
  authority_name: "Juinen",
};

export function emptyResults(model: DataEntryModel = "CSOFirstSession"): Results {
  const commonPollingStationResults: CommonPollingStationResults = {
    voters_counts: {
      poll_card_count: 0,
      proxy_certificate_count: 0,
      total_admitted_voters_count: 0,
    },
    votes_counts: {
      political_group_total_votes: electionMockData.political_groups.map((pg) => ({
        number: pg.number,
        total: 0,
      })),
      total_votes_candidates_count: 0,
      blank_votes_count: 0,
      invalid_votes_count: 0,
      total_votes_cast_count: 0,
    },
    differences_counts: {
      more_ballots_count: 0,
      fewer_ballots_count: 0,
      compare_votes_cast_admitted_voters: {
        admitted_voters_equal_votes_cast: false,
        votes_cast_greater_than_admitted_voters: false,
        votes_cast_smaller_than_admitted_voters: false,
      },
      difference_completely_accounted_for: { yes: false, no: false },
    },
    political_group_votes: electionMockData.political_groups.map((group) => ({
      number: group.number,
      total: 0,
      candidate_votes: group.candidates.map((candidate) => ({
        number: candidate.number,
        votes: 0,
      })),
    })),
  };

  switch (model) {
    case "CSOFirstSession":
      return {
        model,
        extra_investigation: {
          extra_investigation_done: { yes: false, no: false },
          ballots_recounted_extra_investigation: { yes: false, no: false },
        },
        counting_differences_polling_station: {
          difference_ballots_voters_completely_accounted_for: { yes: false, no: false },
          difference_ballots_per_list: { yes: false, no: false },
        },
        ...commonPollingStationResults,
      };
    case "CSONextSession":
      return {
        model,
        ...commonPollingStationResults,
      };
    case "BSB":
      return {
        model,
        total_admitted_voters_count: commonPollingStationResults.voters_counts.total_admitted_voters_count,
        ...commonPollingStationResults,
      };
    default:
      throw new Error(`Unknown model ${model}`);
  }
}

export const claimDataEntryResponse: ClaimDataEntryResponse = {
  data: emptyResults(),
  validation_results: emptyValidationResults,
  client_state: null,
  source: source(1),
  status: "first_entry_in_progress",
  is_correction: false,
};

export const saveDataEntryResponse: SaveDataEntryResponse = {
  validation_results: emptyValidationResults,
};

export const dataEntryStatusDifferences: DataEntryGetDifferencesResponse = {
  first_entry_origin: { type: "Typist", user_id: 3 },
  second_entry_user_id: 4,
  first_entry: {
    model: "CSOFirstSession",
    extra_investigation: {
      extra_investigation_done: { yes: false, no: true },
      ballots_recounted_extra_investigation: { yes: false, no: false },
    },
    counting_differences_polling_station: {
      difference_ballots_voters_completely_accounted_for: { yes: false, no: false },
      difference_ballots_per_list: { yes: false, no: false },
    },
    voters_counts: {
      poll_card_count: 2,
      proxy_certificate_count: 0,
      total_admitted_voters_count: 2,
    },
    votes_counts: {
      political_group_total_votes: [
        { number: 1, total: 0 },
        { number: 2, total: 2 },
      ],
      total_votes_candidates_count: 2,
      blank_votes_count: 0,
      invalid_votes_count: 0,
      total_votes_cast_count: 2,
    },
    differences_counts: {
      more_ballots_count: 0,
      fewer_ballots_count: 0,
      compare_votes_cast_admitted_voters: {
        admitted_voters_equal_votes_cast: false,
        votes_cast_greater_than_admitted_voters: false,
        votes_cast_smaller_than_admitted_voters: false,
      },
      difference_completely_accounted_for: { yes: false, no: false },
    },
    political_group_votes: [
      {
        number: 1,
        total: 0,
        candidate_votes: politicalGroupMockData.candidates.map((c) => ({
          number: c.number,
          votes: 0,
        })),
      },
      {
        number: 2,
        total: 2,
        candidate_votes: [
          {
            number: 1,
            votes: 2,
          },
          {
            number: 2,
            votes: 0,
          },
        ],
      },
    ],
  },
  second_entry: {
    model: "CSOFirstSession",
    extra_investigation: {
      extra_investigation_done: { yes: false, no: true },
      ballots_recounted_extra_investigation: { yes: false, no: false },
    },
    counting_differences_polling_station: {
      difference_ballots_voters_completely_accounted_for: { yes: false, no: false },
      difference_ballots_per_list: { yes: false, no: false },
    },
    voters_counts: {
      poll_card_count: 2,
      proxy_certificate_count: 0,
      total_admitted_voters_count: 2,
    },
    votes_counts: {
      political_group_total_votes: [
        { number: 1, total: 0 },
        { number: 2, total: 2 },
      ],
      total_votes_candidates_count: 2,
      blank_votes_count: 0,
      invalid_votes_count: 0,
      total_votes_cast_count: 2,
    },
    differences_counts: {
      more_ballots_count: 0,
      fewer_ballots_count: 0,
      compare_votes_cast_admitted_voters: {
        admitted_voters_equal_votes_cast: false,
        votes_cast_greater_than_admitted_voters: false,
        votes_cast_smaller_than_admitted_voters: false,
      },
      difference_completely_accounted_for: { yes: false, no: false },
    },
    political_group_votes: [
      {
        number: 1,
        total: 0,
        candidate_votes: politicalGroupMockData.candidates.map((c) => ({
          number: c.number,
          votes: 0,
        })),
      },
      {
        number: 2,
        total: 2,
        candidate_votes: [
          {
            number: 1,
            votes: 0,
          },
          {
            number: 2,
            votes: 2,
          },
        ],
      },
    ],
  },
  first_entry_has_errors: false,
  second_entry_has_errors: false,
  source: source(3),
};

export const dataEntryHasErrorsGetMockResponse: DataEntryGetResponse = {
  user_id: 3,
  data: emptyResults(),
  status: "first_entry_has_errors",
  validation_results: {
    errors: [validationResultMockData.F201],
    warnings: [validationResultMockData.W001, validationResultMockData.W201, validationResultMockData.W202],
  },
  source: source(5),
};

export const dataEntryHasWarningsGetMockResponse: DataEntryGetResponse = {
  user_id: 3,
  data: emptyResults(),
  status: "first_entry_finalised",
  validation_results: {
    errors: [],
    warnings: [validationResultMockData.W001, validationResultMockData.W201, validationResultMockData.W202],
  },
  source: source(1),
};

export const dataEntryValidGetMockResponse: DataEntryGetResponse = {
  user_id: 3,
  data: emptyResults(),
  status: "first_entry_finalised",
  validation_results: {
    errors: [],
    warnings: [],
  },
  source: source(5),
};
