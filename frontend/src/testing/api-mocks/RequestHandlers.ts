import { type HttpHandler, HttpResponse, http } from "msw";

import type {
  ACCOUNT_REQUEST_PARAMS,
  ACCOUNT_REQUEST_PATH,
  ACCOUNT_UPDATE_REQUEST_BODY,
  ACCOUNT_UPDATE_REQUEST_PARAMS,
  ACCOUNT_UPDATE_REQUEST_PATH,
  ADD_DECEASED_CANDIDATE_REQUEST_BODY,
  ADD_DECEASED_CANDIDATE_REQUEST_PARAMS,
  ADD_DECEASED_CANDIDATE_REQUEST_PATH,
  ADMIN_EXISTS_REQUEST_PARAMS,
  ADMIN_EXISTS_REQUEST_PATH,
  AddSubCommitteeCertificateResponse,
  ApportionmentState,
  AUDIT_LOG_LIST_REQUEST_PARAMS,
  AUDIT_LOG_LIST_REQUEST_PATH,
  AUDIT_LOG_LIST_USERS_REQUEST_PARAMS,
  AUDIT_LOG_LIST_USERS_REQUEST_PATH,
  AuditLogListResponse,
  CERTIFICATE_DETAILS_REQUEST_PARAMS,
  CERTIFICATE_DETAILS_REQUEST_PATH,
  CertificateDetailsResponse,
  ClaimDataEntryResponse,
  COMMITTEE_SESSION_CREATE_REQUEST_PARAMS,
  COMMITTEE_SESSION_CREATE_REQUEST_PATH,
  COMMITTEE_SESSION_DELETE_REQUEST_PARAMS,
  COMMITTEE_SESSION_DELETE_REQUEST_PATH,
  COMMITTEE_SESSION_INVESTIGATIONS_REQUEST_PARAMS,
  COMMITTEE_SESSION_INVESTIGATIONS_REQUEST_PATH,
  COMMITTEE_SESSION_STATUS_CHANGE_REQUEST_BODY,
  COMMITTEE_SESSION_STATUS_CHANGE_REQUEST_PARAMS,
  COMMITTEE_SESSION_STATUS_CHANGE_REQUEST_PATH,
  COMMITTEE_SESSION_UPDATE_REQUEST_BODY,
  COMMITTEE_SESSION_UPDATE_REQUEST_PARAMS,
  COMMITTEE_SESSION_UPDATE_REQUEST_PATH,
  CommitteeSession,
  CREATE_FIRST_ADMIN_REQUEST_BODY,
  CREATE_FIRST_ADMIN_REQUEST_PARAMS,
  CREATE_FIRST_ADMIN_REQUEST_PATH,
  DATA_ENTRY_CLAIM_REQUEST_PARAMS,
  DATA_ENTRY_CLAIM_REQUEST_PATH,
  DATA_ENTRY_DISCARD_REQUEST_PARAMS,
  DATA_ENTRY_DISCARD_REQUEST_PATH,
  DATA_ENTRY_FINALISE_REQUEST_PARAMS,
  DATA_ENTRY_FINALISE_REQUEST_PATH,
  DATA_ENTRY_GET_DIFFERENCES_REQUEST_PARAMS,
  DATA_ENTRY_GET_DIFFERENCES_REQUEST_PATH,
  DATA_ENTRY_GET_REQUEST_PARAMS,
  DATA_ENTRY_GET_REQUEST_PATH,
  DATA_ENTRY_RESET_REQUEST_PARAMS,
  DATA_ENTRY_RESET_REQUEST_PATH,
  DATA_ENTRY_RESOLVE_DIFFERENCES_REQUEST_BODY,
  DATA_ENTRY_RESOLVE_DIFFERENCES_REQUEST_PARAMS,
  DATA_ENTRY_RESOLVE_DIFFERENCES_REQUEST_PATH,
  DATA_ENTRY_RESOLVE_ERRORS_REQUEST_BODY,
  DATA_ENTRY_RESOLVE_ERRORS_REQUEST_PARAMS,
  DATA_ENTRY_RESOLVE_ERRORS_REQUEST_PATH,
  DATA_ENTRY_SAVE_REQUEST_BODY,
  DATA_ENTRY_SAVE_REQUEST_PARAMS,
  DATA_ENTRY_SAVE_REQUEST_PATH,
  DataEntryGetDifferencesResponse,
  DataEntryGetResponse,
  DataEntryStatusResponse,
  DELETE_DECEASED_CANDIDATE_REQUEST_BODY,
  DELETE_DECEASED_CANDIDATE_REQUEST_PARAMS,
  DELETE_DECEASED_CANDIDATE_REQUEST_PATH,
  DISMISS_PUBLIC_KEY_UPLOAD_REMINDER_REQUEST_PARAMS,
  DISMISS_PUBLIC_KEY_UPLOAD_REMINDER_REQUEST_PATH,
  ELECTION_DETAILS_REQUEST_PARAMS,
  ELECTION_DETAILS_REQUEST_PATH,
  ELECTION_IMPORT_REQUEST_BODY,
  ELECTION_IMPORT_REQUEST_PARAMS,
  ELECTION_IMPORT_REQUEST_PATH,
  ELECTION_IMPORT_VALIDATE_REQUEST_BODY,
  ELECTION_IMPORT_VALIDATE_REQUEST_PARAMS,
  ELECTION_IMPORT_VALIDATE_REQUEST_PATH,
  ELECTION_LIST_REQUEST_PARAMS,
  ELECTION_LIST_REQUEST_PATH,
  ELECTION_NUMBER_OF_VOTERS_CHANGE_REQUEST_BODY,
  ELECTION_NUMBER_OF_VOTERS_CHANGE_REQUEST_PARAMS,
  ELECTION_NUMBER_OF_VOTERS_CHANGE_REQUEST_PATH,
  ELECTION_STATUS_REQUEST_PARAMS,
  ELECTION_STATUS_REQUEST_PATH,
  ElectionDefinitionValidateResponse,
  ElectionDetailsResponse,
  ElectionListResponse,
  ElectionStatusResponse,
  ElectionWithPoliticalGroups,
  ErrorResponse,
  FINALISE_DECEASED_CANDIDATES_REQUEST_PARAMS,
  FINALISE_DECEASED_CANDIDATES_REQUEST_PATH,
  GET_APPORTIONMENT_STATE_REQUEST_PARAMS,
  GET_APPORTIONMENT_STATE_REQUEST_PATH,
  INITIALISED_REQUEST_PARAMS,
  INITIALISED_REQUEST_PATH,
  InvestigationListResponse,
  LOGIN_REQUEST_BODY,
  LOGIN_REQUEST_PARAMS,
  LOGIN_REQUEST_PATH,
  LoginResponse,
  POLLING_STATION_CREATE_REQUEST_BODY,
  POLLING_STATION_CREATE_REQUEST_PARAMS,
  POLLING_STATION_DELETE_REQUEST_PARAMS,
  POLLING_STATION_DELETE_REQUEST_PATH,
  POLLING_STATION_GET_REQUEST_PARAMS,
  POLLING_STATION_GET_REQUEST_PATH,
  POLLING_STATION_INVESTIGATION_CONCLUDE_REQUEST_BODY,
  POLLING_STATION_INVESTIGATION_CONCLUDE_REQUEST_PARAMS,
  POLLING_STATION_INVESTIGATION_CONCLUDE_REQUEST_PATH,
  POLLING_STATION_INVESTIGATION_CREATE_REQUEST_BODY,
  POLLING_STATION_INVESTIGATION_CREATE_REQUEST_PARAMS,
  POLLING_STATION_INVESTIGATION_CREATE_REQUEST_PATH,
  POLLING_STATION_INVESTIGATION_DELETE_REQUEST_PARAMS,
  POLLING_STATION_INVESTIGATION_DELETE_REQUEST_PATH,
  POLLING_STATION_INVESTIGATION_UPDATE_REQUEST_BODY,
  POLLING_STATION_INVESTIGATION_UPDATE_REQUEST_PARAMS,
  POLLING_STATION_INVESTIGATION_UPDATE_REQUEST_PATH,
  POLLING_STATION_LIST_REQUEST_PARAMS,
  POLLING_STATION_LIST_REQUEST_PATH,
  POLLING_STATION_UPDATE_REQUEST_BODY,
  POLLING_STATION_UPDATE_REQUEST_PARAMS,
  POLLING_STATION_UPDATE_REQUEST_PATH,
  PollingStation,
  PollingStationInvestigation,
  PollingStationListResponse,
  REGISTER_DECEASED_CANDIDATES_REQUEST_PARAMS,
  REGISTER_DECEASED_CANDIDATES_REQUEST_PATH,
  RESET_APPORTIONMENT_STATE_REQUEST_PARAMS,
  RESET_APPORTIONMENT_STATE_REQUEST_PATH,
  SaveDataEntryResponse,
  SKIP_DECEASED_CANDIDATES_REQUEST_PARAMS,
  SKIP_DECEASED_CANDIDATES_REQUEST_PATH,
  SUB_COMMITTEE_CERTIFICATE_ADD_REQUEST_BODY,
  SUB_COMMITTEE_CERTIFICATE_ADD_REQUEST_PARAMS,
  SUB_COMMITTEE_CERTIFICATE_ADD_REQUEST_PATH,
  SUB_COMMITTEE_CERTIFICATES_REQUEST_PARAMS,
  SUB_COMMITTEE_CERTIFICATES_REQUEST_PATH,
  SubCommittee,
  USER_CREATE_REQUEST_BODY,
  USER_CREATE_REQUEST_PARAMS,
  USER_CREATE_REQUEST_PATH,
  USER_DELETE_REQUEST_PARAMS,
  USER_DELETE_REQUEST_PATH,
  USER_GET_REQUEST_PARAMS,
  USER_GET_REQUEST_PATH,
  USER_LIST_REQUEST_PARAMS,
  USER_LIST_REQUEST_PATH,
  USER_UPDATE_REQUEST_BODY,
  USER_UPDATE_REQUEST_PARAMS,
  USER_UPDATE_REQUEST_PATH,
  User,
  UserListResponse,
} from "@/types/generated/openapi";

import { getCommitteeSessionMockData } from "./CommitteeSessionMockData";
import {
  claimDataEntryResponse,
  dataEntryHasErrorsGetMockResponse,
  dataEntryStatusDifferences,
  saveDataEntryResponse,
} from "./DataEntryMockData";
import {
  csbElectionDetailsMockResponse,
  electionDetailsMockResponse,
  electionImportMockResponse,
  electionImportValidateMockResponse,
  electionListMockResponse,
  hsbElectionDetailsMockResponse,
  investigationListMockResponse,
  nbsbElectionDetailsMockResponse,
} from "./ElectionMockData";
import { CSBStatusResponseMock, HSBStatusResponseMock, statusResponseMock } from "./ElectionStatusMockData";
import { logMockResponse } from "./LogMockData";
import { pollingStationMockData } from "./PollingStationMockData";
import { addCertificateResponse, subCommitteesMockData } from "./SubCommitteeMockData";
import { loginResponseMockData, userMockData } from "./UserMockData";

type ParamsToString<T> = {
  [P in keyof T]: string;
};

type PingParams = Record<string, never>;
type PingRequestBody = {
  ping: string;
};
type PingResponseBody = {
  pong: string;
};

// ping handler for testing
export const pingHandler = http.post<PingParams, PingRequestBody, PingResponseBody>("/ping", async ({ request }) => {
  const data = await request.json();

  const pong = data.ping || "pong";

  return HttpResponse.json({
    pong,
  });
});

export const AccountRequestHandler = http.get<ACCOUNT_REQUEST_PARAMS, null, LoginResponse>(
  "/api/account" satisfies ACCOUNT_REQUEST_PATH,
  () =>
    HttpResponse.json(loginResponseMockData, {
      status: 200,
      headers: { "x-session-expires-at": new Date(Date.now() + 1000 * 60 * 30).toString() },
    }),
);

export const AccountUpdateRequestHandler = http.put<
  ACCOUNT_UPDATE_REQUEST_PARAMS,
  ACCOUNT_UPDATE_REQUEST_BODY,
  LoginResponse
>("/api/account" satisfies ACCOUNT_UPDATE_REQUEST_PATH, () =>
  HttpResponse.json(loginResponseMockData, { status: 200 }),
);

export const LogRequestHandler = http.get<ParamsToString<AUDIT_LOG_LIST_REQUEST_PARAMS>, null, AuditLogListResponse>(
  "/api/log" satisfies AUDIT_LOG_LIST_REQUEST_PATH,
  () => HttpResponse.json(logMockResponse, { status: 200 }),
);

export const LogUsersRequestHandler = http.get<ParamsToString<AUDIT_LOG_LIST_USERS_REQUEST_PARAMS>, null, User[]>(
  "/api/log-users" satisfies AUDIT_LOG_LIST_USERS_REQUEST_PATH,
  () => HttpResponse.json(userMockData, { status: 200 }),
);

// committee session status change handler
export const CommitteeSessionStatusChangeRequestHandler = http.put<
  ParamsToString<COMMITTEE_SESSION_STATUS_CHANGE_REQUEST_PARAMS>,
  COMMITTEE_SESSION_STATUS_CHANGE_REQUEST_BODY
>("/api/elections/1/committee_sessions/1/status" satisfies COMMITTEE_SESSION_STATUS_CHANGE_REQUEST_PATH, () =>
  HttpResponse.json(null, { status: 200 }),
);

// committee session status change handler
export const HSBCommitteeSessionStatusChangeRequestHandler = http.put<
  ParamsToString<COMMITTEE_SESSION_STATUS_CHANGE_REQUEST_PARAMS>,
  COMMITTEE_SESSION_STATUS_CHANGE_REQUEST_BODY
>("/api/elections/7/committee_sessions/3/status" satisfies COMMITTEE_SESSION_STATUS_CHANGE_REQUEST_PATH, () =>
  HttpResponse.json(null, { status: 200 }),
);

// committee session status change handler
export const CSBCommitteeSessionStatusChangeRequestHandler = http.put<
  ParamsToString<COMMITTEE_SESSION_STATUS_CHANGE_REQUEST_PARAMS>,
  COMMITTEE_SESSION_STATUS_CHANGE_REQUEST_BODY
>("/api/elections/2/committee_sessions/2/status" satisfies COMMITTEE_SESSION_STATUS_CHANGE_REQUEST_PATH, () =>
  HttpResponse.json(null, { status: 200 }),
);

export const CommitteeSessionUpdateHandler = http.put<
  ParamsToString<COMMITTEE_SESSION_UPDATE_REQUEST_PARAMS>,
  COMMITTEE_SESSION_UPDATE_REQUEST_BODY
>(
  "/api/elections/1/committee_sessions/1" satisfies COMMITTEE_SESSION_UPDATE_REQUEST_PATH,
  () => new HttpResponse(null, { status: 200 }),
);

export const CommitteeSessionCreateHandler = http.post<
  ParamsToString<COMMITTEE_SESSION_CREATE_REQUEST_PARAMS>,
  null,
  CommitteeSession
>("/api/elections/1/committee_sessions" satisfies COMMITTEE_SESSION_CREATE_REQUEST_PATH, () => {
  const response: CommitteeSession = getCommitteeSessionMockData({ id: 2, number: 2, status: "created" });
  return HttpResponse.json(response, { status: 201 });
});

export const CommitteeSessionDeleteHandler = http.delete<ParamsToString<COMMITTEE_SESSION_DELETE_REQUEST_PARAMS>>(
  "/api/elections/1/committee_sessions/4" satisfies COMMITTEE_SESSION_DELETE_REQUEST_PATH,
  () => new HttpResponse(null, { status: 200 }),
);

// get investigation list handler
export const InvestigationListRequestHandler = http.get<
  ParamsToString<COMMITTEE_SESSION_INVESTIGATIONS_REQUEST_PARAMS>,
  null,
  InvestigationListResponse
>("/api/elections/1/committee_sessions/1/investigations" satisfies COMMITTEE_SESSION_INVESTIGATIONS_REQUEST_PATH, () =>
  HttpResponse.json(investigationListMockResponse, { status: 200 }),
);

// investigation handlers
export const PollingStationInvestigationCreateHandler = http.post<
  ParamsToString<POLLING_STATION_INVESTIGATION_CREATE_REQUEST_PARAMS>,
  POLLING_STATION_INVESTIGATION_CREATE_REQUEST_BODY,
  PollingStationInvestigation
>("/api/polling_stations/3/investigation" satisfies POLLING_STATION_INVESTIGATION_CREATE_REQUEST_PATH, () => {
  const response: PollingStationInvestigation = {
    polling_station_id: 3,
    reason: "Test reason",
  };
  return HttpResponse.json(response, { status: 201 });
});

export const PollingStationInvestigationConcludeHandler = http.post<
  ParamsToString<POLLING_STATION_INVESTIGATION_CONCLUDE_REQUEST_PARAMS>,
  POLLING_STATION_INVESTIGATION_CONCLUDE_REQUEST_BODY,
  PollingStationInvestigation
>(
  "/api/polling_stations/3/investigation/conclude" satisfies POLLING_STATION_INVESTIGATION_CONCLUDE_REQUEST_PATH,
  () => {
    const response: PollingStationInvestigation = {
      polling_station_id: 3,
      reason: "Test reason",
      findings: "Test findings",
      corrected_results: true,
    };
    return HttpResponse.json(response, { status: 200 });
  },
);

export const PollingStationInvestigationUpdateHandler = http.put<
  ParamsToString<POLLING_STATION_INVESTIGATION_UPDATE_REQUEST_PARAMS>,
  POLLING_STATION_INVESTIGATION_UPDATE_REQUEST_BODY,
  PollingStationInvestigation
>("/api/polling_stations/3/investigation" satisfies POLLING_STATION_INVESTIGATION_UPDATE_REQUEST_PATH, () => {
  const response: PollingStationInvestigation = {
    polling_station_id: 3,
    reason: "Test reason",
    findings: "Test findings",
    corrected_results: true,
  };
  return HttpResponse.json(response, { status: 200 });
});

export const PollingStationInvestigationDeleteHandler = http.delete<
  ParamsToString<POLLING_STATION_INVESTIGATION_DELETE_REQUEST_PARAMS>
>(
  "/api/polling_stations/3/investigation" satisfies POLLING_STATION_INVESTIGATION_DELETE_REQUEST_PATH,
  () => new HttpResponse(null, { status: 204 }),
);

// get election list handler
export const ElectionListRequestHandler = http.get<
  ParamsToString<ELECTION_LIST_REQUEST_PARAMS>,
  null,
  ElectionListResponse
>("/api/elections" satisfies ELECTION_LIST_REQUEST_PATH, () =>
  HttpResponse.json(electionListMockResponse, { status: 200 }),
);

// get election details handler
export const ElectionRequestHandler = http.get<
  ParamsToString<ELECTION_DETAILS_REQUEST_PARAMS>,
  null,
  ElectionDetailsResponse | ErrorResponse
>("/api/elections/1" satisfies ELECTION_DETAILS_REQUEST_PATH, () =>
  HttpResponse.json(electionDetailsMockResponse, { status: 200 }),
);

export const ElectionCertificateDetailsRequestHandler = http.get<
  ParamsToString<CERTIFICATE_DETAILS_REQUEST_PARAMS>,
  null,
  CertificateDetailsResponse
>("/api/elections/1/certificate_details" satisfies CERTIFICATE_DETAILS_REQUEST_PATH, () => {
  const response: CertificateDetailsResponse = {
    election_identifier: "AB2027_Aardenboezem",
    organizational_unit: "Abacus 1.2.0",
    common_name: "Gemeente Juinen",
    signature_algorithm: "RSA 4096-bit",
    not_before: "2026-01-01T00:00:00Z",
    not_after: "2026-04-01T00:00:00Z",
  };
  return HttpResponse.json(response, { status: 200 });
});

export const DismissPublicKeyUploadReminderRequestHandler = http.put<
  ParamsToString<DISMISS_PUBLIC_KEY_UPLOAD_REMINDER_REQUEST_PARAMS>
>(
  "/api/elections/1/dismiss_public_key_upload_reminder" satisfies DISMISS_PUBLIC_KEY_UPLOAD_REMINDER_REQUEST_PATH,
  () => new HttpResponse(null, { status: 204 }),
);

// get election details handler
export const NBSBElectionRequestHandler = http.get<
  ParamsToString<ELECTION_DETAILS_REQUEST_PARAMS>,
  null,
  ElectionDetailsResponse | ErrorResponse
>("/api/elections/8" satisfies ELECTION_DETAILS_REQUEST_PATH, () =>
  HttpResponse.json(nbsbElectionDetailsMockResponse, { status: 200 }),
);

// get election details handler
export const HSBElectionRequestHandler = http.get<
  ParamsToString<ELECTION_DETAILS_REQUEST_PARAMS>,
  null,
  ElectionDetailsResponse | ErrorResponse
>("/api/elections/7" satisfies ELECTION_DETAILS_REQUEST_PATH, () =>
  HttpResponse.json(hsbElectionDetailsMockResponse, { status: 200 }),
);

// get election details handler
export const CSBElectionRequestHandler = http.get<
  ParamsToString<ELECTION_DETAILS_REQUEST_PARAMS>,
  null,
  ElectionDetailsResponse | ErrorResponse
>("/api/elections/2" satisfies ELECTION_DETAILS_REQUEST_PATH, () =>
  HttpResponse.json(csbElectionDetailsMockResponse, { status: 200 }),
);

export const CSBSubCommitteeCertificatesRequestHandler = http.get<
  ParamsToString<SUB_COMMITTEE_CERTIFICATES_REQUEST_PARAMS>,
  null,
  SubCommittee[]
>("/api/elections/2/sub_committee_certificates" satisfies SUB_COMMITTEE_CERTIFICATES_REQUEST_PATH, () =>
  HttpResponse.json(subCommitteesMockData, { status: 200 }),
);

export const CSBSubCommitteeCertificateAddRequestHandler = http.post<
  ParamsToString<SUB_COMMITTEE_CERTIFICATE_ADD_REQUEST_PARAMS>,
  SUB_COMMITTEE_CERTIFICATE_ADD_REQUEST_BODY,
  AddSubCommitteeCertificateResponse
>("/api/elections/2/sub_committee_certificates" satisfies SUB_COMMITTEE_CERTIFICATE_ADD_REQUEST_PATH, () =>
  HttpResponse.json(addCertificateResponse, { status: 201 }),
);

// get election status handler
export const ElectionStatusRequestHandler = http.get<
  ParamsToString<ELECTION_STATUS_REQUEST_PARAMS>,
  null,
  ElectionStatusResponse
>("/api/elections/1/status" satisfies ELECTION_STATUS_REQUEST_PATH, () =>
  HttpResponse.json(statusResponseMock, { status: 200 }),
);

// get election status handler
export const HSBElectionStatusRequestHandler = http.get<
  ParamsToString<ELECTION_STATUS_REQUEST_PARAMS>,
  null,
  ElectionStatusResponse
>("/api/elections/7/status" satisfies ELECTION_STATUS_REQUEST_PATH, () =>
  HttpResponse.json(HSBStatusResponseMock, { status: 200 }),
);

// get election status handler
export const CSBElectionStatusRequestHandler = http.get<
  ParamsToString<ELECTION_STATUS_REQUEST_PARAMS>,
  null,
  ElectionStatusResponse
>("/api/elections/2/status" satisfies ELECTION_STATUS_REQUEST_PATH, () =>
  HttpResponse.json(CSBStatusResponseMock, { status: 200 }),
);

export const GSBABElectionImportRequestHandler = http.post<
  ParamsToString<ELECTION_IMPORT_REQUEST_PARAMS>,
  ELECTION_IMPORT_REQUEST_BODY,
  ElectionWithPoliticalGroups
>("/api/elections/import" satisfies ELECTION_IMPORT_REQUEST_PATH, () =>
  HttpResponse.json(electionImportMockResponse({ committeeCategory: "GSB", category: "WaterAuthority" }), {
    status: 201,
  }),
);

export const GSBGRElectionImportRequestHandler = http.post<
  ParamsToString<ELECTION_IMPORT_REQUEST_PARAMS>,
  ELECTION_IMPORT_REQUEST_BODY,
  ElectionWithPoliticalGroups
>("/api/elections/import" satisfies ELECTION_IMPORT_REQUEST_PATH, () =>
  HttpResponse.json(electionImportMockResponse({ committeeCategory: "GSB", category: "Municipal" }), { status: 201 }),
);

export const GSBPSElectionImportRequestHandler = http.post<
  ParamsToString<ELECTION_IMPORT_REQUEST_PARAMS>,
  ELECTION_IMPORT_REQUEST_BODY,
  ElectionWithPoliticalGroups
>("/api/elections/import" satisfies ELECTION_IMPORT_REQUEST_PATH, () =>
  HttpResponse.json(electionImportMockResponse({ committeeCategory: "GSB", category: "Provincial" }), { status: 201 }),
);

export const GSBTKElectionImportRequestHandler = http.post<
  ParamsToString<ELECTION_IMPORT_REQUEST_PARAMS>,
  ELECTION_IMPORT_REQUEST_BODY,
  ElectionWithPoliticalGroups
>("/api/elections/import" satisfies ELECTION_IMPORT_REQUEST_PATH, () =>
  HttpResponse.json(electionImportMockResponse({ committeeCategory: "GSB", category: "HouseOfRepresentatives" }), {
    status: 201,
  }),
);

export const NBSBTKElectionImportRequestHandler = http.post<
  ParamsToString<ELECTION_IMPORT_REQUEST_PARAMS>,
  ELECTION_IMPORT_REQUEST_BODY,
  ElectionWithPoliticalGroups
>("/api/elections/import" satisfies ELECTION_IMPORT_REQUEST_PATH, () =>
  HttpResponse.json(electionImportMockResponse({ committeeCategory: "NBSB", category: "HouseOfRepresentatives" }), {
    status: 201,
  }),
);

export const HSBTKElectionImportRequestHandler = http.post<
  ParamsToString<ELECTION_IMPORT_REQUEST_PARAMS>,
  ELECTION_IMPORT_REQUEST_BODY,
  ElectionWithPoliticalGroups
>("/api/elections/import" satisfies ELECTION_IMPORT_REQUEST_PATH, () =>
  HttpResponse.json(electionImportMockResponse({ committeeCategory: "HSB", category: "HouseOfRepresentatives" }), {
    status: 201,
  }),
);

export const CSBABElectionImportRequestHandler = http.post<
  ParamsToString<ELECTION_IMPORT_REQUEST_PARAMS>,
  ELECTION_IMPORT_REQUEST_BODY,
  ElectionWithPoliticalGroups
>("/api/elections/import" satisfies ELECTION_IMPORT_REQUEST_PATH, () =>
  HttpResponse.json(electionImportMockResponse({ committeeCategory: "CSB", category: "WaterAuthority" }), {
    status: 201,
  }),
);

export const CSBGRElectionImportRequestHandler = http.post<
  ParamsToString<ELECTION_IMPORT_REQUEST_PARAMS>,
  ELECTION_IMPORT_REQUEST_BODY,
  ElectionWithPoliticalGroups
>("/api/elections/import" satisfies ELECTION_IMPORT_REQUEST_PATH, () =>
  HttpResponse.json(electionImportMockResponse({ committeeCategory: "CSB", category: "Municipal" }), { status: 201 }),
);

export const ElectionImportValidateRequestHandler = http.post<
  ParamsToString<ELECTION_IMPORT_VALIDATE_REQUEST_PARAMS>,
  ELECTION_IMPORT_VALIDATE_REQUEST_BODY,
  ElectionDefinitionValidateResponse
>("/api/elections/import/validate" satisfies ELECTION_IMPORT_VALIDATE_REQUEST_PATH, () =>
  HttpResponse.json(electionImportValidateMockResponse(), { status: 200 }),
);

export const ElectionChangeNumberOfVotersHandler = http.put<
  ParamsToString<ELECTION_NUMBER_OF_VOTERS_CHANGE_REQUEST_PARAMS>,
  ELECTION_NUMBER_OF_VOTERS_CHANGE_REQUEST_BODY
>(
  "/api/elections/1/voters" satisfies ELECTION_NUMBER_OF_VOTERS_CHANGE_REQUEST_PATH,
  () => new HttpResponse(null, { status: 200 }),
);

export const LoginHandler = http.post<LOGIN_REQUEST_PARAMS, LOGIN_REQUEST_BODY, LoginResponse>(
  "/api/login" satisfies LOGIN_REQUEST_PATH,
  () => HttpResponse.json(loginResponseMockData, { status: 200 }),
);

export const InitialisedHandler = http.get<INITIALISED_REQUEST_PARAMS>(
  "/api/initialised" satisfies INITIALISED_REQUEST_PATH,
  () => new HttpResponse(null, { status: 200 }),
);

export const DataEntryGetDifferencesHandler = http.get<
  ParamsToString<DATA_ENTRY_GET_DIFFERENCES_REQUEST_PARAMS>,
  null,
  DataEntryGetDifferencesResponse
>("/api/data_entries/3/resolve_differences" satisfies DATA_ENTRY_GET_DIFFERENCES_REQUEST_PATH, () =>
  HttpResponse.json(dataEntryStatusDifferences, { status: 200 }),
);

export const DataEntryGetHandler = http.get<ParamsToString<DATA_ENTRY_GET_REQUEST_PARAMS>, null, DataEntryGetResponse>(
  "/api/data_entries/5/get" satisfies DATA_ENTRY_GET_REQUEST_PATH,
  () => HttpResponse.json(dataEntryHasErrorsGetMockResponse, { status: 200 }),
);

export const DataEntryResolveDifferencesHandler = http.post<
  ParamsToString<DATA_ENTRY_RESOLVE_DIFFERENCES_REQUEST_PARAMS>,
  DATA_ENTRY_RESOLVE_DIFFERENCES_REQUEST_BODY,
  DataEntryStatusResponse
>("/api/data_entries/3/resolve_differences" satisfies DATA_ENTRY_RESOLVE_DIFFERENCES_REQUEST_PATH, () =>
  HttpResponse.json({ status: "empty" }, { status: 200 }),
);

export const DataEntryResolveErrorsHandler = http.post<
  ParamsToString<DATA_ENTRY_RESOLVE_ERRORS_REQUEST_PARAMS>,
  DATA_ENTRY_RESOLVE_ERRORS_REQUEST_BODY,
  DataEntryStatusResponse
>("/api/data_entries/5/resolve_errors" satisfies DATA_ENTRY_RESOLVE_ERRORS_REQUEST_PATH, () =>
  HttpResponse.json({ status: "empty" }, { status: 200 }),
);

// get polling stations
export const PollingStationListRequestHandler = http.get<
  ParamsToString<POLLING_STATION_LIST_REQUEST_PARAMS>,
  null,
  PollingStationListResponse
>("/api/elections/1/polling_stations" satisfies POLLING_STATION_LIST_REQUEST_PATH, () => {
  const response: PollingStationListResponse = { polling_stations: pollingStationMockData };
  return HttpResponse.json(response, { status: 200 });
});

// save data entry handler
export const DataEntrySaveHandler = http.post<
  ParamsToString<DATA_ENTRY_SAVE_REQUEST_PARAMS>,
  DATA_ENTRY_SAVE_REQUEST_BODY,
  SaveDataEntryResponse | ErrorResponse
>("/api/data_entries/1/1" satisfies DATA_ENTRY_SAVE_REQUEST_PATH, () =>
  HttpResponse.json(saveDataEntryResponse, { status: 200 }),
);

// get data entry handler
export const DataEntryClaimHandler = http.post<
  ParamsToString<DATA_ENTRY_CLAIM_REQUEST_PARAMS>,
  null,
  ClaimDataEntryResponse | ErrorResponse
>("/api/data_entries/1/1/claim" satisfies DATA_ENTRY_CLAIM_REQUEST_PATH, () =>
  HttpResponse.json(claimDataEntryResponse, { status: 200 }),
);

// discard data entry handler
export const DataEntryDiscardHandler = http.delete<ParamsToString<DATA_ENTRY_DISCARD_REQUEST_PARAMS>>(
  "/api/data_entries/1/1" satisfies DATA_ENTRY_DISCARD_REQUEST_PATH,
  () => new HttpResponse(null, { status: 204 }),
);

// finalise data entry handler
export const DataEntryFinaliseHandler = http.post<
  ParamsToString<DATA_ENTRY_FINALISE_REQUEST_PARAMS>,
  null,
  DataEntryStatusResponse | ErrorResponse
>("/api/data_entries/1/1/finalise" satisfies DATA_ENTRY_FINALISE_REQUEST_PATH, () =>
  HttpResponse.json({ status: "first_entry_finalised" }, { status: 200 }),
);

// reset data entry handler
export const DataEntryResetHandler = http.delete<ParamsToString<DATA_ENTRY_RESET_REQUEST_PARAMS>>(
  "/api/data_entries/5" satisfies DATA_ENTRY_RESET_REQUEST_PATH,
  () => new HttpResponse(null, { status: 204 }),
);

export const PollingStationCreateHandler = http.post<
  ParamsToString<POLLING_STATION_CREATE_REQUEST_PARAMS>,
  POLLING_STATION_CREATE_REQUEST_BODY,
  PollingStation
>("/api/elections/1/polling_stations" satisfies POLLING_STATION_LIST_REQUEST_PATH, () =>
  HttpResponse.json(pollingStationMockData[1], { status: 201 }),
);

export const PollingStationDeleteHandler = http.delete<ParamsToString<POLLING_STATION_DELETE_REQUEST_PARAMS>>(
  "/api/elections/1/polling_stations/1" satisfies POLLING_STATION_DELETE_REQUEST_PATH,
  () => new HttpResponse(null, { status: 200 }),
);

export const PollingStationUpdateHandler = http.put<
  ParamsToString<POLLING_STATION_UPDATE_REQUEST_PARAMS>,
  POLLING_STATION_UPDATE_REQUEST_BODY,
  PollingStation
>("/api/elections/1/polling_stations/1" satisfies POLLING_STATION_UPDATE_REQUEST_PATH, () =>
  HttpResponse.json(pollingStationMockData[1], { status: 200 }),
);

export const PollingStationGetHandler = http.get<
  ParamsToString<POLLING_STATION_GET_REQUEST_PARAMS>,
  null,
  PollingStation
>("/api/elections/1/polling_stations/1" satisfies POLLING_STATION_GET_REQUEST_PATH, () =>
  HttpResponse.json(pollingStationMockData[0], { status: 200 }),
);

export const UserCreateRequestHandler = http.post<USER_CREATE_REQUEST_PARAMS, USER_CREATE_REQUEST_BODY, User>(
  "/api/users" satisfies USER_CREATE_REQUEST_PATH,
  () => HttpResponse.json(userMockData[0], { status: 200 }),
);

export const CreateFirstAdminRequestHandler = http.post<
  ParamsToString<CREATE_FIRST_ADMIN_REQUEST_PARAMS>,
  CREATE_FIRST_ADMIN_REQUEST_BODY,
  User
>("/api/initialise/first-admin" satisfies CREATE_FIRST_ADMIN_REQUEST_PATH, () =>
  HttpResponse.json(userMockData[0], { status: 200 }),
);

export const AdminExistsRequestHandler = http.get<ParamsToString<ADMIN_EXISTS_REQUEST_PARAMS>>(
  "/api/initialise/admin-exists" satisfies ADMIN_EXISTS_REQUEST_PATH,
  () => new HttpResponse(null, { status: 404 }),
);

export const UserGetRequestHandler = http.get<ParamsToString<USER_GET_REQUEST_PARAMS>>(
  "/api/users/1" satisfies USER_GET_REQUEST_PATH,
  () => HttpResponse.json(userMockData[0], { status: 200 }),
);

export const UserListRequestHandler = http.get<USER_LIST_REQUEST_PARAMS, null, UserListResponse>(
  "/api/users" satisfies USER_LIST_REQUEST_PATH,
  () => HttpResponse.json({ users: userMockData }, { status: 200 }),
);

export const UserUpdateRequestHandler = http.put<
  ParamsToString<USER_UPDATE_REQUEST_PARAMS>,
  USER_UPDATE_REQUEST_BODY,
  User
>("/api/users/1" satisfies USER_UPDATE_REQUEST_PATH, () => HttpResponse.json(userMockData[0], { status: 200 }));

export const UserDeleteRequestHandler = http.delete<ParamsToString<USER_DELETE_REQUEST_PARAMS>>(
  "/api/users/1" satisfies USER_DELETE_REQUEST_PATH,
  () => new HttpResponse(null, { status: 200 }),
);

export const GetApportionmentStateFinalisedRequestHandler = http.get<
  ParamsToString<GET_APPORTIONMENT_STATE_REQUEST_PARAMS>
>("/api/elections/2/apportionment/state" satisfies GET_APPORTIONMENT_STATE_REQUEST_PATH, () =>
  HttpResponse.json(
    {
      type: "Finalised",
      deceased_candidates: [],
      lists_drawn: [],
      candidates_drawn: [],
    } satisfies ApportionmentState,
    {
      status: 200,
    },
  ),
);

export const GetApportionmentStateRequestHandler = http.get<ParamsToString<GET_APPORTIONMENT_STATE_REQUEST_PARAMS>>(
  "/api/elections/3/apportionment/state" satisfies GET_APPORTIONMENT_STATE_REQUEST_PATH,
  () =>
    HttpResponse.json({ type: "Uninitialised" } satisfies ApportionmentState, {
      status: 200,
    }),
);

export const ResetApportionmentStateRequestHandler = http.post<
  ParamsToString<RESET_APPORTIONMENT_STATE_REQUEST_PARAMS>
>("/api/elections/3/apportionment/reset" satisfies RESET_APPORTIONMENT_STATE_REQUEST_PATH, () =>
  HttpResponse.json({ type: "Uninitialised" } satisfies ApportionmentState, {
    status: 200,
  }),
);

export const RegisterDeceasedCandidatesRequestHandler = http.post<
  ParamsToString<REGISTER_DECEASED_CANDIDATES_REQUEST_PARAMS>
>(
  "/api/elections/3/apportionment/register_deceased_candidates" satisfies REGISTER_DECEASED_CANDIDATES_REQUEST_PATH,
  () =>
    HttpResponse.json({ deceased_candidates: [], type: "RegisteringDeceasedCandidates" } satisfies ApportionmentState, {
      status: 200,
    }),
);

export const SkipDeceasedCandidatesRequestHandler = http.post<ParamsToString<SKIP_DECEASED_CANDIDATES_REQUEST_PARAMS>>(
  "/api/elections/3/apportionment/skip_deceased_candidates" satisfies SKIP_DECEASED_CANDIDATES_REQUEST_PATH,
  () =>
    HttpResponse.json(
      {
        deceased_candidates: [],
        lists_drawn: [],
        candidates_drawn: [],
        type: "Finalised",
      } satisfies ApportionmentState,
      { status: 200 },
    ),
);

export const AddDeceasedCandidateRequestHandler = http.post<
  ParamsToString<ADD_DECEASED_CANDIDATE_REQUEST_PARAMS>,
  ADD_DECEASED_CANDIDATE_REQUEST_BODY
>("/api/elections/3/apportionment/add_deceased_candidate" satisfies ADD_DECEASED_CANDIDATE_REQUEST_PATH, () =>
  HttpResponse.json(
    {
      deceased_candidates: [
        { pg_number: 1, candidate_number: 1 },
        { pg_number: 1, candidate_number: 2 },
      ],
      type: "RegisteringDeceasedCandidates",
    } satisfies ApportionmentState,
    {
      status: 200,
    },
  ),
);

export const DeleteDeceasedCandidateRequestHandler = http.post<
  ParamsToString<DELETE_DECEASED_CANDIDATE_REQUEST_PARAMS>,
  DELETE_DECEASED_CANDIDATE_REQUEST_BODY
>("/api/elections/3/apportionment/delete_deceased_candidate" satisfies DELETE_DECEASED_CANDIDATE_REQUEST_PATH, () =>
  HttpResponse.json({ deceased_candidates: [], type: "RegisteringDeceasedCandidates" } satisfies ApportionmentState, {
    status: 200,
  }),
);

export const FinaliseDeceasedCandidatesRequestHandler = http.post<
  ParamsToString<FINALISE_DECEASED_CANDIDATES_REQUEST_PARAMS>
>(
  "/api/elections/3/apportionment/finalise_deceased_candidates" satisfies FINALISE_DECEASED_CANDIDATES_REQUEST_PATH,
  () =>
    HttpResponse.json(
      {
        deceased_candidates: [],
        lists_drawn: [],
        candidates_drawn: [],
        type: "Finalised",
      } satisfies ApportionmentState,
      { status: 200 },
    ),
);

export const handlers: HttpHandler[] = [
  pingHandler,
  AccountRequestHandler,
  AccountUpdateRequestHandler,
  LogRequestHandler,
  LogUsersRequestHandler,
  CommitteeSessionStatusChangeRequestHandler,
  HSBCommitteeSessionStatusChangeRequestHandler,
  CSBCommitteeSessionStatusChangeRequestHandler,
  CommitteeSessionUpdateHandler,
  CommitteeSessionCreateHandler,
  CommitteeSessionDeleteHandler,
  InvestigationListRequestHandler,
  PollingStationInvestigationCreateHandler,
  PollingStationInvestigationConcludeHandler,
  PollingStationInvestigationDeleteHandler,
  PollingStationInvestigationUpdateHandler,
  ElectionListRequestHandler,
  ElectionRequestHandler,
  ElectionCertificateDetailsRequestHandler,
  DismissPublicKeyUploadReminderRequestHandler,
  NBSBElectionRequestHandler,
  HSBElectionRequestHandler,
  CSBElectionRequestHandler,
  CSBSubCommitteeCertificatesRequestHandler,
  CSBSubCommitteeCertificateAddRequestHandler,
  ElectionStatusRequestHandler,
  HSBElectionStatusRequestHandler,
  CSBElectionStatusRequestHandler,
  GSBABElectionImportRequestHandler,
  GSBGRElectionImportRequestHandler,
  GSBPSElectionImportRequestHandler,
  GSBTKElectionImportRequestHandler,
  NBSBTKElectionImportRequestHandler,
  HSBTKElectionImportRequestHandler,
  CSBABElectionImportRequestHandler,
  CSBGRElectionImportRequestHandler,
  ElectionImportValidateRequestHandler,
  ElectionChangeNumberOfVotersHandler,
  LoginHandler,
  InitialisedHandler,
  DataEntryGetDifferencesHandler,
  DataEntryGetHandler,
  DataEntryResolveDifferencesHandler,
  DataEntryResolveErrorsHandler,
  PollingStationListRequestHandler,
  DataEntrySaveHandler,
  DataEntryClaimHandler,
  DataEntryDiscardHandler,
  DataEntryFinaliseHandler,
  DataEntryResetHandler,
  PollingStationCreateHandler,
  PollingStationDeleteHandler,
  PollingStationUpdateHandler,
  PollingStationGetHandler,
  UserCreateRequestHandler,
  CreateFirstAdminRequestHandler,
  AdminExistsRequestHandler,
  UserGetRequestHandler,
  UserListRequestHandler,
  UserUpdateRequestHandler,
  UserDeleteRequestHandler,
  GetApportionmentStateFinalisedRequestHandler,
  GetApportionmentStateRequestHandler,
  ResetApportionmentStateRequestHandler,
  RegisterDeceasedCandidatesRequestHandler,
  SkipDeceasedCandidatesRequestHandler,
  AddDeceasedCandidateRequestHandler,
  DeleteDeceasedCandidateRequestHandler,
  FinaliseDeceasedCandidatesRequestHandler,
];
