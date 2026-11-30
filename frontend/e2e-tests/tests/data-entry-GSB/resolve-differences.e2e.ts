import { expect } from "@playwright/test";
import { ElectionStatus } from "e2e-tests/page-objects/election/ElectionStatusPgObj";
import { ResolveDifferencesPgObj } from "e2e-tests/page-objects/election/ResolveDifferencesPgObj";
import { ResolveErrorsPgObj } from "e2e-tests/page-objects/election/ResolveErrorsPgObj";
import { test } from "../../fixtures";

test.describe("resolve differences", () => {
  test("do not proceed until both questions are answered", async ({
    coordinatorOneGSB,
    dataEntryGSBEntriesDifferent,
  }) => {
    const { page } = coordinatorOneGSB;
    await page.goto(`/elections/${dataEntryGSBEntriesDifferent.election_id}/status`);

    const electionStatusPage = new ElectionStatus(page);
    await electionStatusPage.errorsAndWarnings.getByRole("row", { name: dataEntryGSBEntriesDifferent.name }).click();

    const resolveDifferencesPage = new ResolveDifferencesPgObj(page);

    // The second question is disabled until an entry is chosen
    await expect(resolveDifferencesPage.correctWrongEntry).toBeDisabled();
    await expect(resolveDifferencesPage.discardWrongEntry).toBeDisabled();

    // Saving without answering the first question shows an error and stays on the page
    await resolveDifferencesPage.save.click();
    await expect(resolveDifferencesPage.validationError).toBeVisible();
    await expect(resolveDifferencesPage.title).toBeVisible();

    // Choosing an entry enables the second question, but saving without answering it still errors
    await resolveDifferencesPage.keepFirstEntry.click();
    await expect(resolveDifferencesPage.discardWrongEntry).toBeEnabled();
    await resolveDifferencesPage.save.click();
    await expect(resolveDifferencesPage.validationError).toBeVisible();
    await expect(resolveDifferencesPage.title).toBeVisible();
  });

  test("keep first entry", async ({ coordinatorOneGSB, dataEntryGSBEntriesDifferent }) => {
    const { page } = coordinatorOneGSB;
    await page.goto(`/elections/${dataEntryGSBEntriesDifferent.election_id}/status`);

    const electionStatusPage = new ElectionStatus(page);
    await electionStatusPage.errorsAndWarnings.getByRole("row", { name: dataEntryGSBEntriesDifferent.name }).click();

    const resolveDifferencesPage = new ResolveDifferencesPgObj(page);
    await resolveDifferencesPage.keepFirstEntry.click();
    await expect(resolveDifferencesPage.firstValue).toHaveClass(/keep/);
    await expect(resolveDifferencesPage.secondValue).toHaveClass(/discard/);
    await resolveDifferencesPage.discardWrongEntry.click();
    await resolveDifferencesPage.save.click();

    await expect(electionStatusPage.firstEntryFinished).toContainText(
      `${dataEntryGSBEntriesDifferent.name}Sam Kuijpers`,
    );
    await expect(electionStatusPage.alertDifferencesResolved).toBeVisible();
    await expect(electionStatusPage.alertDifferencesResolved).toContainText(
      "Omdat er nog maar één invoer over is, moet er een nieuwe tweede invoer gedaan worden. Kies hiervoor een andere invoerder dan Sam Kuijpers.",
    );
  });

  test("keep first entry and let the original typist correct the second", async ({
    coordinatorOneGSB,
    dataEntryGSBEntriesDifferent,
  }) => {
    const { page } = coordinatorOneGSB;
    await page.goto(`/elections/${dataEntryGSBEntriesDifferent.election_id}/status`);

    const electionStatusPage = new ElectionStatus(page);
    await electionStatusPage.errorsAndWarnings.getByRole("row", { name: dataEntryGSBEntriesDifferent.name }).click();

    const resolveDifferencesPage = new ResolveDifferencesPgObj(page);
    await resolveDifferencesPage.keepFirstEntry.click();
    await expect(resolveDifferencesPage.firstValue).toHaveClass(/keep/);
    await expect(resolveDifferencesPage.secondValue).toHaveClass(/discard/);
    await resolveDifferencesPage.correctWrongEntry.click();
    await resolveDifferencesPage.save.click();

    await expect(electionStatusPage.inProgress).toContainText(
      [dataEntryGSBEntriesDifferent.name, "2e invoer", "Aliyah van den Berg"].join(""),
    );
    await expect(electionStatusPage.alertDifferencesResolved).toBeVisible();
    await expect(electionStatusPage.alertDifferencesResolved).toContainText(
      "De invoer die niet klopt moet worden hersteld door Aliyah van den Berg.",
    );
  });

  test("keep second entry", async ({ coordinatorOneGSB, dataEntryGSBEntriesDifferent }) => {
    const { page } = coordinatorOneGSB;
    await page.goto(`/elections/${dataEntryGSBEntriesDifferent.election_id}/status`);

    const electionStatusPage = new ElectionStatus(page);
    await electionStatusPage.errorsAndWarnings.getByRole("row", { name: dataEntryGSBEntriesDifferent.name }).click();

    const resolveDifferencesPage = new ResolveDifferencesPgObj(page);
    await resolveDifferencesPage.keepSecondEntry.click();
    await expect(resolveDifferencesPage.firstValue).toHaveClass(/discard/);
    await expect(resolveDifferencesPage.secondValue).toHaveClass(/keep/);
    await resolveDifferencesPage.discardWrongEntry.click();
    await resolveDifferencesPage.save.click();

    await expect(electionStatusPage.firstEntryFinished).toContainText(
      `${dataEntryGSBEntriesDifferent.name}Aliyah van den Berg`,
    );
    await expect(electionStatusPage.alertDifferencesResolved).toBeVisible();
    await expect(electionStatusPage.alertDifferencesResolved).toContainText(
      "Omdat er nog maar één invoer over is, moet er een nieuwe tweede invoer gedaan worden. Kies hiervoor een andere invoerder dan Aliyah van den Berg.",
    );
  });

  test("discard both", async ({ coordinatorOneGSB, dataEntryGSBEntriesDifferent }) => {
    const { page } = coordinatorOneGSB;
    await page.goto(`/elections/${dataEntryGSBEntriesDifferent.election_id}/status`);

    const electionStatusPage = new ElectionStatus(page);
    await electionStatusPage.errorsAndWarnings.getByRole("row", { name: dataEntryGSBEntriesDifferent.name }).click();

    const resolveDifferencesPage = new ResolveDifferencesPgObj(page);
    await resolveDifferencesPage.discardBothEntries.click();
    await expect(resolveDifferencesPage.firstValue).toHaveClass(/discard/);
    await expect(resolveDifferencesPage.secondValue).toHaveClass(/discard/);
    await resolveDifferencesPage.save.click();

    await expect(electionStatusPage.notStarted).toContainText(dataEntryGSBEntriesDifferent.name);
    await expect(electionStatusPage.alertDifferencesResolved).toBeVisible();
    await expect(electionStatusPage.alertDifferencesResolved).toContainText(
      "Omdat beide invoeren zijn verwijderd, moet stembureau 33 twee keer opnieuw ingevoerd worden.",
    );
  });
});

test.describe("resolve differences then errors", () => {
  test("keep second entry with errors then resolve errors", async ({
    coordinatorOneGSB,
    dataEntryGSBEntriesDifferentWithErrors,
  }) => {
    const { page } = coordinatorOneGSB;
    await page.goto(`/elections/${dataEntryGSBEntriesDifferentWithErrors.election_id}/status`);

    const electionStatusPage = new ElectionStatus(page);
    await electionStatusPage.errorsAndWarnings
      .getByRole("row", { name: dataEntryGSBEntriesDifferentWithErrors.name })
      .click();

    const resolveDifferencesPage = new ResolveDifferencesPgObj(page);
    await expect(resolveDifferencesPage.title).toBeVisible();
    await resolveDifferencesPage.keepSecondEntry.click();

    // The kept second entry has errors, so the first entry cannot be corrected
    await expect(resolveDifferencesPage.correctionBlocked).toBeVisible();
    await expect(resolveDifferencesPage.correctWrongEntry).toBeDisabled();
    await expect(resolveDifferencesPage.correctWrongEntry).not.toBeChecked();
    await expect(resolveDifferencesPage.discardWrongEntry).toBeDisabled();
    await expect(resolveDifferencesPage.discardWrongEntry).toBeChecked();
    await resolveDifferencesPage.continueToResolveErrors.click();

    const resolveErrorsPage = new ResolveErrorsPgObj(page);
    await expect(resolveErrorsPage.title).toBeVisible();
    await expect(resolveErrorsPage.alertDifferencesResolved).toBeVisible();
    await resolveErrorsPage.resumeFirstEntry.click();
    await resolveErrorsPage.save.click();

    await expect(electionStatusPage.inProgress).toContainText(dataEntryGSBEntriesDifferentWithErrors.name);
    await expect(electionStatusPage.alertFirstDataEntryResumed).toBeVisible();
  });
});
