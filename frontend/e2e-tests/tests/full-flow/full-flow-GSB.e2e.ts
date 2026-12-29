/* eslint-disable playwright/no-conditional-in-test, playwright/no-conditional-expect */
import { stat } from "node:fs/promises";
import { expect, request } from "@playwright/test";
import {
  apiLogout,
  createUser,
  firstLogin,
  getTestPassword,
} from "e2e-tests/helpers-utils/api-helpers/user-api-helpers";
import {
  createInvestigation,
  fillCandidatesListPages,
  fillDataEntryPagesAndSave,
  logout,
  uploadCandidatesAndInputHash,
  uploadElectionAndInputHash,
  uploadPollingStations,
} from "e2e-tests/helpers-utils/e2e-test-browser-helpers";
import { AccountSetupPgObj } from "e2e-tests/page-objects/authentication/AccountSetupPgObj";
import { LoginPgObj } from "e2e-tests/page-objects/authentication/LoginPgObj";
import { CandidatesListPage } from "e2e-tests/page-objects/data_entry/CandidatesListPgObj";
import { CheckAndSavePage } from "e2e-tests/page-objects/data_entry/CheckAndSavePgObj";
import { DataEntryHomePage } from "e2e-tests/page-objects/data_entry/DataEntryHomePgObj";
import { DifferencesPage } from "e2e-tests/page-objects/data_entry/DifferencesPgObj";
import { ExtraInvestigationPage } from "e2e-tests/page-objects/data_entry/ExtraInvestigationPgObj";
import { ProgressList } from "e2e-tests/page-objects/data_entry/ProgressListPgObj";
import { VotersAndVotesPage } from "e2e-tests/page-objects/data_entry/VotersAndVotesPgObj";
import { CheckAndSavePgObj } from "e2e-tests/page-objects/election/create/CheckAndSavePgObj";
import { CommitteeCategoryPgObj } from "e2e-tests/page-objects/election/create/CommitteeCategoryPgObj";
import { CountingMethodTypePgObj } from "e2e-tests/page-objects/election/create/CountingMethodTypePgObj";
import { NumberOfVotersPgObj } from "e2e-tests/page-objects/election/create/NumberOfVotersPgObj";
import { SelectRegionPgObj } from "e2e-tests/page-objects/election/create/SelectRegionPgObj";
import { ElectionDetailsPgObj } from "e2e-tests/page-objects/election/ElectionDetailsPgObj";
import { ElectionHome } from "e2e-tests/page-objects/election/ElectionHomePgObj";
import { ElectionReport } from "e2e-tests/page-objects/election/ElectionReportPgObj";
import { ElectionStatus } from "e2e-tests/page-objects/election/ElectionStatusPgObj";
import { ElectionsOverviewPgObj } from "e2e-tests/page-objects/election/ElectionsOverviewPgObj";
import { FinishDataEntry } from "e2e-tests/page-objects/election/FinishDataEntryPgObj";
import { AddInvestigationPgObj } from "e2e-tests/page-objects/investigations/AddInvestigationPgObj";
import { InvestigationFindingsPgObj } from "e2e-tests/page-objects/investigations/InvestigationFindingsPgObj";
import { InvestigationOverviewPgObj } from "e2e-tests/page-objects/investigations/InvestigationOverviewPgObj";
import { AdminNavBar } from "e2e-tests/page-objects/nav_bar/AdminNavBarPgObj";
import { UserInfoTopBar } from "e2e-tests/page-objects/nav_bar/UserInfoTopBarPgObj";
import { PollingStationFormPgObj } from "e2e-tests/page-objects/polling_station/PollingStationFormPgObj";
import { PollingStationListPgObj } from "e2e-tests/page-objects/polling_station/PollingStationListPgObj";
import { UserCreateDetailsPgObj } from "e2e-tests/page-objects/users/UserCreateDetailsPgObj";
import { UserCreateElectionPgObj } from "e2e-tests/page-objects/users/UserCreateElectionPgObj";
import { UserCreateRolePgObj } from "e2e-tests/page-objects/users/UserCreateRolePgObj";
import { UserCreateTypePgObj } from "e2e-tests/page-objects/users/UserCreateTypePgObj";
import { UserListPgObj } from "e2e-tests/page-objects/users/UserListPgObj";
import {
  type Eml110a,
  type Eml230b,
  eml110a,
  eml110a_AB,
  eml110a_PS1,
  eml110a_PS2,
  eml110a_TK,
  eml110b_single,
  eml230b,
  eml230b_AB,
  eml230b_PS1,
  eml230b_PS2,
  eml230b_TK_district_2,
} from "e2e-tests/test-data/eml-files";
import {
  checksAndCorrectionsDataEntryDSO,
  checksAndCorrectionsWithVoterCardCountDataEntryDSO,
  noChecksAndCorrectionsWithVoterCardCountDataEntryDSO,
  noRecountNoDifferencesDataEntry,
  noRecountNoDifferencesWithVoterCardCountDataEntry,
} from "e2e-tests/test-data/request-response-templates";
import type { TestUser } from "e2e-tests/test-data/users";
import type { Results, VoteCountingMethod } from "@/types/generated/openapi";
import { test } from "../../fixtures";

const dateTimePattern = /\d{8}-\d{6}/;
type TestVariant = {
  name: string;
  electionDefinition: Eml110a;
  candidateDefinition: Eml230b;
  countingMethod: VoteCountingMethod;
  regionNumber?: string;
  regionName: string;
  electionName: string;
  filename: string;
  corrigendumFilename: RegExp;
  dataEntry: Exclude<Results, { model: "GSB" } | { model: "BSB" }>;
};

const variants: TestVariant[] = [
  {
    name: "GR-CSO",
    electionDefinition: eml110a,
    candidateDefinition: eml230b,
    countingMethod: "CSO",
    regionName: "Test",
    electionName: "Gemeenteraad Test 2022",
    filename: "gr2022_test_gemeente_test",
    corrigendumFilename: /Model_Na14-2_GR2022_Stembureau_\d+_Bijlage_1.pdf/,
    dataEntry: noRecountNoDifferencesDataEntry,
  },
  {
    name: "GR-DSO",
    electionDefinition: eml110a,
    candidateDefinition: eml230b,
    countingMethod: "DSO",
    regionName: "Test",
    electionName: "Gemeenteraad Test 2022",
    filename: "gr2022_test_gemeente_test",
    corrigendumFilename: /Model_Na14-1_versie_2_GR2022_Stembureau_\d+.pdf/,
    dataEntry: checksAndCorrectionsDataEntryDSO,
  },
  {
    name: "WS-CSO",
    electionDefinition: eml110a_AB,
    candidateDefinition: eml230b_AB,
    countingMethod: "CSO",
    regionNumber: "0123",
    regionName: "Heemdamseburg",
    electionName: "Waterschap Rivier en Polder 2023",
    filename: "ab2023_rivierenpolder_gemeente_heemdamseburg",
    corrigendumFilename: /Model_Na14-2_AB2023_Stembureau_\d+_Bijlage_1.pdf/,
    dataEntry: noRecountNoDifferencesWithVoterCardCountDataEntry,
  },
  {
    name: "WS-DSO",
    electionDefinition: eml110a_AB,
    candidateDefinition: eml230b_AB,
    countingMethod: "DSO",
    regionNumber: "0126",
    regionName: "'s-Gravenveen",
    electionName: "Waterschap Rivier en Polder 2023",
    filename: "ab2023_rivierenpolder_gemeente_s-gravenveen",
    corrigendumFilename: /Model_Na14-1_versie_2_AB2023_Stembureau_\d+.pdf/,
    dataEntry: checksAndCorrectionsWithVoterCardCountDataEntryDSO,
  },
  {
    name: "PS1-CSO",
    electionDefinition: eml110a_PS1,
    candidateDefinition: eml230b_PS1,
    countingMethod: "CSO",
    regionNumber: "0124",
    regionName: "Juinen",
    electionName: "Provinciale Staten Oost-Holland 2023",
    filename: "ps2023_oostholland_gemeente_juinen",
    corrigendumFilename: /Model_Na14-2_PS2023_Stembureau_\d+_Bijlage_1.pdf/,
    dataEntry: noRecountNoDifferencesWithVoterCardCountDataEntry,
  },
  {
    name: "PS2-DSO",
    electionDefinition: eml110a_PS2,
    candidateDefinition: eml230b_PS2,
    countingMethod: "DSO",
    regionNumber: "0125",
    regionName: "Middelgein",
    electionName: "Provinciale Staten Zuid-Brabant 2023",
    filename: "ps2023_zuidbrabant_gemeente_middelgein",
    corrigendumFilename: /Model_Na14-1_versie_2_PS2023_Stembureau_\d+.pdf/,
    dataEntry: noChecksAndCorrectionsWithVoterCardCountDataEntryDSO,
  },
  {
    name: "TK-CSO",
    electionDefinition: eml110a_TK,
    candidateDefinition: eml230b_TK_district_2,
    countingMethod: "CSO",
    regionNumber: "0126",
    regionName: "'s-Gravenveen",
    electionName: "Tweede Kamer 2025",
    filename: "tk2025_gemeente_s-gravenveen",
    corrigendumFilename: /Model_Na14-2_TK2025_Stembureau_\d+_Bijlage_1.pdf/,
    dataEntry: noRecountNoDifferencesWithVoterCardCountDataEntry,
  },
  {
    name: "TK-DSO",
    electionDefinition: eml110a_TK,
    candidateDefinition: eml230b_TK_district_2,
    countingMethod: "DSO",
    regionNumber: "0125",
    regionName: "Middelgein",
    electionName: "Tweede Kamer 2025",
    filename: "tk2025_gemeente_middelgein",
    corrigendumFilename: /Model_Na14-1_versie_2_TK2025_Stembureau_\d+.pdf/,
    dataEntry: noChecksAndCorrectionsWithVoterCardCountDataEntryDSO,
  },
];

const investigations = [
  {
    number: "1",
    name: "Stadhuis",
    reason: "Reden",
    findings: "Probleem",
    correctedResults: true,
    alertDescription: "Laat het corrigendum door 2 invoerders invoeren in Abacus.",
  },
  {
    number: "2",
    name: "Basisschool de Regenboog",
    reason: "Reden",
    findings: "Geen probleem",
    correctedResults: false,
    alertDescription: "",
  },
  {
    number: "5",
    name: "Sportfondsenbad",
    reason: "Stembureau vergeten te importeren",
    findings: "Stembureau toegevoegd en ingevoerd",
    correctedResults: true,
    alertDescription: "Laat het corrigendum door 2 invoerders invoeren in Abacus.",
  },
];

for (const variant of variants) {
  test.describe(`full flow ${variant.name}`, () => {
    test.describe.configure({ mode: "serial" });

    // Note: Do not use the randomSuffix in test titles. You cannot interpolate a non-static value.
    // Using the randomSuffix in test titles will result in those tests being executed last.
    const randomSuffix = Date.now();

    const adminUser: TestUser = {
      username: `admin1-${variant.name}-${randomSuffix}`,
      fullname: `full flow admin1 ${variant.name}`,
      role: "administrator",
    };

    const coordinatorUser: TestUser = {
      username: `coordinator1-${variant.name}-${randomSuffix}`,
      fullname: `full flow coordinator1 ${variant.name}`,
      role: "coordinator_gsb",
    };

    const typistUsers: TestUser[] = [
      {
        username: `typist1-${variant.name}-${randomSuffix}`,
        fullname: `full flow typist1 ${variant.name}`,
        role: "typist_gsb",
      },
      {
        username: `typist2-${variant.name}-${randomSuffix}`,
        fullname: `full flow typist2 ${variant.name}`,
        role: "typist_gsb",
      },
    ];

    let electionId: number | null = null;

    test("create and complete admin user account", async ({ adminOne }) => {
      const { request: adminOneContext } = adminOne;

      await createUser(adminOneContext, adminUser);

      const newAdminContext = await request.newContext();
      await firstLogin(newAdminContext, adminUser);
      const logoutResponse = await apiLogout(newAdminContext);
      expect(logoutResponse.status()).toBe(204);
    });

    test("create GSB election and a new polling station", async ({ page }) => {
      await page.goto("/account/login");

      const loginPage = new LoginPgObj(page);
      await loginPage.login(adminUser.username, getTestPassword(adminUser.username));

      const electionsOverviewPage = new ElectionsOverviewPgObj(page);
      await electionsOverviewPage.create.click();

      await uploadElectionAndInputHash(page, variant.electionDefinition);

      const committeeCategoryPage = new CommitteeCategoryPgObj(page);
      await expect(committeeCategoryPage.header).toBeVisible();
      await expect(committeeCategoryPage.gsb).toBeChecked();
      await committeeCategoryPage.next.click();

      if (variant.regionNumber) {
        const selectRegionPage = new SelectRegionPgObj(page);
        await expect(selectRegionPage.getHeaderByName("Selecteer het gemeentelijk stembureau")).toBeVisible();
        await expect(selectRegionPage.regions).toHaveCount(4);
        await selectRegionPage.clickRegionFromList(variant.regionNumber);
      }

      await uploadCandidatesAndInputHash(page, variant.candidateDefinition);

      await uploadPollingStations(page, `Importeer stembureaus gemeente ${variant.regionName}`, eml110b_single);

      const countingMethodPage = new CountingMethodTypePgObj(page);
      await expect(countingMethodPage.getHeader(variant.regionName)).toBeVisible();
      await expect(countingMethodPage.cso).not.toBeChecked();
      await expect(countingMethodPage.dso).not.toBeChecked();
      if (variant.countingMethod === "CSO") {
        await countingMethodPage.cso.check();
      } else {
        await countingMethodPage.dso.check();
      }
      await countingMethodPage.next.click();

      const numberOfVotersPage = new NumberOfVotersPgObj(page);
      await expect(numberOfVotersPage.getHeaderByName("Hoeveel kiesgerechtigden telt het GSB?")).toBeVisible();
      await expect(numberOfVotersPage.input).toHaveValue("612694"); // value comes from eml110b
      await numberOfVotersPage.input.fill("61269");
      await numberOfVotersPage.next.click();

      const checkAndSavePage = new CheckAndSavePgObj(page);
      await expect(checkAndSavePage.header).toBeVisible();
      await expect(checkAndSavePage.electionName).toHaveText(`Verkiezing: ${variant.electionName}`);
      await expect(checkAndSavePage.committeeCategory).toHaveText("Type stembureau: Gemeentelijk stembureau");
      await expect(checkAndSavePage.areaDesignation).toHaveText(`Gebiedsaanduiding: ${variant.regionName}`);
      if (variant.candidateDefinition.electionDistrict) {
        await expect(checkAndSavePage.electionDistrict).toHaveText(
          `Kieskring: ${variant.candidateDefinition.electionDistrict}`,
        );
      }
      await expect(checkAndSavePage.numberOfVoters).toHaveText("61.269 kiesgerechtigden");
      const election = await checkAndSavePage.saveElection();

      electionId = election.id;

      const electionHomePage = new ElectionHome(page);
      await expect(electionHomePage.header).toHaveText(variant.electionName);
      await expect(electionHomePage.getAlertElectionCreated("GSB", variant.electionName)).toBeVisible();
      const sessionCard = electionHomePage.getCommitteeSessionCard(1);
      await expect(sessionCard).toContainText("Eerste zitting — Klaar voor invoer");

      await electionHomePage.pollingStationsRow.click();
      const pollingStationListPage = new PollingStationListPgObj(page);
      await expect(pollingStationListPage.header).toBeVisible();
      await pollingStationListPage.createPollingStation.click();

      const form = new PollingStationFormPgObj(page);
      await form.fillIn({ number: 2, name: "Basisschool de Regenboog" });
      await form.create.click();
      await expect(pollingStationListPage.alert).toHaveText("Stembureau 2 (Basisschool de Regenboog) toegevoegd");

      await logout(page);
    });

    test("create coordinator user account", async ({ page }) => {
      await page.goto("/account/login");

      const loginPage = new LoginPgObj(page);
      await loginPage.login(adminUser.username, getTestPassword(adminUser.username));

      const userInfoTopBar = new UserInfoTopBar(page);
      await expect(userInfoTopBar.username).toHaveText(adminUser.fullname);

      const adminNavBar = new AdminNavBar(page);
      await adminNavBar.users.click();

      const userListPgObj = new UserListPgObj(page);
      await userListPgObj.create.click();

      const userCreateRolePgObj = new UserCreateRolePgObj(page);
      await userCreateRolePgObj.coordinator.click();
      await userCreateRolePgObj.continue.click();

      const userCreateElectionPgObj = new UserCreateElectionPgObj(page);
      await userCreateElectionPgObj.gsb.click();
      await userCreateElectionPgObj.continue.click();

      const userCreateDetailsPgObj = new UserCreateDetailsPgObj(page);
      await userCreateDetailsPgObj.createNamedUser(
        coordinatorUser.username,
        coordinatorUser.fullname,
        getTestPassword(coordinatorUser.username, "Temp"),
      );

      await expect(userListPgObj.alert).toContainText(
        `${coordinatorUser.username} is toegevoegd met de rol Coördinator`,
      );

      await logout(page);
    });

    test("complete coordinator user account", async ({ page }) => {
      await page.goto("/account/login");
      const loginPage = new LoginPgObj(page);
      await loginPage.login(coordinatorUser.username, getTestPassword(coordinatorUser.username, "Temp"));

      const password = getTestPassword(coordinatorUser.username);
      const accountSetupPage = new AccountSetupPgObj(page);
      await accountSetupPage.password.fill(password);
      await accountSetupPage.passwordRepeat.fill(password);
      await accountSetupPage.saveBtn.click();

      const overviewPage = new ElectionsOverviewPgObj(page);
      await expect(overviewPage.alertAccountSetup).toBeVisible();

      await logout(page);
    });

    test("create typist user accounts", async ({ page }) => {
      await page.goto("/account/login");

      const loginPage = new LoginPgObj(page);
      await loginPage.login(adminUser.username, getTestPassword(adminUser.username));

      const userInfoTopBar = new UserInfoTopBar(page);
      await expect(userInfoTopBar.username).toHaveText(adminUser.fullname);

      for (const typist of typistUsers) {
        const adminNavBar = new AdminNavBar(page);
        await adminNavBar.users.click();

        const userListPgObj = new UserListPgObj(page);
        await userListPgObj.create.click();

        const userCreateRolePgObj = new UserCreateRolePgObj(page);
        await userCreateRolePgObj.typist.click();
        await userCreateRolePgObj.continue.click();

        const userCreateElectionPgObj = new UserCreateElectionPgObj(page);
        await userCreateElectionPgObj.gsb.click();
        await userCreateElectionPgObj.continue.click();

        const userCreateTypePgObj = new UserCreateTypePgObj(page);
        await userCreateTypePgObj.continue.click();

        const userCreateDetailsPgObj = new UserCreateDetailsPgObj(page);
        await userCreateDetailsPgObj.createNamedUser(typist.username, typist.fullname, typist.username.repeat(3));
        await expect(userListPgObj.alert).toContainText(`${typist.username} is toegevoegd met de rol Invoerder`);
      }
      await logout(page);
    });

    test("start data entry", async ({ page }) => {
      await page.goto("/account/login");

      const loginPage = new LoginPgObj(page);
      await loginPage.login(coordinatorUser.username, getTestPassword(coordinatorUser.username));

      const overviewPage = new ElectionsOverviewPgObj(page);
      await expect(overviewPage.header).toBeVisible();
      await overviewPage.findElectionRowById(electionId!).click();

      const electionHome = new ElectionHome(page);
      await expect(electionHome.header).toHaveText(variant.electionName);
      await expect(electionHome.getCommitteeSessionCard(1)).toContainText("Eerste zitting");
      await electionHome.detailsButton.click();

      const electionDetails = new ElectionDetailsPgObj(page);
      await expect(electionDetails.header).toHaveText(`Gemeentelijk stembureau ${variant.regionName}`);
      await electionDetails.fillForm("Pannerdam", "18-03-2026", "21:34");

      await expect(electionHome.header).toContainText(variant.electionName);
      await expect(page.getByText("Begon op 18 maart 2026 om 21:34")).toBeVisible();
      await electionHome.startButton.click();

      const electionStatus = new ElectionStatus(page);
      await expect(electionStatus.header).toContainText("Eerste zitting");

      await logout(page);
    });

    for (const typist of typistUsers) {
      test(`complete user account for ${typist.fullname}`, async ({ page }) => {
        await page.goto("/account/login");
        const loginPage = new LoginPgObj(page);
        await loginPage.login(typist.username, typist.username.repeat(3));

        const password = getTestPassword(typist.username);
        const accountSetupPage = new AccountSetupPgObj(page);
        await accountSetupPage.password.fill(password);
        await accountSetupPage.passwordRepeat.fill(password);
        await accountSetupPage.saveBtn.click();

        const overviewPage = new ElectionsOverviewPgObj(page);
        await expect(overviewPage.alertAccountSetup).toBeVisible();

        await logout(page);
      });
    }

    for (const station of [
      { number: "1", name: "Stadhuis" },
      { number: "2", name: "Basisschool de Regenboog" },
    ]) {
      test(`first data entry ${station.name}`, async ({ page }) => {
        await page.goto("/account/login");

        const firstTypist = typistUsers[0]!;
        const loginPage = new LoginPgObj(page);
        const password = getTestPassword(firstTypist.username);
        await loginPage.login(firstTypist.username, password);

        const overviewPage = new ElectionsOverviewPgObj(page);
        await expect(overviewPage.header).toBeVisible();
        await overviewPage.findElectionRowById(electionId!).click();

        const dataEntryHomePage = new DataEntryHomePage(page);
        await expect(dataEntryHomePage.fieldset).toBeVisible();
        await dataEntryHomePage.number.fill(station.number);
        await expect(dataEntryHomePage.feedback).toContainText(station.name);
        await dataEntryHomePage.start.click();

        await fillDataEntryPagesAndSave(page, variant.dataEntry);
        await expect(dataEntryHomePage.alertDataEntrySaved).toBeVisible();

        await logout(page);
      });

      test(`second data entry ${station.name}`, async ({ page }) => {
        await page.goto("/account/login");

        const secondTypist = typistUsers[1]!;
        const loginPage = new LoginPgObj(page);
        await loginPage.login(secondTypist.username, getTestPassword(secondTypist.username));

        const overviewPage = new ElectionsOverviewPgObj(page);
        await expect(overviewPage.header).toBeVisible();
        await overviewPage.findElectionRowById(electionId!).click();

        const dataEntryHomePage = new DataEntryHomePage(page);
        await expect(dataEntryHomePage.fieldset).toBeVisible();
        await dataEntryHomePage.number.fill(station.number);
        await expect(dataEntryHomePage.feedback).toContainText(station.name);
        await dataEntryHomePage.start.click();

        await fillDataEntryPagesAndSave(page, variant.dataEntry);
        await expect(dataEntryHomePage.alertDataEntrySaved).toBeVisible();

        await logout(page);
      });
    }

    test("finish first session and download results", async ({ page }) => {
      await page.goto("/account/login");

      const loginPage = new LoginPgObj(page);
      await loginPage.login(coordinatorUser.username, getTestPassword(coordinatorUser.username));

      const overviewPage = new ElectionsOverviewPgObj(page);
      await expect(overviewPage.header).toBeVisible();
      await overviewPage.findElectionRowById(electionId!).click();

      const electionHomePage = new ElectionHome(page);
      await expect(electionHomePage.header).toHaveText(variant.electionName);
      await electionHomePage.statusButton.click();

      const electionStatusPage = new ElectionStatus(page);
      await electionStatusPage.finish.click();

      const finishDataEntryPage = new FinishDataEntry(page);
      await finishDataEntryPage.finishDataEntry.click();

      const electionReportPage = new ElectionReport(page);
      const downloadPromise = page.waitForEvent("download");
      await electionReportPage.downloadFirstSessionZip.click();
      const download = await downloadPromise;
      expect(download.suggestedFilename()).toMatch(
        new RegExp(`definitieve-documenten_${variant.filename}-${dateTimePattern.source}.zip`),
      );
      expect((await stat(await download.path())).size).toBeGreaterThan(1024);

      await logout(page);
    });

    test("create new committee session", async ({ page }) => {
      await page.goto("/account/login");

      const loginPage = new LoginPgObj(page);
      await loginPage.login(coordinatorUser.username, getTestPassword(coordinatorUser.username));

      const overviewPage = new ElectionsOverviewPgObj(page);
      await expect(overviewPage.header).toBeVisible();
      await overviewPage.findElectionRowById(electionId!).click();

      const electionHome = new ElectionHome(page);
      await expect(electionHome.header).toHaveText(variant.electionName);
      await electionHome.newSessionButton.click();
      await electionHome.newSessionModalConfirmButton.click();
      await expect(electionHome.getCommitteeSessionCard(2)).toContainText("Tweede zitting");
      await electionHome.detailsButton.click();

      const electionDetails = new ElectionDetailsPgObj(page);
      await expect(electionDetails.header).toHaveText(`Gemeentelijk stembureau ${variant.regionName}`);
      await electionDetails.fillForm("Pannerdam", "18-03-2026", "21:34");
      await expect(electionHome.header).toContainText(variant.electionName);
      await expect(electionHome.getCommitteeSessionCard(2)).toContainText("Begon op 18 maart 2026 om 21:34");

      await logout(page);
    });

    test("download inlegvel", async ({ page }) => {
      await page.goto("/account/login");

      const loginPage = new LoginPgObj(page);
      await loginPage.login(coordinatorUser.username, getTestPassword(coordinatorUser.username));

      const overviewPage = new ElectionsOverviewPgObj(page);
      await expect(overviewPage.header).toBeVisible();
      await overviewPage.findElectionRowById(electionId!).click();

      const electionHomePage = new ElectionHome(page);
      await expect(electionHomePage.header).toHaveText(variant.electionName);

      const downloadPromise = page.waitForEvent("download");
      if (variant.countingMethod === "CSO") {
        await electionHomePage.downloadNa31_2Inlegvel.click();
      } else {
        await electionHomePage.downloadNa31_1Inlegvel.click();
      }
      const download = await downloadPromise;

      const expectedFilename =
        variant.countingMethod === "CSO" ? "Model_Na_31_2_Inlegvel.pdf" : "Model_Na_31_1_Inlegvel.pdf";
      expect(download.suggestedFilename()).toBe(expectedFilename);
      expect((await stat(await download.path())).size).toBeGreaterThan(1024);

      await logout(page);
    });

    test("add missing polling station", async ({ page }) => {
      await page.goto("/account/login");

      const loginPage = new LoginPgObj(page);
      await loginPage.login(coordinatorUser.username, getTestPassword(coordinatorUser.username));

      const overviewPage = new ElectionsOverviewPgObj(page);
      await expect(overviewPage.header).toBeVisible();
      await overviewPage.findElectionRowById(electionId!).click();

      const electionHome = new ElectionHome(page);
      await expect(electionHome.header).toHaveText(variant.electionName);
      await electionHome.investigationsOverviewButton.click();

      const investigationsOverviewPage = new InvestigationOverviewPgObj(page);
      await expect(investigationsOverviewPage.header).toHaveText("Onderzoeken in tweede zitting");
      await investigationsOverviewPage.addInvestigationButton.click();

      const addInvestigationPage = new AddInvestigationPgObj(page);
      await expect(addInvestigationPage.header).toBeVisible();
      await addInvestigationPage.addPollingStation.click();

      const form = new PollingStationFormPgObj(page);
      await form.fillIn({
        number: 5,
        name: "Sportfondsenbad",
      });
      await form.create.click();

      const pollingStationListPage = new PollingStationListPgObj(page);
      await expect(pollingStationListPage.alert).toHaveText("Stembureau 5 (Sportfondsenbad) toegevoegd");

      await logout(page);
    });

    for (const station of investigations) {
      test(`create investigation for ${station.name}`, async ({ page }) => {
        await page.goto("/account/login");

        const loginPage = new LoginPgObj(page);
        await loginPage.login(coordinatorUser.username, getTestPassword(coordinatorUser.username));

        const overviewPage = new ElectionsOverviewPgObj(page);
        await expect(overviewPage.header).toBeVisible();
        await overviewPage.findElectionRowById(electionId!).click();

        const electionHome = new ElectionHome(page);
        await electionHome.investigationsOverviewButton.click();

        await createInvestigation(page, station.name, station.reason, variant.corrigendumFilename);
        const investigationsOverviewPage = new InvestigationOverviewPgObj(page);
        await expect(investigationsOverviewPage.alert).toHaveText(
          `Onderzoek voor stembureau ${station.number} (${station.name}) toegevoegd`,
        );

        await logout(page);
      });
    }

    test("start data entry of corrected results", async ({ page }) => {
      await page.goto("/account/login");

      const loginPage = new LoginPgObj(page);
      await loginPage.login(coordinatorUser.username, getTestPassword(coordinatorUser.username));

      const overviewPage = new ElectionsOverviewPgObj(page);
      await expect(overviewPage.header).toBeVisible();
      await overviewPage.findElectionRowById(electionId!).click();

      const electionHome = new ElectionHome(page);
      await expect(electionHome.header).toHaveText(variant.electionName);
      await electionHome.startDataEntryButton.click();

      const electionStatus = new ElectionStatus(page);
      await expect(electionStatus.header).toContainText("Tweede zitting");

      await logout(page);
    });

    for (const station of investigations) {
      test(`finish investigation for ${station.name}`, async ({ page }) => {
        await page.goto("/account/login");

        const loginPage = new LoginPgObj(page);
        await loginPage.login(coordinatorUser.username, getTestPassword(coordinatorUser.username));

        const overviewPage = new ElectionsOverviewPgObj(page);
        await expect(overviewPage.header).toBeVisible();
        await overviewPage.findElectionRowById(electionId!).click();

        const electionHome = new ElectionHome(page);
        await expect(electionHome.header).toHaveText(variant.electionName);
        await electionHome.investigationsOverviewButton.click();

        const investigationsOverviewPage = new InvestigationOverviewPgObj(page);
        await expect(investigationsOverviewPage.header).toHaveText("Onderzoeken in tweede zitting");
        await investigationsOverviewPage.getInvestigationEditButtonByPollingStationId(station.number).click();

        const investigationsFindingsPage = new InvestigationFindingsPgObj(page);
        await expect(investigationsFindingsPage.header).toBeVisible();
        await investigationsFindingsPage.findingsField.fill(station.findings);
        await investigationsFindingsPage.setCorrectedResults(station.correctedResults);
        await investigationsFindingsPage.save.click();

        await expect(investigationsOverviewPage.alert).toHaveText(
          `Onderzoek voor stembureau ${station.number} (${station.name}) aangepast${station.alertDescription}`,
        );

        await logout(page);
      });
    }

    for (const user of typistUsers) {
      test(`corrected data entry with ${user.fullname}`, async ({ page }) => {
        await page.goto("/account/login");

        const loginPage = new LoginPgObj(page);
        await loginPage.login(user.username, getTestPassword(user.username));

        const overviewPage = new ElectionsOverviewPgObj(page);
        await expect(overviewPage.header).toBeVisible();
        await overviewPage.findElectionRowById(electionId!).click();

        const dataEntryHomePage = new DataEntryHomePage(page);
        await expect(dataEntryHomePage.fieldset).toBeVisible();
        await dataEntryHomePage.number.fill("1");
        await expect(dataEntryHomePage.feedback).toContainText("Stadhuis");
        await dataEntryHomePage.start.click();

        const extraInvestigationPage = new ExtraInvestigationPage(page);
        await extraInvestigationPage.next.click();

        const differencesPage = new DifferencesPage(page);
        await differencesPage.admittedVotersEqualsVotesCastCheckbox.check();
        await differencesPage.next.click();

        const progressList = new ProgressList(page);
        const listNames = await progressList.allListNames();

        const firstCandidatesPage = new CandidatesListPage(page, 0, listNames[0]!);
        await firstCandidatesPage.fillCandidate(0, 1336);
        await firstCandidatesPage.fillCandidate(1, 424);
        await firstCandidatesPage.next.click();

        for (let i = 1; i < variant.dataEntry.political_group_votes.length; i++) {
          const candidatesPage = new CandidatesListPage(page, i, listNames[i]!);
          await expect(candidatesPage.fieldset).toBeVisible();
          await page.keyboard.press("Shift+Enter");
        }

        const checkAndSavePage = new CheckAndSavePage(page);
        await checkAndSavePage.save.click();

        await expect(dataEntryHomePage.alertDataEntrySaved).toBeVisible();

        await logout(page);
      });
    }

    for (const typist of typistUsers) {
      test(`data entry for new polling station with ${typist.fullname}`, async ({ page }) => {
        await page.goto("/account/login");

        const loginPage = new LoginPgObj(page);
        await loginPage.login(typist.username, getTestPassword(typist.username));

        const overviewPage = new ElectionsOverviewPgObj(page);
        await expect(overviewPage.header).toBeVisible();
        await overviewPage.findElectionRowById(electionId!).click();

        const dataEntryHomePage = new DataEntryHomePage(page);
        await expect(dataEntryHomePage.fieldset).toBeVisible();
        await dataEntryHomePage.number.fill("5");
        await expect(dataEntryHomePage.feedback).toContainText("Sportfondsenbad");
        await dataEntryHomePage.start.click();

        const votersAndVotesPage = new VotersAndVotesPage(page);
        await expect(votersAndVotesPage.fieldset).toBeVisible();
        await votersAndVotesPage.fillInPageAndClickNext(
          variant.dataEntry.voters_counts,
          variant.dataEntry.votes_counts,
        );

        const differencesPage = new DifferencesPage(page);
        await expect(differencesPage.fieldset).toBeVisible();
        await differencesPage.fillInPageAndClickNext(variant.dataEntry.differences_counts);

        await fillCandidatesListPages(page, variant.dataEntry);

        const checkAndSavePage = new CheckAndSavePage(page);
        await checkAndSavePage.save.click();

        await expect(dataEntryHomePage.alertDataEntrySaved).toBeVisible();

        await logout(page);
      });
    }

    test("finish second session and download results", async ({ page }) => {
      await page.goto("/account/login");

      const loginPage = new LoginPgObj(page);
      await loginPage.login(coordinatorUser.username, getTestPassword(coordinatorUser.username));

      const overviewPage = new ElectionsOverviewPgObj(page);
      await expect(overviewPage.header).toBeVisible();
      await overviewPage.findElectionRowById(electionId!).click();

      const electionHome = new ElectionHome(page);
      await expect(electionHome.header).toHaveText(variant.electionName);
      await expect(electionHome.header).toBeVisible();
      await electionHome.statusButton.click();

      const statusPage = new ElectionStatus(page);
      await expect(statusPage.definitive).toBeVisible();
      await statusPage.finish.click();

      const finishDataEntryPage = new FinishDataEntry(page);
      await finishDataEntryPage.finishDataEntry.click();

      const electionHomePage = new ElectionReport(page);
      await expect(electionHomePage.header).toContainText("Tweede zitting gemeentelijk stembureau");
      const downloadPromise = page.waitForEvent("download");
      await electionHomePage.downloadSecondSessionZip.click();
      const download = await downloadPromise;
      expect(download.suggestedFilename()).toMatch(
        new RegExp(`correctie_${variant.filename}-${dateTimePattern.source}.zip`),
      );
      expect((await stat(await download.path())).size).toBeGreaterThan(1024);

      await logout(page);
    });
  });
}
