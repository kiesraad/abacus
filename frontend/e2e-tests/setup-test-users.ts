import { expect, request, test } from "@playwright/test";
import { testUsers, testUsersCSB, testUsersHSB } from "e2e-tests/test-data/users";
import { apiLoginAs, createUser, firstLogin } from "./helpers-utils/api-helpers/user-api-helpers";

test.describe("setup test users", () => {
  for (const [committee, users] of [
    ["GSB", testUsers],
    ["HSB", testUsersHSB],
    ["CSB", testUsersCSB],
  ] as const) {
    test(`create test user accounts ${committee}`, async () => {
      // create a new APIRequestContext
      const adminContext = await request.newContext();
      const loginResponse = await apiLoginAs(adminContext, "admin1");
      expect(loginResponse.status()).toBe(200);

      await adminContext.storageState({ path: "e2e-tests/state/admin1.json" });

      for (const user of users) {
        await createUser(adminContext, user);

        const userContext = await request.newContext();
        await firstLogin(userContext, user);
        await userContext.storageState({ path: `e2e-tests/state/${user.username}.json` });
      }
    });
  }
});
