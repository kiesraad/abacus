import { NotFoundError } from "@/api/ApiResult";
import { DownloadButton } from "@/components/ui/DownloadButton/DownloadButton";
import { t, tx } from "@/i18n/translate";
import { cn } from "@/utils/classnames";
import { formatDateTimeFull } from "@/utils/dateTime";
import { getDistrictLabel } from "@/utils/election";
import cls from "../ElectionManagement.module.css";
import type { ElectionReportSectionProps } from "./utils";

export function HSBElectionReportSection({ election, committeeSession, sessionLabel }: ElectionReportSectionProps) {
  if (election.district.district !== "Specific") {
    throw new NotFoundError("error.not_found");
  }

  return (
    <>
      <h2 className="form_title">
        {t("election_report.counting_results")} {t("committee_category.HSB.abbreviation")}{" "}
        {getDistrictLabel(election.district, true)}
      </h2>
      <div className={cls.reportInfoSection}>
        {t("election_report.committee_session_started", {
          date_time: committeeSession.start_date_time
            ? formatDateTimeFull(new Date(committeeSession.start_date_time))
            : "",
        })}
        .
        <DownloadButton
          icon="download"
          href={`/api/elections/${election.id}/committee_sessions/${committeeSession.id}/download_zip_results_hsb`}
          title={t("election_management.HSB.download_definitive_documents", { sessionLabel: sessionLabel })}
          subtitle={t("election_management.zip_file")}
        />
      </div>
      <section className={cn(cls.reportInfoSection, "sm")}>
        <h3>{t("election_management.what_now")}?</h3>
        <p>{t(`election_management.HSB.save_files`)}</p>
        <section className="sm">
          <p>{t("election_management.zip_file_explanation")}</p>
          <ol>{tx("election_management.HSB.documents")}</ol>
          <p>{t(`election_management.upload_explanation`)}</p>
        </section>
      </section>
    </>
  );
}
