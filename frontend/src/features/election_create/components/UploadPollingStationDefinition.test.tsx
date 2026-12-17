import { userEvent } from "@testing-library/user-event";
import { describe, expect, test, vi } from "vitest";
import { electionImportMockResponse, electionImportValidateMockResponse } from "@/testing/api-mocks/ElectionMockData";
import { overrideOnce } from "@/testing/server";
import { render, renderReturningRouter, screen, waitFor } from "@/testing/test-utils";
import type { CommitteeCategory, ElectionCategory, NewElection } from "@/types/generated/openapi";
import * as uploadFileSize from "@/utils/uploadFileSize";
import * as useElectionCreateContext from "../hooks/useElectionCreateContext";
import { ElectionCreateContextProvider } from "./ElectionCreateContextProvider";
import { UploadPollingStationDefinition } from "./UploadPollingStationDefinition";

const election = { name: "Naam", location: "Plek" } as NewElection;

async function renderPage() {
  render(
    <ElectionCreateContextProvider>
      <UploadPollingStationDefinition />
    </ElectionCreateContextProvider>,
  );

  expect(
    await screen.findByRole("heading", { level: 2, name: `Importeer stembureaus gemeente ${election.location}` }),
  ).toBeInTheDocument();
}

async function uploadFile(file: File) {
  const user = userEvent.setup();

  const input = await screen.findByLabelText("Bestand kiezen");
  expect(input).toBeVisible();
  expect(await screen.findByLabelText("Geen bestand gekozen")).toBeVisible();
  await user.upload(input, file);
}

const filename = "foo.txt";
const file = new File(["foo"], filename, { type: "text/plain" });

describe("UploadPollingStationDefinition component", () => {
  test("Navigate to election create page when no electionDefinitionData", () => {
    const state = { election, numberOfVoters: 0 };
    const dispatch = vi.fn();
    vi.spyOn(useElectionCreateContext, "useElectionCreateContext").mockReturnValue({ state, dispatch });
    const router = renderReturningRouter(<UploadPollingStationDefinition />);

    expect(router.state.location.pathname).toEqual("/elections/create");
  });

  test.each<[CommitteeCategory, string]>([
    ["NBSB", "/elections/create/number-of-voters"],
    ["GSB", "/elections/create/counting-method-type"],
  ])("%s", async (committeeCategory, expected) => {
    const state = {
      electionDefinitionData: "mocked",
      electionDefinitionHash: ["1234"],
      candidateDefinitionFileName: filename,
      candidateDefinitionData: "mocked",
      candidateDefinitionHash: ["1234"],
      election: { ...election, category: "HouseOfRepresentatives" as ElectionCategory },
      committeeCategory,
    };

    const dispatch = vi.fn();
    vi.spyOn(useElectionCreateContext, "useElectionCreateContext").mockReturnValue({ state, dispatch });
    overrideOnce(
      "post",
      "/api/elections/import/validate",
      200,
      electionImportValidateMockResponse({
        election: electionImportMockResponse({
          category: "HouseOfRepresentatives",
          committeeCategory: committeeCategory,
        }),
      }),
    );

    const router = renderReturningRouter(
      <ElectionCreateContextProvider>
        <UploadPollingStationDefinition />
      </ElectionCreateContextProvider>,
    );
    await uploadFile(file);

    await waitFor(() => {
      expect(dispatch).toHaveBeenCalled();
    });
    expect(router.state.location.pathname).toEqual(expected);
  });

  test("Shows an error when uploading invalid polling stations file", async () => {
    const state = {
      election: election,
      committeeCategory: "GSB" as CommitteeCategory,
      numberOfVoters: 0,
      electionDefinitionData: "mocked",
    };
    const dispatch = vi.fn();
    vi.spyOn(useElectionCreateContext, "useElectionCreateContext").mockReturnValue({ state, dispatch });
    overrideOnce("post", "/api/elections/import/validate", 400, {
      error: "EML import error",
      fatal: false,
      reference: "EmlImportError",
    });

    await renderPage();
    await uploadFile(file);

    expect(screen.queryByLabelText("Geen bestand gekozen")).not.toBeInTheDocument();
    expect(screen.getAllByText(filename).length).toBe(2);
    expect(screen.getByRole("alert")).toHaveTextContent("Ongeldig stembureaubestand");
    expect(screen.getByRole("alert")).toHaveTextContent(
      "Het bestand foo.txt bevat geen geldige lijst met stembureaus. Kies een ander bestand.",
    );
    expect(dispatch).not.toHaveBeenCalled();
  });

  test("Shows an error when frontend determines polling stations file is too large", async () => {
    const state = {
      election: election,
      committeeCategory: "GSB" as CommitteeCategory,
      numberOfVoters: 0,
      electionDefinitionData: "mocked",
    };
    const dispatch = vi.fn();
    vi.spyOn(useElectionCreateContext, "useElectionCreateContext").mockReturnValue({ state, dispatch });
    vi.spyOn(uploadFileSize, "isFileTooLarge").mockResolvedValueOnce(true);

    await renderPage();
    await uploadFile(file);

    expect(screen.queryByLabelText("Geen bestand gekozen")).not.toBeInTheDocument();
    expect(screen.getAllByText(filename).length).toBe(2);
    expect(screen.getByRole("alert")).toHaveTextContent("Ongeldig stembureaubestand");
    expect(screen.getByRole("alert")).toHaveTextContent(
      `Het bestand ${filename} is te groot. Kies een bestand van maximaal 5 Megabyte`,
    );
    expect(dispatch).not.toHaveBeenCalled();
  });

  test("Shows an error when backend determines polling stations file is too large", async () => {
    const state = {
      election: election,
      committeeCategory: "GSB" as CommitteeCategory,
      numberOfVoters: 0,
      electionDefinitionData: "mocked",
    };
    const dispatch = vi.fn();
    vi.spyOn(useElectionCreateContext, "useElectionCreateContext").mockReturnValue({ state, dispatch });
    overrideOnce("post", "/api/elections/import/validate", 413, {
      error: "15",
      fatal: false,
      reference: "RequestPayloadTooLarge",
    });

    await renderPage();
    await uploadFile(file);

    expect(screen.queryByLabelText("Geen bestand gekozen")).not.toBeInTheDocument();
    expect(screen.getAllByText(filename).length).toBe(2);
    expect(screen.getByRole("alert")).toHaveTextContent("Ongeldig stembureaubestand");
    expect(screen.getByRole("alert")).toHaveTextContent(
      `Het bestand ${filename} is te groot. Kies een bestand van maximaal 5 Megabyte`,
    );
    expect(dispatch).not.toHaveBeenCalled();
  });
});
