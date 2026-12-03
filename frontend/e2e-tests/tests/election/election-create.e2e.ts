import { expect } from "@playwright/test";
import {
  uploadCandidatesAndInputHash,
  uploadElectionAndInputHash,
  uploadPollingStations,
} from "e2e-tests/helpers-utils/e2e-test-browser-helpers";
import { AbortModalPgObj } from "e2e-tests/page-objects/election/create/AbortModalPgObj";
import { CheckAndSavePgObj } from "e2e-tests/page-objects/election/create/CheckAndSavePgObj";
import { CheckCandidateDefinitionPgObj } from "e2e-tests/page-objects/election/create/CheckCandidateDefinitionPgObj";
import { CheckElectionDefinitionPgObj } from "e2e-tests/page-objects/election/create/CheckElectionDefinitionPgObj";
import { CommitteeCategoryPgObj } from "e2e-tests/page-objects/election/create/CommitteeCategoryPgObj";
import { CountingMethodTypePgObj } from "e2e-tests/page-objects/election/create/CountingMethodTypePgObj";
import { NumberOfVotersPgObj } from "e2e-tests/page-objects/election/create/NumberOfVotersPgObj";
import { SelectRegionPgObj } from "e2e-tests/page-objects/election/create/SelectRegionPgObj";
import { UploadCandidateDefinitionPgObj } from "e2e-tests/page-objects/election/create/UploadCandidateDefinitionPgObj";
import { UploadElectionDefinitionPgObj } from "e2e-tests/page-objects/election/create/UploadElectionDefinitionPgObj";
import { UploadPollingStationsFilePgObj } from "e2e-tests/page-objects/election/create/UploadPollingStationsFilePgObj";
import { ElectionHome } from "e2e-tests/page-objects/election/ElectionHomePgObj";
import { ElectionStatus } from "e2e-tests/page-objects/election/ElectionStatusPgObj";
import { ElectionsOverviewPgObj } from "e2e-tests/page-objects/election/ElectionsOverviewPgObj";
import { AdminNavBar } from "e2e-tests/page-objects/nav_bar/AdminNavBarPgObj";
import { PollingStationImportPgObj } from "e2e-tests/page-objects/polling_station/PollingStationImportPgObj";
import { PollingStationListEmptyPgObj } from "e2e-tests/page-objects/polling_station/PollingStationListEmptyPgObj";
import { PollingStationListPgObj } from "e2e-tests/page-objects/polling_station/PollingStationListPgObj";
import {
  type Eml110a,
  type Eml230b,
  eml110a,
  eml110a_AB,
  eml110a_TK,
  eml110b,
  eml110b_zero_voters,
  eml230b,
  eml230b_AB,
  eml230b_TK,
} from "e2e-tests/test-data/eml-files";
import { test } from "../../fixtures";

test.describe("Election creation", () => {
  test.describe("GSB CSO election creation", () => {
    test("it uploads an election file, candidate list and polling stations", async ({ adminOne }) => {
      const { page } = adminOne;
      await page.goto("/elections");
      const overviewPage = new ElectionsOverviewPgObj(page);
      await overviewPage.create.click();

      // upload election and check hash
      await uploadElectionAndInputHash(page);

      // committee category
      const committeeCategoryPage = new CommitteeCategoryPgObj(page);
      await expect(committeeCategoryPage.header).toBeVisible();
      await committeeCategoryPage.next.click();

      // upload candidates list and check
      await uploadCandidatesAndInputHash(page, eml230b);

      // upload polling stations
      await uploadPollingStations(page);

      // Counting method page
      const countingMethodPage = new CountingMethodTypePgObj(page);
      await expect(countingMethodPage.getHeader("Test")).toBeVisible();
      await expect(countingMethodPage.cso).not.toBeChecked();
      await expect(countingMethodPage.dso).not.toBeChecked();
      await countingMethodPage.cso.check();
      await countingMethodPage.next.click();

      // Number of voters page
      const numberOfVotersPage = new NumberOfVotersPgObj(page);
      await expect(numberOfVotersPage.header).toBeVisible();
      await expect(numberOfVotersPage.hint).toBeVisible();
      await numberOfVotersPage.next.click();

      // Now we should be at the check and save page
      const checkAndSavePage = new CheckAndSavePgObj(page);
      await expect(checkAndSavePage.header).toBeVisible();

      await expect(checkAndSavePage.electionName).toContainText("Verkiezing: Gemeenteraad Test 2022");
      await expect(checkAndSavePage.committeeCategory).toContainText("Type stembureau: Gemeentelijk stembureau");
      await expect(checkAndSavePage.electionLocation).toContainText("Gebiedsaanduiding: Test");
      await expect(checkAndSavePage.numberOfListsAndCandidates).toContainText("3 lijsten en 18 kandidaten");
      await expect(checkAndSavePage.numberOfPollingStations).toContainText("420 stembureaus");
      await expect(checkAndSavePage.countingMethod).toContainText("Centrale stemopneming");
      await expect(checkAndSavePage.numberOfVoters).toContainText("612.694 kiesgerechtigden");

      // Now go back and fill the number of voters with a custom value
      await page.goBack();
      await expect(numberOfVotersPage.header).toBeVisible();
      await expect(numberOfVotersPage.hint).toBeVisible();
      await numberOfVotersPage.input.fill("1234");
      await numberOfVotersPage.next.click();

      // Check that the value is updated
      await expect(checkAndSavePage.header).toBeVisible();
      await expect(checkAndSavePage.numberOfVoters).toContainText("1.234 kiesgerechtigden");

      // Go back another time to check that the hint is gone (since now it's not an imported value anymore)
      // It should also still show the updated value
      await page.goBack();
      await expect(numberOfVotersPage.input).toHaveValue("1234");
      await expect(numberOfVotersPage.hint).toBeHidden();
      await numberOfVotersPage.next.click();

      // Back to the check and save page to test saving the election
      const election = await checkAndSavePage.saveElection();
      const electionHomePage = new ElectionHome(page);
      await expect(electionHomePage.header).toHaveText("Gemeenteraad Test 2022");
      await expect(electionHomePage.getAlertElectionCreated("GSB", "Gemeenteraad Test 2022")).toBeVisible();

      await new AdminNavBar(page).electionOverviewButton.click();
      await expect(overviewPage.adminHeader).toBeVisible();
      const electionRow = overviewPage.findElectionRowById(election.id);
      await expect(electionRow).toBeVisible();
      await expect(electionRow).toContainText("Gemeenteraad Test 2022");
      await expect(electionRow).toContainText("GSB 0000 Test");
      await expect(electionRow).toContainText("Klaar voor invoer");
    });

    test("it uploads an election file, candidate list but adds polling stations afterwards", async ({ adminOne }) => {
      const { page } = adminOne;
      await page.goto("/elections");
      const overviewPage = new ElectionsOverviewPgObj(page);
      await overviewPage.create.click();

      // upload election and check hash
      await uploadElectionAndInputHash(page);

      // committee category
      const committeeCategoryPage = new CommitteeCategoryPgObj(page);
      await expect(committeeCategoryPage.header).toBeVisible();
      await committeeCategoryPage.next.click();

      // upload candidates list and check
      await uploadCandidatesAndInputHash(page, eml230b);

      // skip polling stations
      const uploadPollingStationsPage = new UploadPollingStationsFilePgObj(page);
      await expect(uploadPollingStationsPage.header).toBeVisible();
      await uploadPollingStationsPage.skipButton.click();

      // Counting method page
      const countingMethodPage = new CountingMethodTypePgObj(page);
      await expect(countingMethodPage.getHeader("Test")).toBeVisible();
      await countingMethodPage.cso.check();
      await countingMethodPage.next.click();

      // Number of voters page
      const numberOfVotersPage = new NumberOfVotersPgObj(page);
      await expect(numberOfVotersPage.header).toBeVisible();
      await expect(numberOfVotersPage.hint).toBeHidden();
      await numberOfVotersPage.next.click();

      // Expect error, input a value and try clicking Next again
      await expect(numberOfVotersPage.error).toBeVisible();
      await numberOfVotersPage.input.fill("1234");
      await numberOfVotersPage.next.click();

      // Now we should be at the check and save page
      const checkAndSavePage = new CheckAndSavePgObj(page);
      await expect(checkAndSavePage.header).toBeVisible();
      await expect(checkAndSavePage.electionName).toContainText("Verkiezing: Gemeenteraad Test 2022");
      await expect(checkAndSavePage.committeeCategory).toHaveText("Type stembureau: Gemeentelijk stembureau");
      await expect(checkAndSavePage.electionLocation).toContainText("Gebiedsaanduiding: Test");
      await expect(checkAndSavePage.numberOfListsAndCandidates).toContainText("3 lijsten en 18 kandidaten");
      await expect(checkAndSavePage.numberOfPollingStations).toBeHidden();
      await expect(checkAndSavePage.countingMethod).toContainText("Centrale stemopneming");
      await expect(checkAndSavePage.numberOfVoters).toContainText("1.234 kiesgerechtigden");

      await checkAndSavePage.saveElection();

      const electionHomePage = new ElectionHome(page);
      const sessionCard = electionHomePage.getCommitteeSessionCard(1);
      await expect(electionHomePage.header).toHaveText("Gemeenteraad Test 2022");
      await expect(sessionCard).toContainText("Zitting voorbereiden");
      await electionHomePage.alertLinkToPollingStations.click();

      const pollingStationsPage = new PollingStationListEmptyPgObj(page);
      await pollingStationsPage.importButton.click();
      const importPage = new PollingStationImportPgObj(page);
      await importPage.uploadFile(eml110b.path);
      await importPage.importButton.click();

      const listPage = new PollingStationListPgObj(page);
      await expect(listPage.header).toBeVisible();
      await expect(listPage.alert).toContainText(/Er zijn \d+ stembureaus geïmporteerd/);

      const navBar = new AdminNavBar(page);
      await navBar.getElectionBreadcrumb(eml110a.electionName).click();

      await expect(electionHomePage.header).toBeVisible();
      await expect(sessionCard).toContainText("Klaar voor invoer");
    });
  });

  test.describe("GSB DSO election creation", () => {
    test("it uploads an election file, candidate list and polling stations", async ({ adminOne }) => {
      const { page } = adminOne;
      await page.goto("/elections");
      const overviewPage = new ElectionsOverviewPgObj(page);
      await overviewPage.create.click();

      // upload election and check hash
      await uploadElectionAndInputHash(page);

      // committee category
      const committeeCategoryPage = new CommitteeCategoryPgObj(page);
      await expect(committeeCategoryPage.header).toBeVisible();
      await committeeCategoryPage.next.click();

      // upload candidates list and check
      await uploadCandidatesAndInputHash(page, eml230b);

      // upload polling stations
      await uploadPollingStations(page);

      // Counting method page
      const countingMethodPage = new CountingMethodTypePgObj(page);
      await expect(countingMethodPage.getHeader("Test")).toBeVisible();
      await expect(countingMethodPage.cso).not.toBeChecked();
      await expect(countingMethodPage.dso).not.toBeChecked();
      await countingMethodPage.dso.check();
      await countingMethodPage.next.click();

      // Number of voters page
      const numberOfVotersPage = new NumberOfVotersPgObj(page);
      await expect(numberOfVotersPage.header).toBeVisible();
      await expect(numberOfVotersPage.hint).toBeVisible();
      await numberOfVotersPage.next.click();

      // Now we should be at the check and save page
      const checkAndSavePage = new CheckAndSavePgObj(page);
      await expect(checkAndSavePage.header).toBeVisible();

      await expect(checkAndSavePage.electionName).toContainText("Verkiezing: Gemeenteraad Test 2022");
      await expect(checkAndSavePage.committeeCategory).toContainText("Type stembureau: Gemeentelijk stembureau");
      await expect(checkAndSavePage.electionLocation).toContainText("Gebiedsaanduiding: Test");
      await expect(checkAndSavePage.numberOfListsAndCandidates).toContainText("3 lijsten en 18 kandidaten");
      await expect(checkAndSavePage.numberOfPollingStations).toContainText("420 stembureaus");
      await expect(checkAndSavePage.countingMethod).toContainText("Decentrale stemopneming");
      await expect(checkAndSavePage.numberOfVoters).toContainText("612.694 kiesgerechtigden");

      // Now go back and fill the number of voters with a custom value
      await page.goBack();
      await expect(numberOfVotersPage.header).toBeVisible();
      await expect(numberOfVotersPage.hint).toBeVisible();
      await numberOfVotersPage.input.fill("1234");
      await numberOfVotersPage.next.click();

      // Check that the value is updated
      await expect(checkAndSavePage.header).toBeVisible();
      await expect(checkAndSavePage.numberOfVoters).toContainText("1.234 kiesgerechtigden");

      // Go back another time to check that the hint is gone (since now it's not an imported value anymore)
      // It should also still show the updated value
      await page.goBack();
      await expect(numberOfVotersPage.input).toHaveValue("1234");
      await expect(numberOfVotersPage.hint).toBeHidden();
      await numberOfVotersPage.next.click();

      // Back to the check and save page to test saving the election
      const election = await checkAndSavePage.saveElection();
      const electionHomePage = new ElectionHome(page);
      await expect(electionHomePage.header).toHaveText("Gemeenteraad Test 2022");
      await expect(electionHomePage.getAlertElectionCreated("GSB", "Gemeenteraad Test 2022")).toBeVisible();

      await new AdminNavBar(page).electionOverviewButton.click();
      await expect(overviewPage.adminHeader).toBeVisible();
      const electionRow = overviewPage.findElectionRowById(election.id);
      await expect(electionRow).toBeVisible();
      await expect(electionRow).toContainText("Gemeenteraad Test 2022");
      await expect(electionRow).toContainText("GSB 0000 Test");
      await expect(electionRow).toContainText("Klaar voor invoer");
    });

    test("it uploads an election file, candidate list but adds polling stations afterwards", async ({ adminOne }) => {
      const { page } = adminOne;
      await page.goto("/elections");
      const overviewPage = new ElectionsOverviewPgObj(page);
      await overviewPage.create.click();

      // upload election and check hash
      await uploadElectionAndInputHash(page);

      // committee category
      const committeeCategoryPage = new CommitteeCategoryPgObj(page);
      await expect(committeeCategoryPage.header).toBeVisible();
      await committeeCategoryPage.next.click();

      // upload candidates list and check
      await uploadCandidatesAndInputHash(page, eml230b);

      // skip polling stations
      const uploadPollingStationsPage = new UploadPollingStationsFilePgObj(page);
      await expect(uploadPollingStationsPage.header).toBeVisible();
      await uploadPollingStationsPage.skipButton.click();

      // Counting method page
      const countingMethodPage = new CountingMethodTypePgObj(page);
      await expect(countingMethodPage.getHeader("Test")).toBeVisible();
      await countingMethodPage.dso.check();
      await countingMethodPage.next.click();

      // Number of voters page
      const numberOfVotersPage = new NumberOfVotersPgObj(page);
      await expect(numberOfVotersPage.header).toBeVisible();
      await expect(numberOfVotersPage.hint).toBeHidden();
      await numberOfVotersPage.next.click();

      // Expect error, input a value and try clicking Next again
      await expect(numberOfVotersPage.error).toBeVisible();
      await numberOfVotersPage.input.fill("1234");
      await numberOfVotersPage.next.click();

      // Now we should be at the check and save page
      const checkAndSavePage = new CheckAndSavePgObj(page);
      await expect(checkAndSavePage.header).toBeVisible();
      await expect(checkAndSavePage.electionName).toContainText("Verkiezing: Gemeenteraad Test 2022");
      await expect(checkAndSavePage.committeeCategory).toHaveText("Type stembureau: Gemeentelijk stembureau");
      await expect(checkAndSavePage.electionLocation).toContainText("Gebiedsaanduiding: Test");
      await expect(checkAndSavePage.numberOfListsAndCandidates).toContainText("3 lijsten en 18 kandidaten");
      await expect(checkAndSavePage.numberOfPollingStations).toBeHidden();
      await expect(checkAndSavePage.countingMethod).toContainText("Decentrale stemopneming");
      await expect(checkAndSavePage.numberOfVoters).toContainText("1.234 kiesgerechtigden");

      await checkAndSavePage.saveElection();

      const electionHomePage = new ElectionHome(page);
      const sessionCard = electionHomePage.getCommitteeSessionCard(1);
      await expect(electionHomePage.header).toHaveText("Gemeenteraad Test 2022");
      await expect(sessionCard).toContainText("Zitting voorbereiden");
      await electionHomePage.alertLinkToPollingStations.click();

      const pollingStationsPage = new PollingStationListEmptyPgObj(page);
      await pollingStationsPage.importButton.click();
      const importPage = new PollingStationImportPgObj(page);
      await importPage.uploadFile(eml110b.path);
      await importPage.importButton.click();

      const listPage = new PollingStationListPgObj(page);
      await expect(listPage.header).toBeVisible();
      await expect(listPage.alert).toContainText(/Er zijn \d+ stembureaus geïmporteerd/);

      const navBar = new AdminNavBar(page);
      await navBar.getElectionBreadcrumb(eml110a.electionName).click();

      await expect(electionHomePage.header).toBeVisible();
      await expect(sessionCard).toContainText("Klaar voor invoer");
    });
  });

  test.describe("TK HSB election creation", () => {
    test("it creates an election", async ({ adminOne }) => {
      const { page } = adminOne;
      await page.goto("/elections");
      const overviewPage = new ElectionsOverviewPgObj(page);
      await overviewPage.create.click();

      // upload election and check hash
      await uploadElectionAndInputHash(page, eml110a_TK);

      // committee category
      const committeeCategoryPage = new CommitteeCategoryPgObj(page);
      await expect(committeeCategoryPage.header).toBeVisible();
      await committeeCategoryPage.hsb.check();
      await expect(committeeCategoryPage.hsb).toBeChecked();
      await committeeCategoryPage.next.click();

      // select region
      const selectRegionPage = new SelectRegionPgObj(page);
      await expect(selectRegionPage.getHeaderByName("Selecteer de kieskring")).toBeVisible();
      await expect(selectRegionPage.regions).toHaveCount(2);
      await selectRegionPage.clickRegionFromList("2");

      // upload candidates list and check
      await uploadCandidatesAndInputHash(page, eml230b_TK);

      // Now we should be at the check and save page
      const checkAndSavePage = new CheckAndSavePgObj(page);
      await expect(checkAndSavePage.header).toBeVisible();
      await expect(checkAndSavePage.electionName).toContainText("Verkiezing: Tweede Kamer 2025");
      await expect(checkAndSavePage.committeeCategory).toContainText("Type stembureau: Hoofdstembureau");
      await expect(checkAndSavePage.electionLocation).toContainText("Gebiedsaanduiding: 's-Gravenveen");
      await expect(checkAndSavePage.electionDistrict).toContainText("Kieskring: 2 - 's-Gravenveen");
      await expect(checkAndSavePage.numberOfListsAndCandidates).toContainText("3 lijsten en 18 kandidaten");
      const election = await checkAndSavePage.saveElection();

      const electionHomePage = new ElectionHome(page);
      await expect(electionHomePage.header).toHaveText("Tweede Kamer 2025");
      await expect(electionHomePage.getAlertElectionCreated("HSB", "Tweede Kamer 2025")).toBeVisible();

      await new AdminNavBar(page).electionOverviewButton.click();
      await expect(overviewPage.adminHeader).toBeVisible();
      const electionRow = overviewPage.findElectionRowById(election.id);
      await expect(electionRow).toBeVisible();
      await expect(electionRow).toContainText("Tweede Kamer 2025");
      await expect(electionRow).toContainText("HSB 's-Gravenveen");
      await expect(electionRow).toContainText("Klaar voor invoer");
    });
  });

  type CsbVariant = {
    name: string;
    electionDefinition: Eml110a;
    candidateDefinition: Eml230b;
    regionName: string;
    committeeLabel: string;
    subCommittees: string[];
  };

  const csbVariants: CsbVariant[] = [
    {
      name: "GR",
      electionDefinition: eml110a,
      candidateDefinition: eml230b,
      regionName: "Test",
      committeeLabel: "CSB Test",
      subCommittees: ["Test"],
    },
    {
      name: "WS",
      electionDefinition: eml110a_AB,
      candidateDefinition: eml230b_AB,
      regionName: "Rivier en Polder",
      committeeLabel: "CSB Rivier en Polder",
      subCommittees: ["'s-Gravenveen", "Heemdamseburg", "Juinen", "Middelgein"],
    },
  ];

  for (const variant of csbVariants) {
    test.describe(`${variant.name} CSB election creation`, () => {
      test("it creates an election", async ({ adminOne }) => {
        const { page } = adminOne;
        await page.goto("/elections");
        const overviewPage = new ElectionsOverviewPgObj(page);
        await overviewPage.create.click();

        // Upload election definition and check hash.
        await uploadElectionAndInputHash(page, variant.electionDefinition);

        // Pick committee category.
        const committeeCategoryPage = new CommitteeCategoryPgObj(page);
        await expect(committeeCategoryPage.header).toBeVisible();
        await committeeCategoryPage.csb.check();
        await expect(committeeCategoryPage.csb).toBeChecked();
        await committeeCategoryPage.next.click();

        // Upload candidate list and check hash.
        await uploadCandidatesAndInputHash(page, variant.candidateDefinition);

        // Check the election summary before saving.
        const checkAndSavePage = new CheckAndSavePgObj(page);
        await expect(checkAndSavePage.header).toBeVisible();
        await expect(checkAndSavePage.electionName).toContainText(
          `Verkiezing: ${variant.electionDefinition.electionName}`,
        );
        await expect(checkAndSavePage.committeeCategory).toHaveText("Type stembureau: Centraal stembureau");
        await expect(checkAndSavePage.electionLocation).toContainText(`Gebiedsaanduiding: ${variant.regionName}`);
        await expect(checkAndSavePage.numberOfListsAndCandidates).toContainText("3 lijsten en 18 kandidaten");
        await expect(checkAndSavePage.numberOfPollingStations).toBeHidden();
        await expect(checkAndSavePage.countingMethod).toBeHidden();
        await expect(checkAndSavePage.numberOfVoters).toBeHidden();

        // Save the election.
        const election = await checkAndSavePage.saveElection();
        const electionHomePage = new ElectionHome(page);
        await expect(electionHomePage.header).toHaveText(variant.electionDefinition.electionName);
        await expect(
          electionHomePage.getAlertElectionCreated("CSB", variant.electionDefinition.electionName),
        ).toBeVisible();

        // Check the election overview row.
        await new AdminNavBar(page).electionOverviewButton.click();
        await expect(overviewPage.adminHeader).toBeVisible();
        const electionRow = overviewPage.findElectionRowById(election.id);
        await expect(electionRow).toBeVisible();
        await expect(electionRow).toContainText(variant.electionDefinition.electionName);
        await expect(electionRow).toContainText(variant.committeeLabel);
        await expect(electionRow).toContainText("Klaar voor invoer— Zitting CSB");

        await test.step("check a sub committee exists for every GSB", async () => {
          await page.goto(`/elections/${election.id}/status`); // This page is not accessible via the UI at this point, hence the `goto`.
          const statusPage = new ElectionStatus(page);
          await expect(statusPage.notStartedRows).toHaveCount(variant.subCommittees.length);
          await expect(statusPage.notStartedRows).toContainText(variant.subCommittees);
        });
      });
    });
  }

  test.describe("election definition", () => {
    test("it fails on incorrect hash for election definition", async ({ adminOne }) => {
      const { page } = adminOne;
      await page.goto("/elections");
      const overviewPage = new ElectionsOverviewPgObj(page);
      await overviewPage.create.click();

      // Upload election
      const uploadElectionDefinitionPage = new UploadElectionDefinitionPgObj(page);
      await expect(uploadElectionDefinitionPage.header).toBeVisible();
      await uploadElectionDefinitionPage.uploadFile(eml110a.path);

      // Wrong hash
      const checkDefinitionPage = new CheckElectionDefinitionPgObj(page);
      await expect(checkDefinitionPage.hashInput1).toBeFocused();
      await checkDefinitionPage.inputHash("1234", "abcd");
      await expect(checkDefinitionPage.error).toBeVisible();
    });

    test("it succeeds on incorrect case of election definition hash", async ({ adminOne }) => {
      const { page } = adminOne;
      await page.goto("/elections");
      const overviewPage = new ElectionsOverviewPgObj(page);
      await overviewPage.create.click();

      // Upload election
      const uploadElectionDefinitionPage = new UploadElectionDefinitionPgObj(page);
      await expect(uploadElectionDefinitionPage.header).toBeVisible();
      await uploadElectionDefinitionPage.uploadFile(eml110a.path);

      // Correct hash, incorrect case
      const checkDefinitionPage = new CheckElectionDefinitionPgObj(page);
      await expect(checkDefinitionPage.hashInput1).toBeFocused();
      await checkDefinitionPage.inputHashFrom(eml110a.fullHash.map((chunk) => chunk.toUpperCase()));

      const committeeCategoryPage = new CommitteeCategoryPgObj(page);
      await expect(committeeCategoryPage.header).toBeVisible();
    });

    test("it fails on valid, but incorrect file", async ({ adminOne }) => {
      const { page } = adminOne;
      await page.goto("/elections");
      const overviewPage = new ElectionsOverviewPgObj(page);
      await overviewPage.create.click();

      // Incorrect file
      const uploadElectionDefinitionPage = new UploadElectionDefinitionPgObj(page);
      await expect(uploadElectionDefinitionPage.header).toBeVisible();
      await uploadElectionDefinitionPage.uploadFile(eml110b.path);
      await expect(uploadElectionDefinitionPage.invalidFileAlert).toBeVisible();
      await expect(uploadElectionDefinitionPage.invalidFileAlert).toContainText(
        "Het bestand eml110b_test_420_polling_stations.eml.xml bevat geen geldige verkiezingsdefinitie. Kies een bestand met een geldige definitie.",
      );
    });
  });

  test.describe("candidate list", () => {
    test("it fails on incorrect hash for candidate list", async ({ adminOne }) => {
      const { page } = adminOne;
      await page.goto("/elections");
      const overviewPage = new ElectionsOverviewPgObj(page);
      await overviewPage.create.click();

      // upload election and check hash
      await uploadElectionAndInputHash(page);

      // committee category
      const committeeCategoryPage = new CommitteeCategoryPgObj(page);
      await expect(committeeCategoryPage.header).toBeVisible();
      await committeeCategoryPage.next.click();

      // Candidate page
      const uploadCandidateDefinitionPage = new UploadCandidateDefinitionPgObj(page);
      await expect(uploadCandidateDefinitionPage.header).toBeVisible();
      await uploadCandidateDefinitionPage.uploadFile(eml230b.path);

      // Wrong hash
      const checkCandidateDefinitionPage = new CheckCandidateDefinitionPgObj(page);
      await expect(checkCandidateDefinitionPage.header).toBeVisible();
      await checkCandidateDefinitionPage.inputHash("1234", "abcd");
      await expect(checkCandidateDefinitionPage.error).toBeVisible();
    });

    test("it fails on valid, but incorrect file for candidate list", async ({ adminOne }) => {
      const { page } = adminOne;
      await page.goto("/elections");
      const overviewPage = new ElectionsOverviewPgObj(page);
      await overviewPage.create.click();

      // upload election and check hash
      await uploadElectionAndInputHash(page);

      // committee category
      const committeeCategoryPage = new CommitteeCategoryPgObj(page);
      await expect(committeeCategoryPage.header).toBeVisible();
      await committeeCategoryPage.next.click();

      // Candidate page
      const uploadCandidateDefinitionPage = new UploadCandidateDefinitionPgObj(page);
      await expect(uploadCandidateDefinitionPage.header).toBeVisible();
      await uploadCandidateDefinitionPage.uploadFile(eml110b.path);
      await expect(uploadCandidateDefinitionPage.invalidFileAlert).toBeVisible();
      await expect(uploadCandidateDefinitionPage.invalidFileAlert).toContainText(
        "Het bestand eml110b_test_420_polling_stations.eml.xml bevat geen geldige kandidatenlijsten. Kies een bestand met een geldige definitie.",
      );
    });
  });

  test("Clicking abort modal delete button should navigate back to overview page", async ({ adminOne }) => {
    const { page } = adminOne;
    await page.goto("/elections");
    const overviewPage = new ElectionsOverviewPgObj(page);
    await overviewPage.create.click();

    const uploadElectionDefinitionPage = new UploadElectionDefinitionPgObj(page);
    await expect(uploadElectionDefinitionPage.header).toBeVisible();
    await uploadElectionDefinitionPage.uploadFile(eml110a.path);

    const checkDefinitionPage = new CheckElectionDefinitionPgObj(page);
    await expect(checkDefinitionPage.header).toBeVisible();

    // Menu button back to election overview
    const navBarPage = new AdminNavBar(page);
    await navBarPage.electionOverviewButton.click();

    // Abort modal should have stopped navigation
    const abortModal = new AbortModalPgObj(page);
    await expect(abortModal.header).toBeVisible();

    // Click delete, assert we are back at the overview
    await abortModal.deleteButton.click();
    await expect(overviewPage.adminHeader).toBeVisible();
  });

  test.describe("navigation", () => {
    test("after election upload, moving back to election page resets election", async ({ adminOne }) => {
      const { page } = adminOne;
      await page.goto("/elections");
      const overviewPage = new ElectionsOverviewPgObj(page);
      await overviewPage.create.click();

      // upload election and check hash
      await uploadElectionAndInputHash(page);

      // committee category
      const committeeCategoryPage = new CommitteeCategoryPgObj(page);
      await expect(committeeCategoryPage.header).toBeVisible();
      await committeeCategoryPage.next.click();

      // Candidate page
      const uploadCandidateDefinitionPage = new UploadCandidateDefinitionPgObj(page);
      await expect(uploadCandidateDefinitionPage.header).toBeVisible();

      // Back button
      await page.goBack();
      await expect(committeeCategoryPage.header).toBeVisible();
    });

    test("after candidate upload, moving back to candidate page resets candidates", async ({ adminOne }) => {
      const { page } = adminOne;
      await page.goto("/elections");
      const overviewPage = new ElectionsOverviewPgObj(page);
      await overviewPage.create.click();

      // upload election and check hash
      await uploadElectionAndInputHash(page);

      // committee category
      const committeeCategoryPage = new CommitteeCategoryPgObj(page);
      await expect(committeeCategoryPage.header).toBeVisible();
      await committeeCategoryPage.next.click();

      // upload candidates list and check hash
      await uploadCandidatesAndInputHash(page, eml230b);

      // Now we should be at the polling station upload page
      const uploadPollingStationsPage = new UploadPollingStationsFilePgObj(page);
      await expect(uploadPollingStationsPage.header).toBeVisible();

      // Back button
      await page.goBack();

      // We should be back at the candidate page
      const uploadCandidateDefinitionPage = new UploadCandidateDefinitionPgObj(page);
      await expect(uploadCandidateDefinitionPage.header).toBeVisible();
    });

    // upload election and candidates, then go to start and upload new election,
    // use browser back button should redirect back to election
    test("after resetting an election upload, the back button should redirect to the beginning", async ({
      adminOne,
    }) => {
      const { page } = adminOne;
      await page.goto("/elections");
      const overviewPage = new ElectionsOverviewPgObj(page);
      await overviewPage.create.click();

      // upload election and check hash
      await uploadElectionAndInputHash(page);

      // committee category
      const committeeCategoryPage = new CommitteeCategoryPgObj(page);
      await expect(committeeCategoryPage.header).toBeVisible();
      await committeeCategoryPage.next.click();

      // upload candidates list and check hash
      await uploadCandidatesAndInputHash(page, eml230b);

      // Now we should be at the polling station upload page
      const uploadPollingStationsPage = new UploadPollingStationsFilePgObj(page);
      await expect(uploadPollingStationsPage.header).toBeVisible();

      // Now upload a new election
      const uploadElectionDefinitionPage = new UploadElectionDefinitionPgObj(page);
      await page.goto("/elections/create");
      await expect(uploadElectionDefinitionPage.header).toBeVisible();
      await uploadElectionDefinitionPage.uploadFile(eml110a.path);

      // Back button
      await page.goBack();
      await expect(uploadElectionDefinitionPage.header).toBeVisible();
    });

    test("after the successful creation of new election, the back button should redirect to the beginning", async ({
      adminOne,
    }) => {
      const { page } = adminOne;
      await page.goto("/elections");
      const overviewPage = new ElectionsOverviewPgObj(page);
      await overviewPage.create.click();

      // upload election and check hash
      await uploadElectionAndInputHash(page);

      // committee category
      const committeeCategoryPage = new CommitteeCategoryPgObj(page);
      await expect(committeeCategoryPage.header).toBeVisible();
      await committeeCategoryPage.next.click();

      // upload candidates list and check hash
      await uploadCandidatesAndInputHash(page, eml230b);

      // upload polling stations
      await uploadPollingStations(page);

      // Counting method page
      const countingMethodPage = new CountingMethodTypePgObj(page);
      await expect(countingMethodPage.getHeader("Test")).toBeVisible();
      await countingMethodPage.cso.check();
      await countingMethodPage.next.click();

      // Number of voters page
      const numberOfVotersPage = new NumberOfVotersPgObj(page);
      await expect(numberOfVotersPage.header).toBeVisible();
      await numberOfVotersPage.next.click();

      // Now we should be at the check and save page
      const checkAndSavePage = new CheckAndSavePgObj(page);
      await expect(checkAndSavePage.header).toBeVisible();
      await checkAndSavePage.save.click();

      const electionHomePage = new ElectionHome(page);
      await expect(electionHomePage.header).toHaveText("Gemeenteraad Test 2022");

      // Back button
      await page.goBack();

      // We should be at the election upload page, not the check-and-save
      const uploadElectionDefinitionPage = new UploadElectionDefinitionPgObj(page);
      await expect(uploadElectionDefinitionPage.header).toBeVisible();
    });
  });

  test.describe("polling stations", () => {
    test("it accepts a polling station file with maxvotes 0", async ({ adminOne }) => {
      const { page } = adminOne;
      await page.goto("/elections");
      const overviewPage = new ElectionsOverviewPgObj(page);
      await overviewPage.create.click();

      await uploadElectionAndInputHash(page);

      const committeeCategoryPage = new CommitteeCategoryPgObj(page);
      await expect(committeeCategoryPage.header).toBeVisible();
      await committeeCategoryPage.next.click();

      await uploadCandidatesAndInputHash(page, eml230b);

      await uploadPollingStations(page, eml110b_zero_voters);

      const countingMethodPage = new CountingMethodTypePgObj(page);
      await expect(countingMethodPage.getHeader("Test")).toBeVisible();
      await countingMethodPage.cso.check();
      await countingMethodPage.next.click();

      const numberOfVotersPage = new NumberOfVotersPgObj(page);
      await expect(numberOfVotersPage.header).toBeVisible();
      await expect(numberOfVotersPage.input).toHaveValue("");
      await numberOfVotersPage.input.fill("45678");
      await numberOfVotersPage.next.click();

      const checkAndSavePage = new CheckAndSavePgObj(page);
      await expect(checkAndSavePage.header).toBeVisible();
      await expect(checkAndSavePage.numberOfVoters).toContainText("45.678");

      await checkAndSavePage.saveElection();

      const electionHomePage = new ElectionHome(page);
      await expect(electionHomePage.header).toHaveText("Gemeenteraad Test 2022");
      await expect(electionHomePage.getAlertElectionCreated("GSB", "Gemeenteraad Test 2022")).toBeVisible();
    });

    test("it fails on valid, but incorrect polling station file", async ({ adminOne }) => {
      const { page } = adminOne;
      await page.goto("/elections");
      const overviewPage = new ElectionsOverviewPgObj(page);
      await overviewPage.create.click();

      // upload election and check hash
      await uploadElectionAndInputHash(page);

      // committee category
      const committeeCategoryPage = new CommitteeCategoryPgObj(page);
      await expect(committeeCategoryPage.header).toBeVisible();
      await committeeCategoryPage.next.click();

      // upload candidates list and check hash
      await uploadCandidatesAndInputHash(page, eml230b);

      // upload wrong file
      const uploadPollingStationsPage = new UploadPollingStationsFilePgObj(page);
      await expect(uploadPollingStationsPage.header).toBeVisible();
      await uploadPollingStationsPage.uploadFile(eml110a.path);
      await expect(uploadPollingStationsPage.fieldset).toContainText(eml110a.filename);
      await expect(uploadPollingStationsPage.invalidFileAlert).toBeVisible();
      await expect(uploadPollingStationsPage.invalidFileAlert).toContainText(
        "Het bestand eml110a_test.eml.xml bevat geen geldige lijst met stembureaus. Kies een ander bestand.",
      );
    });
  });
});
