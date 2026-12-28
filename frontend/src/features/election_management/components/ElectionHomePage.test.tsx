import { render as rtlRender } from "@testing-library/react";
import { userEvent } from "@testing-library/user-event";
import { HttpResponse, http } from "msw";
import type { ReactNode } from "react";
import * as ReactRouter from "react-router";
import { RouterProvider } from "react-router";
import { beforeEach, describe, expect, test, vi } from "vitest";
import { ApiProvider } from "@/api/ApiProvider";
import { ErrorBoundary } from "@/components/error/ErrorBoundary";
import { electionManagementRoutes } from "@/features/election_management/routes";
import { ElectionProvider } from "@/hooks/election/ElectionProvider";
import { ElectionStatusProvider } from "@/hooks/election/ElectionStatusProvider";
import { MessagesProvider } from "@/hooks/messages/MessagesProvider";
import {
  getCommitteeSessionListMockData,
  getCSBCommitteeSessionMockData,
  getHSBCommitteeSessionMockData,
  getNBSBCommitteeSessionMockData,
} from "@/testing/api-mocks/CommitteeSessionMockData";
import {
  getCSBElectionMockData,
  getElectionMockData,
  getHSBElectionMockData,
  getNBSBElectionMockData,
} from "@/testing/api-mocks/ElectionMockData";
import {
  CommitteeSessionCreateHandler,
  CommitteeSessionDeleteHandler,
  DismissPublicKeyUploadReminderRequestHandler,
  ElectionRequestHandler,
  GetApportionmentStateFinalisedRequestHandler,
  NBSBElectionRequestHandler,
} from "@/testing/api-mocks/RequestHandlers";
import { getRouter, type Router } from "@/testing/router";
import { overrideOnce, server } from "@/testing/server";
import { TestUserProvider } from "@/testing/TestUserProvider";
import { expectConflictErrorPage, render, screen, setupTestRouter, spyOnHandler, within } from "@/testing/test-utils";
import type {
  CommitteeSession,
  ELECTION_DOWNLOAD_N_10_1_INLEGVEL_REQUEST_PATH,
  ELECTION_DOWNLOAD_N_10_1_REQUEST_PATH,
  ELECTION_DOWNLOAD_N_10_2_REQUEST_PATH,
  ELECTION_DOWNLOAD_N_29_1_REQUEST_PATH,
  ELECTION_DOWNLOAD_N_29_2_REQUEST_PATH,
  ELECTION_DOWNLOAD_NA_14_1_VERSIE1_REQUEST_PATH,
  ELECTION_DOWNLOAD_NA_31_2_BIJLAGE1_REQUEST_PATH,
  ElectionDetailsResponse,
  ElectionId,
  ErrorResponse,
  Role,
} from "@/types/generated/openapi";
import * as download from "@/utils/download";
import { ElectionHomePage } from "./ElectionHomePage";

const navigate = vi.fn();

const renderPage = (userRole: Role, electionId: ElectionId) => {
  render(
    <TestUserProvider userRole={userRole}>
      <ElectionProvider electionId={electionId}>
        <ElectionStatusProvider electionId={electionId}>
          <MessagesProvider>
            <ElectionHomePage />
          </MessagesProvider>
        </ElectionStatusProvider>
      </ElectionProvider>
    </TestUserProvider>,
  );
};

const renderGSBPage = async (userRole: Role) => {
  renderPage(userRole, 1);
  expect(await screen.findByRole("heading", { level: 1, name: "Gemeenteraad Heemdamseburg 2026" })).toBeVisible();
  expect(await screen.findByRole("heading", { level: 2, name: "Gemeentelijk stembureau Heemdamseburg" })).toBeVisible();
};

const renderNBSBPage = async (userRole: Role) => {
  renderPage(userRole, 8);
  expect(await screen.findByRole("heading", { level: 1, name: "Tweede Kamer 2025" })).toBeVisible();
  expect(await screen.findByRole("heading", { level: 2, name: "Nationaal briefstembureau" })).toBeVisible();
};

const renderHSBPage = async (userRole: Role) => {
  renderPage(userRole, 7);
  expect(await screen.findByRole("heading", { level: 1, name: "Tweede Kamer 2025" })).toBeVisible();
  expect(await screen.findByRole("heading", { level: 2, name: "Hoofdstembureau Juinen" })).toBeVisible();
};

const renderCSBPage = async (userRole: Role) => {
  renderPage(userRole, 2);
  expect(await screen.findByRole("heading", { level: 1, name: "Gemeenteraad Heemdamseburg 2026" })).toBeVisible();
  expect(await screen.findByRole("heading", { level: 2, name: "Centraal stembureau Heemdamseburg" })).toBeVisible();
};

describe("ElectionHomePage", () => {
  describe("GSB", () => {
    beforeEach(() => {
      overrideOnce("get", "/api/elections/1/status", 200, {
        statuses: [],
      });
    });

    test("Shows committee session card(s) and election information table", async () => {
      const committeeSessionData: Partial<CommitteeSession> = {
        status: "data_entry",
        location: "Den Haag",
        start_date_time: "2026-03-18T21:36:00",
      };
      const electionData = getElectionMockData({}, committeeSessionData);
      electionData.committee_sessions = getCommitteeSessionListMockData(committeeSessionData);
      server.use(
        http.get("/api/elections/1", () =>
          HttpResponse.json(electionData satisfies ElectionDetailsResponse, { status: 200 }),
        ),
      );

      await renderGSBPage("coordinator_gsb");

      const committee_session_cards = await screen.findByTestId("committee-session-cards");
      expect(committee_session_cards).toBeVisible();

      expect(within(committee_session_cards).getByTestId("session-4")).toHaveTextContent(
        /Vierde zitting — Invoer bezig/,
      );
      expect(within(committee_session_cards).getByTestId("session-3")).toHaveTextContent(
        /Derde zitting — Invoer afgerond/,
      );
      expect(within(committee_session_cards).getByTestId("session-2")).toHaveTextContent(
        /Tweede zitting — Invoer afgerond/,
      );
      expect(within(committee_session_cards).getByTestId("session-1")).toHaveTextContent(
        /Eerste zitting — Invoer afgerond/,
      );

      expect(screen.queryByRole("button", { name: "Nieuwe zitting voorbereiden" })).not.toBeInTheDocument();
      expect(screen.queryByRole("button", { name: "Zitting verwijderen" })).not.toBeInTheDocument();

      expect(await screen.findByRole("heading", { level: 3, name: "Over deze verkiezing" })).toBeVisible();
      const election_information_table = await screen.findByTestId("election-information-table");
      expect(election_information_table).toBeVisible();
      expect(election_information_table).toHaveTableContent([
        ["Verkiezing", "Gemeenteraad Heemdamseburg 2026, 30 november"],
        ["Lijsten en kandidaten", "2 lijsten en 31 kandidaten"],
        ["Gebiedsaanduiding", "0035 - Heemdamseburg"],
        ["Aantal kiesgerechtigden", "2.000"],
        ["Type stembureau", "Gemeentelijk stembureau"],
        ["Stembureaus", "8 stembureaus"],
        ["Type stemopneming", "Centrale stemopneming"],
      ]);
    });

    describe("Add committee session", () => {
      test("With details, modal shows and adds session", async () => {
        const user = userEvent.setup();
        server.use(CommitteeSessionCreateHandler);
        const sessionCreateRequestSpy = spyOnHandler(CommitteeSessionCreateHandler);
        const electionData = getElectionMockData(
          {},
          { status: "completed", start_date_time: "2026-03-18T21:36:00", location: "Test Location" },
        );
        server.use(
          http.get("/api/elections/1", () =>
            HttpResponse.json(electionData satisfies ElectionDetailsResponse, { status: 200 }),
          ),
        );

        await renderGSBPage("coordinator_gsb");

        const committee_session_cards = await screen.findByTestId("committee-session-cards");
        expect(committee_session_cards).toBeVisible();
        expect(within(committee_session_cards).getByTestId("session-1")).toHaveTextContent(
          /Eerste zitting — Invoer afgerond/,
        );
        expect(screen.queryByRole("button", { name: "Zitting verwijderen" })).not.toBeInTheDocument();

        const createButton = screen.getByRole("button", { name: "Nieuwe zitting voorbereiden" });
        expect(createButton).toBeVisible();

        await user.click(createButton);

        const modal = await screen.findByRole("dialog");
        expect(modal).toBeVisible();
        const title = within(modal).getByText("Onderzoek in opdracht van het CSB?");
        expect(title).toBeVisible();

        const addButton = within(modal).getByRole("button", { name: "Ja, zitting toevoegen" });
        expect(addButton).toBeVisible();
        await user.click(addButton);

        expect(sessionCreateRequestSpy).toHaveBeenCalledOnce();
      });

      test("Without details, modal 'missing committee session details' is shown", async () => {
        vi.spyOn(ReactRouter, "useNavigate").mockImplementation(() => navigate);

        const user = userEvent.setup();
        server.use(CommitteeSessionCreateHandler);
        const sessionCreateRequestSpy = spyOnHandler(CommitteeSessionCreateHandler);
        const electionData = getElectionMockData({}, { status: "completed" });
        server.use(
          http.get("/api/elections/1", () =>
            HttpResponse.json(electionData satisfies ElectionDetailsResponse, { status: 200 }),
          ),
        );

        await renderGSBPage("coordinator_gsb");

        expect(screen.queryByRole("button", { name: "Zitting verwijderen" })).not.toBeInTheDocument();
        await user.click(screen.getByRole("button", { name: "Nieuwe zitting voorbereiden" }));

        const modal = await screen.findByRole("dialog");
        expect(modal).toBeVisible();
        expect(within(modal).getByText("Rond eerst vorige zitting af")).toBeVisible();

        const detailButton = within(modal).getByRole("button", { name: "Details invullen" });
        expect(detailButton).toBeVisible();
        await user.click(detailButton);

        expect(sessionCreateRequestSpy).not.toHaveBeenCalled();
        expect(navigate).toHaveBeenCalledExactlyOnceWith("/elections/1/details");
      });

      test("Does not show create new committee session button for administrator", async () => {
        const electionData = getElectionMockData({}, { status: "completed" });
        server.use(
          http.get("/api/elections/1", () =>
            HttpResponse.json(electionData satisfies ElectionDetailsResponse, { status: 200 }),
          ),
        );

        await renderGSBPage("administrator");

        const committee_session_cards = await screen.findByTestId("committee-session-cards");
        expect(committee_session_cards).toBeVisible();
        expect(within(committee_session_cards).getByTestId("session-1")).toHaveTextContent(
          /Eerste zitting — Invoer afgerond/,
        );

        expect(screen.queryByRole("button", { name: "Nieuwe zitting voorbereiden" })).not.toBeInTheDocument();
        expect(screen.queryByRole("button", { name: "Zitting verwijderen" })).not.toBeInTheDocument();

        expect(await screen.findByRole("heading", { level: 3, name: "Over deze verkiezing" })).toBeVisible();
        const election_information_table = await screen.findByTestId("election-information-table");
        expect(election_information_table).toBeVisible();
        expect(election_information_table).toHaveTableContent([
          ["Verkiezing", "Gemeenteraad Heemdamseburg 2026, 30 november"],
          ["Lijsten en kandidaten", "2 lijsten en 31 kandidaten"],
          ["Gebiedsaanduiding", "0035 - Heemdamseburg"],
          ["Aantal kiesgerechtigden", "2.000"],
          ["Type stembureau", "Gemeentelijk stembureau"],
          ["Publieke sleutel", "Bekijken en downloaden"],
          ["Stembureaus", "8 stembureaus"],
          ["Type stemopneming", "Centrale stemopneming"],
        ]);
      });
    });

    describe("Delete committee session", () => {
      test("Shows button for coordinator", async () => {
        const committeeSessionData: Partial<CommitteeSession> = { id: 4, number: 4, status: "created" };
        const electionData = getElectionMockData({}, committeeSessionData);
        server.use(
          http.get("/api/elections/1", () =>
            HttpResponse.json(electionData satisfies ElectionDetailsResponse, { status: 200 }),
          ),
        );

        await renderGSBPage("coordinator_gsb");

        const deleteButton = screen.getByRole("button", { name: "Zitting verwijderen" });
        expect(deleteButton).toBeVisible();
      });

      test("Doesn't show button for administrator", async () => {
        const committeeSessionData: Partial<CommitteeSession> = { id: 4, number: 4, status: "created" };
        const electionData = getElectionMockData({}, committeeSessionData);
        server.use(
          http.get("/api/elections/1", () =>
            HttpResponse.json(electionData satisfies ElectionDetailsResponse, { status: 200 }),
          ),
        );

        await renderGSBPage("administrator");

        expect(screen.queryByRole("button", { name: "Zitting verwijderen" })).not.toBeInTheDocument();
      });

      test("With investigations, modal 'delete investigations first' is shown", async () => {
        const committeeSessionData: Partial<CommitteeSession> = { id: 4, number: 4, status: "created" };
        const electionData = getElectionMockData({}, committeeSessionData);
        server.use(
          http.get("/api/elections/1", () =>
            HttpResponse.json(electionData satisfies ElectionDetailsResponse, { status: 200 }),
          ),
        );

        await renderGSBPage("coordinator_gsb");

        const user = userEvent.setup();
        const deleteButton = screen.getByRole("button", { name: "Zitting verwijderen" });
        await user.click(deleteButton);

        const modal = await screen.findByRole("dialog");
        const title = within(modal).getByText("Verwijder eerst onderzoeken");
        expect(title).toBeVisible();

        const viewInvestigations = within(modal).getByRole("button", { name: "Bekijk onderzoeken" });
        expect(viewInvestigations).toBeVisible();
      });

      test("Without investigations, modal 'are you sure' is shown", async () => {
        server.use(CommitteeSessionDeleteHandler);
        const sessionDeleteRequestSpy = spyOnHandler(CommitteeSessionDeleteHandler);

        const committeeSessionData: Partial<CommitteeSession> = { id: 4, number: 4, status: "created" };
        const electionData = getElectionMockData({}, committeeSessionData);
        electionData.investigations = [];
        server.use(
          http.get("/api/elections/1", () =>
            HttpResponse.json(electionData satisfies ElectionDetailsResponse, { status: 200 }),
          ),
        );

        await renderGSBPage("coordinator_gsb");

        const user = userEvent.setup();
        const deleteButton = screen.getByRole("button", { name: "Zitting verwijderen" });
        await user.click(deleteButton);

        const modal = await screen.findByRole("dialog");
        const title = within(modal).getByText("Zitting verwijderen?");
        expect(title).toBeVisible();

        const confirmButton = within(modal).getByRole("button", { name: "Verwijder zitting" });
        expect(confirmButton).toBeVisible();
        await user.click(confirmButton);

        expect(sessionDeleteRequestSpy).toHaveBeenCalledOnce();
      });
    });

    test("Shows error page when start data entry call returns an error", async () => {
      // error is expected
      vi.spyOn(console, "error").mockImplementation(() => {});
      const Providers = ({
        children,
        router = getRouter(children),
        fetchInitialUser = false,
      }: {
        children?: ReactNode;
        router?: Router;
        fetchInitialUser?: boolean;
      }) => {
        return (
          <ApiProvider fetchInitialUser={fetchInitialUser}>
            <TestUserProvider userRole="coordinator_gsb">
              <ElectionProvider electionId={1}>
                <ElectionStatusProvider electionId={1}>
                  <MessagesProvider>
                    <RouterProvider router={router} />
                  </MessagesProvider>
                </ElectionStatusProvider>
              </ElectionProvider>
            </TestUserProvider>
          </ApiProvider>
        );
      };
      const router = setupTestRouter([
        {
          Component: null,
          errorElement: <ErrorBoundary />,
          children: [
            {
              path: "elections/:electionId",
              children: electionManagementRoutes,
            },
          ],
        },
      ]);
      const user = userEvent.setup();
      const committeeSessionData: Partial<CommitteeSession> = { status: "in_preparation" };
      const electionData = getElectionMockData({}, committeeSessionData);
      electionData.committee_sessions = getCommitteeSessionListMockData(committeeSessionData);
      server.use(
        http.get("/api/elections/1", () =>
          HttpResponse.json(electionData satisfies ElectionDetailsResponse, { status: 200 }),
        ),
      );
      overrideOnce("put", "/api/elections/1/committee_sessions/4/status", 409, {
        error: "Invalid committee session status",
        fatal: true,
        reference: "InvalidCommitteeSessionStatus",
      } satisfies ErrorResponse);

      await router.navigate("/elections/1");

      rtlRender(<Providers router={router} />);

      expect(await screen.findByRole("heading", { level: 1, name: "Gemeenteraad Heemdamseburg 2026" })).toBeVisible();
      expect(
        await screen.findByRole("heading", { level: 2, name: "Gemeentelijk stembureau Heemdamseburg" }),
      ).toBeVisible();

      const committee_session_cards = await screen.findByTestId("committee-session-cards");
      expect(committee_session_cards).toBeVisible();
      const session4 = within(committee_session_cards).getByTestId("session-4");
      expect(session4).toHaveTextContent(/Vierde zitting — Klaar voor invoer/);

      const startButton = within(session4).getByRole("button", { name: "Start invoer" });
      expect(startButton).toBeVisible();

      await user.click(startButton);

      await expectConflictErrorPage();
      expect(console.error).toHaveBeenCalled();
    });

    test("Shows alert when there are no polling stations", async () => {
      const electionData = getElectionMockData();
      electionData.polling_stations = [];
      server.use(
        http.get("/api/elections/1", () =>
          HttpResponse.json(electionData satisfies ElectionDetailsResponse, { status: 200 }),
        ),
      );

      await renderGSBPage("coordinator_gsb");

      const alert = await screen.findByRole("alert");
      expect(within(alert).getByRole("strong")).toHaveTextContent("Geen stembureaus");
      const alertParagraphs = within(alert).getAllByRole("paragraph");
      expect(alertParagraphs[0]!).toHaveTextContent(
        "De invoerfase kan pas gestart worden als er stembureaus zijn toegevoegd.",
      );
      expect(within(alertParagraphs[1]!).getByRole("link", { name: "Stembureaus beheren" })).toBeVisible();

      const committee_session_cards = await screen.findByTestId("committee-session-cards");
      expect(committee_session_cards).toBeVisible();

      expect(await screen.findByRole("heading", { level: 3, name: "Over deze verkiezing" })).toBeVisible();
      const election_information_table = await screen.findByTestId("election-information-table");
      expect(election_information_table).toBeVisible();
      expect(election_information_table).toHaveTableContent([
        ["Verkiezing", "Gemeenteraad Heemdamseburg 2026, 30 november"],
        ["Lijsten en kandidaten", "2 lijsten en 31 kandidaten"],
        ["Gebiedsaanduiding", "0035 - Heemdamseburg"],
        ["Aantal kiesgerechtigden", "2.000"],
        ["Type stembureau", "Gemeentelijk stembureau"],
        ["Stembureaus", "0 stembureaus"],
        ["Type stemopneming", "Centrale stemopneming"],
      ]);
    });

    describe("CSO", () => {
      test("Shows empty documents section for first committee session", async () => {
        server.use(ElectionRequestHandler);

        await renderGSBPage("coordinator_gsb");

        expect(
          await screen.findByRole("heading", { level: 3, name: "Lege processen-verbaal voor deze verkiezing" }),
        ).toBeVisible();
        const downloadSection = screen.getByTestId("CSO-first-session-download-section");
        expect(downloadSection).toBeVisible();
        expect(within(downloadSection).getByRole("paragraph")).toHaveTextContent(
          "Onderstaande modellen zijn relevant voor de huidige zitting van het gemeentelijk stembureau. Overige modellen zijn te downloaden via de toolkit van de Kiesraad.",
        );
        const table = within(downloadSection).getByRole("table");
        expect(table).toBeVisible();
        expect(table).toHaveTableContent([
          ["Model", "Doel"],
          ["N 10-2", "Processen-verbaal per stembureau"],
          ["Na 31-2 Bijlage 1", "Verslagen van tellingen van stembureau"],
        ]);
      });

      test.each([
        { model: "N 10-2", rowIndex: 1, role: "coordinator_gsb", endpoint: "/api/elections/1/download_n_10_2" },
        {
          model: "Na 31-2 Bijlage 1",
          rowIndex: 2,
          role: "coordinator_gsb",
          endpoint: "/api/elections/1/download_na_31_2_bijlage1",
        },
        { model: "N 10-2", rowIndex: 1, role: "administrator", endpoint: "/api/elections/1/download_n_10_2" },
        {
          model: "Na 31-2 Bijlage 1",
          rowIndex: 2,
          role: "administrator",
          endpoint: "/api/elections/1/download_na_31_2_bijlage1",
        },
      ] satisfies {
        model: string;
        rowIndex: number;
        role: Role;
        endpoint: ELECTION_DOWNLOAD_N_10_2_REQUEST_PATH | ELECTION_DOWNLOAD_NA_31_2_BIJLAGE1_REQUEST_PATH;
      }[])("Does not show modal on clicking download $model when polling stations exist for $role", async ({
        model,
        rowIndex,
        role,
        endpoint,
      }) => {
        const user = userEvent.setup();
        const electionDataFirstSession = getElectionMockData();
        const directDownload = vi.spyOn(download, "directDownload").mockImplementation(() => {});
        vi.spyOn(ReactRouter, "useNavigate").mockImplementation(() => navigate);
        server.use(
          http.get("/api/elections/1", () =>
            HttpResponse.json(electionDataFirstSession satisfies ElectionDetailsResponse, { status: 200 }),
          ),
        );

        await renderGSBPage(role);

        expect(
          await screen.findByRole("heading", { level: 3, name: "Lege processen-verbaal voor deze verkiezing" }),
        ).toBeVisible();
        const downloadSection = screen.getByTestId("CSO-first-session-download-section");
        expect(downloadSection).toBeVisible();
        expect(within(downloadSection).getByRole("paragraph")).toHaveTextContent(
          "Onderstaande modellen zijn relevant voor de huidige zitting van het gemeentelijk stembureau. Overige modellen zijn te downloaden via de toolkit van de Kiesraad.",
        );
        const table = within(downloadSection).getByRole("table");
        const rows = within(table).getAllByRole("row");
        const row = rows[rowIndex]!;
        expect(row).toHaveTextContent(model);
        await user.click(row);

        expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
        expect(directDownload).toHaveBeenCalledExactlyOnceWith(endpoint);
      });

      test.each([
        { model: "N 10-2", rowIndex: 1, role: "coordinator_gsb" },
        {
          model: "Na 31-2 Bijlage 1",
          rowIndex: 2,
          role: "coordinator_gsb",
        },
        { model: "N 10-2", rowIndex: 1, role: "administrator" },
        {
          model: "Na 31-2 Bijlage 1",
          rowIndex: 2,
          role: "administrator",
        },
      ] satisfies {
        model: string;
        rowIndex: number;
        role: Role;
      }[])("Shows modal on clicking download $model when polling stations missing for $role", async ({
        model,
        rowIndex,
        role,
      }) => {
        const user = userEvent.setup();
        const electionDataFirstSession = getElectionMockData();
        electionDataFirstSession.polling_stations = [];
        vi.spyOn(ReactRouter, "useNavigate").mockImplementation(() => navigate);
        server.use(
          http.get("/api/elections/1", () =>
            HttpResponse.json(electionDataFirstSession satisfies ElectionDetailsResponse, { status: 200 }),
          ),
        );

        await renderGSBPage(role);

        expect(
          await screen.findByRole("heading", { level: 3, name: "Lege processen-verbaal voor deze verkiezing" }),
        ).toBeVisible();
        const downloadSection = screen.getByTestId("CSO-first-session-download-section");
        expect(downloadSection).toBeVisible();
        expect(within(downloadSection).getByRole("paragraph")).toHaveTextContent(
          "Onderstaande modellen zijn relevant voor de huidige zitting van het gemeentelijk stembureau. Overige modellen zijn te downloaden via de toolkit van de Kiesraad.",
        );
        const table = within(downloadSection).getByRole("table");
        const rows = within(table).getAllByRole("row");
        const row = rows[rowIndex]!;
        expect(row).toHaveTextContent(model);
        await user.click(row);

        const modal = await screen.findByRole("dialog");
        expect(modal).toBeVisible();
        const title = within(modal).getByText("Voeg eerst stembureaus toe");
        expect(title).toBeVisible();
        const instruction = within(modal).getByText(
          "In deze download zit voor elk onderliggend stembureau een proces-verbaal met de gegevens van dat stembureau al ingevuld. Voeg daarom eerst de onderliggende stembureaus toe.",
        );
        expect(instruction).toBeVisible();

        const add_polling_stations_button = await within(modal).findByRole("button", { name: "Stembureaus toevoegen" });
        expect(add_polling_stations_button).toBeVisible();
        await user.click(add_polling_stations_button);

        expect(navigate).toHaveBeenCalledExactlyOnceWith("polling-stations");
      });

      test("Shows empty document section for second committee session", async () => {
        const electionDataSecondSession = getElectionMockData({}, { id: 2, number: 2 });
        electionDataSecondSession.committee_sessions = getCommitteeSessionListMockData().slice(2, 3);
        server.use(
          http.get("/api/elections/1", () =>
            HttpResponse.json(electionDataSecondSession satisfies ElectionDetailsResponse, { status: 200 }),
          ),
        );

        await renderGSBPage("coordinator_gsb");

        expect(
          await screen.findByRole("heading", { level: 3, name: "Leeg inlegvel voor deze verkiezing" }),
        ).toBeVisible();
        const downloadSection = screen.getByTestId("CSO-next-session-download-section");
        expect(downloadSection).toBeVisible();
        expect(within(downloadSection).getByRole("paragraph")).toHaveTextContent(
          "Onderstaand model is relevant voor de huidige zitting van het gemeentelijk stembureau. Overige modellen zijn te downloaden via de toolkit van de Kiesraad.",
        );
        const table = within(downloadSection).getByRole("table");
        expect(table).toBeVisible();
        expect(table).toHaveTableContent([
          ["Model", "Doel"],
          ["Na 31-2 inlegvel", "Inlegvel controles en correcties"],
        ]);
      });

      test("Shows empty document section for third committee session", async () => {
        const electionDataThirdSession = getElectionMockData({}, { id: 2, number: 3 });
        electionDataThirdSession.committee_sessions = getCommitteeSessionListMockData().slice(1, 3);
        server.use(
          http.get("/api/elections/1", () =>
            HttpResponse.json(electionDataThirdSession satisfies ElectionDetailsResponse, { status: 200 }),
          ),
        );

        await renderGSBPage("coordinator_gsb");

        expect(
          await screen.findByRole("heading", { level: 3, name: "Leeg inlegvel voor deze verkiezing" }),
        ).toBeVisible();
        const downloadSection = screen.getByTestId("CSO-next-session-download-section");
        expect(downloadSection).toBeVisible();
        expect(within(downloadSection).getByRole("paragraph")).toHaveTextContent(
          "Onderstaand model is relevant voor de huidige zitting van het gemeentelijk stembureau. Overige modellen zijn te downloaden via de toolkit van de Kiesraad.",
        );
        const table = within(downloadSection).getByRole("table");
        expect(table).toBeVisible();
        expect(table).toHaveTableContent([
          ["Model", "Doel"],
          ["Na 31-2 inlegvel", "Inlegvel controles en correcties"],
        ]);
      });
    });

    describe("DSO", () => {
      test("Shows empty documents section for first committee session", async () => {
        const electionDataFirstSession = getElectionMockData({ counting_method: "DSO" });
        vi.spyOn(ReactRouter, "useNavigate").mockImplementation(() => navigate);
        server.use(
          http.get("/api/elections/1", () =>
            HttpResponse.json(electionDataFirstSession satisfies ElectionDetailsResponse, { status: 200 }),
          ),
        );

        await renderGSBPage("coordinator_gsb");

        expect(
          await screen.findByRole("heading", { level: 3, name: "Lege processen-verbaal voor deze verkiezing" }),
        ).toBeVisible();
        const downloadSection = screen.getByTestId("DSO-first-session-download-section");
        expect(downloadSection).toBeVisible();
        expect(within(downloadSection).getByRole("paragraph")).toHaveTextContent(
          "Onderstaande modellen zijn relevant voor de huidige zitting van het gemeentelijk stembureau. Overige modellen zijn te downloaden via de toolkit van de Kiesraad.",
        );
        const table = within(downloadSection).getByRole("table");
        expect(table).toBeVisible();
        expect(table).toHaveTableContent([
          ["Model", "Doel"],
          ["N 10-1", "Processen-verbaal per stembureau"],
          ["N 10-1", "Inlegvellen controles en correcties per stembureau"],
          ["Na 14-1, versie 1", "Corrigenda eerste zitting per stembureau"],
        ]);
      });

      test.each([
        {
          model: ["N 10-1", "Processen-verbaal per stembureau"].join(""),
          rowIndex: 1,
          role: "coordinator_gsb",
          endpoint: "/api/elections/1/download_n_10_1",
        },
        {
          model: ["N 10-1", "Inlegvellen controles en correcties per stembureau"].join(""),
          rowIndex: 2,
          role: "coordinator_gsb",
          endpoint: "/api/elections/1/download_n_10_1_inlegvel",
        },
        {
          model: "Na 14-1, versie 1",
          rowIndex: 3,
          role: "coordinator_gsb",
          endpoint: "/api/elections/1/download_na_14_1_versie1",
        },
        {
          model: ["N 10-1", "Processen-verbaal per stembureau"].join(""),
          rowIndex: 1,
          role: "administrator",
          endpoint: "/api/elections/1/download_n_10_1",
        },
        {
          model: ["N 10-1", "Inlegvellen controles en correcties per stembureau"].join(""),
          rowIndex: 2,
          role: "administrator",
          endpoint: "/api/elections/1/download_n_10_1_inlegvel",
        },
        {
          model: "Na 14-1, versie 1",
          rowIndex: 3,
          role: "administrator",
          endpoint: "/api/elections/1/download_na_14_1_versie1",
        },
      ] satisfies {
        model: string;
        rowIndex: number;
        role: Role;
        endpoint:
          | ELECTION_DOWNLOAD_N_10_1_REQUEST_PATH
          | ELECTION_DOWNLOAD_N_10_1_INLEGVEL_REQUEST_PATH
          | ELECTION_DOWNLOAD_NA_14_1_VERSIE1_REQUEST_PATH;
      }[])("Does not show modal on clicking download $model when polling stations exist for $role", async ({
        model,
        rowIndex,
        role,
        endpoint,
      }) => {
        const user = userEvent.setup();
        const directDownload = vi.spyOn(download, "directDownload").mockImplementation(() => {});
        const electionDataFirstSessionWithDetails = getElectionMockData(
          { counting_method: "DSO" },
          { location: "Den Haag", start_date_time: "2026-03-18T21:36:00" },
        );
        vi.spyOn(ReactRouter, "useNavigate").mockImplementation(() => navigate);
        server.use(
          http.get("/api/elections/1", () =>
            HttpResponse.json(electionDataFirstSessionWithDetails satisfies ElectionDetailsResponse, { status: 200 }),
          ),
        );

        await renderGSBPage(role);

        expect(
          await screen.findByRole("heading", { level: 3, name: "Lege processen-verbaal voor deze verkiezing" }),
        ).toBeVisible();
        const downloadSection = screen.getByTestId("DSO-first-session-download-section");
        expect(downloadSection).toBeVisible();
        expect(within(downloadSection).getByRole("paragraph")).toHaveTextContent(
          "Onderstaande modellen zijn relevant voor de huidige zitting van het gemeentelijk stembureau. Overige modellen zijn te downloaden via de toolkit van de Kiesraad.",
        );
        const table = within(downloadSection).getByRole("table");
        const rows = within(table).getAllByRole("row");
        const row = rows[rowIndex]!;
        expect(row).toHaveTextContent(model);
        await user.click(row);

        expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
        expect(directDownload).toHaveBeenCalledExactlyOnceWith(endpoint);
      });

      test.each([
        { model: ["N 10-1", "Processen-verbaal per stembureau"].join(""), rowIndex: 1, role: "coordinator_gsb" },
        {
          model: ["N 10-1", "Inlegvellen controles en correcties per stembureau"].join(""),
          rowIndex: 2,
          role: "coordinator_gsb",
        },
        { model: "Na 14-1, versie 1", rowIndex: 3, role: "coordinator_gsb" },
        { model: ["N 10-1", "Processen-verbaal per stembureau"].join(""), rowIndex: 1, role: "administrator" },
        {
          model: ["N 10-1", "Inlegvellen controles en correcties per stembureau"].join(""),
          rowIndex: 2,
          role: "administrator",
        },
        { model: "Na 14-1, versie 1", rowIndex: 3, role: "administrator" },
      ] satisfies {
        model: string;
        rowIndex: number;
        role: Role;
      }[])("Shows modal on clicking download $model when polling stations missing for $role", async ({
        model,
        rowIndex,
        role,
      }) => {
        const user = userEvent.setup();
        const electionDataFirstSession = getElectionMockData({ counting_method: "DSO" });
        electionDataFirstSession.polling_stations = [];
        vi.spyOn(ReactRouter, "useNavigate").mockImplementation(() => navigate);
        server.use(
          http.get("/api/elections/1", () =>
            HttpResponse.json(electionDataFirstSession satisfies ElectionDetailsResponse, { status: 200 }),
          ),
        );

        await renderGSBPage(role);

        expect(
          await screen.findByRole("heading", { level: 3, name: "Lege processen-verbaal voor deze verkiezing" }),
        ).toBeVisible();
        const downloadSection = screen.getByTestId("DSO-first-session-download-section");
        expect(downloadSection).toBeVisible();
        expect(within(downloadSection).getByRole("paragraph")).toHaveTextContent(
          "Onderstaande modellen zijn relevant voor de huidige zitting van het gemeentelijk stembureau. Overige modellen zijn te downloaden via de toolkit van de Kiesraad.",
        );
        const table = within(downloadSection).getByRole("table");
        const rows = within(table).getAllByRole("row");
        const row = rows[rowIndex]!;
        expect(row).toHaveTextContent(model);
        await user.click(row);

        const modal = await screen.findByRole("dialog");
        expect(modal).toBeVisible();
        const title = within(modal).getByText("Voeg eerst stembureaus toe");
        expect(title).toBeVisible();
        const instruction = within(modal).getByText(
          "In deze download zit voor elk onderliggend stembureau een proces-verbaal met de gegevens van dat stembureau al ingevuld. Voeg daarom eerst de onderliggende stembureaus toe.",
        );
        expect(instruction).toBeVisible();

        const add_polling_stations_button = await within(modal).findByRole("button", { name: "Stembureaus toevoegen" });
        expect(add_polling_stations_button).toBeVisible();
        await user.click(add_polling_stations_button);

        expect(navigate).toHaveBeenCalledExactlyOnceWith("polling-stations");
      });

      test("Shows modal on clicking download Na 14-1 versie 1 when committee session details missing", async () => {
        const user = userEvent.setup();
        const electionDataFirstSession = getElectionMockData({ counting_method: "DSO" });
        vi.spyOn(ReactRouter, "useNavigate").mockImplementation(() => navigate);
        server.use(
          http.get("/api/elections/1", () =>
            HttpResponse.json(electionDataFirstSession satisfies ElectionDetailsResponse, { status: 200 }),
          ),
        );

        await renderGSBPage("coordinator_gsb");

        expect(
          await screen.findByRole("heading", { level: 3, name: "Lege processen-verbaal voor deze verkiezing" }),
        ).toBeVisible();
        const downloadSection = screen.getByTestId("DSO-first-session-download-section");
        expect(downloadSection).toBeVisible();
        expect(within(downloadSection).getByRole("paragraph")).toHaveTextContent(
          "Onderstaande modellen zijn relevant voor de huidige zitting van het gemeentelijk stembureau. Overige modellen zijn te downloaden via de toolkit van de Kiesraad.",
        );
        const table = within(downloadSection).getByRole("table");
        const rows = within(table).getAllByRole("row");
        await user.click(rows[3]!);

        const modal = await screen.findByRole("dialog");
        expect(modal).toBeVisible();
        const title = within(modal).getByText("Vul eerst de details van de zitting in");
        expect(title).toBeVisible();

        const enter_details_button = within(modal).getByRole("button", { name: "Details invullen" });
        expect(enter_details_button).toBeVisible();
        await user.click(enter_details_button);

        expect(navigate).toHaveBeenCalledExactlyOnceWith("details");
      });

      test("Does not show modal on clicking download Na 14-1 versie 1 when committee session details present", async () => {
        const user = userEvent.setup();
        const directDownload = vi.spyOn(download, "directDownload").mockImplementation(() => {});
        const electionDataFirstSessionWithDetails = getElectionMockData(
          { counting_method: "DSO" },
          { location: "Den Haag", start_date_time: "2026-03-18T21:36:00" },
        );
        server.use(
          http.get("/api/elections/1", () =>
            HttpResponse.json(electionDataFirstSessionWithDetails satisfies ElectionDetailsResponse, { status: 200 }),
          ),
        );

        await renderGSBPage("coordinator_gsb");

        expect(
          await screen.findByRole("heading", { level: 3, name: "Lege processen-verbaal voor deze verkiezing" }),
        ).toBeVisible();
        const downloadSection = screen.getByTestId("DSO-first-session-download-section");
        expect(downloadSection).toBeVisible();
        expect(within(downloadSection).getByRole("paragraph")).toHaveTextContent(
          "Onderstaande modellen zijn relevant voor de huidige zitting van het gemeentelijk stembureau. Overige modellen zijn te downloaden via de toolkit van de Kiesraad.",
        );
        const table = within(downloadSection).getByRole("table");
        const rows = within(table).getAllByRole("row");
        await user.click(rows[3]!);

        expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
        expect(directDownload).toHaveBeenCalledExactlyOnceWith("/api/elections/1/download_na_14_1_versie1");
      });

      test("Shows modal on clicking download Na 14-1 versie 1 when committee session details missing for administrator", async () => {
        const user = userEvent.setup();
        const electionDataFirstSession = getElectionMockData({ counting_method: "DSO" });
        vi.spyOn(ReactRouter, "useNavigate").mockImplementation(() => navigate);
        server.use(
          http.get("/api/elections/1", () =>
            HttpResponse.json(electionDataFirstSession satisfies ElectionDetailsResponse, { status: 200 }),
          ),
        );

        await renderGSBPage("administrator");

        expect(
          await screen.findByRole("heading", { level: 3, name: "Lege processen-verbaal voor deze verkiezing" }),
        ).toBeVisible();
        const downloadSection = screen.getByTestId("DSO-first-session-download-section");
        expect(downloadSection).toBeVisible();
        expect(within(downloadSection).getByRole("paragraph")).toHaveTextContent(
          "Onderstaande modellen zijn relevant voor de huidige zitting van het gemeentelijk stembureau. Overige modellen zijn te downloaden via de toolkit van de Kiesraad.",
        );
        const table = within(downloadSection).getByRole("table");
        const rows = within(table).getAllByRole("row");
        await user.click(rows[3]!);

        const modal = await screen.findByRole("dialog");
        expect(modal).toBeVisible();
        const title = within(modal).getByText("Vul eerst de details van de zitting in");
        expect(title).toBeVisible();
        const instruction = within(modal).getByText("Vraag de coördinator om de details van de zitting in te vullen.");
        expect(instruction).toBeVisible();

        const enter_details_button = within(modal).queryByRole("button", { name: "Details invullen" });
        expect(enter_details_button).not.toBeInTheDocument();
      });

      test("Shows empty document section for second committee session", async () => {
        const electionDataSecondSession = getElectionMockData({ counting_method: "DSO" }, { id: 2, number: 2 });
        electionDataSecondSession.committee_sessions = getCommitteeSessionListMockData().slice(2, 3);
        server.use(
          http.get("/api/elections/1", () =>
            HttpResponse.json(electionDataSecondSession satisfies ElectionDetailsResponse, { status: 200 }),
          ),
        );

        await renderGSBPage("coordinator_gsb");

        expect(
          await screen.findByRole("heading", { level: 3, name: "Lege inlegvellen voor deze verkiezing" }),
        ).toBeVisible();
        const downloadSection = screen.getByTestId("DSO-next-session-download-section");
        expect(downloadSection).toBeVisible();
        expect(within(downloadSection).getByRole("paragraph")).toHaveTextContent(
          "Onderstaande modellen zijn relevant voor de huidige zitting van het gemeentelijk stembureau. Overige modellen zijn te downloaden via de toolkit van de Kiesraad.",
        );
        const table = within(downloadSection).getByRole("table");
        expect(table).toBeVisible();
        expect(table).toHaveTableContent([
          ["Model", "Doel"],
          ["N 10-1", "Inlegvellen controles en correcties per stembureau"],
          ["Na 31-1 inlegvel", "Inlegvel controles en correcties bij GSB proces-verbaal"],
        ]);
      });

      test("Shows empty document section for third committee session", async () => {
        const electionDataThirdSession = getElectionMockData({ counting_method: "DSO" }, { id: 2, number: 3 });
        electionDataThirdSession.committee_sessions = getCommitteeSessionListMockData().slice(1, 3);
        server.use(
          http.get("/api/elections/1", () =>
            HttpResponse.json(electionDataThirdSession satisfies ElectionDetailsResponse, { status: 200 }),
          ),
        );

        await renderGSBPage("coordinator_gsb");

        expect(
          await screen.findByRole("heading", { level: 3, name: "Lege inlegvellen voor deze verkiezing" }),
        ).toBeVisible();
        const downloadSection = screen.getByTestId("DSO-next-session-download-section");
        expect(downloadSection).toBeVisible();
        expect(within(downloadSection).getByRole("paragraph")).toHaveTextContent(
          "Onderstaande modellen zijn relevant voor de huidige zitting van het gemeentelijk stembureau. Overige modellen zijn te downloaden via de toolkit van de Kiesraad.",
        );
        const table = within(downloadSection).getByRole("table");
        expect(table).toBeVisible();
        expect(table).toHaveTableContent([
          ["Model", "Doel"],
          ["N 10-1", "Inlegvellen controles en correcties per stembureau"],
          ["Na 31-1 inlegvel", "Inlegvel controles en correcties bij GSB proces-verbaal"],
        ]);
      });
    });

    describe("Certificate registration alert", () => {
      test("Shows dismissable alert for administrator and hides it after confirming", async () => {
        const user = userEvent.setup();
        const dismissReminder = spyOnHandler(DismissPublicKeyUploadReminderRequestHandler);
        server.use(ElectionRequestHandler, DismissPublicKeyUploadReminderRequestHandler);
        server.use(
          http.get("/api/elections/1", () =>
            HttpResponse.json(
              { ...getElectionMockData(), show_keypair_reminder: "Dismissable" } satisfies ElectionDetailsResponse,
              { status: 200 },
            ),
          ),
        );
        await renderGSBPage("administrator");

        const alert = await screen.findByRole("alert");
        expect(within(alert).getByText("Publieke sleutel registreren", { selector: "strong" })).toBeVisible();
        expect(within(alert).getByRole("paragraph")).toHaveTextContent(
          "Je moet de publieke sleutel van dit gemeentelijk stembureau registreren. Doe dit door de sleutel te uploaden naar het overdrachtsplatform van Kiesraad. Doe dit uiterlijk twee dagen voor de dag van stemming.",
        );
        expect(within(alert).getByRole("link", { name: "Publieke sleutel registreren" })).toHaveAttribute(
          "href",
          "/certificate",
        );

        const election_information_table = await screen.findByTestId("election-information-table");
        expect(within(election_information_table).getByRole("row", { name: /Publieke sleutel/ })).toHaveTextContent(
          "Nog niet geregistreerd",
        );

        overrideOnce("get", "/api/elections/1", 200, getElectionMockData());
        await user.click(within(alert).getByRole("button", { name: "Ik heb dit al gedaan" }));
        expect(alert).not.toBeInTheDocument();
        expect(dismissReminder).toHaveBeenCalledOnce();
        expect(within(election_information_table).getByRole("row", { name: /Publieke sleutel/ })).toHaveTextContent(
          "Bekijken en downloaden",
        );
      });

      test("Disables dismiss button when non-dismissable", async () => {
        server.use(
          http.get("/api/elections/1", () =>
            HttpResponse.json(
              { ...getElectionMockData(), show_keypair_reminder: "NonDismissable" } satisfies ElectionDetailsResponse,
              { status: 200 },
            ),
          ),
        );
        await renderGSBPage("administrator");

        const alert = await screen.findByRole("alert");
        expect(within(alert).getByText("Publieke sleutel registreren", { selector: "strong" })).toBeVisible();
        expect(within(alert).getByRole("paragraph")).toHaveTextContent(
          "Je moet de publieke sleutel van dit gemeentelijk stembureau registreren. Doe dit door de sleutel te uploaden naar het overdrachtsplatform van Kiesraad. Doe dit uiterlijk twee dagen voor de dag van stemming.",
        );
        expect(within(alert).getByRole("link", { name: "Publieke sleutel registreren" })).toHaveAttribute(
          "href",
          "/certificate",
        );
        expect(within(alert).getByRole("button", { name: "Ik heb dit al gedaan" })).toBeDisabled();
      });

      test("Does not show alert for administrator when no reminder is set", async () => {
        server.use(
          http.get("/api/elections/1", () =>
            HttpResponse.json(getElectionMockData() satisfies ElectionDetailsResponse, { status: 200 }),
          ),
        );
        await renderGSBPage("administrator");
        expect(screen.queryByRole("alert")).not.toBeInTheDocument();
      });

      test("Does not show alert for coordinator", async () => {
        server.use(
          http.get("/api/elections/1", () =>
            HttpResponse.json(
              { ...getElectionMockData(), show_keypair_reminder: "Dismissable" } satisfies ElectionDetailsResponse,
              { status: 200 },
            ),
          ),
        );
        await renderGSBPage("coordinator_gsb");
        expect(screen.queryByRole("alert")).not.toBeInTheDocument();
      });
    });
  });

  describe("NBSB", () => {
    beforeEach(() => {
      overrideOnce("get", "/api/elections/8/status", 200, {
        statuses: [],
      });
    });

    test("Shows committee session card and election information table", async () => {
      const committeeSessionData: Partial<CommitteeSession> = {
        status: "data_entry",
        location: "Den Haag",
        start_date_time: "2026-03-18T21:36:00",
      };
      const electionData = getNBSBElectionMockData({}, committeeSessionData);
      electionData.committee_sessions = [getNBSBCommitteeSessionMockData(committeeSessionData)];
      server.use(
        http.get("/api/elections/8", () =>
          HttpResponse.json(electionData satisfies ElectionDetailsResponse, { status: 200 }),
        ),
      );

      await renderNBSBPage("coordinator_nbsb");

      const committee_session_cards = await screen.findByTestId("committee-session-cards");
      expect(committee_session_cards).toBeVisible();

      expect(within(committee_session_cards).getByTestId("session-1")).toHaveTextContent(
        /Eerste zitting — Invoer bezig/,
      );

      expect(screen.queryByRole("button", { name: "Nieuwe zitting voorbereiden" })).not.toBeInTheDocument();
      expect(screen.queryByRole("button", { name: "Zitting verwijderen" })).not.toBeInTheDocument();

      expect(await screen.findByRole("heading", { level: 3, name: "Over deze verkiezing" })).toBeVisible();
      const election_information_table = await screen.findByTestId("election-information-table");
      expect(election_information_table).toBeVisible();
      expect(election_information_table).toHaveTableContent([
        ["Verkiezing", "Tweede Kamer 2025, 29 oktober"],
        ["Kieskring", "2 - Juinen"],
        ["Lijsten en kandidaten", "2 lijsten en 31 kandidaten"],
        ["Gebiedsaanduiding", "Kiezers buiten Nederland"],
        ["Aantal kiesgerechtigden", "2.000"],
        ["Type stembureau", "Nationaal briefstembureau"],
        ["Stembureaus", "4 stembureaus"],
        ["Type stemopneming", "Centrale stemopneming"],
      ]);
    });

    test("Does not show create new committee session button on completed committee session", async () => {
      const committeeSessionData: Partial<CommitteeSession> = {
        status: "completed",
        location: "Den Haag",
        start_date_time: "2026-03-18T21:36:00",
      };
      const electionData = getNBSBElectionMockData({}, committeeSessionData);
      electionData.committee_sessions = [getNBSBCommitteeSessionMockData(committeeSessionData)];
      server.use(
        http.get("/api/elections/8", () =>
          HttpResponse.json(electionData satisfies ElectionDetailsResponse, { status: 200 }),
        ),
      );

      await renderNBSBPage("coordinator_nbsb");

      const committee_session_cards = await screen.findByTestId("committee-session-cards");
      expect(committee_session_cards).toBeVisible();

      expect(within(committee_session_cards).getByTestId("session-1")).toHaveTextContent(
        /Eerste zitting — Invoer afgerond/,
      );

      expect(screen.queryByRole("button", { name: "Nieuwe zitting voorbereiden" })).not.toBeInTheDocument();
      expect(screen.queryByRole("button", { name: "Zitting verwijderen" })).not.toBeInTheDocument();
    });

    test("Shows alert when there are no polling stations", async () => {
      const electionData = getNBSBElectionMockData();
      electionData.polling_stations = [];
      server.use(
        http.get("/api/elections/8", () =>
          HttpResponse.json(electionData satisfies ElectionDetailsResponse, { status: 200 }),
        ),
      );

      await renderNBSBPage("coordinator_nbsb");

      const alert = await screen.findByRole("alert");
      expect(within(alert).getByRole("strong")).toHaveTextContent("Geen stembureaus");
      const alertParagraphs = within(alert).getAllByRole("paragraph");
      expect(alertParagraphs[0]!).toHaveTextContent(
        "De invoerfase kan pas gestart worden als er stembureaus zijn toegevoegd.",
      );
      expect(within(alertParagraphs[1]!).getByRole("link", { name: "Stembureaus beheren" })).toBeVisible();

      const committee_session_cards = await screen.findByTestId("committee-session-cards");
      expect(committee_session_cards).toBeVisible();

      expect(await screen.findByRole("heading", { level: 3, name: "Over deze verkiezing" })).toBeVisible();
      const election_information_table = await screen.findByTestId("election-information-table");
      expect(election_information_table).toBeVisible();
      expect(election_information_table).toHaveTableContent([
        ["Verkiezing", "Tweede Kamer 2025, 29 oktober"],
        ["Kieskring", "2 - Juinen"],
        ["Lijsten en kandidaten", "2 lijsten en 31 kandidaten"],
        ["Gebiedsaanduiding", "Kiezers buiten Nederland"],
        ["Aantal kiesgerechtigden", "2.000"],
        ["Type stembureau", "Nationaal briefstembureau"],
        ["Stembureaus", "0 stembureaus"],
        ["Type stemopneming", "Centrale stemopneming"],
      ]);
    });

    test("Shows empty documents section for first committee session", async () => {
      server.use(NBSBElectionRequestHandler);

      await renderNBSBPage("coordinator_nbsb");

      expect(
        await screen.findByRole("heading", { level: 3, name: "Lege processen-verbaal voor deze verkiezing" }),
      ).toBeVisible();
      const downloadSection = screen.getByTestId("NBSB-first-session-download-section");
      expect(downloadSection).toBeVisible();
      const table = within(downloadSection).getByRole("table");
      expect(table).toBeVisible();
      expect(table).toHaveTableContent([
        ["Model", "Doel"],
        ["N 29-1", "Processen-verbaal per briefstembureau (stemming)"],
        ["N 29-2", "Processen-verbaal per briefstembureau (telling)"],
      ]);
    });

    test.each([
      { model: "N 29-1", rowIndex: 1, role: "coordinator_nbsb", endpoint: "/api/elections/8/download_n_29_1" },
      { model: "N 29-2", rowIndex: 2, role: "coordinator_nbsb", endpoint: "/api/elections/8/download_n_29_2" },
      { model: "N 29-1", rowIndex: 1, role: "administrator", endpoint: "/api/elections/8/download_n_29_1" },
      { model: "N 29-2", rowIndex: 2, role: "administrator", endpoint: "/api/elections/8/download_n_29_2" },
    ] satisfies {
      model: string;
      rowIndex: number;
      role: Role;
      endpoint: ELECTION_DOWNLOAD_N_29_1_REQUEST_PATH | ELECTION_DOWNLOAD_N_29_2_REQUEST_PATH;
    }[])("Does not show modal on clicking download $model when polling stations exist for $role", async ({
      model,
      rowIndex,
      role,
      endpoint,
    }) => {
      const user = userEvent.setup();
      const electionDataFirstSession = getNBSBElectionMockData();
      const directDownload = vi.spyOn(download, "directDownload").mockImplementation(() => {});
      vi.spyOn(ReactRouter, "useNavigate").mockImplementation(() => navigate);
      server.use(
        http.get("/api/elections/8", () =>
          HttpResponse.json(electionDataFirstSession satisfies ElectionDetailsResponse, { status: 200 }),
        ),
      );

      await renderNBSBPage(role);

      expect(
        await screen.findByRole("heading", { level: 3, name: "Lege processen-verbaal voor deze verkiezing" }),
      ).toBeVisible();
      const downloadSection = screen.getByTestId("NBSB-first-session-download-section");
      expect(downloadSection).toBeVisible();
      const table = within(downloadSection).getByRole("table");
      const rows = within(table).getAllByRole("row");
      const row = rows[rowIndex]!;
      expect(row).toHaveTextContent(model);
      await user.click(row);

      expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
      expect(directDownload).toHaveBeenCalledExactlyOnceWith(endpoint);
    });

    test.each([
      {
        model: ["N 29-1", "Processen-verbaal per briefstembureau (stemming)"].join(""),
        rowIndex: 1,
        role: "coordinator_nbsb",
      },
      {
        model: ["N 29-2", "Processen-verbaal per briefstembureau (telling)"].join(""),
        rowIndex: 2,
        role: "coordinator_nbsb",
      },
      {
        model: ["N 29-1", "Processen-verbaal per briefstembureau (stemming)"].join(""),
        rowIndex: 1,
        role: "administrator",
      },
      {
        model: ["N 29-2", "Processen-verbaal per briefstembureau (telling)"].join(""),
        rowIndex: 2,
        role: "administrator",
      },
    ] satisfies {
      model: string;
      rowIndex: number;
      role: Role;
    }[])("Shows modal on clicking download $model when polling stations missing for $role", async ({
      model,
      rowIndex,
      role,
    }) => {
      const user = userEvent.setup();
      const electionDataFirstSession = getNBSBElectionMockData();
      electionDataFirstSession.polling_stations = [];
      vi.spyOn(ReactRouter, "useNavigate").mockImplementation(() => navigate);
      server.use(
        http.get("/api/elections/8", () =>
          HttpResponse.json(electionDataFirstSession satisfies ElectionDetailsResponse, { status: 200 }),
        ),
      );

      await renderNBSBPage(role);

      expect(
        await screen.findByRole("heading", { level: 3, name: "Lege processen-verbaal voor deze verkiezing" }),
      ).toBeVisible();
      const downloadSection = screen.getByTestId("NBSB-first-session-download-section");
      expect(downloadSection).toBeVisible();
      const table = within(downloadSection).getByRole("table");
      const rows = within(table).getAllByRole("row");
      const row = rows[rowIndex]!;
      expect(row).toHaveTextContent(model);
      await user.click(row);

      const modal = await screen.findByRole("dialog");
      expect(modal).toBeVisible();
      const title = within(modal).getByText("Voeg eerst stembureaus toe");
      expect(title).toBeVisible();
      const instruction = within(modal).getByText(
        "In deze download zit voor elk onderliggend stembureau een proces-verbaal met de gegevens van dat stembureau al ingevuld. Voeg daarom eerst de onderliggende stembureaus toe.",
      );
      expect(instruction).toBeVisible();

      const add_polling_stations_button = await within(modal).findByRole("button", { name: "Stembureaus toevoegen" });
      expect(add_polling_stations_button).toBeVisible();
      await user.click(add_polling_stations_button);

      expect(navigate).toHaveBeenCalledExactlyOnceWith("polling-stations");
    });
  });

  describe("HSB", () => {
    beforeEach(() => {
      overrideOnce("get", "/api/elections/7/status", 200, {
        statuses: [],
      });
    });

    test("Shows committee session card and election information table", async () => {
      const committeeSessionData: Partial<CommitteeSession> = {
        status: "data_entry",
        location: "Den Haag",
        start_date_time: "2026-03-18T21:36:00",
      };
      const electionData = getHSBElectionMockData({}, committeeSessionData);
      electionData.committee_sessions = [getHSBCommitteeSessionMockData(committeeSessionData)];
      server.use(
        http.get("/api/elections/7", () =>
          HttpResponse.json(electionData satisfies ElectionDetailsResponse, { status: 200 }),
        ),
      );

      await renderHSBPage("coordinator_hsb");

      const committee_session_cards = await screen.findByTestId("committee-session-cards");
      expect(committee_session_cards).toBeVisible();

      expect(within(committee_session_cards).getByTestId("session-1")).toHaveTextContent(/Zitting HSB — Invoer bezig/);

      expect(screen.queryByRole("button", { name: "Nieuwe zitting voorbereiden" })).not.toBeInTheDocument();
      expect(screen.queryByRole("button", { name: "Zitting verwijderen" })).not.toBeInTheDocument();

      expect(await screen.findByRole("heading", { level: 3, name: "Over deze verkiezing" })).toBeVisible();
      const election_information_table = await screen.findByTestId("election-information-table");
      expect(election_information_table).toBeVisible();
      expect(election_information_table).toHaveTableContent([
        ["Verkiezing", "Tweede Kamer 2025, 29 oktober"],
        ["Kieskring", "2 - Juinen"],
        ["Lijsten en kandidaten", "2 lijsten en 31 kandidaten"],
        ["Gebiedsaanduiding", "HSB2 - Juinen"],
        ["Type stembureau", "Hoofdstembureau"],
      ]);
    });

    test("Does not show create new committee session button on completed committee session", async () => {
      const committeeSessionData: Partial<CommitteeSession> = {
        status: "completed",
        location: "Den Haag",
        start_date_time: "2026-03-18T21:36:00",
      };
      const electionData = getHSBElectionMockData({}, committeeSessionData);
      electionData.committee_sessions = [getHSBCommitteeSessionMockData(committeeSessionData)];
      server.use(
        http.get("/api/elections/7", () =>
          HttpResponse.json(electionData satisfies ElectionDetailsResponse, { status: 200 }),
        ),
      );

      await renderHSBPage("coordinator_hsb");

      const committee_session_cards = await screen.findByTestId("committee-session-cards");
      expect(committee_session_cards).toBeVisible();

      expect(within(committee_session_cards).getByTestId("session-1")).toHaveTextContent(
        /Zitting HSB — Invoer afgerond/,
      );

      expect(screen.queryByRole("button", { name: "Nieuwe zitting voorbereiden" })).not.toBeInTheDocument();
      expect(screen.queryByRole("button", { name: "Zitting verwijderen" })).not.toBeInTheDocument();
    });
  });

  describe("CSB", () => {
    beforeEach(() => {
      server.use(GetApportionmentStateFinalisedRequestHandler);
      overrideOnce("get", "/api/elections/2/status", 200, {
        statuses: [],
      });
    });

    test("Shows committee session card and election information table", async () => {
      const committeeSessionData: Partial<CommitteeSession> = {
        status: "data_entry",
        location: "Den Haag",
        start_date_time: "2026-03-18T21:36:00",
      };
      const electionData = getCSBElectionMockData({}, committeeSessionData);
      electionData.committee_sessions = [getCSBCommitteeSessionMockData(committeeSessionData)];
      server.use(
        http.get("/api/elections/2", () =>
          HttpResponse.json(electionData satisfies ElectionDetailsResponse, { status: 200 }),
        ),
      );

      await renderCSBPage("coordinator_csb");

      const committee_session_cards = await screen.findByTestId("committee-session-cards");
      expect(committee_session_cards).toBeVisible();

      expect(within(committee_session_cards).getByTestId("session-1")).toHaveTextContent(/Zitting CSB — Invoer bezig/);

      expect(screen.queryByRole("button", { name: "Nieuwe zitting voorbereiden" })).not.toBeInTheDocument();
      expect(screen.queryByRole("button", { name: "Zitting verwijderen" })).not.toBeInTheDocument();

      expect(await screen.findByRole("heading", { level: 3, name: "Over deze verkiezing" })).toBeVisible();
      const election_information_table = await screen.findByTestId("election-information-table");
      expect(election_information_table).toBeVisible();
      expect(election_information_table).toHaveTableContent([
        ["Verkiezing", "Gemeenteraad Heemdamseburg 2026, 30 november"],
        ["Lijsten en kandidaten", "2 lijsten en 31 kandidaten"],
        ["Gebiedsaanduiding", "CSB - Heemdamseburg"],
        ["Type stembureau", "Centraal stembureau"],
      ]);
    });

    test("Does not show create new committee session button on completed committee session", async () => {
      const committeeSessionData: Partial<CommitteeSession> = {
        status: "completed",
        location: "Den Haag",
        start_date_time: "2026-03-18T21:36:00",
      };
      const electionData = getCSBElectionMockData({}, committeeSessionData);
      electionData.committee_sessions = [getCSBCommitteeSessionMockData(committeeSessionData)];
      server.use(
        http.get("/api/elections/2", () =>
          HttpResponse.json(electionData satisfies ElectionDetailsResponse, { status: 200 }),
        ),
      );

      await renderCSBPage("coordinator_csb");

      const committee_session_cards = await screen.findByTestId("committee-session-cards");
      expect(committee_session_cards).toBeVisible();

      expect(within(committee_session_cards).getByTestId("session-1")).toHaveTextContent(
        /Zitting CSB — Invoer afgerond/,
      );

      expect(screen.queryByRole("button", { name: "Nieuwe zitting voorbereiden" })).not.toBeInTheDocument();
      expect(screen.queryByRole("button", { name: "Zitting verwijderen" })).not.toBeInTheDocument();
    });
  });
});
