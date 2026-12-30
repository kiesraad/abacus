import { useLocation } from "react-router";
import { CommitteeSessionPausedModal } from "@/components/data_entry/CommitteeSessionPausedModal";
import { Footer } from "@/components/footer/Footer";
import { Messages } from "@/components/messages/Messages";
import { PageTitle } from "@/components/page_title/PageTitle";
import { Alert } from "@/components/ui/Alert/Alert";
import { CollapsibleDataEntryList } from "@/features/data_entry_home/components/CollapsibleDataEntryList";
import { DataEntryList } from "@/features/data_entry_home/components/DataEntryList";
import { UnfinishedEntriesList } from "@/features/data_entry_home/components/UnfinishedEntriesList";
import { useAvailableDataEntries } from "@/features/data_entry_home/hooks/useAvailableDataEntries";
import { useElection } from "@/hooks/election/useElection";
import { useElectionStatus } from "@/hooks/election/useElectionStatus";
import { useLiveData } from "@/hooks/useLiveData";
import { t } from "@/i18n/translate";
import { DataEntryPicker } from "./DataEntryPicker";
import { ElectionProgress } from "./ElectionProgress";

export function DataEntryHomePage() {
  const location = useLocation();
  const { currentCommitteeSession, election, refetch: refetchElection } = useElection();
  const { statuses, refetch: refetchStatuses } = useElectionStatus();
  const { dataEntryWithStatus, availableCurrentUser, inProgressCurrentUser } = useAvailableDataEntries(statuses);
  const polling_station_type = election.committee_category === "NBSB" ? "postal" : "regular";
  const pageTitle =
    location.hash === "#next"
      ? t(`data_entry_home.continue_next_polling_station.${polling_station_type}`)
      : t(`data_entry_home.which_polling_station.${polling_station_type}`);

  // live data polling (initial fetch + 30s interval + visibility change)
  useLiveData(refetchStatuses, true);
  useLiveData(refetchElection, true);

  return (
    <>
      <PageTitle title={`${t("data_entry.pick_polling_station")} - Abacus`} />
      <header>
        <section>
          <h1>{election.name}</h1>
        </section>
      </header>
      {currentCommitteeSession.status === "paused" && <CommitteeSessionPausedModal />}
      <Messages autoCloseTimeout={300_000} /> {/* auto close success alerts after 5 minutes */}
      {statuses.length > 0 && statuses.every((s) => s.status === "definitive") && (
        <Alert type="success">
          <strong className="heading-md">{t("data_entry.completed.all_entries_completed")}</strong>
          <p>{t("data_entry.completed.thank_you")}</p>
          <p>{t("data_entry.completed.info", { electionName: election.name })}</p>
          <p>{t("data_entry.completed.wait_for_instructions")}</p>
        </Alert>
      )}
      <main>
        <article>
          <fieldset>
            <legend className="mb-sm">
              <h2>{pageTitle}</h2>
            </legend>

            <UnfinishedEntriesList electionId={election.id} dataEntries={inProgressCurrentUser} />

            {election.committee_category === "GSB" ? (
              <>
                <DataEntryPicker dataEntryWithStatus={dataEntryWithStatus} />
                <CollapsibleDataEntryList
                  election={election}
                  availableDataEntries={availableCurrentUser}
                  onToggle={() => void refetchStatuses()}
                />
              </>
            ) : (
              <DataEntryList election={election} dataEntries={availableCurrentUser} showHeading={false} />
            )}
          </fieldset>
        </article>
        <ElectionProgress />
      </main>
      <Footer />
    </>
  );
}
