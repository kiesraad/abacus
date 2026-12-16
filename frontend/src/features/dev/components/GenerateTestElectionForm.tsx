import { type ChangeEvent, Fragment, type SubmitEvent, useState } from "react";

import { isSuccess } from "@/api/ApiResult";
import { useApiClient } from "@/api/useApiClient";
import { Button } from "@/components/ui/Button/Button";
import { Checkbox } from "@/components/ui/CheckboxAndRadio/CheckboxAndRadio";
import { ChoiceList } from "@/components/ui/CheckboxAndRadio/ChoiceList";
import { Form } from "@/components/ui/Form/Form";
import { FormLayout } from "@/components/ui/Form/FormLayout";
import { InputField } from "@/components/ui/InputField/InputField";
import { t } from "@/i18n/translate";
import {
  type CommitteeCategory,
  committeeCategoryValues,
  type ElectionCategory,
  electionCategoryValues,
  type VoteCountingMethod,
  voteCountingMethodValues,
} from "@/types/generated/openapi";
import { StringFormData } from "@/utils/stringFormData";

const RANGE_HINT = "Gebruik notatie zoals 10..50 of 9..=45 of een enkel getal zoals 40";

const RANGE_FIELDS = [
  { key: "gsbs", label: "Aantal GSB's", placeholder: "5..10" },
  { key: "political_groups", label: "Aantal politieke partijen", placeholder: "20..50" },
  { key: "candidates_per_group", label: "Aantal kandidaten per partij", placeholder: "10..50" },
  { key: "polling_stations", label: "Aantal stembureaus", placeholder: "50..200" },
  { key: "voters", label: "Aantal kiezers", placeholder: "100_000..250_000" },
  { key: "seats", label: "Aantal zetels", placeholder: "9..=45" },
  { key: "first_data_entry", label: "Percentage stembureaus met afgeronde eerste invoer", placeholder: "100" },
  {
    key: "second_data_entry",
    label: "Percentage stembureaus met tweede invoer van de afgeronde eerste invoer",
    placeholder: "100",
  },
  { key: "turnout", label: "Opkomstpercentage", placeholder: "60..=85" },
  { key: "candidate_distribution_slope", label: "Kandidaten distributiehelling", placeholder: "1100" },
  { key: "political_group_distribution_slope", label: "Partijen distributiehelling", placeholder: "1100" },
] as const;

type RangeFieldKey = (typeof RANGE_FIELDS)[number]["key"];

type RangeFormState = Record<RangeFieldKey, string>;

interface FormState extends RangeFormState {
  committee_category: CommitteeCategory;
  counting_method: VoteCountingMethod | null;
  election_category: ElectionCategory;
  generate_p22_2_variants: boolean;
  generate_drawing_lots: boolean;
  with_data_entry: boolean;
}

// eslint-disable-next-line @typescript-eslint/no-unsafe-type-assertion
const INITIAL_RANGE_STATE: RangeFormState = Object.fromEntries(
  RANGE_FIELDS.map((field) => [field.key, ""] as const),
) as RangeFormState;

const INITIAL_FORM_STATE: FormState = {
  ...INITIAL_RANGE_STATE,
  committee_category: committeeCategoryValues[0],
  counting_method: voteCountingMethodValues[0],
  election_category: electionCategoryValues[0],
  generate_p22_2_variants: false,
  generate_drawing_lots: false,
  with_data_entry: true,
};

// biome-ignore lint/complexity/noExcessiveLinesPerFunction: TODO function should be refactored
export function GenerateTestElectionForm() {
  const client = useApiClient();
  const [formState, setFormState] = useState<FormState>(INITIAL_FORM_STATE);

  const updateRangeField = (field: RangeFieldKey) => (event: ChangeEvent<HTMLInputElement>) => {
    const value = event.target.value;
    setFormState((prev) => ({ ...prev, [field]: value }));
  };

  const handleBooleanChange = (event: ChangeEvent<HTMLInputElement>) => {
    const { checked, name } = event.target;
    setFormState((prev) => ({ ...prev, [name]: checked }));
  };

  const handleRadioChange = (event: ChangeEvent<HTMLInputElement>) => {
    const { name } = event.target;
    const value = event.target.value;
    setFormState((prev) => ({ ...prev, [name]: value }));
  };

  const submitForm = async (event: SubmitEvent<HTMLFormElement>) => {
    const formData = new StringFormData(event.currentTarget);
    const committee_category =
      formState.generate_p22_2_variants || formState.generate_drawing_lots
        ? "CSB"
        : formData.getString("committee_category");
    const counting_method = committee_category === "GSB" ? formData.getString("counting_method") : null;
    const election_category =
      formState.generate_p22_2_variants || formState.generate_drawing_lots
        ? "Municipal"
        : formData.getString("election_category");

    const payload = RANGE_FIELDS.reduce<Record<string, string | boolean | null>>(
      (acc, field) =>
        Object.assign(acc, { [field.key]: formState[field.key] ? formState[field.key] : field.placeholder }),
      {
        committee_category,
        counting_method,
        election_category,
        generate_p22_2_variants: formState.generate_p22_2_variants,
        generate_drawing_lots: formState.generate_drawing_lots,
        with_data_entry: formState.with_data_entry,
      },
    );

    try {
      const response = await client.postRequest("/api/generate_test_election", payload);

      if (isSuccess(response)) {
        window.location.reload();
      } else {
        throw response;
      }
    } catch (error) {
      window.alert(error instanceof Error ? error.message : String(error));
    }
  };

  return (
    <Form
      onSubmit={(event: SubmitEvent<HTMLFormElement>) => {
        event.preventDefault();
        void submitForm(event);
      }}
    >
      <FormLayout>
        <Checkbox
          id="generate-p22-2-variants"
          name="generate_p22_2_variants"
          label="Genereer meerdere verkiezingen voor P 22-2 varianten (CSB GR)"
          checked={formState.generate_p22_2_variants}
          onChange={handleBooleanChange}
        />
        <Checkbox
          id="generate-drawing-lots"
          name="generate_drawing_lots"
          label="Genereer meerdere verkiezingen met verschillende vormen van loting (CSB GR)"
          checked={formState.generate_drawing_lots}
          onChange={handleBooleanChange}
        />
        {formState.generate_p22_2_variants || formState.generate_drawing_lots || (
          <>
            <ChoiceList>
              <ChoiceList.Legend>{t("election.committee_category.title")}</ChoiceList.Legend>
              {/* TODO #4532: generate NBSB test elections */}
              {committeeCategoryValues
                .filter((committeeCategory) => committeeCategory !== "NBSB")
                .map((committeeCategory, index) => (
                  <ChoiceList.Radio
                    id={committeeCategory}
                    key={committeeCategory}
                    name="committee_category"
                    defaultChecked={index === 0}
                    defaultValue={committeeCategory}
                    label={t(`committee_category.${committeeCategory}.full`)}
                    onChange={handleRadioChange}
                  />
                ))}
            </ChoiceList>
            {formState.committee_category === "GSB" && (
              <ChoiceList>
                <ChoiceList.Legend>{t("counting_method_type")}</ChoiceList.Legend>
                {voteCountingMethodValues.map((countingMethod, index) => {
                  return (
                    <ChoiceList.Radio
                      id={countingMethod}
                      key={countingMethod}
                      name="counting_method"
                      defaultChecked={index === 0}
                      defaultValue={countingMethod}
                      label={`${t(countingMethod)} (${countingMethod})`}
                      onChange={handleRadioChange}
                    />
                  );
                })}
              </ChoiceList>
            )}
            <ChoiceList>
              <ChoiceList.Legend>{t("election.election_category.title")}</ChoiceList.Legend>
              {electionCategoryValues.map((electionCategory, index) => (
                <ChoiceList.Radio
                  id={electionCategory}
                  key={electionCategory}
                  name="election_category"
                  defaultChecked={index === 0}
                  defaultValue={electionCategory}
                  label={t(`election_category.${electionCategory}`)}
                  onChange={handleRadioChange}
                />
              ))}
            </ChoiceList>
            {RANGE_FIELDS.map((field) => {
              // Skip GSB's field when only one GSB is ever generated
              if (
                field.key === "gsbs" &&
                (formState.committee_category === "GSB" || formState.election_category === "Municipal")
              ) {
                return null;
              }

              // Only show polling stations field for GSBs
              if (field.key === "polling_stations" && formState.committee_category !== "GSB") {
                return null;
              }

              let hint = RANGE_HINT;
              if (field.key === "seats") {
                hint += ". Voor WS is het aantal zetels beperkt tot 19..=30.";
              }

              const input = (
                <InputField
                  id={field.key}
                  key={field.key}
                  name={field.key}
                  label={field.label}
                  placeholder={field.placeholder}
                  value={formState[field.key]}
                  onChange={updateRangeField(field.key)}
                  hint={hint}
                  fieldWidth="full"
                />
              );

              if (field.key === "seats") {
                return (
                  <Fragment key={field.key}>
                    {input}
                    <Checkbox
                      id="with-data-entry"
                      name="with_data_entry"
                      label="Inclusief invoer"
                      checked={formState.with_data_entry}
                      onChange={handleBooleanChange}
                    />
                  </Fragment>
                );
              }

              return input;
            })}
          </>
        )}
        <Button type="submit">Genereer verkiezing</Button>
      </FormLayout>
    </Form>
  );
}
