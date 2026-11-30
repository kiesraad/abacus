import { expect } from "@playwright/test";
import { createRandomUsername } from "e2e-tests/helpers-utils/e2e-test-utils";
import { UserCreateDetailsPgObj } from "e2e-tests/page-objects/users/UserCreateDetailsPgObj";
import { UserCreateElectionPgObj } from "e2e-tests/page-objects/users/UserCreateElectionPgObj";
import { UserCreateRolePgObj } from "e2e-tests/page-objects/users/UserCreateRolePgObj";
import { UserCreateTypePgObj } from "e2e-tests/page-objects/users/UserCreateTypePgObj";
import { UserDeleteModal } from "e2e-tests/page-objects/users/UserDeleteModalPgObj";
import { UserListPgObj } from "e2e-tests/page-objects/users/UserListPgObj";
import { UserUpdatePgObj } from "e2e-tests/page-objects/users/UserUpdatePgObj";
import { test } from "../fixtures";

test.describe("Users", () => {
  test("create a user with role administrator", async ({ adminOne }) => {
    const { page } = adminOne;
    const username = createRandomUsername("Beheerder");
    await page.goto(`/users`);

    const userListPgObj = new UserListPgObj(page);
    await userListPgObj.create.click();

    const userCreateRolePgObj = new UserCreateRolePgObj(page);
    await expect(userCreateRolePgObj.administrator).not.toBeChecked();
    await expect(userCreateRolePgObj.coordinator).not.toBeChecked();
    await expect(userCreateRolePgObj.typist).not.toBeChecked();

    await userCreateRolePgObj.administrator.click();
    await userCreateRolePgObj.continue.click();

    const userCreateDetailsPgObj = new UserCreateDetailsPgObj(page);
    await expect(userCreateDetailsPgObj.fullname).toBeVisible();
    await userCreateDetailsPgObj.username.fill(username);
    await userCreateDetailsPgObj.fullname.fill("Volledige naam");
    await userCreateDetailsPgObj.password.fill("Tijdelijk wachtwoord");
    await userCreateDetailsPgObj.save.click();

    await expect(userListPgObj.alert).toContainText(`${username} is toegevoegd met de rol Beheerder`);
    await expect(userListPgObj.table).toContainText(username);
  });

  test("create an anonymous user with role typist", async ({ adminOne }) => {
    const { page } = adminOne;
    const username = createRandomUsername("Invoerder");
    await page.goto(`/users`);

    const userListPgObj = new UserListPgObj(page);
    await userListPgObj.create.click();

    const userCreateRolePgObj = new UserCreateRolePgObj(page);
    await expect(userCreateRolePgObj.administrator).not.toBeChecked();
    await expect(userCreateRolePgObj.coordinator).not.toBeChecked();
    await expect(userCreateRolePgObj.typist).not.toBeChecked();

    await userCreateRolePgObj.typist.click();
    await userCreateRolePgObj.continue.click();

    const userCreateElectionPgObj = new UserCreateElectionPgObj(page);
    await userCreateElectionPgObj.gsb.click();
    await userCreateElectionPgObj.continue.click();

    const userCreateTypePgObj = new UserCreateTypePgObj(page);
    await expect(userCreateTypePgObj.withName).toBeChecked();
    await userCreateTypePgObj.anonymous.click();
    await userCreateTypePgObj.continue.click();

    const userCreateDetailsPgObj = new UserCreateDetailsPgObj(page);
    await expect(userCreateDetailsPgObj.fullname).toBeHidden();
    await userCreateDetailsPgObj.username.fill(username);
    await userCreateDetailsPgObj.password.fill("Tijdelijk wachtwoord");
    await userCreateDetailsPgObj.save.click();

    await expect(userListPgObj.alert).toContainText(`${username} is toegevoegd met de rol Invoerder`);
    await expect(userListPgObj.table).toContainText(username);
  });

  test("update user", async ({ newTypistGSB, adminOne }) => {
    const { page } = adminOne;
    await page.goto(`/users`);

    const userListPgObj = new UserListPgObj(page);

    await userListPgObj.row(newTypistGSB.username).click();

    const userUpdatePgObj = new UserUpdatePgObj(page);
    await expect(userUpdatePgObj.fullname).toHaveValue("Gebruiker met Achternaam");
    await userUpdatePgObj.fullname.fill("Gebruiker met Wijzigingen");
    await userUpdatePgObj.save.click();

    await expect(userListPgObj.alert).toContainText("Wijzigingen opgeslagen");
    await expect(userListPgObj.alert).toContainText(
      "De wijzigingen in het account van Gebruiker met Wijzigingen zijn opgeslagen",
    );
    await expect(userListPgObj.row(newTypistGSB.username)).toContainText("Gebruiker met Wijzigingen");
  });

  test("delete user", async ({ newTypistGSB, adminOne }) => {
    const { page } = adminOne;
    await page.goto(`/users`);

    const userListPgObj = new UserListPgObj(page);

    await userListPgObj.row(newTypistGSB.username).click();

    const userUpdatePgObj = new UserUpdatePgObj(page);
    await expect(userUpdatePgObj.fullname).toHaveValue("Gebruiker met Achternaam");
    await userUpdatePgObj.delete.click();

    const modal = new UserDeleteModal(page);
    await modal.delete.click();

    await expect(userListPgObj.alert).toContainText("Gebruiker verwijderd");
    await expect(userListPgObj.alert).toContainText("Het account van Gebruiker met Achternaam is verwijderd");
    await expect(userListPgObj.row(newTypistGSB.username)).toHaveCount(0);
  });
});
