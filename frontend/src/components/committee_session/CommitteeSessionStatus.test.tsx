import { render, screen } from "@testing-library/react";
import { describe, expect, test } from "vitest";

import { type CommitteeSessionStatus, committeeCategoryValues } from "@/types/generated/openapi";

import {
  CommitteeSessionStatusWithIcon,
  CommitteeSessionStatusWithRightIcon,
  HeaderCommitteeSessionStatusWithIcon,
} from "./CommitteeSessionStatus";

type Scenario = [CommitteeSessionStatus, "coordinator" | "typist", string, string];

const testScenarios: Scenario[] = [
  ["created", "coordinator", "IconSettings", "Zitting voorbereiden"],
  ["in_preparation", "coordinator", "IconSettings", "Klaar voor invoer"],
  ["data_entry", "coordinator", "IconCheckHeart", "Invoer bezig"],
  ["paused", "coordinator", "IconHourglass", "Invoer gepauzeerd"],
  ["completed", "coordinator", "IconCheckVerified", "Invoer afgerond"],
  ["created", "typist", "IconClock", "Nog niet gestart"],
  ["in_preparation", "typist", "IconClock", "Nog niet gestart"],
  ["data_entry", "typist", "IconCheckHeart", "Je kan invoeren"],
  ["paused", "typist", "IconHourglass", "Invoer gepauzeerd"],
  ["completed", "typist", "IconCheckVerified", "Alles is ingevoerd"],
];

describe.each(committeeCategoryValues)("HeaderCommitteeSessionStatusWithIcon %s", (committeeCategory) => {
  test.each(testScenarios)("Status with icon for %s with role %s", (state, role, icon, label) => {
    render(
      <HeaderCommitteeSessionStatusWithIcon
        committeeCategory={committeeCategory}
        status={state}
        userRole={role}
        committeeSessionNumber={1}
      />,
    );
    expect(screen.getByText(label)).toBeVisible();
    if (label === "Invoer afgerond") {
      switch (committeeCategory) {
        case "GSB":
          expect(screen.getByText("(eerste zitting)")).toBeVisible();
          break;
        case "HSB":
          expect(screen.getByText("(zitting HSB)")).toBeVisible();
          break;
        case "CSB":
          expect(screen.getByText("(zitting CSB)")).toBeVisible();
          break;
      }
    }
    if (committeeCategory === "GSB") {
      expect(screen.getByRole("img", { hidden: true })).toHaveAttribute("data-icon", icon);
    }
  });
});

describe.each(committeeCategoryValues)("CommitteeSessionStatusWithIcon %s", (committeeCategory) => {
  test.each(testScenarios)("Status with icon for %s with role %s", (state, role, icon, label) => {
    render(<CommitteeSessionStatusWithIcon status={state} userRole={role} committeeCategory={committeeCategory} />);
    expect(screen.getByText(label)).toBeVisible();

    if (committeeCategory === "GSB") {
      expect(screen.getByRole("img", { hidden: true })).toHaveAttribute("data-icon", icon);
    }
  });
});

describe.each(committeeCategoryValues)("CommitteeSessionStatusWithRightIcon %s", (committeeCategory) => {
  test.each(testScenarios)("Status with right icon for %s with role %s", (state, role, icon, label) => {
    render(
      <CommitteeSessionStatusWithRightIcon status={state} userRole={role} committeeCategory={committeeCategory} />,
    );
    expect(screen.getByText(label)).toBeVisible();

    if (committeeCategory === "GSB") {
      expect(screen.getByRole("img", { hidden: true })).toHaveAttribute("data-icon", icon);
    }
  });
});
