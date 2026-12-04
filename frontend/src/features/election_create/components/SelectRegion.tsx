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
import { sortHSBList, sortList } from "@/utils/sorting";
import { useElectionCreateContext } from "../hooks/useElectionCreateContext";
import cls from "./SelectRegion.module.css";

function formatNumber(gsb: RegionDetails): string {
  return gsb.key.number === undefined ? "" : String(gsb.key.number).padStart(4, "0");
}

export function SelectRegion() {
  const { state, dispatch } = useElectionCreateContext();
  const navigate = useNavigate();
  const [error, setError] = useState<ReactNode | undefined>();
  const createPath: ELECTION_IMPORT_VALIDATE_REQUEST_PATH = `/api/elections/import/validate`;
  const { create } = useCrud<ElectionDefinitionValidateResponse>({ createPath });

  if (
    (!state.gsbList && !state.hsbList) ||
    state.committeeCategory === undefined ||
    state.committeeCategory === "CSB"
  ) {
    return <Navigate to="/elections/create" />;
  }

  let regionList: RegionDetails[];
  if (state.committeeCategory === "GSB" && state.gsbList) {
    // Sort gsbList alphabetically (ignoring leading `'s-`)
    regionList = sortList(state.gsbList, (gsb) => gsb);
  } else if (state.committeeCategory === "HSB" && state.hsbList) {
    // Sort hsbList on district number
    regionList = sortHSBList(state.hsbList);
  } else {
    return <Navigate to="/elections/create" />;
  }

  async function selectRegion(region: RegionDetails) {
    const response = await create({
      committee_category: state.committeeCategory,
      election_data: state.electionDefinitionData,
      election_hash: state.electionDefinitionHash,
      candidate_data: state.candidateDefinitionData,
      candidate_hash: state.candidateDefinitionHash,
      selected_region: region.key,
    });

    if (isSuccess(response)) {
      dispatch({
        type: "SET_SELECTED_REGION",
        response: response.data,
        selectedRegion: region.key,
      });
      await navigate("/elections/create/list-of-candidates");
    } else if (isError(response)) {
      setError(response.message);
    }
  }

  return (
    <section className={cls.container}>
      <h2>{t(`election.select_region.${state.committeeCategory}.title`)}</h2>
      {error && (
        <Alert type="error" title={t(`election.select_region.${state.committeeCategory}.error`)} inline>
          <p>{error}</p>
        </Alert>
      )}
      <Table id="region_list" className="mt-lg">
        <Table.Header>
          <Table.HeaderCell numberWidth className="text-align-r">
            {t("number")}
          </Table.HeaderCell>
          <Table.HeaderCell>{t(`committee_category.${state.committeeCategory}.short`)}</Table.HeaderCell>
        </Table.Header>
        <Table.Body className="fs-md">
          {regionList.map((region) => {
            const region_number = state.committeeCategory === "HSB" ? region.key.number : formatNumber(region);
            return (
              <Table.ClickRow
                key={`${region.key.category}-${region.key.number}`}
                id={`region-${region_number}`}
                active={
                  state.selectedRegion?.category === region.key.category &&
                  state.selectedRegion.number === region.key.number
                }
                onClick={() => void selectRegion(region)}
              >
                <Table.NumberCell>
                  <strong>{region_number}</strong>
                </Table.NumberCell>
                <Table.Cell className="break-word">{region.name}</Table.Cell>
              </Table.ClickRow>
            );
          })}
        </Table.Body>
      </Table>
    </section>
  );
}
