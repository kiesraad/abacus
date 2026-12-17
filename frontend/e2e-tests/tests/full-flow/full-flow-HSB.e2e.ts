import { readFile, stat } from "node:fs/promises";
import { expect, request } from "@playwright/test";
import {
  apiLogout,
  createUser,
  firstLogin,
  getTestPassword,
} from "e2e-tests/helpers-utils/api-helpers/user-api-helpers";
import {
  fillDataEntryPagesAndSave,
  logout,
  uploadCandidatesAndInputHash,
  uploadElectionAndInputHash,
} from "e2e-tests/helpers-utils/e2e-test-browser-helpers";
import { AccountSetupPgObj } from "e2e-tests/page-objects/authentication/AccountSetupPgObj";
import { LoginPgObj } from "e2e-tests/page-objects/authentication/LoginPgObj";
import { DataEntryHomePage } from "e2e-tests/page-objects/data_entry/DataEntryHomePgObj";
import { CheckAndSavePgObj } from "e2e-tests/page-objects/election/create/CheckAndSavePgObj";
import { CommitteeCategoryPgObj } from "e2e-tests/page-objects/election/create/CommitteeCategoryPgObj";
import { SelectRegionPgObj } from "e2e-tests/page-objects/election/create/SelectRegionPgObj";
import { ElectionDetailsPgObj } from "e2e-tests/page-objects/election/ElectionDetailsPgObj";
import { ElectionHome } from "e2e-tests/page-objects/election/ElectionHomePgObj";
import { ElectionReport } from "e2e-tests/page-objects/election/ElectionReportPgObj";
import { ElectionStatus } from "e2e-tests/page-objects/election/ElectionStatusPgObj";
import { ElectionsOverviewPgObj } from "e2e-tests/page-objects/election/ElectionsOverviewPgObj";
import { FinishDataEntry } from "e2e-tests/page-objects/election/FinishDataEntryPgObj";
import { AdminNavBar } from "e2e-tests/page-objects/nav_bar/AdminNavBarPgObj";
import { UserInfoTopBar } from "e2e-tests/page-objects/nav_bar/UserInfoTopBarPgObj";
import { UserCreateDetailsPgObj } from "e2e-tests/page-objects/users/UserCreateDetailsPgObj";
import { UserCreateElectionPgObj } from "e2e-tests/page-objects/users/UserCreateElectionPgObj";
import { UserCreateRolePgObj } from "e2e-tests/page-objects/users/UserCreateRolePgObj";
import { UserCreateTypePgObj } from "e2e-tests/page-objects/users/UserCreateTypePgObj";
import { UserListPgObj } from "e2e-tests/page-objects/users/UserListPgObj";
import { type Eml110a, type Eml230b, eml110a_TK, eml230b_TK_district_2 } from "e2e-tests/test-data/eml-files";
import { commonDataEntryWithVoterCardCountGSB } from "e2e-tests/test-data/request-response-templates";
import type { TestUser } from "e2e-tests/test-data/users";
import { unzipSync } from "fflate";
import type { Results } from "@/types/generated/openapi";
import { test } from "../../fixtures";

const dateTimePattern = /\d{8}-\d{6}/;
type TestVariant = {
  name: string;
  electionDefinition: Eml110a;
  candidateDefinition: Eml230b;
  regionNumber: string;
  regionName: string;
  electionName: string;
  zipFilename: string;
  countsFilename: string;
  dataEntry: Extract<Results, { model: "GSB" }>;
  subCommittees: { number: number; name: string }[];
};

const variants: TestVariant[] = [
  {
    name: "TK",
    electionDefinition: eml110a_TK,
    candidateDefinition: eml230b_TK_district_2,
    regionNumber: "2",
    regionName: "'s-Gravenveen",
    electionName: "Tweede Kamer 2025",
    zipFilename: "tk2025_kieskring_s-gravenveen",
    countsFilename: "TK2025_kieskring_s-Gravenveen",
    dataEntry: commonDataEntryWithVoterCardCountGSB,
    subCommittees: [
      { number: 125, name: "Middelgein" },
      { number: 126, name: "'s-Gravenveen" },
    ],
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
      role: "coordinator_hsb",
    };

    const typistUsers: TestUser[] = [
      {
        username: `typist1-${variant.name}-${randomSuffix}`,
        fullname: `full flow typist1 ${variant.name}`,
        role: "typist_hsb",
      },
      {
        username: `typist2-${variant.name}-${randomSuffix}`,
        fullname: `full flow typist2 ${variant.name}`,
        role: "typist_hsb",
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

    test("create HSB election", async ({ page }) => {
      await page.goto("/account/login");

      const loginPage = new LoginPgObj(page);
      await loginPage.login(adminUser.username, getTestPassword(adminUser.username));

      const electionsOverviewPage = new ElectionsOverviewPgObj(page);
      await electionsOverviewPage.create.click();

      await uploadElectionAndInputHash(page, variant.electionDefinition);

      const committeeCategoryPage = new CommitteeCategoryPgObj(page);
      await expect(committeeCategoryPage.header).toBeVisible();
      await committeeCategoryPage.hsb.click();
      await expect(committeeCategoryPage.hsb).toBeChecked();
      await committeeCategoryPage.next.click();

      const selectRegionPage = new SelectRegionPgObj(page);
      await expect(selectRegionPage.getHeaderByName("Selecteer de kieskring")).toBeVisible();
      await expect(selectRegionPage.regions).toHaveCount(2);
      await selectRegionPage.clickRegionFromList(variant.regionNumber);

      await uploadCandidatesAndInputHash(page, variant.candidateDefinition);

      const checkAndSavePage = new CheckAndSavePgObj(page);
      await expect(checkAndSavePage.header).toBeVisible();
      await expect(checkAndSavePage.electionName).toHaveText(`Verkiezing: ${variant.electionName}`);
      await expect(checkAndSavePage.committeeCategory).toHaveText("Type stembureau: Hoofdstembureau");
      await expect(checkAndSavePage.electionLocation).toHaveText(`Gebiedsaanduiding: ${variant.regionName}`);
      const election = await checkAndSavePage.saveElection();

      electionId = election.id;

      const electionHomePage = new ElectionHome(page);
      await expect(electionHomePage.header).toHaveText(variant.electionName);
      await expect(electionHomePage.getAlertElectionCreated("HSB", variant.electionName)).toBeVisible();
      const sessionCard = electionHomePage.getCommitteeSessionCard(1);
      await expect(sessionCard).toContainText("Zitting HSB — Klaar voor invoer");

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
      await userCreateElectionPgObj.hsb.click();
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
        await userCreateElectionPgObj.hsb.click();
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
      await expect(electionHome.getCommitteeSessionCard(1)).toContainText("Zitting HSB");
      await electionHome.detailsButton.click();

      const electionDetails = new ElectionDetailsPgObj(page);
      await expect(electionDetails.header).toHaveText(`Hoofdstembureau ${variant.regionName}`);
      await electionDetails.fillForm("Pannerdam", "18-03-2026", "21:34");

      await expect(electionHome.header).toContainText(variant.electionName);
      await expect(page.getByText("Begon op 18 maart 2026 om 21:34")).toBeVisible();
      await electionHome.startButton.click();

      const electionStatus = new ElectionStatus(page);
      await expect(electionStatus.header).toContainText("Zitting HSB");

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

    for (const [idx, subCommittee] of variant.subCommittees.entries()) {
      test(`first data entry ${subCommittee.name}`, async ({ page }) => {
        await page.goto("/account/login");

        const firstTypist = typistUsers[0]!;
        const loginPage = new LoginPgObj(page);
        await loginPage.login(firstTypist.username, getTestPassword(firstTypist.username));

        const overviewPage = new ElectionsOverviewPgObj(page);
        await expect(overviewPage.header).toBeVisible();
        await overviewPage.findElectionRowById(electionId!).click();

        const dataEntryHomePage = new DataEntryHomePage(page);
        await expect(dataEntryHomePage.fieldset).toBeVisible();
        const rowsVisible = variant.subCommittees.length - idx; // Row is removed after data entry completed.
        await expect(dataEntryHomePage.dataEntries).toHaveCount(rowsVisible);

        await dataEntryHomePage.clickDataEntryFromList(subCommittee.number);

        await fillDataEntryPagesAndSave(page, variant.dataEntry);
        await expect(dataEntryHomePage.alertDataEntrySaved).toBeVisible();

        await logout(page);
      });
    }

    for (const [idx, subCommittee] of variant.subCommittees.entries()) {
      test(`second data entry ${subCommittee.name}`, async ({ page }) => {
        await page.goto("/account/login");

        const secondTypist = typistUsers[1]!;
        const loginPage = new LoginPgObj(page);
        await loginPage.login(secondTypist.username, getTestPassword(secondTypist.username));

        const overviewPage = new ElectionsOverviewPgObj(page);
        await expect(overviewPage.header).toBeVisible();
        await overviewPage.findElectionRowById(electionId!).click();

        const dataEntryHomePage = new DataEntryHomePage(page);
        await expect(dataEntryHomePage.fieldset).toBeVisible();
        const rowsVisible = variant.subCommittees.length - idx; // Row is removed after data entry completed.
        await expect(dataEntryHomePage.dataEntries).toHaveCount(rowsVisible);

        await dataEntryHomePage.clickDataEntryFromList(subCommittee.number);

        await fillDataEntryPagesAndSave(page, variant.dataEntry);
        await expect(dataEntryHomePage.alertDataEntrySaved).toBeVisible();

        await logout(page);
      });
    }

    test("finish session, download results and check contents", async ({ page }) => {
      await page.goto("/account/login");

      const loginPage = new LoginPgObj(page);
      await loginPage.login(coordinatorUser.username, getTestPassword(coordinatorUser.username));

      const overviewPage = new ElectionsOverviewPgObj(page);
      await expect(overviewPage.header).toBeVisible();
      await overviewPage.findElectionRowById(electionId!).click();

      const electionHomePage = new ElectionHome(page);
      await expect(electionHomePage.header).toHaveText(variant.electionName);
      const sessionCard = electionHomePage.getCommitteeSessionCard(1);
      await expect(sessionCard).toContainText("Zitting HSB — Invoer bezig");
      await electionHomePage.statusButton.click();

      const electionStatusPage = new ElectionStatus(page);
      await electionStatusPage.finish.click();

      const finishDataEntryPage = new FinishDataEntry(page);
      await finishDataEntryPage.finishDataEntry.click();

      const electionReportPage = new ElectionReport(page);
      const downloadPromise = page.waitForEvent("download");
      await electionReportPage.downloadHSBCountsZip.click();
      const download = await downloadPromise;
      expect(download.suggestedFilename()).toMatch(
        new RegExp(`definitieve-documenten_${variant.zipFilename}-${dateTimePattern.source}.zip`),
      );
      expect((await stat(await download.path())).size).toBeGreaterThan(1024);

      const zip = unzipSync(await readFile(await download.path()));
      expect(Object.keys(zip)).toStrictEqual([
        "Model_O7.pdf",
        `Telling_${variant.countsFilename}.zip`,
        `abacus_telling_${variant.countsFilename}.csv`,
      ]);

      // The EML and signature are in a nested ZIP file
      const emlZip = unzipSync(zip[`Telling_${variant.countsFilename}.zip`]!);
      expect(Object.keys(emlZip)).toStrictEqual([
        `Telling_${variant.countsFilename}.eml.xml`,
        `Telling_${variant.countsFilename}.eml.xml.signature`,
      ]);

      const signature = emlZip[`Telling_${variant.countsFilename}.eml.xml.signature`]!;
      expect(signature.length).toBeGreaterThan(1024);

      await logout(page);
    });
  });
}
