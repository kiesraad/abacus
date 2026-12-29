import { Alert } from "@/components/ui/Alert/Alert";
import { Badge } from "@/components/ui/Badge/Badge";
import { Table } from "@/components/ui/Table/Table";
import { useUser } from "@/hooks/user/useUser";
import { t } from "@/i18n/translate";
import type { ElectionWithPoliticalGroups } from "@/types/generated/openapi";
import { getDataEntrySourceNumber } from "@/utils/dataEntrySource";
import { type DataEntryStatusWithUserStatus, getUrlForDataEntry } from "../utils/util";

export interface DataEntryListProps {
  election: ElectionWithPoliticalGroups;
  dataEntries: DataEntryStatusWithUserStatus[];
  showHeading: boolean;
}

export function DataEntryList({ election, dataEntries, showHeading }: DataEntryListProps) {
  const user = useUser();

  if (!user) {
    return null;
  }

  return (
    <>
      {showHeading && <h3 className="mb-lg">{t("data_entry_home.choose_polling_station")}</h3>}
      {dataEntries.length === 0 ? (
        <Alert type="notify" small>
          <p>{t("data_entry_home.there_are_no_polling_stations_left_to_fill_in")}</p>
        </Alert>
      ) : (
        <Table id="data_entry_list">
          <Table.Header>
            <Table.HeaderCell className="text-align-r">{t("number")}</Table.HeaderCell>
            <Table.HeaderCell>
              {election.committee_category === "NBSB"
                ? t("polling_station.postal")
                : t("polling_station.title.singular")}
            </Table.HeaderCell>
          </Table.Header>
          <Table.Body>
            {dataEntries.map((dataEntry) => {
              const source = dataEntry.statusEntry.source;
              return (
                <Table.Row
                  id={`data-entry-row-${source.number}`}
                  key={source.number}
                  to={getUrlForDataEntry(election.id, dataEntry.statusEntry)}
                >
                  <Table.NumberCell>{getDataEntrySourceNumber(source)}</Table.NumberCell>
                  <Table.Cell>
                    <span>{source.name}</span>
                    <Badge type={dataEntry.statusEntry.status} userRole={user.role} showIcon />
                  </Table.Cell>
                </Table.Row>
              );
            })}
          </Table.Body>
        </Table>
      )}
    </>
  );
}
