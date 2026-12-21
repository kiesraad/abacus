import type { Meta, StoryObj } from "@storybook/react-vite";
import { expect, fn } from "storybook/test";
import { t } from "@/i18n/translate";
import { NumberOfVotersForm } from "./NumberOfVotersForm";

const meta = {
  component: NumberOfVotersForm,
} satisfies Meta<typeof NumberOfVotersForm>;

export default meta;
type Story = StoryObj<typeof meta>;

export const GSB: Story = {
  args: {
    defaultValue: 0,
    title: t("election_management.how_many_voters.GSB"),
    instructions: t("election_management.enter_number_of_voters.GSB"),
    hint: t("election_management.enter_a_number"),
    button: t("save"),
    onSubmit: fn(),
  },
  play: async ({ args, canvas, userEvent }) => {
    await expect(
      canvas.getByRole("heading", { level: 2, name: "Hoeveel kiesgerechtigden telt het GSB?" }),
    ).toBeVisible();
    await expect(
      canvas.getByText(
        "Voer het aantal kiesgerechtigden voor deze verkiezing in zoals door de burgemeester en wethouders aan het gemeentelijk stembureau is doorgegeven.",
      ),
    ).toBeInTheDocument();
    await expect(canvas.getByText("Voer een getal in")).toBeInTheDocument();

    const inputField = canvas.getByRole("textbox", { name: "Aantal kiesgerechtigden" });
    await expect(inputField).toHaveValue("");

    const button = canvas.getByRole("button");
    await expect(button).toHaveAccessibleName("Opslaan");

    await userEvent.click(button);
    await expect(args.onSubmit).toHaveBeenCalledWith(0);

    await userEvent.type(inputField, "2000");
    await userEvent.click(button);
    await expect(args.onSubmit).toHaveBeenCalledWith(2000);
  },
};

export const NBSB: Story = {
  args: {
    defaultValue: 0,
    title: t("election_management.how_many_voters.NBSB"),
    instructions: t("election_management.enter_number_of_voters.NBSB"),
    hint: t("election_management.enter_a_number"),
    button: t("save"),
    onSubmit: fn(),
  },
  play: async ({ args, canvas, userEvent }) => {
    await expect(
      canvas.getByRole("heading", { level: 2, name: "Hoeveel kiesgerechtigden telt het NBSB?" }),
    ).toBeVisible();
    await expect(
      canvas.getByText(
        "Voer het aantal kiesgerechtigden met een woonplaats buiten Nederland in. Gebruik het aantal dat de burgemeester en wethouders voor deze verkiezing aan het nationaal briefstembureau hebben doorgegeven.",
      ),
    ).toBeInTheDocument();
    await expect(canvas.getByText("Voer een getal in")).toBeInTheDocument();

    const inputField = canvas.getByRole("textbox", { name: "Aantal kiesgerechtigden" });
    await expect(inputField).toHaveValue("");

    const button = canvas.getByRole("button");
    await expect(button).toHaveAccessibleName("Opslaan");

    await userEvent.click(button);
    await expect(args.onSubmit).toHaveBeenCalledWith(0);

    await userEvent.type(inputField, "2000");
    await userEvent.click(button);
    await expect(args.onSubmit).toHaveBeenCalledWith(2000);
  },
};
