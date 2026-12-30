import { describe, expect, test, vi } from "vitest";

import { ApiClient } from "@/api/ApiClient";
import { ApiResponseStatus } from "@/api/ApiResult";
import { electionMockData } from "@/testing/api-mocks/ElectionMockData";
import { pollingStationMockData } from "@/testing/api-mocks/PollingStationMockData";
import {
  DataEntryDiscardHandler,
  DataEntryFinaliseHandler,
  DataEntrySaveHandler,
} from "@/testing/api-mocks/RequestHandlers";
import { validationResultMockData } from "@/testing/api-mocks/ValidationResultMockData";
import { overrideOnce, server } from "@/testing/server";
import type { DATA_ENTRY_FINALISE_REQUEST_PATH, DataEntrySource, Results } from "@/types/generated/openapi";
import { getDataEntryStructure } from "@/utils/dataEntryStructure";
import { ValidationResultSet } from "@/utils/ValidationResults";
import { getCSOInitialValues, getDefaultDataEntryState, getDSOInitialValues } from "../testing/mock-data";
import type { DataEntryAction, DataEntryState } from "../types/types";
import { onDiscardDataEntry, onFinaliseDataEntry, onSubmitForm } from "./actions";
import { getInitialFormState } from "./dataEntryUtils";
import dataEntryReducer, { getInitialState as _getInitialState } from "./reducer";

function getInitialState(): DataEntryState {
  return _getInitialState(electionMockData, 1, 1);
}

const source: DataEntrySource = {
  type: "PollingStation",
  id: pollingStationMockData[0]!.id,
  number: pollingStationMockData[0]!.number,
  name: pollingStationMockData[0]!.name,
  committee_session_id: 1,
  session_type: "First",
  data_entry_id: 1,
  locality: pollingStationMockData[0]!.locality,
  postal_code: pollingStationMockData[0]!.postal_code,
  address: pollingStationMockData[0]!.address,
};

test("should handle CSOFirstSession DATA_ENTRY_CLAIMED with no client_state", () => {
  const action: DataEntryAction = {
    type: "DATA_ENTRY_CLAIMED",
    dataEntry: {
      client_state: null,
      data: {
        model: "CSOFirstSession",
        ...getCSOInitialValues(),
      },
      source,
      status: "first_entry_in_progress",
      is_correction: false,
      validation_results: {
        errors: [],
        warnings: [],
      },
    },
  };
  const state = dataEntryReducer(getInitialState(), action);
  expect(state.formState).toBeDefined();
  expect(state.dataEntryStructure?.map(({ id }) => id)).toEqual([
    "extra_investigation",
    "counting_differences_polling_station",
    "voters_votes_counts",
    "differences_counts",
    "political_group_votes_1",
    "political_group_votes_2",
  ]);
  expect(state.targetFormSectionId).toEqual("extra_investigation");
  expect(state.results).toEqual(action.dataEntry.data);
  expect(state.error).toBeNull();
});

test("should handle CSONextSession DATA_ENTRY_CLAIMED with no client_state", () => {
  const action: DataEntryAction = {
    type: "DATA_ENTRY_CLAIMED",
    dataEntry: {
      client_state: null,
      data: {
        model: "CSONextSession",
        ...getCSOInitialValues(),
      },
      source,
      status: "first_entry_in_progress",
      is_correction: false,
      validation_results: {
        errors: [],
        warnings: [],
      },
    },
  };
  const state = dataEntryReducer(getInitialState(), action);
  expect(state.formState).toBeDefined();
  expect(state.dataEntryStructure?.map(({ id }) => id)).toEqual([
    "voters_votes_counts",
    "differences_counts",
    "political_group_votes_1",
    "political_group_votes_2",
  ]);
  expect(state.targetFormSectionId).toEqual("voters_votes_counts");
  expect(state.results).toEqual(action.dataEntry.data);
  expect(state.error).toBeNull();
});

test("should handle DATA_ENTRY_CLAIMED with a disabled section", () => {
  const data: Results = {
    model: "DSOFirstSession",
    ...getDSOInitialValues(),
  };
  data.about_report.corrigendum_present = "OneDocument";
  data.about_report.checks_and_corrections_present = "PageMissing";

  const action: DataEntryAction = {
    type: "DATA_ENTRY_CLAIMED",
    dataEntry: {
      client_state: {
        furthest: "voters_votes_counts",
        current: "about_report",
        acceptedErrorsAndWarnings: [],
        continue: true,
      },
      data,
      source,
      status: "first_entry_in_progress",
      is_correction: false,
      validation_results: {
        errors: [],
        warnings: [],
      },
    },
  };
  const state = dataEntryReducer(getInitialState(), action);
  expect(state.formState?.sections.checks_and_corrections?.isDisabled).toBe(true);
  // getNextSectionID is called due to continue=true
  // continuing from about_report skips checks_and_corrections and goes to voters_votes_counts
  expect(state.targetFormSectionId).toEqual("voters_votes_counts");
});

test("should handle DATA_ENTRY_CLAIMED for a correction", () => {
  const action: DataEntryAction = {
    type: "DATA_ENTRY_CLAIMED",
    dataEntry: {
      client_state: null,
      data: {
        model: "CSOFirstSession",
        ...getCSOInitialValues(),
      },
      source,
      status: "first_entry_in_progress",
      is_correction: true,
      validation_results: {
        errors: [validationResultMockData.F204],
        warnings: [],
      },
    },
  };

  const state = dataEntryReducer(getInitialState(), action);

  // every section is reachable and typist starts at the first section
  expect(state.formState?.furthest).toBe("save");
  for (const section of state.dataEntryStructure!) {
    expect(state.formState?.sections[section.id]?.isSaved).toBe(true);
  }
  expect(state.targetFormSectionId).toBe("extra_investigation");

  // errors and warnings are not accepted anymore
  expect(state.formState?.sections.differences_counts?.acceptErrorsAndWarnings).toBe(false);
});

test("should handle DATA_ENTRY_CLAIM_FAILED", () => {
  const action: DataEntryAction = {
    type: "DATA_ENTRY_CLAIM_FAILED",
    error: {
      message: "error",
      code: 1,
      status: ApiResponseStatus.ServerError,
      reference: "InternalServerError",
      name: "test",
    },
  };

  const state = dataEntryReducer(getInitialState(), action);
  expect(state.error).toBeDefined();
  expect(state.error).toEqual(action.error);
});

test("should handle SET_STATUS", () => {
  const action: DataEntryAction = {
    type: "SET_STATUS",
    status: "saving",
    sectionId: "voters_votes_counts",
  };

  const state = dataEntryReducer(getInitialState(), action);
  expect(state.status).toBeDefined();
  expect(state.status).toEqual(action.status);
});

test("should handle SET_CACHE", () => {
  const action: DataEntryAction = {
    type: "SET_CACHE",
    cache: {
      key: "voters_votes_counts",
      data: {
        "voters_counts.poll_card_count": "100",
      },
    },
  };

  const state = dataEntryReducer(getInitialState(), action);
  expect(state.cache).toBeDefined();
  expect(state.cache).toEqual(action.cache);
});

test("should handle UPDATE_FORM_SECTION", () => {
  const oldState = getDefaultDataEntryState();

  const action: DataEntryAction = {
    type: "UPDATE_FORM_SECTION",
    sectionId: "voters_votes_counts",
    partialFormSection: {
      hasChanges: true,
    },
  };

  const state = dataEntryReducer(oldState, action);
  expect(state.formState!.sections.voters_votes_counts!.hasChanges).toBeDefined();
  expect(state.formState!.sections.voters_votes_counts!.hasChanges).toEqual(true);
});

test("should reject UPDATE_FORM_SECTION when state is not loaded", () => {
  const initialState = getInitialState();

  const action: DataEntryAction = {
    type: "UPDATE_FORM_SECTION",
    sectionId: "voters_votes_counts",
    partialFormSection: {
      hasChanges: true,
    },
  };

  expect(() => dataEntryReducer(initialState, action)).toThrow();
});

test("should handle FORM_SAVE_FAILED", () => {
  const action: DataEntryAction = {
    type: "FORM_SAVE_FAILED",
    error: {
      message: "error",
      code: 1,
      status: ApiResponseStatus.ServerError,
      reference: "InternalServerError",
      name: "test",
    },
  };

  const state = dataEntryReducer(getInitialState(), action);
  expect(state.error).toBeDefined();
  expect(state.error).toEqual(action.error);
});

test("should handle FORM_SAVED", () => {
  const action: DataEntryAction = {
    type: "FORM_SAVED",
    data: getCSOInitialValues(),
    validationResults: {
      errors: [],
      warnings: [],
    },
    sectionId: "voters_votes_counts",
    aborting: false,
    continueToNextSection: true,
  };

  const state = dataEntryReducer(getDefaultDataEntryState(), action);
  expect(state.error).toBeNull();
  expect(state.results).toEqual(action.data);
  expect(state.targetFormSectionId).toBeDefined();
  expect(state.targetFormSectionId).toEqual("differences_counts");
});

describe("FORM_SAVED with a disabled section", () => {
  const getClaimedDSOState = (): DataEntryState => {
    return dataEntryReducer(getInitialState(), {
      type: "DATA_ENTRY_CLAIMED",
      dataEntry: {
        client_state: null,
        data: {
          model: "DSOFirstSession",
          ...getDSOInitialValues(),
        },
        source,
        status: "first_entry_in_progress",
        is_correction: false,
        validation_results: {
          errors: [],
          warnings: [],
        },
      },
    });
  };

  const getFormSavedAction = (checksAndCorrectionsPresent: "PagePresent" | "PageMissing"): DataEntryAction => {
    const data: Results = {
      model: "DSOFirstSession",
      ...getDSOInitialValues(),
    };
    data.about_report.corrigendum_present = "OneDocument";
    data.about_report.checks_and_corrections_present = checksAndCorrectionsPresent;

    return {
      type: "FORM_SAVED",
      data,
      validationResults: {
        errors: [],
        warnings: [],
      },
      sectionId: "about_report",
      aborting: false,
      continueToNextSection: true,
    };
  };

  test("should skip checks_and_corrections when the page is missing", () => {
    const state = dataEntryReducer(getClaimedDSOState(), getFormSavedAction("PageMissing"));

    expect(state.formState?.sections.checks_and_corrections?.isDisabled).toBe(true);
    expect(state.formState?.furthest).toEqual("voters_votes_counts");
    expect(state.targetFormSectionId).toEqual("voters_votes_counts");
  });

  test("should continue to checks_and_corrections when the page is present", () => {
    const state = dataEntryReducer(getClaimedDSOState(), getFormSavedAction("PagePresent"));

    expect(state.formState?.sections.checks_and_corrections?.isDisabled).toBe(false);
    expect(state.formState?.furthest).toEqual("checks_and_corrections");
    expect(state.targetFormSectionId).toEqual("checks_and_corrections");
  });

  test("should re-enable checks_and_corrections when the answer changes back", () => {
    const state = dataEntryReducer(getClaimedDSOState(), getFormSavedAction("PageMissing"));
    expect(state.formState?.sections.checks_and_corrections?.isDisabled).toBe(true);

    const newState = dataEntryReducer(state, getFormSavedAction("PagePresent"));
    expect(newState.formState?.sections.checks_and_corrections?.isDisabled).toBe(false);
  });

  test("should clear the cache if the corresponding section is now disabled", () => {
    const state = dataEntryReducer(getClaimedDSOState(), getFormSavedAction("PagePresent"));
    state.cache = { key: "checks_and_corrections", data: {} };

    const newState = dataEntryReducer(state, getFormSavedAction("PageMissing"));
    expect(newState.cache).toBeNull();
  });

  test("should not clear the cache if the corresponding section is not disabled", () => {
    const state = dataEntryReducer(getClaimedDSOState(), getFormSavedAction("PagePresent"));
    state.cache = { key: "checks_and_corrections", data: {} };

    const newState = dataEntryReducer(state, getFormSavedAction("PagePresent"));
    expect(newState.cache).not.toBeNull();
  });
});

test("should handle RESET_TARGET_FORM_SECTION", () => {
  const oldState = getInitialState();
  oldState.targetFormSectionId = "voters_votes_counts";

  const action: DataEntryAction = {
    type: "RESET_TARGET_FORM_SECTION",
  };

  const state = dataEntryReducer(oldState, action);
  expect(state.targetFormSectionId).toBeNull();
});

describe("onSubmitForm", () => {
  test("No current section", async () => {
    const dispatch = vi.fn();
    const client = {} as ApiClient;

    const submit = onSubmitForm(client, "", dispatch, getDefaultDataEntryState());

    const result = await submit("section_does_not_exist", {}, { showAcceptErrorsAndWarnings: true });
    expect(result).toBe(false);
    expect(dispatch).toHaveBeenCalledTimes(0);
  });

  test("Unaccepted warnings", async () => {
    const dispatch = vi.fn();
    const client = {} as ApiClient;
    const defaultState = getDefaultDataEntryState();
    const state: DataEntryState = {
      ...defaultState,
      results: {
        model: "CSOFirstSession",
        ...getCSOInitialValues(),
      },
      formState: {
        furthest: "voters_votes_counts",
        sections: {
          ...defaultState.formState.sections,
          voters_votes_counts: {
            ...defaultState.formState.sections.voters_votes_counts!,
            acceptErrorsAndWarnings: false,
            warnings: new ValidationResultSet([validationResultMockData.W201]),
          },
        },
      },
    };

    const submit = onSubmitForm(client, "", dispatch, state);

    const result = await submit("voters_votes_counts", {}, { showAcceptErrorsAndWarnings: true });
    expect(result).toBe(false);
    expect(dispatch).toHaveBeenCalledWith({
      type: "UPDATE_FORM_SECTION",
      sectionId: "voters_votes_counts",
      partialFormSection: { acceptErrorsAndWarningsError: true },
    } satisfies DataEntryAction);
  });

  test("Aborting on an earlier section sends the cached values of the furthest section", async () => {
    const dispatch = vi.fn();

    const defaultState = getDefaultDataEntryState();
    const state: DataEntryState = {
      ...defaultState,
      results: {
        model: "CSOFirstSession",
        ...getCSOInitialValues(),
      },
      cache: {
        key: "voters_votes_counts",
        data: {
          "voters_counts.poll_card_count": "1",
          "voters_counts.proxy_certificate_count": "2",
          "voters_counts.total_admitted_voters_count": "4",
          "votes_counts.political_group_total_votes.0.total": "5",
          "votes_counts.political_group_total_votes.1.total": "0",
          "votes_counts.total_votes_candidates_count": "5",
          "votes_counts.blank_votes_count": "6",
          "votes_counts.invalid_votes_count": "7",
          "votes_counts.total_votes_cast_count": "8",
        },
      },
    };

    const client = new ApiClient();

    const requestPath = "/api/data_entries/1/1";
    const submit = onSubmitForm(client, requestPath, dispatch, state);

    overrideOnce("post", requestPath, 200, {
      validation_results: {
        errors: [],
        warnings: [],
      },
    });

    const result = await submit("counting_differences_polling_station", {}, { aborting: true });

    expect(dispatch).toHaveBeenCalledTimes(3);

    expect(dispatch.mock.calls[0]).toStrictEqual([
      {
        type: "SET_STATUS",
        status: "saving",
        sectionId: "counting_differences_polling_station",
      } satisfies DataEntryAction,
    ]);
    expect(dispatch.mock.calls[1]).toStrictEqual([{ type: "SET_STATUS", status: "aborted" } satisfies DataEntryAction]);

    const data: Results = {
      model: "CSOFirstSession",
      ...getCSOInitialValues(),
      voters_counts: {
        poll_card_count: 1,
        proxy_certificate_count: 2,
        total_admitted_voters_count: 4,
      },
      votes_counts: {
        political_group_total_votes: [
          { number: 1, total: 5 },
          { number: 2, total: 0 },
        ],
        total_votes_candidates_count: 5,
        blank_votes_count: 6,
        invalid_votes_count: 7,
        total_votes_cast_count: 8,
      },
    };

    expect(dispatch.mock.calls[2]).toStrictEqual([
      {
        type: "FORM_SAVED",
        data,
        validationResults: { errors: [], warnings: [] },
        sectionId: "counting_differences_polling_station",
        aborting: true,
        continueToNextSection: true,
      } satisfies DataEntryAction,
    ]);
    expect(result).toBe(true);
  });

  test("Aborting on the cached section sends the current values", async () => {
    const dispatch = vi.fn();

    const state: DataEntryState = {
      ...getDefaultDataEntryState(),
      cache: {
        key: "voters_votes_counts",
        data: {
          "voters_counts.poll_card_count": "99",
          "voters_counts.proxy_certificate_count": "",
        },
      },
    };

    const client = new ApiClient();

    const requestPath = "/api/data_entries/1/1";
    const submit = onSubmitForm(client, requestPath, dispatch, state);

    server.use(DataEntrySaveHandler);

    const result = await submit(
      "voters_votes_counts",
      {
        "voters_counts.poll_card_count": "",
        "voters_counts.proxy_certificate_count": "7",
      },
      { aborting: true },
    );
    expect(result).toBe(true);

    expect(dispatch.mock.calls[2]?.[0]).toMatchObject({
      type: "FORM_SAVED",
      data: { voters_counts: { poll_card_count: 0, proxy_certificate_count: 7 } },
    });
  });

  test("Resets values of a section that becomes disabled by the submitted values", async () => {
    const dispatch = vi.fn();

    const dataEntryStructure = getDataEntryStructure("DSOFirstSession", electionMockData);
    // checks_and_corrections was filled in before the user went back to about_report
    const results: Results = { model: "DSOFirstSession", ...getDSOInitialValues() };
    results.checks_and_corrections.reason_investigation_own_initiative.unaccounted_difference = true;
    results.checks_and_corrections.corrected_results_own_initiative.yes = true;

    const state: DataEntryState = {
      ...getDefaultDataEntryState(),
      results,
      dataEntryStructure,
      formState: getInitialFormState(dataEntryStructure),
    };

    const client = new ApiClient();

    const requestPath = "/api/data_entries/1/1";
    const submit = onSubmitForm(client, requestPath, dispatch, state);

    overrideOnce("post", requestPath, 200, {
      validation_results: {
        errors: [],
        warnings: [],
      },
    });

    const result = await submit("about_report", {
      "about_report.corrigendum_present": "OneDocument",
      "about_report.checks_and_corrections_present": "PageMissing",
    });
    expect(result).toBe(true);

    // the submitted data contains the reset (initial) checks_and_corrections values
    const data: Results = { model: "DSOFirstSession", ...getDSOInitialValues() };
    data.about_report.corrigendum_present = "OneDocument";
    data.about_report.checks_and_corrections_present = "PageMissing";

    expect(dispatch.mock.calls[2]).toStrictEqual([
      {
        type: "FORM_SAVED",
        data,
        validationResults: { errors: [], warnings: [] },
        sectionId: "about_report",
        aborting: false,
        continueToNextSection: true,
      } satisfies DataEntryAction,
    ]);
  });
});

describe("onDiscardDataEntry", () => {
  test("should handle discard data entry", async () => {
    server.use(DataEntryDiscardHandler);

    const dispatch = vi.fn();
    const client = new ApiClient();

    const requestPath = "/api/data_entries/1/1";
    const onDiscard = onDiscardDataEntry(client, requestPath, dispatch);

    const result = await onDiscard();

    expect(dispatch).toHaveBeenCalledTimes(2);
    expect(dispatch.mock.calls[0]).toStrictEqual([
      { type: "SET_STATUS", status: "discarding" } satisfies DataEntryAction,
    ]);
    expect(dispatch.mock.calls[1]).toStrictEqual([
      { type: "SET_STATUS", status: "discarded" } satisfies DataEntryAction,
    ]);

    expect(result).toBe(true);
  });
});

describe("onFinaliseDataEntry", () => {
  test("should handle finalise data entry", async () => {
    server.use(DataEntryFinaliseHandler);
    const dispatch = vi.fn();
    const client = new ApiClient();

    const finaliseUrl: DATA_ENTRY_FINALISE_REQUEST_PATH = "/api/data_entries/1/1/finalise";
    const onFinalise = onFinaliseDataEntry(client, finaliseUrl, dispatch);

    const result = await onFinalise();

    expect(dispatch).toHaveBeenCalledTimes(2);
    expect(dispatch.mock.calls[0]).toStrictEqual([
      { type: "SET_STATUS", status: "finalising" } satisfies DataEntryAction,
    ]);
    expect(dispatch.mock.calls[1]).toStrictEqual([
      { type: "SET_STATUS", status: "finalised" } satisfies DataEntryAction,
    ]);

    expect(result?.status).toBe("first_entry_finalised");
  });
});
