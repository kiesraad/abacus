import { userEvent } from "@testing-library/user-event";
import { describe, expect, test, vi } from "vitest";
import {
  csbElectionMockData,
  electionImportValidateMockResponse,
  electionMockData,
  hsbElectionMockData,
} from "@/testing/api-mocks/ElectionMockData";
import { overrideOnce } from "@/testing/server";
import { renderReturningRouter, screen } from "@/testing/test-utils";
import type {
  CommitteeCategory,
  ElectionCategory,
  ElectionWithPoliticalGroups,
  NewElection,
} from "@/types/generated/openapi";
import * as useElectionCreateContext from "../hooks/useElectionCreateContext";
import { ElectionCreateContextProvider } from "./ElectionCreateContextProvider";
import { SelectCommitteeCategory } from "./SelectCommitteeCategory";

const election = { name: "Naam", location: "Plek", committee_category: "GSB" } as NewElection;

describe("CommitteeCategory component", () => {
  test("Navigates to election create page when no election", () => {
    const state = {};
    const dispatch = vi.fn();
    vi.spyOn(useElectionCreateContext, "useElectionCreateContext").mockReturnValue({ state, dispatch });
    const router = renderReturningRouter(<SelectCommitteeCategory />);

    expect(router.state.location.pathname).toEqual("/elections/create");
  });

  test.each<[string, CommitteeCategory, ElectionCategory, string]>([
    ["CSB for a municipal election", "CSB", "Municipal", "/elections/create/list-of-candidates"],
    ["CSB for a water authority election", "CSB", "WaterAuthority", "/elections/create/list-of-candidates"],
    ["HSB for a house of representatives election", "HSB", "HouseOfRepresentatives", "/elections/create/select-region"],
    ["GSB for a municipal election", "GSB", "Municipal", "/elections/create/list-of-candidates"],
    ["GSB for a provincial election", "GSB", "Provincial", "/elections/create/select-region"],
    ["GSB for a water authority election", "GSB", "WaterAuthority", "/elections/create/select-region"],
    ["GSB for a house of representatives election", "GSB", "HouseOfRepresentatives", "/elections/create/select-region"],
  ])("%s", async (_, committeeCategory, electionCategory, expected) => {
    const state = { election: { ...election, category: electionCategory }, committeeCategory: committeeCategory };
    const dispatch = vi.fn();
    vi.spyOn(useElectionCreateContext, "useElectionCreateContext").mockReturnValue({ state, dispatch });
    let mockData: ElectionWithPoliticalGroups;
    switch (committeeCategory) {
      case "GSB":
        mockData = electionMockData;
        break;
      case "HSB":
        mockData = hsbElectionMockData;
        break;
      case "CSB":
        mockData = csbElectionMockData;
        break;
    }

    overrideOnce(
      "post",
      "/api/elections/import/validate",
      200,
      electionImportValidateMockResponse({ election: mockData }),
    );
    const user = userEvent.setup();

    const router = renderReturningRouter(
      <ElectionCreateContextProvider>
        <SelectCommitteeCategory />
      </ElectionCreateContextProvider>,
    );

    expect(await screen.findByRole("heading", { name: "Type stembureau" })).toBeInTheDocument();
    const optionGsb = screen.getByRole("radio", { name: "Gemeentelijk stembureau (GSB)" });
    const optionHsb = screen.queryByRole("radio", { name: "Hoofdstembureau (HSB)" });
    const optionCsb = screen.getByRole("radio", { name: "Centraal stembureau (CSB)" });
    switch (committeeCategory) {
      case "GSB": {
        expect(optionGsb).toBeChecked();
        expect(optionCsb).not.toBeChecked();
        if (electionCategory === "HouseOfRepresentatives") {
          expect(optionHsb).not.toBeChecked();
        } else {
          expect(optionHsb).not.toBeInTheDocument();
        }
        break;
      }
      case "HSB": {
        expect(optionGsb).not.toBeChecked();
        expect(optionHsb).toBeChecked();
        expect(optionCsb).not.toBeChecked();
        break;
      }
      case "CSB": {
        expect(optionGsb).not.toBeChecked();
        expect(optionCsb).toBeChecked();
        if (electionCategory === "HouseOfRepresentatives") {
          expect(optionHsb).not.toBeChecked();
        } else {
          expect(optionHsb).not.toBeInTheDocument();
        }
        break;
      }
    }
    if (electionCategory === "Provincial" || electionCategory === "HouseOfRepresentatives") {
      expect(optionCsb).toBeDisabled();
    } else {
      expect(optionCsb).not.toBeDisabled();
    }

    await user.click(screen.getByRole("button", { name: "Volgende" }));

    expect(dispatch).toHaveBeenCalledWith({
      type: "SET_COMMITTEE_CATEGORY",
      committeeCategory: committeeCategory,
    });

    expect(router.state.location.pathname).toEqual(expected);
  });
});
