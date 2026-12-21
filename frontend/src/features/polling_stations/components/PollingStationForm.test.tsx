import { type UserEvent, userEvent } from "@testing-library/user-event";
import { beforeEach, describe, expect, test, vi } from "vitest";

import { postalPollingStationMockData } from "@/testing/api-mocks/PollingStationMockData";
import { PollingStationCreateHandler, PollingStationUpdateHandler } from "@/testing/api-mocks/RequestHandlers";
import { overrideOnce, server } from "@/testing/server";
import { render, screen, spyOnHandler, waitFor, within } from "@/testing/test-utils";
import type { ErrorResponse, PollingStation } from "@/types/generated/openapi";

import { PollingStationForm } from "./PollingStationForm";

function getInputs() {
  return {
    number: screen.getByRole("textbox", { name: "Nummer" }),
    name: screen.getByRole("textbox", { name: "Naam" }),
    numberOfVoters: screen.getByRole("textbox", { name: "Aantal kiesgerechtigden Optioneel" }),
    address: screen.getByRole("textbox", { name: "Straatnaam en huisnummer" }),
    postalCode: screen.getByRole("textbox", { name: "Postcode" }),
    locality: screen.getByRole("textbox", { name: "Plaats" }),
    typeOptionFixedLocation: screen.getByRole("radio", { name: "Vaste locatie" }),
    typeOptionSpecial: screen.getByRole("radio", { name: "Bijzonder (afwijkende openingstijden)" }),
    typeOptionMobile: screen.getByRole("radio", { name: "Mobiel" }),
  };
}

async function fillForm(user: UserEvent, testPollingStation: PollingStation | Omit<PollingStation, "id">) {
  const inputs = getInputs();
  await user.type(inputs.number, testPollingStation.number.toString());
  await user.type(inputs.name, testPollingStation.name);
  await user.type(inputs.address, testPollingStation.address);
  await user.type(inputs.postalCode, testPollingStation.postal_code);
  await user.type(inputs.locality, testPollingStation.locality);
  await user.type(inputs.numberOfVoters, String(testPollingStation.number_of_voters?.toString()));

  switch (testPollingStation.polling_station_type) {
    case "FixedLocation":
      await user.click(inputs.typeOptionFixedLocation);
      break;
    case "Special":
      await user.click(inputs.typeOptionSpecial);
      break;
    case "Mobile":
      await user.click(inputs.typeOptionMobile);
      break;
  }
}

describe("PollingStationForm GSB", () => {
  beforeEach(() => {
    server.use(PollingStationCreateHandler, PollingStationUpdateHandler);
  });

  describe("PollingStationForm create", () => {
    test("Successful create", async () => {
      const testPollingStation: Omit<PollingStation, "id"> = {
        election_id: 1,
        committee_session_id: 1,
        number: 1,
        name: "test",
        address: "Teststraat 1",
        postal_code: "1234 AB",
        locality: "test",
        polling_station_type: "FixedLocation",
        number_of_voters: 1,
      };

      const createdPollingStation: PollingStation = { id: 99, ...testPollingStation };
      overrideOnce("post", "/api/elections/1/polling_stations", 201, createdPollingStation);

      const onSaved = vi.fn();
      render(<PollingStationForm electionId={1} committeeCategory="GSB" onSaved={onSaved} />);

      const user = userEvent.setup();
      await fillForm(user, testPollingStation);

      await user.click(screen.getByRole("button", { name: "Opslaan en toevoegen" }));

      await waitFor(() => {
        expect(onSaved).toHaveBeenCalledWith(createdPollingStation);
      });
    });

    test("Validation required fields", async () => {
      const onSaved = vi.fn();
      render(<PollingStationForm electionId={1} committeeCategory="GSB" onSaved={onSaved} />);

      const user = userEvent.setup();
      await user.click(screen.getByRole("button", { name: "Opslaan en toevoegen" }));
      const inputs = getInputs();

      await waitFor(() => {
        expect(inputs.number).toBeInvalid();
        expect(inputs.number).toHaveAccessibleErrorMessage("Dit veld mag niet leeg zijn");
        expect(inputs.name).toBeInvalid();
        expect(inputs.name).toHaveAccessibleErrorMessage("Dit veld mag niet leeg zijn");
      });

      expect(onSaved).not.toHaveBeenCalled();
    });

    test("Validation client error - invalid polling station number: asd", async () => {
      const onSaved = vi.fn();
      render(<PollingStationForm electionId={1} committeeCategory="GSB" onSaved={onSaved} />);

      const user = userEvent.setup();

      const inputs = getInputs();

      await user.type(inputs.number, "asd");

      await user.click(screen.getByRole("button", { name: "Opslaan en toevoegen" }));

      await waitFor(() => {
        expect(inputs.number).toBeInvalid();
        expect(inputs.number).toHaveAccessibleErrorMessage("Dit is geen getal. Voer een getal in");
      });

      expect(onSaved).not.toHaveBeenCalled();
    });

    test("Validation client error - invalid polling station number: 0", async () => {
      const onSaved = vi.fn();
      render(<PollingStationForm electionId={1} committeeCategory="GSB" onSaved={onSaved} />);

      const user = userEvent.setup();

      const inputs = getInputs();

      await user.type(inputs.number, "0");

      await user.click(screen.getByRole("button", { name: "Opslaan en toevoegen" }));

      await waitFor(() => {
        expect(inputs.number).toBeInvalid();
        expect(inputs.number).toHaveAccessibleErrorMessage("Waarde is te laag");
      });

      expect(onSaved).not.toHaveBeenCalled();
    });

    test("Validation backend errors", async () => {
      const onSaved = vi.fn();
      render(<PollingStationForm electionId={1} committeeCategory="GSB" onSaved={onSaved} />);

      const testObj: Omit<PollingStation, "id"> = {
        election_id: 1,
        committee_session_id: 1,
        number: 42,
        name: "test",
        address: "Teststraat 5A",
        postal_code: "1234 AB",
        locality: "test",
        polling_station_type: "FixedLocation",
        number_of_voters: 1,
      };

      const user = userEvent.setup();
      await fillForm(user, testObj);

      overrideOnce("post", "/api/elections/1/polling_stations", 409, {
        error: "Polling station already exists",
        fatal: false,
        reference: "EntryNotUnique",
      } satisfies ErrorResponse);

      await user.click(screen.getByRole("button", { name: "Opslaan en toevoegen" }));

      const alert = await screen.findByRole("alert");
      expect(within(alert).getByRole("strong")).toHaveTextContent("Er bestaat al een stembureau met nummer 42.");
      expect(within(alert).getByRole("paragraph")).toHaveTextContent("Het nummer van het stembureau moet uniek zijn.");

      expect(onSaved).not.toHaveBeenCalled();
    });
  });

  describe("PollingStationForm update", () => {
    const testPollingStation: PollingStation = {
      id: 1,
      election_id: 1,
      committee_session_id: 1,
      number: 123,
      name: "test",
      address: "Teststraat 2",
      postal_code: "1234 AB",
      locality: "test",
      polling_station_type: "FixedLocation",
      number_of_voters: 1,
    };

    test.each([undefined, 42])("Successful update", async (prev_data_entry_id) => {
      const testObj: PollingStation = {
        ...testPollingStation,
        prev_data_entry_id,
      };

      const onSaved = vi.fn();
      render(<PollingStationForm electionId={1} committeeCategory="GSB" onSaved={onSaved} pollingStation={testObj} />);

      const user = userEvent.setup();

      const input = await screen.findByRole("textbox", { name: "Naam" });
      await user.clear(input);
      await user.type(input, "test2");

      await user.click(screen.getByRole("button", { name: "Wijzigingen opslaan" }));

      await waitFor(() => {
        expect(onSaved).toHaveBeenCalled();
      });
    });

    test("Number should be disabled when polling station is linked to previous session", () => {
      const testObj: PollingStation = {
        ...testPollingStation,
        prev_data_entry_id: 42,
      };
      const onSaved = vi.fn();

      // Disabled with prev_data_entry_id defined
      render(<PollingStationForm electionId={1} committeeCategory="GSB" onSaved={onSaved} pollingStation={testObj} />);
      expect(screen.queryByRole("textbox", { name: "Nummer" })).not.toBeInTheDocument();
      expect(screen.getByText("123")).toHaveClass("disabled_input");
    });

    test("Number should be enabled when polling station is not linked to previous session", () => {
      const testObj: PollingStation = {
        ...testPollingStation,
        prev_data_entry_id: undefined,
      };
      const onSaved = vi.fn();

      // Enabled with prev_data_entry_id undefined
      render(<PollingStationForm electionId={1} committeeCategory="GSB" onSaved={onSaved} pollingStation={testObj} />);
      expect(screen.queryByRole("textbox", { name: "Nummer" })).toBeInTheDocument();
    });
  });

  describe("PollingStationForm NBSB", () => {
    const testPostalPollingStation: PollingStation = {
      ...postalPollingStationMockData[1]!,
      id: 1,
      address: "Teststraat 1",
      postal_code: "1234 AB",
      locality: "Willemstad",
    };

    test("Only number and name are shown", () => {
      render(<PollingStationForm electionId={1} committeeCategory="NBSB" />);

      expect(screen.getByRole("textbox", { name: "Nummer" })).toBeVisible();
      expect(screen.getByRole("textbox", { name: "Naam" })).toBeVisible();
      expect(screen.queryByRole("radio")).not.toBeInTheDocument();
      expect(screen.queryByRole("textbox", { name: "Aantal kiesgerechtigden Optioneel" })).not.toBeInTheDocument();
      expect(screen.queryByText("Adres van het stembureau")).not.toBeInTheDocument();
    });

    test("Create sends no type and no number of voters", async () => {
      const create = spyOnHandler(PollingStationCreateHandler);
      const onSaved = vi.fn();
      render(<PollingStationForm electionId={1} committeeCategory="NBSB" onSaved={onSaved} />);

      const user = userEvent.setup();
      await user.type(screen.getByRole("textbox", { name: "Nummer" }), "1");
      await user.type(screen.getByRole("textbox", { name: "Naam" }), "Land Aruba te Oranjestad");
      await user.click(screen.getByRole("button", { name: "Opslaan en toevoegen" }));

      await waitFor(() => {
        expect(onSaved).toHaveBeenCalled();
      });
      expect(create).toHaveBeenCalledExactlyOnceWith({
        number: 1,
        name: "Land Aruba te Oranjestad",
        address: "",
        postal_code: "",
        locality: "",
      });
    });

    test("Update clears any existing address fields for a postal polling station", async () => {
      const update = spyOnHandler(PollingStationUpdateHandler);
      const onSaved = vi.fn();
      render(
        <PollingStationForm
          electionId={1}
          committeeCategory="NBSB"
          pollingStation={testPostalPollingStation}
          onSaved={onSaved}
        />,
      );

      const user = userEvent.setup();
      const name = screen.getByRole("textbox", { name: "Naam" });
      await user.clear(name);
      await user.type(name, "Land Curaçao te Punda");
      await user.click(screen.getByRole("button", { name: "Wijzigingen opslaan" }));

      await waitFor(() => {
        expect(onSaved).toHaveBeenCalled();
      });
      expect(update).toHaveBeenCalledExactlyOnceWith({
        number: 2,
        name: "Land Curaçao te Punda",
        address: "",
        postal_code: "",
        locality: "",
      });
    });
  });

  test("Client errors after server error", async () => {
    const onSaved = vi.fn();
    render(<PollingStationForm electionId={1} committeeCategory="GSB" onSaved={onSaved} />);
    const inputs = getInputs();

    const user = userEvent.setup();

    // generate server error
    overrideOnce("post", "/api/elections/1/polling_stations", 409, {
      error: "Polling station already exists",
      fatal: false,
      reference: "EntryNotUnique",
    } satisfies ErrorResponse);
    await user.type(inputs.number, "42");
    await user.type(inputs.name, "A great name");

    await user.click(screen.getByRole("button", { name: "Opslaan en toevoegen" }));

    const alert = await screen.findByRole("alert");
    expect(within(alert).getByRole("strong")).toHaveTextContent("Er bestaat al een stembureau met nummer 42.");
    expect(within(alert).getByRole("paragraph")).toHaveTextContent("Het nummer van het stembureau moet uniek zijn.");

    // generate client error
    await user.type(inputs.number, "asd");
    await user.click(screen.getByRole("button", { name: "Opslaan en toevoegen" }));

    await waitFor(() => {
      expect(inputs.number).toHaveAccessibleErrorMessage("Dit is geen getal. Voer een getal in");
    });

    expect(onSaved).not.toHaveBeenCalled();
  });
});
