import type {
  CommitteeCategory,
  CommitteeSession,
  Election,
  ElectionCategory,
  ElectionDefinitionValidateResponse,
  ElectionDetailsResponse,
  ElectionListResponse,
  ElectionWithPoliticalGroups,
  InvestigationListResponse,
  NewElection,
  PoliticalGroup,
  PollingStation,
  PollingStationInvestigation,
  RedactedEmlHash,
  RegionDetails,
  RegionKey,
} from "@/types/generated/openapi";

import {
  committeeSessionMockData,
  getCommitteeSessionMockData,
  getCSBCommitteeSessionMockData,
  getHSBCommitteeSessionMockData,
} from "./CommitteeSessionMockData";
import { pollingStationMockData, postalPollingStationMockData } from "./PollingStationMockData";

export const politicalGroupMockData: PoliticalGroup = {
  number: 1,
  name: "Vurige Vleugels Partij",
  candidates: [
    {
      number: 1,
      initials: "E.",
      first_name: "Eldor",
      last_name: "Zilverlicht",
      locality: "Amsterdam",
    },
    {
      number: 2,
      initials: "G.",
      first_name: "Grom",
      last_name: "Donderbrul",
      locality: "Rotterdam",
    },
    {
      number: 3,
      initials: "S.",
      first_name: "Seraphina",
      last_name: "Fluisterwind",
      locality: "Almere",
    },
    {
      number: 4,
      initials: "V.",
      first_name: "Vesper",
      last_name: "Nachtschaduw",
      locality: "Haarlem",
    },
    {
      number: 5,
      initials: "R.",
      first_name: "Ravian",
      last_name: "Stormvleugel",
      locality: "Den Haag",
    },
    {
      number: 6,
      initials: "M.",
      first_name: "Mirella",
      last_name: "Sterrenzwerver",
      locality: "Almelo",
    },
    {
      number: 7,
      initials: "X.",
      first_name: "Xander",
      last_name: "Maanfluisteraar",
      locality: "Leeuwarden",
    },
    {
      number: 8,
      initials: "P.",
      first_name: "Paxton",
      last_name: "Windzanger",
      locality: "Groningen",
    },
    {
      number: 9,
      initials: "F.",
      first_name: "Faelia",
      last_name: "Vuurvlinder",
      locality: "Heerlen",
    },
    {
      number: 10,
      initials: "H.",
      first_name: "Helga",
      last_name: "Rotsbreker",
      locality: "Maastricht",
    },
    {
      number: 11,
      initials: "L.",
      first_name: "Luna",
      last_name: "Zonnewende",
      locality: "Den Bosch",
    },
    {
      number: 12,
      initials: "T.",
      first_name: "Timo",
      last_name: "Groenhart",
      locality: "Eindhoven",
    },
    {
      number: 13,
      initials: "N.",
      first_name: "Naima",
      last_name: "Veldbloem",
      locality: "Utrecht",
    },
    {
      number: 14,
      initials: "V.",
      first_name: "Vincent",
      last_name: "IJzeren",
      locality: "Leerdam",
    },
    {
      number: 15,
      initials: "P.",
      first_name: "Priya",
      last_name: "Blauwhof",
      locality: "Zeist",
    },
    {
      number: 16,
      initials: "J.",
      first_name: "Jamal",
      last_name: "Windmaker",
      locality: "Nijmegen",
    },
    {
      number: 17,
      initials: "E.",
      first_name: "Esmée",
      last_name: "Sterrenveld",
      locality: "Wageningen",
    },
    {
      number: 18,
      initials: "M.",
      first_name: "Mohammed",
      last_name: "Roodman",
      locality: "Enschede",
    },
    {
      number: 19,
      initials: "C.",
      first_name: "Chen",
      last_name: "Zilverberg",
      locality: "Scheveningen",
    },
    {
      number: 20,
      initials: "S.",
      first_name: "Soraya",
      last_name: "Duinwalker",
      locality: "Zandvoort",
    },
    {
      number: 21,
      initials: "A.",
      first_name: "Alex",
      last_name: "Lichtveld",
      locality: "Bloemendaal",
    },
    {
      number: 22,
      initials: "H.",
      first_name: "Habiba",
      last_name: "Kruidentuin",
      locality: "Emmeloord",
    },
    {
      number: 23,
      initials: "B.",
      first_name: "Bram",
      last_name: "Vlietstra",
      locality: "Lelystad",
    },
    {
      number: 24,
      initials: "K.",
      first_name: "Kai",
      last_name: "Meermin",
      locality: "Hoorn",
    },
    {
      number: 25,
      initials: "D.",
      first_name: "Diana",
      last_name: "Goudappel",
      locality: "Nieuwegein",
    },
    {
      number: 26,
      initials: "F.",
      first_name: "Finn",
      last_name: "Bosrank",
      locality: "Berkel en Roderijs",
    },
    {
      number: 27,
      initials: "J.",
      first_name: "Julia",
      last_name: "Sterrenveld",
      locality: "Nieuw-Vennep",
    },
    {
      number: 28,
      initials: "G.",
      first_name: "Giovanni",
      last_name: "Regenboog",
      locality: "Arnhem",
    },
    {
      number: 29,
      initials: "M.",
      first_name: "Milan",
      last_name: "Hemelrijk",
      locality: "Zwolle",
    },
  ],
};

export const politicalGroupsMockData: PoliticalGroup[] = [
  politicalGroupMockData,
  {
    number: 2,
    name: "Wijzen van Water en Wind",
    candidates: [
      {
        number: 1,
        initials: "A.",
        first_name: "Alice",
        last_name: "Foo",
        locality: "Amsterdam",
        gender: "Female",
      },
      {
        number: 2,
        initials: "C.",
        first_name: "Charlie",
        last_name: "Doe",
        locality: "Rotterdam",
      },
    ],
  },
];

const baseElectionGR = {
  name: "Gemeenteraad Heemdamseburg 2026",
  official_name: "Gemeenteraad Heemdamseburg 2026",
  election_id: "GR2026_Heemdamseburg",
  location: "Heemdamseburg",
  authority_id: "0035",
  authority_name: "Heemdamseburg",
  authority_region: "Heemdamseburg",
  district: { district: "None" },
  domain: { id: "0035", name: "Heemdamseburg" },
  category: "Municipal",
  sub_category: "GR2",
  number_of_seats: 29,
  election_date: "2026-11-30",
  nomination_date: "2026-11-01",
} satisfies Omit<Election, "id" | "committee_category" | "number_of_voters">;

const baseElectionPS1 = {
  name: "Provinciale Staten Oost-Holland 2027",
  official_name: "Provinciale Staten Oost-Holland 2027",
  election_id: "PS2027_Juinen",
  location: "Juinen",
  authority_id: "0036",
  authority_name: "Juinen",
  authority_region: "Juinen",
  district: { district: "None" },
  domain: { name: "Oost-Holland" },
  category: "Provincial",
  sub_category: "PS1",
  number_of_seats: 29,
  election_date: "2027-11-30",
  nomination_date: "2027-11-01",
} satisfies Omit<Election, "id" | "committee_category" | "number_of_voters">;

const baseElectionPS2 = {
  ...baseElectionPS1,
  district: {
    district: "Specific",
    name: "Juinen",
    key: {
      category: "ElectoralDistrict",
      number: 2,
    },
    roman_numerals: true,
    frisian_export_allowed: false,
  },
  sub_category: "PS2",
} satisfies Omit<Election, "id" | "committee_category" | "number_of_voters">;

const baseElectionABGSB = {
  name: "Waterschap Rivier en Polder 2027",
  official_name: "Algemeen bestuur van het waterschap Rivier en Polder 2027",
  election_id: "AB2027_Juinen",
  location: "Juinen",
  authority_id: "0037",
  authority_name: "Juinen",
  authority_region: "Juinen",
  district: { district: "None" },
  domain: { id: "10", name: "Rivier en Polder" },
  category: "WaterAuthority",
  sub_category: "AB2",
  number_of_seats: 29,
  election_date: "2027-11-30",
  nomination_date: "2027-11-01",
} satisfies Omit<Election, "id" | "committee_category" | "number_of_voters">;

const baseElectionABCSB = {
  ...baseElectionABGSB,
  election_id: "AB2027_RivierenPolder",
  location: "Rivier en Polder",
  authority_name: "Rivier en Polder",
  authority_region: "Rivier en Polder",
} satisfies Omit<Election, "id" | "committee_category" | "number_of_voters">;

const baseElectionTK = {
  name: "Tweede Kamer 2025",
  official_name: "Tweede Kamer der Staten-Generaal 2025",
  election_id: "TK2025",
  location: "Juinen",
  authority_id: "0037",
  authority_name: "Juinen",
  authority_region: "Juinen",
  district: {
    district: "Specific",
    name: "Juinen",
    key: {
      category: "ElectoralDistrict",
      number: 2,
    },
    roman_numerals: false,
    frisian_export_allowed: false,
  },
  domain: undefined,
  category: "HouseOfRepresentatives",
  sub_category: "TK",
  number_of_seats: 150,
  election_date: "2025-10-29",
  nomination_date: "2025-09-15",
} satisfies Omit<Election, "id" | "committee_category" | "number_of_voters">;

const baseElections = {
  HouseOfRepresentatives: baseElectionTK,
  Municipal: baseElectionGR,
  Provincial: baseElectionPS1,
  WaterAuthority: baseElectionABGSB,
} satisfies Record<ElectionCategory, Omit<Election, "id" | "committee_category" | "number_of_voters">>;

export const electionListMockResponse: ElectionListResponse = {
  committee_sessions: [committeeSessionMockData],
  elections: [
    { ...baseElectionGR, id: 1, committee_category: "GSB", counting_method: "CSO", number_of_voters: 2000 },
    { ...baseElectionGR, id: 2, committee_category: "CSB", authority_id: "CSB", number_of_voters: 0 },
    { ...baseElectionABGSB, id: 3, committee_category: "GSB", counting_method: "CSO", number_of_voters: 2000 },
    { ...baseElectionABCSB, id: 4, committee_category: "CSB", authority_id: "CSB", number_of_voters: 0 },
    { ...baseElectionPS1, id: 5, committee_category: "GSB", counting_method: "CSO", number_of_voters: 2000 },
    { ...baseElectionTK, id: 6, committee_category: "GSB", counting_method: "CSO", number_of_voters: 2000 },
    { ...baseElectionTK, id: 7, committee_category: "HSB", authority_id: "HSB2", number_of_voters: 0 },
    {
      ...baseElectionTK,
      id: 8,
      committee_category: "NBSB",
      authority_id: "9010",
      authority_name: "NBSB",
      authority_region: "NBSB",
      number_of_voters: 2000,
    },
  ],
};

export const mockInvestigations: PollingStationInvestigation[] = [
  {
    polling_station_id: 3,
    reason: "Test reason 1",
  },
  {
    polling_station_id: 1,
    reason: "Test reason 2",
    findings: "Test findings 2",
    corrected_results: true,
  },
  {
    polling_station_id: 4,
    reason: "Test reason 3",
    findings: "Test findings 3",
    corrected_results: true,
  },
  {
    polling_station_id: 2,
    reason: "Test reason 4",
    findings: "Test findings 4",
    corrected_results: true,
  },
  {
    polling_station_id: 8,
    reason: "Test reason 5",
    findings: "Test findings 5",
    corrected_results: false,
  },
];

export const getElectionMockData = (
  election: Partial<ElectionWithPoliticalGroups> = {},
  committeeSession: Partial<CommitteeSession> = {},
  investigations: PollingStationInvestigation[] = mockInvestigations,
  category: CommitteeCategory = "GSB",
): ElectionDetailsResponse => {
  switch (category) {
    case "GSB":
      return getGSBElectionMockData(election, committeeSession, investigations);
    case "HSB":
      return getHSBElectionMockData(election, committeeSession);
    case "CSB":
      return getCSBElectionMockData(election, committeeSession);
    case "NBSB":
      return getNBSBElectionMockData(election, committeeSession, investigations);
  }
};

export const getGSBElectionMockData = (
  election: Partial<ElectionWithPoliticalGroups> = {},
  committeeSession: Partial<CommitteeSession> = {},
  investigations: PollingStationInvestigation[] = mockInvestigations,
  pollingStations: PollingStation[] = pollingStationMockData,
): ElectionDetailsResponse => {
  const updatedCommitteeSession = getCommitteeSessionMockData(committeeSession);

  // If committee session number > 1, add prev_data_entry_id to polling stations
  const updatedPollingStations =
    updatedCommitteeSession.number > 1
      ? pollingStations.map((ps) => ({
          ...ps,
          prev_data_entry_id: 1000 + ps.id,
        }))
      : pollingStations;

  return {
    current_committee_session: updatedCommitteeSession,
    committee_sessions: [updatedCommitteeSession],
    election: {
      ...electionListMockResponse.elections[0]!,
      political_groups: politicalGroupsMockData,
      ...election,
    },
    polling_stations: updatedPollingStations,
    investigations: updatedCommitteeSession.number > 1 ? investigations : [],
  };
};

export const getNBSBElectionMockData = (
  election: Partial<ElectionWithPoliticalGroups> = {},
  committeeSession: Partial<CommitteeSession> = {},
  investigations: PollingStationInvestigation[] = mockInvestigations,
): ElectionDetailsResponse => {
  return getGSBElectionMockData(
    {
      ...electionListMockResponse.elections[7]!,
      ...election,
    },
    committeeSession,
    investigations,
    postalPollingStationMockData,
  );
};

export const getCSBElectionMockData = (
  election: Partial<ElectionWithPoliticalGroups> = {},
  committeeSession: Partial<CommitteeSession> = {},
): ElectionDetailsResponse => {
  const updatedCommitteeSession = getCSBCommitteeSessionMockData(committeeSession);

  return {
    current_committee_session: updatedCommitteeSession,
    committee_sessions: [updatedCommitteeSession],
    election: {
      ...electionListMockResponse.elections[1]!,
      political_groups: politicalGroupsMockData,
      ...election,
    },
    polling_stations: [],
    investigations: [],
  };
};

export const getHSBElectionMockData = (
  election: Partial<ElectionWithPoliticalGroups> = {},
  committeeSession: Partial<CommitteeSession> = {},
): ElectionDetailsResponse => {
  const updatedCommitteeSession = getHSBCommitteeSessionMockData(committeeSession);
  return {
    current_committee_session: updatedCommitteeSession,
    committee_sessions: [updatedCommitteeSession],
    election: {
      ...electionListMockResponse.elections[6]!,
      political_groups: politicalGroupsMockData,
      ...election,
    },
    polling_stations: [],
    investigations: [],
  };
};

export const investigationListMockResponse: InvestigationListResponse = { investigations: mockInvestigations };
export const electionDetailsMockResponse = getElectionMockData();
export const nbsbElectionDetailsMockResponse = getNBSBElectionMockData();
export const hsbElectionDetailsMockResponse = getHSBElectionMockData();
export const csbElectionDetailsMockResponse = getCSBElectionMockData();

export const electionMockData = electionDetailsMockResponse.election;
export const provincialElectionMockData = getElectionMockData(electionListMockResponse.elections[4]).election;
export const provincialElectionPS2MockData = getElectionMockData({
  ...baseElectionPS2,
  id: 6,
  committee_category: "GSB",
  counting_method: "CSO",
  number_of_voters: 2000,
}).election;
export const waterAuthorityElectionMockData = getElectionMockData(electionListMockResponse.elections[2]).election;
export const houseOfRepresentativesElectionMockData = getElectionMockData(
  electionListMockResponse.elections[5],
).election;

export const csbElectionMockData = csbElectionDetailsMockResponse.election;
export const csbWaterAuthorityElectionMockData = getCSBElectionMockData(electionListMockResponse.elections[3]).election;
export const hsbElectionMockData = hsbElectionDetailsMockResponse.election;
export const nbsbElectionMockData = nbsbElectionDetailsMockResponse.election;

export function getNewElectionMockData(election: Election = electionMockData): NewElection {
  return {
    ...election,
    political_groups: politicalGroupsMockData.map((pg) => ({ ...pg, registered_name: pg.name })),
  };
}

interface ElectionImportMockOptions {
  category?: ElectionCategory;
  committeeCategory?: CommitteeCategory;
}

/// Get a mock response for election import
/// Defaults to a GSB for a municipal election
export function electionImportMockResponse({
  category = "Municipal",
  committeeCategory = "GSB",
}: ElectionImportMockOptions = {}): ElectionWithPoliticalGroups {
  const election = { ...baseElections[category], id: 1 };

  switch (committeeCategory) {
    case "CSB":
    case "HSB":
      return { ...election, committee_category: committeeCategory, number_of_voters: 0, political_groups: [] };
    case "GSB":
      return {
        ...election,
        committee_category: "GSB",
        counting_method: "CSO",
        number_of_voters: 2000,
        political_groups: politicalGroupsMockData,
      };
    case "NBSB":
      return {
        ...election,
        committee_category: "NBSB",
        number_of_voters: 2000,
        political_groups: politicalGroupsMockData,
      };
  }
}

const redactedHash: RedactedEmlHash = {
  chunks: [
    "asdf",
    "qwer",
    "",
    "tyui",
    "ghjk",
    "bnml",
    "1234",
    "5678",
    "8765",
    "",
    "a345",
    "qwer",
    "lgmg",
    "thnr",
    "nytf",
    "sdfr",
  ],
  redacted_indexes: [2, 9],
};

export const gsbListMockData: RegionDetails[] = [
  {
    name: "Wegenstede",
    key: { category: "Municipality", number: 20 },
    roman_numerals: false,
    frisian_export_allowed: true,
  },
  {
    name: "Appeldorp",
    key: { category: "Municipality", number: 36 },
    roman_numerals: false,
    frisian_export_allowed: true,
  },
  {
    name: "Súdwest-Eemstricht",
    key: { category: "Municipality", number: 123 },
    roman_numerals: false,
    frisian_export_allowed: true,
  },
  {
    name: "Sudwest-Eemstricht",
    key: { category: "Municipality", number: 5678 },
    roman_numerals: false,
    frisian_export_allowed: true,
  },
  {
    name: "'s-Gravenveen",
    key: { category: "Municipality", number: 55 },
    roman_numerals: false,
    frisian_export_allowed: true,
  },
  {
    name: "Gravenstad",
    key: { category: "Municipality", number: 999 },
    roman_numerals: false,
    frisian_export_allowed: true,
  },
];

export const hsbListMockData: RegionDetails[] = [
  {
    name: "Juinen",
    key: { category: "ElectoralDistrict", number: 2 },
    roman_numerals: true,
    frisian_export_allowed: false,
  },
  {
    name: "Heemdamseburg",
    key: { category: "ElectoralDistrict", number: 1 },
    roman_numerals: true,
    frisian_export_allowed: false,
  },
];

export interface ElectionImportValidateMockOptions {
  election?: Election;
  matchingElection?: boolean;
  numberOfVoters?: number;
  selectedRegion?: RegionKey;
}

/// Get a mock response for election import validation
/// Defaults to GSB GR
export function electionImportValidateMockResponse({
  election,
  matchingElection = true,
  numberOfVoters = 0,
  selectedRegion,
}: ElectionImportValidateMockOptions = {}): ElectionDefinitionValidateResponse {
  const baseElection = election ? getNewElectionMockData(election) : getNewElectionMockData();
  switch (baseElection.committee_category) {
    case "CSB":
    case "HSB":
      return {
        committee_category: baseElection.committee_category,
        election: baseElection,
        hash: redactedHash,
      };
    case "NBSB":
      return {
        committee_category: baseElection.committee_category,
        election: baseElection,
        hash: redactedHash,
        polling_stations: postalPollingStationMockData,
        polling_station_definition_matches_election: matchingElection,
        number_of_voters: numberOfVoters,
      };
    case "GSB": {
      const gsb = gsbListMockData.find((region) => region.key.number === selectedRegion?.number);
      return {
        committee_category: baseElection.committee_category,
        hash: redactedHash,
        gsb_list: baseElection.category === "Municipal" ? [] : gsbListMockData,
        hsb_list: baseElection.category === "HouseOfRepresentatives" ? hsbListMockData : undefined,
        election: gsb
          ? {
              ...baseElection,
              location: gsb.name,
              authority_id: String(gsb.key.number).padStart(4, "0"),
              authority_name: gsb.name,
              authority_region: gsb.name,
            }
          : baseElection,
        polling_stations: pollingStationMockData,
        polling_station_definition_matches_election: matchingElection,
        number_of_voters: numberOfVoters,
      };
    }
  }
}
