import { mergeTests } from "@playwright/test";
import { csbFixtures } from "./fixtures/csb-fixtures";
import { gsbFixtures } from "./fixtures/gsb-fixtures";
import { hsbFixtures } from "./fixtures/hsb-fixtures";

// userFixtures are available through the other fixtures
export const test = mergeTests(gsbFixtures, hsbFixtures, csbFixtures);
