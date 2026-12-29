import { DataEntryList } from "@/features/data_entry_home/components/DataEntryList";
import type { DataEntryStatusWithUserStatus } from "@/features/data_entry_home/utils/util";
import { t } from "@/i18n/translate";
import type { ElectionWithPoliticalGroups } from "@/types/generated/openapi";
import { cn } from "@/utils/classnames";
import cls from "./DataEntryHome.module.css";

interface CollapsibleDataEntryListProps {
  election: ElectionWithPoliticalGroups;
  availableDataEntries: DataEntryStatusWithUserStatus[];
  onToggle: () => void;
}

export function CollapsibleDataEntryList({ election, availableDataEntries, onToggle }: CollapsibleDataEntryListProps) {
  return (
    <div className={cls.dataEntryList}>
      <details onToggle={onToggle}>
        <summary>
          {t("data_entry_home.unknown_number")}
          <br />
          <span id="openList" className={cn("underlined", cls.pointer)}>
            {t("data_entry_home.view_list")}
          </span>
        </summary>
        <DataEntryList election={election} dataEntries={availableDataEntries} showHeading={true} />
      </details>
    </div>
  );
}
