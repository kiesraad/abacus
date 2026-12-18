import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, test, vi } from "vitest";
import { ElectionProvider } from "@/hooks/election/ElectionProvider";
import * as useMessages from "@/hooks/messages/useMessages";
import { pollingStationRequestMockData } from "@/testing/api-mocks/PollingStationRequestMockData";
import { ElectionRequestHandler, NBSBElectionRequestHandler } from "@/testing/api-mocks/RequestHandlers";
import { overrideOnce, server } from "@/testing/server";
import { render, screen } from "@/testing/test-utils";
import type { PollingStationValidateImportResponse } from "@/types/generated/openapi";
import * as uploadFileSize from "@/utils/uploadFileSize";
import { PollingStationImportPage } from "./PollingStationImportPage";

async function renderPage(electionId = 1) {
  render(
    <ElectionProvider electionId={electionId}>
      <PollingStationImportPage />
    </ElectionProvider>,
  );

  // Ensure rendering is complete
  expect(await screen.findByRole("heading", { level: 1, name: "Stembureaus importeren" })).toBeVisible();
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

describe("PollingStationImportPage", () => {
  beforeEach(() => {
    server.use(ElectionRequestHandler);
    vi.spyOn(useMessages, "useMessages").mockReturnValue({
      pushMessage: vi.fn(),
      popMessages: vi.fn(() => []),
      hasMessages: vi.fn(() => false),
    });
  });

  test("GSB: Shows form", async () => {
    await renderPage();

    expect(
      await screen.findByRole("heading", { level: 2, name: "Importeer stembureaus gemeente Heemdamseburg" }),
    ).toBeVisible();
    const input = await screen.findByLabelText("Bestand kiezen");
    expect(input).toBeVisible();
    expect(await screen.findByLabelText("Geen bestand gekozen")).toBeVisible();
  });

  test("NBSB: Shows form", async () => {
    server.use(NBSBElectionRequestHandler);
    await renderPage(8);

    expect(await screen.findByRole("heading", { level: 2, name: "Importeer briefstembureaus" })).toBeVisible();
    const input = await screen.findByLabelText("Bestand kiezen");
    expect(input).toBeVisible();
    expect(await screen.findByLabelText("Geen bestand gekozen")).toBeVisible();
  });

  test("Shows an error when uploading invalid polling stations file", async () => {
    overrideOnce("post", "/api/elections/1/polling_stations/validate-import", 400, {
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
  });

  test("Shows an error when frontend determines polling stations file is too large", async () => {
    vi.spyOn(uploadFileSize, "isFileTooLarge").mockResolvedValueOnce(true);

    await renderPage();
    await uploadFile(file);

    expect(screen.queryByLabelText("Geen bestand gekozen")).not.toBeInTheDocument();
    expect(screen.getAllByText(filename).length).toBe(2);
    expect(screen.getByRole("alert")).toHaveTextContent("Ongeldig stembureaubestand");
    expect(screen.getByRole("alert")).toHaveTextContent(
      `Het bestand ${filename} is te groot. Kies een bestand van maximaal 5 Megabyte`,
    );
  });

  test("Shows an error when backend determines polling stations file is too large", async () => {
    overrideOnce("post", "/api/elections/1/polling_stations/validate-import", 413, {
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
  });

  test("Upload a file, show preview", async () => {
    overrideOnce("post", "/api/elections/1/polling_stations/validate-import", 200, {
      polling_stations: pollingStationRequestMockData,
      polling_station_definition_matches_election: true,
    } satisfies PollingStationValidateImportResponse);

    await renderPage();
    await uploadFile(file);

    // Check the overview table
    expect(await screen.findByRole("table")).toBeVisible();
    expect(await screen.findAllByRole("row")).toHaveLength(10);

    // No warning
    expect(screen.queryByRole("alert")).not.toBeInTheDocument();
  });

  test("Upload a file, show warning election does not match", async () => {
    overrideOnce("post", "/api/elections/1/polling_stations/validate-import", 200, {
      polling_stations: pollingStationRequestMockData,
      polling_station_definition_matches_election: false,
    } satisfies PollingStationValidateImportResponse);

    await renderPage();
    await uploadFile(file);

    expect(await screen.findByRole("alert")).toHaveTextContent(
      "Afwijkende verkiezing" +
        "Het bestand foo.txt bevat stembureaus voor een andere verkiezing. Controleer voor je verder gaat of de stembureaus juist zijn.",
    );
  });
});
