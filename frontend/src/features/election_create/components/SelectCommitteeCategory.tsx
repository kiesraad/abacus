import { type ReactNode, type SubmitEvent, useState } from "react";
import { Navigate, useNavigate } from "react-router";
import { Alert } from "@/components/ui/Alert/Alert";
import { Button } from "@/components/ui/Button/Button";
import { ChoiceList } from "@/components/ui/CheckboxAndRadio/ChoiceList";
import { Form } from "@/components/ui/Form/Form";
import { FormLayout } from "@/components/ui/Form/FormLayout";
import { t } from "@/i18n/translate";
import { type CommitteeCategory, committeeCategoryValues } from "@/types/generated/openapi";
import { StringFormData } from "@/utils/stringFormData";
import { isOneOf } from "@/utils/typeChecks";
import { useElectionCreateContext } from "../hooks/useElectionCreateContext";

interface CommitteeCategoryListProps {
  committeeCategory?: CommitteeCategory;
  csbDisabled: boolean;
  hsbAndNBSBHidden: boolean;
}

function CommitteeCategoryList({ committeeCategory, csbDisabled, hsbAndNBSBHidden }: CommitteeCategoryListProps) {
  return (
    <ChoiceList>
      <ChoiceList.Legend>{t("election.committee_category.choose")}</ChoiceList.Legend>
      <ChoiceList.Radio
        id="gsb"
        name="committee_category"
        label={t("committee_category.GSB.full")}
        defaultValue="GSB"
        defaultChecked={committeeCategory === "GSB" || !committeeCategory}
      ></ChoiceList.Radio>
      {!hsbAndNBSBHidden && (
        <ChoiceList.Radio
          id="nbsb"
          name="committee_category"
          label={t("committee_category.NBSB.full")}
          defaultValue="NBSB"
          defaultChecked={committeeCategory === "NBSB"}
        ></ChoiceList.Radio>
      )}
      {!hsbAndNBSBHidden && (
        <ChoiceList.Radio
          id="hsb"
          name="committee_category"
          label={t("committee_category.HSB.full")}
          defaultValue="HSB"
          defaultChecked={committeeCategory === "HSB"}
        ></ChoiceList.Radio>
      )}
      <ChoiceList.Radio
        id="csb"
        name="committee_category"
        label={t("committee_category.CSB.full")}
        defaultValue="CSB"
        defaultChecked={committeeCategory === "CSB" && !csbDisabled}
        disabled={csbDisabled}
      ></ChoiceList.Radio>
    </ChoiceList>
  );
}

export function SelectCommitteeCategory() {
  const { state, dispatch } = useElectionCreateContext();
  const navigate = useNavigate();
  const [error, setError] = useState<ReactNode | undefined>();

  // if no election data was stored, navigate back to beginning
  if (!state.election) {
    return <Navigate to="/elections/create" />;
  }

  // Only TK HSB and NBSB are supported
  const hsbAndNBSBHidden = state.election.category !== "HouseOfRepresentatives";
  // PS & TK CSB are not supported yet
  const csbDisabled = state.election.category === "Provincial" || state.election.category === "HouseOfRepresentatives";

  async function handleSubmit(event: SubmitEvent<HTMLFormElement>) {
    event.preventDefault();
    const formData = new StringFormData(event.currentTarget);
    const committeeCategory = formData.getString("committee_category");
    if (
      !isOneOf(committeeCategoryValues, committeeCategory) ||
      (committeeCategory === "CSB" && csbDisabled) ||
      (committeeCategory === "HSB" && hsbAndNBSBHidden) ||
      (committeeCategory === "NBSB" && hsbAndNBSBHidden)
    ) {
      setError(t("election.invalid_committee_category.description"));
      return;
    }

    dispatch({
      type: "SET_COMMITTEE_CATEGORY",
      committeeCategory,
    });
    if (committeeCategory === "CSB" || committeeCategory === "NBSB" || state.election?.category === "Municipal") {
      // Go to upload candidate lists directly
      await navigate("/elections/create/list-of-candidates");
    } else {
      // GSB PS/WS elections and HSB elections need a region to be selected first
      await navigate("/elections/create/select-region");
    }
  }

  return (
    <section className="md">
      <Form title={t("election.committee_category.title")} onSubmit={(e) => void handleSubmit(e)}>
        <FormLayout>
          <FormLayout.Section>
            {error && (
              <Alert type="error" title={t("election.invalid_committee_category.title")} inline>
                <p>{error}</p>
              </Alert>
            )}

            <p>{t("election.committee_category.description")}</p>

            <CommitteeCategoryList
              committeeCategory={state.committeeCategory}
              csbDisabled={csbDisabled}
              hsbAndNBSBHidden={hsbAndNBSBHidden}
            />
          </FormLayout.Section>

          <FormLayout.Controls>
            <Button type="submit">{t("next")}</Button>
          </FormLayout.Controls>
        </FormLayout>
      </Form>
    </section>
  );
}
