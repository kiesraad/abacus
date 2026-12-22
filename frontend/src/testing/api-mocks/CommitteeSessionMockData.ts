import type { CommitteeSession } from "@/types/generated/openapi";

export const committeeSessionMockData: CommitteeSession = {
  id: 1,
  number: 1,
  election_id: 1,
  status: "data_entry",
  location: "",
  start_date_time: "",
};

export const csbCommitteeSessionMockData: CommitteeSession = {
  id: 2,
  number: 1,
  election_id: 2,
  status: "data_entry",
  location: "",
  start_date_time: "",
};

export const hsbCommitteeSessionMockData: CommitteeSession = {
  id: 3,
  number: 1,
  election_id: 7,
  status: "data_entry",
  location: "",
  start_date_time: "",
};

export const nbsbCommitteeSessionMockData: CommitteeSession = {
  id: 4,
  number: 1,
  election_id: 8,
  status: "data_entry",
  location: "",
  start_date_time: "",
};

export const getCommitteeSessionMockData = (committeeSession: Partial<CommitteeSession> = {}): CommitteeSession => {
  return {
    ...committeeSessionMockData,
    ...committeeSession,
  };
};

export const getCSBCommitteeSessionMockData = (committeeSession: Partial<CommitteeSession> = {}): CommitteeSession => {
  return {
    ...csbCommitteeSessionMockData,
    ...committeeSession,
  };
};

export const getHSBCommitteeSessionMockData = (committeeSession: Partial<CommitteeSession> = {}): CommitteeSession => {
  return {
    ...hsbCommitteeSessionMockData,
    ...committeeSession,
  };
};

export const getNBSBCommitteeSessionMockData = (committeeSession: Partial<CommitteeSession> = {}): CommitteeSession => {
  return {
    ...nbsbCommitteeSessionMockData,
    ...committeeSession,
  };
};

export const getCommitteeSessionListMockData = (
  committeeSession: Partial<CommitteeSession> = {},
): CommitteeSession[] => {
  return [
    // backend returns committee sessions sorted by number, descending
    {
      ...committeeSessionMockData,
      id: 4,
      number: 4,
      ...committeeSession,
    },
    {
      ...committeeSessionMockData,
      id: 3,
      number: 3,
      status: "completed",
    },
    {
      ...committeeSessionMockData,
      id: 2,
      number: 2,
      status: "completed",
    },
    {
      ...committeeSessionMockData,
      status: "completed",
    },
  ];
};
