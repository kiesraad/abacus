import type { CommitteeSession, Election } from "@/types/generated/openapi";

export interface ElectionReportSectionProps {
  election: Election;
  committeeSession: CommitteeSession;
  sessionLabel: string;
}
