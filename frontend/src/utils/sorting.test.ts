import { describe, expect, it } from "vitest";
import { gsbListMockData, hsbListMockData } from "../testing/api-mocks/ElectionMockData";
import {
  electionStatusesGSBSubCommitteesMock,
  electionStatusesPollingStationsMock,
} from "../testing/api-mocks/ElectionStatusMockData";
import type { ElectionStatusResponseEntry, RegionDetails } from "../types/generated/openapi";
import { sortHSBList, sortList } from "./sorting";

describe("Sort list", () => {
  it("Sorts ElectionStatusResponseEntry polling station data entry source list correctly by number", () => {
    const unsortedList: ElectionStatusResponseEntry[] = [
      electionStatusesPollingStationsMock[0]!,
      electionStatusesPollingStationsMock[6]!,
      electionStatusesPollingStationsMock[1]!,
      electionStatusesPollingStationsMock[3]!,
      electionStatusesPollingStationsMock[4]!,
      electionStatusesPollingStationsMock[2]!,
      electionStatusesPollingStationsMock[5]!,
      electionStatusesPollingStationsMock[7]!,
    ];
    expect(unsortedList).not.toStrictEqual(electionStatusesPollingStationsMock);
    expect(sortList(unsortedList, (statuses) => statuses.source)).toStrictEqual(electionStatusesPollingStationsMock);
  });

  it("Sorts ElectionStatusResponseEntry subcommittee data entry source list correctly by name", () => {
    const expectedSortedList: ElectionStatusResponseEntry[] = [
      electionStatusesGSBSubCommitteesMock[4]!,
      electionStatusesGSBSubCommitteesMock[5]!,
      electionStatusesGSBSubCommitteesMock[2]!,
      electionStatusesGSBSubCommitteesMock[1]!,
      electionStatusesGSBSubCommitteesMock[6]!,
      electionStatusesGSBSubCommitteesMock[3]!,
      electionStatusesGSBSubCommitteesMock[0]!,
    ];
    expect(electionStatusesGSBSubCommitteesMock).not.toStrictEqual(expectedSortedList);
    expect(sortList(electionStatusesGSBSubCommitteesMock, (statuses) => statuses.source)).toStrictEqual(
      expectedSortedList,
    );
  });

  it("Sorts region details correctly by name", () => {
    const expectedSortedList: RegionDetails[] = [
      gsbListMockData[1]!,
      gsbListMockData[5]!,
      gsbListMockData[4]!,
      gsbListMockData[3]!,
      gsbListMockData[2]!,
      gsbListMockData[0]!,
    ];
    expect(gsbListMockData).not.toStrictEqual(expectedSortedList);
    expect(sortList(gsbListMockData, (gsb) => gsb)).toStrictEqual(expectedSortedList);
  });
});

describe("Sort HSB list", () => {
  it("Sorts HSB region details correctly by number", () => {
    const expectedSortedList: RegionDetails[] = [hsbListMockData[1]!, hsbListMockData[0]!];
    expect(hsbListMockData).not.toStrictEqual(expectedSortedList);
    expect(sortHSBList(hsbListMockData)).toStrictEqual(expectedSortedList);
  });
});
