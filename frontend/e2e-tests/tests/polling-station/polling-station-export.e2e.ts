import { stat } from "node:fs/promises";
import { expect } from "@playwright/test";
import { PollingStationListPgObj } from "e2e-tests/page-objects/polling_station/PollingStationListPgObj";
import { test } from "../../fixtures";

test.describe("Polling station export", () => {
  test("As coordinator export polling station list as a zipped EML file", async ({
    coordinatorOneGSB,
    electionGSB,
  }) => {
    const { page } = coordinatorOneGSB;
    await page.goto(`/elections/${electionGSB.election.id}/polling-stations`);

    const listPage = new PollingStationListPgObj(page);

    const downloadPromise = page.waitForEvent("download");

    await listPage.exportPollingStations.click();

    const download = await downloadPromise;
    expect(download.suggestedFilename()).toMatch(
      /abacus-exporteren_stemgebieden-gemeenteraad_test_2022-eml_110b_stembureaus-\d{8}-\d{6}\.zip/,
    );
    expect((await stat(await download.path())).size).toBeGreaterThan(0);
  });
});
