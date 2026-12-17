import { readFile } from "node:fs/promises";
import { expect } from "@playwright/test";
import { createHSBElection } from "e2e-tests/helpers-utils/api-helpers/election-api-helpers";
import { eml110a_TK, eml230b_TK_district_2, eml510b_TK } from "e2e-tests/test-data/eml-files";
import type {
  AddSubCommitteeCertificateResponse,
  Election,
  SUB_COMMITTEE_CERTIFICATE_ADD_REQUEST_BODY,
  SUB_COMMITTEE_CERTIFICATE_ADD_REQUEST_PATH,
  SUB_COMMITTEE_CERTIFICATES_REQUEST_PATH,
  SubCommittee,
} from "@/types/generated/openapi";
import {
  changeCommitteeSessionStatus,
  fillInCommiteeSessionDetails,
} from "../helpers-utils/api-helpers/coordinator-api-helpers";
import { userFixtures } from "./user-fixtures";

type HSBFixtures = {
  // HSB election for House of Representatives and two subcommittees with one certificate added.
  electionHSBTKWithSubCommitteesCertificate: { election: Election; subCommittee: SubCommittee };
};

export const hsbFixtures = userFixtures.extend<HSBFixtures>({
  electionHSBTKWithSubCommitteesCertificate: async ({ adminOne, coordinatorOneHSB }, use) => {
    const election = await createHSBElection(adminOne, eml110a_TK, eml230b_TK_district_2, {
      category: "ElectoralDistrict",
      number: 2,
    });
    const electionId = election.id;

    // Set committee session status to DataEntry
    const electionDetails = await changeCommitteeSessionStatus(coordinatorOneHSB, electionId, "data_entry");

    // Fill in committee session details with default values
    await fillInCommiteeSessionDetails(coordinatorOneHSB, electionId, electionDetails.current_committee_session.id);

    // Admin: add the certificate of one of the subcommittees.
    const certificate = await readFile(eml510b_TK.certificatePath, "utf8");
    const certificateAddUrl: SUB_COMMITTEE_CERTIFICATE_ADD_REQUEST_PATH = `/api/elections/${electionId}/sub_committee_certificates`;
    const certificateAddBody: SUB_COMMITTEE_CERTIFICATE_ADD_REQUEST_BODY = { data: certificate };
    const certificateAddResponse = await adminOne.request.post(certificateAddUrl, { data: certificateAddBody });
    expect(certificateAddResponse.status()).toBe(201);

    const addedCertificate = (await certificateAddResponse.json()) as AddSubCommitteeCertificateResponse;

    // Retrieve the subcommittee that the certificate was added to.
    const subCommitteesUrl: SUB_COMMITTEE_CERTIFICATES_REQUEST_PATH = `/api/elections/${electionId}/sub_committee_certificates`;
    const subCommitteesRes = await adminOne.request.get(subCommitteesUrl);
    expect(subCommitteesRes.ok()).toBeTruthy();
    const subCommittees = (await subCommitteesRes.json()) as SubCommittee[];
    const subCommittee = subCommittees.find(({ id }) => id === addedCertificate.sub_committee_id);
    if (!subCommittee) throw new Error(`Sub committee ${addedCertificate.sub_committee_id} not found.`);

    await use({ election: election, subCommittee });
  },
});
