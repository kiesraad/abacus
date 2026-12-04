import { describe, expect, test } from "vitest";
import { getCommitteeSessionMockData } from "@/testing/api-mocks/CommitteeSessionMockData";
import type { CommitteeSession } from "@/types/generated/openapi";
import { committeeSessionDetailsPresent, committeeSessionLabel } from "./committeeSession";

describe("CommitteeSessionLabel util", () => {
  test.each([
    [1, "Eerste zitting"],
    [2, "Tweede zitting"],
    [3, "Derde zitting"],
    [4, "Vierde zitting"],
    [5, "Vijfde zitting"],
    [6, "Zitting 6"],
  ])("GSB: Format committeeSessionLabel with number %s as %s", (input: number, expected: string) => {
    expect(committeeSessionLabel("GSB", input)).toBe(expected);
  });

  // HSB doesn't use multiple committee sessions. Possibly update this test in the future.
  test.each([
    [1, "Zitting HSB"],
    [2, "Zitting HSB"],
    [3, "Zitting HSB"],
    [4, "Zitting HSB"],
    [5, "Zitting HSB"],
    [6, "Zitting HSB"],
  ])("HSB: Format committeeSessionLabel with number %s as %s", (input: number, expected: string) => {
    expect(committeeSessionLabel("HSB", input)).toBe(expected);
  });

  // CSB doesn't use multiple committee sessions. Possibly update this test in the future.
  test.each([
    [1, "Zitting CSB"],
    [2, "Zitting CSB"],
    [3, "Zitting CSB"],
    [4, "Zitting CSB"],
    [5, "Zitting CSB"],
    [6, "Zitting CSB"],
  ])("CSB: Format committeeSessionLabel with number %s as %s", (input: number, expected: string) => {
    expect(committeeSessionLabel("CSB", input)).toBe(expected);
  });
});

test.each([
  [getCommitteeSessionMockData({ location: "", start_date_time: undefined }), false],
  [getCommitteeSessionMockData({ location: "Juinen", start_date_time: undefined }), false],
  [getCommitteeSessionMockData({ location: "", start_date_time: "" }), false],
  [getCommitteeSessionMockData({ location: "Juinen", start_date_time: "" }), false],
  [getCommitteeSessionMockData({ location: "", start_date_time: "2026-03-18T21:36:00" }), false],
  [getCommitteeSessionMockData({ location: "Juinen", start_date_time: "2026-03-18T21:36:00" }), true],
])("committeeSessionDetailsPresent with committeeSession %s to be %s", (input: CommitteeSession, expected: boolean) => {
  expect(committeeSessionDetailsPresent(input)).toBe(expected);
});
