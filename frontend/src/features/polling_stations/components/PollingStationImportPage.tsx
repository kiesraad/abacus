import { type ChangeEvent, type ReactNode, useState } from "react";
import { useNavigate } from "react-router";

import { ApiError, isSuccess, NotFoundError } from "@/api/ApiResult";
import { useCrud } from "@/api/useCrud";
import { PageTitle } from "@/components/page_title/PageTitle";
import { PollingStationsPreview } from "@/components/polling_station/PollingStationsPreview";
import { Alert } from "@/components/ui/Alert/Alert";
import { Button } from "@/components/ui/Button/Button";
import { FileInput } from "@/components/ui/FileInput/FileInput";
import { Form } from "@/components/ui/Form/Form";
import { FormLayout } from "@/components/ui/Form/FormLayout";
import { useElection } from "@/hooks/election/useElection";
import { useMessages } from "@/hooks/messages/useMessages";
import { t, tx } from "@/i18n/translate";
import type {
  POLLING_STATION_IMPORT_REQUEST_PATH,
  POLLING_STATION_VALIDATE_IMPORT_REQUEST_PATH,
  PollingStationListResponse,
  PollingStationsRequest,
  PollingStationValidateImportResponse,
} from "@/types/generated/openapi";
import { fileTooLargeError, isFileTooLarge } from "@/utils/uploadFileSize";

import { PollingStationAlert } from "./PollingStationAlert";

// biome-ignore lint/complexity/noExcessiveLinesPerFunction: TODO function should be refactored
export function PollingStationImportPage() {
  const { election } = useElection();
  const { pushMessage } = useMessages();
  const navigate = useNavigate();

  const [error, setError] = useState<ReactNode | undefined>();
  const [file, setFile] = useState<File | undefined>();
  const [validationResponse, setValidationResponse] = useState<PollingStationValidateImportResponse>();

  const parentUrl = `/elections/${election.id}/polling-stations`;
  const validatePath: POLLING_STATION_VALIDATE_IMPORT_REQUEST_PATH = `/api/elections/${election.id}/polling_stations/validate-import`;
  const importPath: POLLING_STATION_IMPORT_REQUEST_PATH = `/api/elections/${election.id}/polling_stations/import`;
  const { create: postImport } = useCrud<PollingStationListResponse>({ createPath: importPath });
  const { create: postValidate } = useCrud<PollingStationValidateImportResponse>({ createPath: validatePath });

  if (election.committee_category !== "GSB" && election.committee_category !== "NBSB") {
    throw new NotFoundError();
  }

  /**
   * Import the polling stations
   */
  async function importPollingStations(file: File) {
    const response = await postImport({
      file_name: file.name,
      polling_stations: await file.text(),
    } satisfies PollingStationsRequest);

    if (isSuccess(response)) {
      pushMessage({
        title: t("polling_station.message.polling_stations_imported", {
          number: response.data.polling_stations.length,
        }),
      });
      void navigate(parentUrl);
    } else {
      setError(response.message);
    }
  }

  /**
   * When a file is uploaded, backend validate the contents
   */
  // biome-ignore lint/complexity/noExcessiveCognitiveComplexity: TODO function should be refactored
  async function onFileChange(e: ChangeEvent<HTMLInputElement>) {
    const currentFile = e.target.files ? e.target.files[0] : undefined;
    if (currentFile !== undefined) {
      setFile(currentFile);
      if (await isFileTooLarge(currentFile)) {
        setError(fileTooLargeError(currentFile));
        return;
      }

      const data = await currentFile.text();
      const response = await postValidate({ data });

      if (isSuccess(response)) {
        setValidationResponse(response.data);
        setError(undefined);
      } else {
        setValidationResponse(undefined);

        // Response code 413 indicates that the file is too large
        if (response instanceof ApiError && response.code === 413) {
          setError(fileTooLargeError(currentFile));
        } else {
          setError(
            tx("election.invalid_polling_station_definition.description", {
              file: () => <strong>{currentFile.name}</strong>,
            }),
          );
        }
      }
    } else {
      setFile(undefined);
    }
  }

  // Show file upload button
  let content = (
    <Form
      title={
        election.committee_category === "GSB"
          ? t("election.import_polling_station_eml.GSB", { location: election.location })
          : t("election.import_polling_station_eml.NBSB")
      }
    >
      <FormLayout>
        <FormLayout.Section>
          {error && (
            <Alert type="error" title={t("election.invalid_polling_station_definition.title")} inline>
              <span>{error}</span>
            </Alert>
          )}

          <p>{t("polling_station.import_instructions")}</p>

          <FormLayout.Controls>
            <FileInput id="upload-eml" file={file} onChange={(e) => void onFileChange(e)}>
              {t("select_file")}
            </FileInput>
          </FormLayout.Controls>
        </FormLayout.Section>
      </FormLayout>
    </Form>
  );

  // Show polling stations and import button
  if (validationResponse && file) {
    content = (
      <Form title={t(`election.polling_stations.check.title.${election.committee_category}`)}>
        <FormLayout>
          <FormLayout.Section>
            {error && (
              <Alert type="error" title={t("election.invalid_polling_station_definition.title")} inline>
                <span>{error}</span>
              </Alert>
            )}

            {!validationResponse.polling_station_definition_matches_election && (
              <Alert
                type="warning"
                title={t("election.polling_station_definition_does_not_match_election.title")}
                inline
              >
                <p>
                  {tx("election.polling_station_definition_does_not_match_election.description", {
                    file: () => <strong>{file.name}</strong>,
                  })}
                </p>
              </Alert>
            )}

            <p>
              {tx("election.polling_stations.check.description", {
                file: () => <strong>{file.name}</strong>,
              })}
            </p>

            <PollingStationsPreview pollingStations={validationResponse.polling_stations} />
          </FormLayout.Section>
          <FormLayout.Controls>
            <Button onClick={() => void importPollingStations(file)}>{t("polling_station.import")}</Button>
          </FormLayout.Controls>
        </FormLayout>
      </Form>
    );
  }

  return (
    <>
      <PageTitle title={`${t("polling_station.title.plural")} - Abacus`} />
      <header>
        <section>
          <h1>{t("polling_station.import")}</h1>
        </section>
      </header>
      <PollingStationAlert />
      <main>
        <article>
          <section className="md">{content}</section>
        </article>
      </main>
    </>
  );
}
