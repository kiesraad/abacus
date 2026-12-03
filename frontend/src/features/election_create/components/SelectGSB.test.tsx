import { userEvent } from "@testing-library/user-event";
import { describe, expect, test, vi } from "vitest";
import {
  electionImportValidateMockResponse,
  getNewElectionMockData,
  gsbListMockData,
  provincialElectionMockData,
} from "@/testing/api-mocks/ElectionMockData";
import { overrideOnce } from "@/testing/server";
import { renderReturningRouter, screen, waitFor } from "@/testing/test-utils";
import type { RegionKey } from "@/types/generated/openapi";
import * as useElectionCreateContext from "../hooks/useElectionCreateContext";
import { ElectionCreateContextProvider } from "./ElectionCreateContextProvider";
import { SelectGSB } from "./SelectGSB";

const state = {
  election: getNewElectionMockData(provincialElectionMockData),
  gsbList: gsbListMockData,
  electionDefinitionData: "<election />",
  electionDefinitionHash: ["1234"],
  candidateDefinitionData: "<candidates />",
  candidateDefinitionHash: ["5678"],
};

describe("SelectGSB component", () => {
  test("Navigates to election create page when no GSB list", () => {
    const dispatch = vi.fn();
    vi.spyOn(useElectionCreateContext, "useElectionCreateContext").mockReturnValue({ state: {}, dispatch });
    const router = renderReturningRouter(<SelectGSB />);

    expect(router.state.location.pathname).toEqual("/elections/create");
  });

  test("Shows the GSBs sorted alphabetically (ignoring leading `'s-`) with zero padded numbers", async () => {
    const dispatch = vi.fn();
    vi.spyOn(useElectionCreateContext, "useElectionCreateContext").mockReturnValue({ state, dispatch });

    renderReturningRouter(
      <ElectionCreateContextProvider>
        <SelectGSB />
      </ElectionCreateContextProvider>,
    );

    expect(await screen.findByRole("heading", { name: "Selecteer het gemeentelijk stembureau" })).toBeVisible();
    expect(screen.getByRole("table")).toHaveTableContent([
      ["Nummer", "Gemeentelijk stembureau"],
      ["0036", "Appeldorp"],
      ["0999", "Gravenstad"],
      ["0055", "'s-Gravenveen"],
      ["5678", "Sudwest-Eemstricht"],
      ["0123", "Súdwest-Eemstricht"],
      ["0020", "Wegenstede"],
    ]);
  });

  test("Selecting a GSB validates and navigates to upload candidate lists", async () => {
    const dispatch = vi.fn();
    vi.spyOn(useElectionCreateContext, "useElectionCreateContext").mockReturnValue({ state, dispatch });
    const user = userEvent.setup();

    const fetchSpy = vi.spyOn(global, "fetch");
    const selectedRegion = { category: "Municipality", number: 123 } satisfies RegionKey;
    overrideOnce(
      "post",
      "/api/elections/import/validate",
      200,
      electionImportValidateMockResponse({
        election: provincialElectionMockData,
        selectedRegion,
      }),
    );

    const router = renderReturningRouter(
      <ElectionCreateContextProvider>
        <SelectGSB />
      </ElectionCreateContextProvider>,
    );

    await user.click(await screen.findByRole("cell", { name: "Súdwest-Eemstricht" }));

    await waitFor(() => {
      expect(dispatch).toHaveBeenCalledWith({
        type: "SET_SELECTED_REGION",
        response: electionImportValidateMockResponse({
          election: provincialElectionMockData,
          selectedRegion,
        }),
        selectedRegion,
      });
    });
    expect(fetchSpy).toHaveBeenCalledOnce();
    expect(router.state.location.pathname).toEqual("/elections/create/list-of-candidates");
  });

  test("Shows an error if validation fails", async () => {
    const dispatch = vi.fn();
    vi.spyOn(useElectionCreateContext, "useElectionCreateContext").mockReturnValue({ state, dispatch });
    const user = userEvent.setup();
    overrideOnce("post", "/api/elections/import/validate", 400, {
      error: "Eml import error",
      fatal: false,
      reference: "EmlImportError",
    });

    const router = renderReturningRouter(
      <ElectionCreateContextProvider>
        <SelectGSB />
      </ElectionCreateContextProvider>,
    );

    await user.click(await screen.findByRole("cell", { name: "Wegenstede" }));

    expect(await screen.findByRole("alert")).toHaveTextContent("Gemeentelijk stembureau kan niet worden geselecteerd");
    expect(dispatch).not.toHaveBeenCalled();
    expect(router.state.location.pathname).toEqual("/");
  });
});
