import { type ReactNode, useState } from "react";
import { Navigate, useNavigate } from "react-router";

import { isError, isSuccess } from "@/api/ApiResult";
import { useCrud } from "@/api/useCrud";
import { Alert } from "@/components/ui/Alert/Alert";
import { Table } from "@/components/ui/Table/Table";
import { t } from "@/i18n/translate";
import type {
  ELECTION_IMPORT_VALIDATE_REQUEST_PATH,
  ElectionDefinitionValidateResponse,
  RegionDetails,
} from "@/types/generated/openapi";
import { sortList } from "@/utils/sorting";
import { useElectionCreateContext } from "../hooks/useElectionCreateContext";
import cls from "./SelectGSB.module.css";

function formatNumber(gsb: RegionDetails): string {
  return gsb.key.number === undefined ? "" : String(gsb.key.number).padStart(4, "0");
}

export function SelectHSB() {
  const { state, dispatch } = useElectionCreateContext();
  const navigate = useNavigate();
  const [error, setError] = useState<ReactNode | undefined>();
  const createPath: ELECTION_IMPORT_VALIDATE_REQUEST_PATH = `/api/elections/import/validate`;
  const { create } = useCrud<ElectionDefinitionValidateResponse>({ createPath });

  if (!state.hsbList) {
    return <Navigate to="/elections/create" />;
  }

  // Sort hsbList alphabetically (ignoring leading `'s-`)
  const hsbList = sortList(state.hsbList, (hsb) => hsb);

  async function selectHSB(district: RegionDetails) {
    const response = await create({
      committee_category: state.committeeCategory,
      election_data: state.electionDefinitionData,
      election_hash: state.electionDefinitionHash,
      candidate_data: state.candidateDefinitionData,
      candidate_hash: state.candidateDefinitionHash,
      selected_region: district.key,
    });

    if (isSuccess(response)) {
      dispatch({
        type: "SET_HSB_SELECTED",
        response: response.data,
        hsbSelected: district.key,
      });
      await navigate("/elections/create/list-of-candidates");
    } else if (isError(response)) {
      setError(response.message);
    }
  }

  return (
    <section className={cls.container}>
      <h2>{t("election.select_hsb.title")}</h2>
      {error && (
        <Alert type="error" title={t("election.select_hsb.error")} inline>
          <p>{error}</p>
        </Alert>
      )}
      <Table id="region_list" className="mt-lg">
        <Table.Header>
          <Table.HeaderCell numberWidth className="text-align-r">
            {t("number")}
          </Table.HeaderCell>
          <Table.HeaderCell>{t("committee_category.HSB.short")}</Table.HeaderCell>
        </Table.Header>
        <Table.Body className="fs-md">
          {hsbList.map((hsb) => (
            <Table.ClickRow
              key={`${hsb.key.category}-${hsb.key.number}`}
              id={`region-${formatNumber(hsb)}`}
              active={state.hsbSelected?.category === hsb.key.category && state.hsbSelected.number === hsb.key.number}
              onClick={() => void selectHSB(hsb)}
            >
              <Table.NumberCell>
                <strong>{formatNumber(hsb)}</strong>
              </Table.NumberCell>
              <Table.Cell className="break-word">{hsb.name}</Table.Cell>
            </Table.ClickRow>
          ))}
        </Table.Body>
      </Table>
    </section>
  );
}
