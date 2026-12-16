import { render as rtlRender, waitFor, within } from "@testing-library/react";
import { userEvent } from "@testing-library/user-event";
import { HttpResponse, http } from "msw";
import * as ReactRouter from "react-router";
import { beforeEach, describe, expect, test, vi } from "vitest";
import { ErrorBoundary } from "@/components/error/ErrorBoundary";
import { ElectionLayout } from "@/components/layout/ElectionLayout";
import { ElectionStatusLayout } from "@/components/layout/ElectionStatusLayout";
import type { Message } from "@/hooks/messages/MessagesContext";
import { MessagesProvider } from "@/hooks/messages/MessagesProvider";
import * as useMessages from "@/hooks/messages/useMessages";
import * as useUser from "@/hooks/user/useUser";
import { getElectionMockData } from "@/testing/api-mocks/ElectionMockData";
import { getElectionStatusMockData } from "@/testing/api-mocks/ElectionStatusMockData";
import {
  CommitteeSessionStatusChangeRequestHandler,
  CSBElectionRequestHandler,
  ElectionListRequestHandler,
  ElectionRequestHandler,
  ElectionStatusRequestHandler,
  UserListRequestHandler,
} from "@/testing/api-mocks/RequestHandlers";
import { Providers } from "@/testing/Providers";
import { overrideOnce, server } from "@/testing/server";
import {
  expectConflictErrorPage,
  expectForbiddenErrorPage,
  screen,
  setupTestRouter,
  spyOnHandler,
} from "@/testing/test-utils";
import { getAdminUser, getCoordinatorUser, getTypistUser } from "@/testing/user-mock-data";
import {
  committeeSessionStatusValues,
  type ElectionDetailsResponse,
  type ErrorResponse,
} from "@/types/generated/openapi";
import { electionStatusRoutes } from "../routes";

const navigate = vi.fn();

async function renderPage(electionId: number) {
  // Set up router and navigate to the election data entry status page
  const router = setupTestRouter([
    {
      path: "/elections/:electionId",
      Component: ElectionLayout,
      errorElement: <ErrorBoundary />,
      children: [
        {
          path: "status",
          Component: ElectionStatusLayout,
          children: electionStatusRoutes,
        },
      ],
    },
  ]);

  await router.navigate(`/elections/${electionId}/status`);
  rtlRender(
    <MessagesProvider>
      <Providers router={router} />
    </MessagesProvider>,
  );

  return router;
}

describe("ElectionStatusPage", () => {
  beforeEach(() => {
    server.use(
      CommitteeSessionStatusChangeRequestHandler,
      ElectionListRequestHandler,
      ElectionRequestHandler,
      ElectionStatusRequestHandler,
      UserListRequestHandler,
    );
    vi.spyOn(ReactRouter, "useNavigate").mockImplementation(() => navigate);
  });

  test.each([
    getCoordinatorUser(),
    getAdminUser(),
  ])("Page render when committee session status is created for user: %s", async (useUserReturn) => {
    vi.spyOn(useUser, "useUser").mockReturnValue(useUserReturn);
    const user = userEvent.setup();
    server.use(
      http.get("/api/elections/1", () =>
        HttpResponse.json(getElectionMockData({}, { status: "created" }) satisfies ElectionDetailsResponse, {
          status: 200,
        }),
      ),
    );

    await renderPage(1);

    // Test that the data entry started, data entry completed and data entry paused alerts don't exist
    expect(screen.queryByText("Invoerfase gestart")).not.toBeInTheDocument();
    expect(screen.queryByText("Alle stembureaus zijn twee keer ingevoerd")).not.toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Invoerfase afronden" })).not.toBeInTheDocument();
    expect(screen.queryByText("Het invoeren van stemmen is gepauzeerd")).not.toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Invoer hervatten" })).not.toBeInTheDocument();

    expect(await screen.findByText("Zitting voorbereiden")).toBeVisible();

    // Test going to polling stations page
    const pollingStationsButton = screen.getByRole("button", { name: "Stembureaus" });
    expect(pollingStationsButton).toBeVisible();

    await user.click(pollingStationsButton);

    expect(navigate).toHaveBeenCalledWith("/elections/1/polling-stations");
  });

  test("Page render when committee session status is in_preparation for coordinator", async () => {
    vi.spyOn(useUser, "useUser").mockReturnValue(getCoordinatorUser());
    const user = userEvent.setup();
    const statusChange = spyOnHandler(CommitteeSessionStatusChangeRequestHandler);
    server.use(
      http.get("/api/elections/1", () =>
        HttpResponse.json(getElectionMockData({}, { status: "in_preparation" }) satisfies ElectionDetailsResponse, {
          status: 200,
        }),
      ),
    );

    await renderPage(1);

    // Test that the data entry started, data entry completed and data entry paused alerts don't exist
    expect(screen.queryByText("Invoerfase gestart")).not.toBeInTheDocument();
    expect(screen.queryByText("Alle stembureaus zijn twee keer ingevoerd")).not.toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Invoerfase afronden" })).not.toBeInTheDocument();
    expect(screen.queryByText("Het invoeren van stemmen is gepauzeerd")).not.toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Invoer hervatten" })).not.toBeInTheDocument();

    // Test starting data entry
    expect(await screen.findByText("Klaar voor invoer")).toBeVisible();
    const startLink = screen.getByRole("button", { name: "Starten" });
    expect(startLink).toBeVisible();

    await user.click(startLink);

    expect(statusChange).toHaveBeenCalledWith({ status: "data_entry" });
    expect(navigate).not.toHaveBeenCalled();
  });

  test("Page render when committee session status is in_preparation for administrator", async () => {
    vi.spyOn(useUser, "useUser").mockReturnValue(getAdminUser());
    server.use(
      http.get("/api/elections/1", () =>
        HttpResponse.json(getElectionMockData({}, { status: "in_preparation" }) satisfies ElectionDetailsResponse, {
          status: 200,
        }),
      ),
    );

    await renderPage(1);

    // Test that the data entry started, data entry completed and data entry paused alerts don't exist
    expect(screen.queryByText("Invoerfase gestart")).not.toBeInTheDocument();
    expect(screen.queryByText("Alle stembureaus zijn twee keer ingevoerd")).not.toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Invoerfase afronden" })).not.toBeInTheDocument();
    expect(screen.queryByText("Het invoeren van stemmen is gepauzeerd")).not.toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Invoer hervatten" })).not.toBeInTheDocument();

    expect(await screen.findByText("Klaar voor invoer")).toBeVisible();
    expect(screen.queryByRole("button", { name: "Starten" })).not.toBeInTheDocument();
  });

  test("Page render when committee session status is data_entry for coordinator", async () => {
    vi.spyOn(useUser, "useUser").mockReturnValue(getCoordinatorUser());
    const user = userEvent.setup();
    const statusChange = spyOnHandler(CommitteeSessionStatusChangeRequestHandler);

    await renderPage(1);

    // Test that the data entry started, data entry completed and data entry paused alerts don't exist
    expect(screen.queryByText("Invoerfase gestart")).not.toBeInTheDocument();
    expect(screen.queryByText("Alle stembureaus zijn twee keer ingevoerd")).not.toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Invoerfase afronden" })).not.toBeInTheDocument();
    expect(screen.queryByText("Het invoeren van stemmen is gepauzeerd")).not.toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Invoer hervatten" })).not.toBeInTheDocument();

    // Test pausing data entry
    const data_entry_labels = await screen.findAllByText("Invoer bezig");
    expect(data_entry_labels.length).toBe(2);
    const pauseLink = screen.getByRole("button", { name: "Pauzeren" });
    expect(pauseLink).toBeVisible();

    await user.click(pauseLink);
    let modal = await screen.findByRole("dialog");

    const closeButton = within(modal).getByRole("button", { name: "Venster sluiten" });
    const cancelButton = within(modal).getByRole("button", { name: "Annuleren" });
    expect(closeButton).toBeVisible();
    expect(cancelButton).toBeVisible();
    await user.click(cancelButton);
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();

    await user.click(pauseLink);
    modal = await screen.findByRole("dialog");

    const pauseButton = within(modal).getByRole("button", { name: "Pauzeren" });
    expect(pauseButton).toBeVisible();
    await user.click(pauseButton);

    expect(statusChange).toHaveBeenCalledWith({ status: "paused" });
    expect(navigate).not.toHaveBeenCalled();
  });

  test("Page render when committee session status is data_entry for administrator", async () => {
    vi.spyOn(useUser, "useUser").mockReturnValue(getAdminUser());

    await renderPage(1);

    // Test that the data entry started, data entry completed and data entry paused alerts don't exist
    expect(screen.queryByText("Invoerfase gestart")).not.toBeInTheDocument();
    expect(screen.queryByText("Alle stembureaus zijn twee keer ingevoerd")).not.toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Invoerfase afronden" })).not.toBeInTheDocument();
    expect(screen.queryByText("Het invoeren van stemmen is gepauzeerd")).not.toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Invoer hervatten" })).not.toBeInTheDocument();

    const data_entry_labels = await screen.findAllByText("Invoer bezig");
    expect(data_entry_labels.length).toBe(2);
    expect(screen.queryByRole("button", { name: "Pauzeren" })).not.toBeInTheDocument();
  });

  test("Page render when data entry started but all data entries empty for coordinator", async () => {
    vi.spyOn(useUser, "useUser").mockReturnValue(getCoordinatorUser());
    const user = userEvent.setup();
    server.use(
      http.get("/api/elections/1/status", () =>
        HttpResponse.json(getElectionStatusMockData([{ status: "empty" }, { status: "empty" }]), {
          status: 200,
        }),
      ),
    );

    await renderPage(1);

    // Test that the data entry completed and data entry paused alerts don't exist
    expect(screen.queryByText("Alle stembureaus zijn twee keer ingevoerd")).not.toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Invoerfase afronden" })).not.toBeInTheDocument();
    expect(screen.queryByText("Het invoeren van stemmen is gepauzeerd")).not.toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Invoer hervatten" })).not.toBeInTheDocument();

    // Test that the data entry started alert is visible
    const alert = await screen.findByRole("alert");
    expect(within(alert).getByRole("strong")).toHaveTextContent("Invoerfase gestart");
    expect(within(alert).getByRole("paragraph")).toHaveTextContent(
      "Invoerders kunnen nu processen-verbaal invoeren. Hieronder zie je hun voortgang.",
    );
    const closeButton = within(alert).getByRole("button", { name: "Melding sluiten" });
    expect(closeButton).toBeVisible();
    await user.click(closeButton);

    expect(screen.queryByText("Invoerfase gestart")).not.toBeInTheDocument();
  });

  test("Page render for next committee session for coordinator", async () => {
    vi.spyOn(useUser, "useUser").mockReturnValue(getCoordinatorUser());
    server.use(
      http.get("/api/elections/1", () =>
        HttpResponse.json(getElectionMockData({}, { number: 2 }) satisfies ElectionDetailsResponse, {
          status: 200,
        }),
      ),
    );
    server.use(
      http.get("/api/elections/1/status", () =>
        HttpResponse.json(getElectionStatusMockData([{ status: "empty" }, { status: "empty" }]), {
          status: 200,
        }),
      ),
    );

    await renderPage(1);

    // Test that the data entry started and data entry paused alerts don't exist
    expect(screen.queryByText("Invoerfase gestart")).not.toBeInTheDocument();
    expect(screen.queryByText("Alle stembureaus zijn twee keer ingevoerd")).not.toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Invoerfase afronden" })).not.toBeInTheDocument();
    expect(screen.queryByText("Het invoeren van stemmen is gepauzeerd")).not.toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Invoer hervatten" })).not.toBeInTheDocument();
  });

  test("Page render when data entry has completed for coordinator", async () => {
    vi.spyOn(useUser, "useUser").mockReturnValue(getCoordinatorUser());
    const user = userEvent.setup();
    server.use(
      http.get("/api/elections/1/status", () =>
        HttpResponse.json(getElectionStatusMockData([{ status: "definitive" }, { status: "definitive" }]), {
          status: 200,
        }),
      ),
    );

    await renderPage(1);

    // Test that the data entry started and data entry paused alerts don't exist
    expect(screen.queryByText("Invoerfase gestart")).not.toBeInTheDocument();
    expect(screen.queryByText("Het invoeren van stemmen is gepauzeerd")).not.toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Invoer hervatten" })).not.toBeInTheDocument();

    // Test that the data entry completed alert is visible
    expect(await screen.findByText("Alle stembureaus zijn twee keer ingevoerd")).toBeVisible();
    expect(
      await screen.findByText(
        "De resultaten van alle stembureaus in jouw gemeente zijn correct ingevoerd. Je kunt de uitkomst nu definitief maken en het proces-verbaal opmaken. Doe dit alleen als er vandaag niks meer herteld hoeft te worden.",
      ),
    ).toBeVisible();
    const finishButton = screen.getByRole("button", { name: "Invoerfase afronden" });
    expect(finishButton).toBeVisible();

    await user.click(finishButton);

    expect(navigate).toHaveBeenCalledWith("../report");
  });

  test("Success messages auto close", async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    vi.spyOn(useUser, "useUser").mockReturnValue(getCoordinatorUser());
    vi.spyOn(useMessages, "useMessages").mockReturnValue({
      hasMessages: vi.fn(),
      popMessages: vi.fn(() => [{ title: "Invoer stembureau 418 verwijderd" }] as Message[]),
      pushMessage: vi.fn(),
    });

    await renderPage(1);

    const alert = await screen.findByRole("alert");
    expect(within(alert).getByRole("strong")).toHaveTextContent("Invoer stembureau 418 verwijderd");

    vi.advanceTimersByTime(300_000);

    await vi.waitFor(() => {
      expect(screen.queryAllByRole("alert")).toHaveLength(0);
    });

    vi.useRealTimers();
  });

  test("Page render when data entry has completed for administrator", async () => {
    vi.spyOn(useUser, "useUser").mockReturnValue(getAdminUser());
    overrideOnce(
      "get",
      "/api/elections/1/status",
      200,
      getElectionStatusMockData([{ status: "definitive" }, { status: "definitive" }]),
    );

    await renderPage(1);

    // Test that the data entry started, data entry completed and data entry paused alerts don't exist
    expect(screen.queryByText("Invoerfase gestart")).not.toBeInTheDocument();
    expect(screen.queryByText("Alle stembureaus zijn twee keer ingevoerd")).not.toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Invoerfase afronden" })).not.toBeInTheDocument();
    expect(screen.queryByText("Het invoeren van stemmen is gepauzeerd")).not.toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Invoer hervatten" })).not.toBeInTheDocument();
  });

  test("Page render when data entry has completed and data entry is paused for coordinator", async () => {
    vi.spyOn(useUser, "useUser").mockReturnValue(getCoordinatorUser());
    const user = userEvent.setup();
    server.use(
      http.get("/api/elections/1", () =>
        HttpResponse.json(getElectionMockData({}, { status: "paused" }) satisfies ElectionDetailsResponse, {
          status: 200,
        }),
      ),
    );
    server.use(
      http.get("/api/elections/1/status", () =>
        HttpResponse.json(getElectionStatusMockData([{ status: "definitive" }, { status: "definitive" }]), {
          status: 200,
        }),
      ),
    );

    await renderPage(1);

    // Test that the data entry started and data entry paused alerts don't exist
    expect(screen.queryByText("Invoerfase gestart")).not.toBeInTheDocument();
    expect(screen.queryByText("Het invoeren van stemmen is gepauzeerd")).not.toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Invoer hervatten" })).not.toBeInTheDocument();

    // Test that the data entry completed alert is visible
    expect(await screen.findByText("Alle stembureaus zijn twee keer ingevoerd")).toBeVisible();
    const finishButton = screen.getByRole("button", { name: "Invoerfase afronden" });
    expect(finishButton).toBeVisible();

    await user.click(finishButton);

    expect(navigate).toHaveBeenCalledWith("../report");
  });

  test("Page render when committee session status is paused for coordinator", async () => {
    vi.spyOn(useUser, "useUser").mockReturnValue(getCoordinatorUser());
    const user = userEvent.setup();
    const statusChange = spyOnHandler(CommitteeSessionStatusChangeRequestHandler);
    server.use(
      http.get("/api/elections/1", () =>
        HttpResponse.json(getElectionMockData({}, { status: "paused" }) satisfies ElectionDetailsResponse, {
          status: 200,
        }),
      ),
    );

    await renderPage(1);

    // Test that the data entry started and data entry completed alerts don't exist
    expect(screen.queryByText("Invoerfase gestart")).not.toBeInTheDocument();
    expect(screen.queryByText("Alle stembureaus zijn twee keer ingevoerd")).not.toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Invoerfase afronden" })).not.toBeInTheDocument();

    // Test that the data entry paused alert is visible
    expect(await screen.findByText("Het invoeren van stemmen is gepauzeerd")).toBeVisible();
    const resumeButton = screen.getByRole("button", { name: "Invoer hervatten" });
    expect(resumeButton).toBeVisible();

    await user.click(resumeButton);

    expect(statusChange).toHaveBeenCalledWith({ status: "data_entry" });
    expect(navigate).not.toHaveBeenCalled();

    expect(await screen.findByText("Invoer gepauzeerd")).toBeVisible();
    const resumeLink = screen.getByRole("button", { name: "Hervatten" });
    expect(resumeLink).toBeVisible();

    await user.click(resumeLink);

    expect(statusChange).toHaveBeenCalledWith({ status: "data_entry" });
    expect(navigate).not.toHaveBeenCalled();
  });

  test("Page render when committee session status is paused for administrator", async () => {
    vi.spyOn(useUser, "useUser").mockReturnValue(getAdminUser());
    server.use(
      http.get("/api/elections/1", () =>
        HttpResponse.json(getElectionMockData({}, { status: "paused" }) satisfies ElectionDetailsResponse, {
          status: 200,
        }),
      ),
    );

    await renderPage(1);

    // Test that the data entry started, data entry completed and data entry paused alerts don't exist
    expect(screen.queryByText("Invoerfase gestart")).not.toBeInTheDocument();
    expect(screen.queryByText("Alle stembureaus zijn twee keer ingevoerd")).not.toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Invoerfase afronden" })).not.toBeInTheDocument();
    expect(screen.queryByText("Het invoeren van stemmen is gepauzeerd")).not.toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Invoer hervatten" })).not.toBeInTheDocument();

    expect(await screen.findByText("Invoer gepauzeerd")).toBeVisible();
    expect(screen.queryByRole("button", { name: "Hervatten" })).not.toBeInTheDocument();
  });

  test.each([
    getCoordinatorUser(),
    getAdminUser(),
  ])("Page render when committee session status is completed for role: %s", async (useUserReturn) => {
    vi.spyOn(useUser, "useUser").mockReturnValue(useUserReturn);
    server.use(
      http.get("/api/elections/1", () =>
        HttpResponse.json(getElectionMockData({}, { status: "completed" }) satisfies ElectionDetailsResponse, {
          status: 200,
        }),
      ),
    );
    overrideOnce(
      "get",
      "/api/elections/1/status",
      200,
      getElectionStatusMockData([{ status: "definitive" }, { status: "definitive" }]),
    );

    await renderPage(1);

    // Test that the data entry started, data entry completed and data entry paused alerts don't exist
    expect(screen.queryByText("Invoerfase gestart")).not.toBeInTheDocument();
    expect(screen.queryByText("Alle stembureaus zijn twee keer ingevoerd")).not.toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Invoerfase afronden" })).not.toBeInTheDocument();
    expect(screen.queryByText("Het invoeren van stemmen is gepauzeerd")).not.toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Invoer hervatten" })).not.toBeInTheDocument();

    expect(await screen.findByText("Invoer afgerond")).toBeVisible();
  });

  test("Shows error page when user is not allowed to view the page", async () => {
    vi.spyOn(useUser, "useUser").mockReturnValue(getTypistUser());
    // error is expected
    vi.spyOn(console, "error").mockImplementation(() => {});
    overrideOnce("get", "/api/users", 403, {
      error: "Forbidden",
      fatal: true,
      reference: "Forbidden",
    } satisfies ErrorResponse);

    await renderPage(1);

    await expectForbiddenErrorPage();
  });

  test("Shows error page when election status change call returns an error", async () => {
    vi.spyOn(useUser, "useUser").mockReturnValue(getCoordinatorUser());
    // error is expected
    vi.spyOn(console, "error").mockImplementation(() => {});
    const user = userEvent.setup();
    const statusChange = spyOnHandler(CommitteeSessionStatusChangeRequestHandler);
    server.use(
      http.get("/api/elections/1", () =>
        HttpResponse.json(getElectionMockData({}, { status: "paused" }) satisfies ElectionDetailsResponse, {
          status: 200,
        }),
      ),
    );
    overrideOnce("put", "/api/elections/1/committee_sessions/1/status", 409, {
      error: "Invalid committee session status",
      fatal: true,
      reference: "InvalidCommitteeSessionStatus",
    } satisfies ErrorResponse);

    await renderPage(1);

    expect(await screen.findByText("Het invoeren van stemmen is gepauzeerd")).toBeVisible();
    const resumeButton = screen.getByRole("button", { name: "Invoer hervatten" });
    expect(resumeButton).toBeVisible();

    await user.click(resumeButton);

    expect(statusChange).toHaveBeenCalledWith({ status: "data_entry" });
    expect(navigate).not.toHaveBeenCalled();

    await expectConflictErrorPage();
    expect(console.error).toHaveBeenCalled();
  });

  test("Clicking progress status scrolls corresponding table into view via element link", async () => {
    vi.spyOn(useUser, "useUser").mockReturnValue(getCoordinatorUser());

    await renderPage(1);

    expect(await screen.findByRole("heading", { level: 2, name: "Statusoverzicht invoer" })).toBeVisible();

    const navigations = screen.getAllByRole("navigation");
    const statusLinks = within(navigations[1]!).getAllByRole("link");

    expect(statusLinks[0]!.textContent).toEqual("Fouten en waarschuwingen (2)");
    statusLinks[0]!.click();
    await waitFor(() => {
      expect(window.location.hash).toEqual("#item-table-errors-and-warnings");
    });

    expect(statusLinks[1]!.textContent).toEqual("Invoer bezig (2)");
    statusLinks[1]!.click();
    await waitFor(() => {
      expect(window.location.hash).toEqual("#item-table-in-progress");
    });

    expect(statusLinks[2]!.textContent).toEqual("Eerste invoer klaar (2)");
    statusLinks[2]!.click();
    await waitFor(() => {
      expect(window.location.hash).toEqual("#item-table-first-entry-finished");
    });

    expect(statusLinks[3]!.textContent).toEqual("Eerste en tweede invoer klaar (1)");
    statusLinks[3]!.click();
    await waitFor(() => {
      expect(window.location.hash).toEqual("#item-table-definitive");
    });

    expect(statusLinks[4]!.textContent).toEqual("Werkvoorraad (1)");
    statusLinks[4]!.click();
    await waitFor(() => {
      expect(window.location.hash).toEqual("#item-table-not-started");
    });
  });

  test.each(
    committeeSessionStatusValues.flatMap((status) => [
      {
        status,
        useUserReturn: getCoordinatorUser(),
        isClickable: ["data_entry", "paused", "completed"].includes(status),
      },
      { status, useUserReturn: getAdminUser(), isClickable: false },
    ]),
  )("Table row clickable is $isClickable for $useUserReturn.role when committee session status is $status", async ({
    status,
    useUserReturn,
    isClickable,
  }) => {
    vi.spyOn(useUser, "useUser").mockReturnValue(useUserReturn);
    const user = userEvent.setup();
    server.use(
      http.get("/api/elections/1", () =>
        HttpResponse.json(getElectionMockData({}, { status }) satisfies ElectionDetailsResponse, {
          status: 200,
        }),
      ),
    );

    await renderPage(1);

    await user.click(await screen.findByRole("row", { name: /Testplek/ }));

    if (isClickable) {
      expect(navigate).toHaveBeenCalledWith("./2/detail");
    } else {
      expect(navigate).not.toHaveBeenCalled();
    }
  });

  test("Refetches data every 30 seconds", async () => {
    // Only fake the polling interval, MSW needs real timers to handle requests
    vi.useFakeTimers({ toFake: ["setInterval", "clearInterval"] });
    const electionRequestSpy = spyOnHandler(ElectionRequestHandler);
    const electionStatusRequestSpy = spyOnHandler(ElectionStatusRequestHandler);
    await renderPage(1);

    // Wait for the page to be loaded, the election and status are each requested twice on load
    await vi.waitFor(() => {
      expect(screen.getByRole("heading", { level: 1, name: "Eerste zitting" })).toBeVisible();
      expect(electionRequestSpy).toHaveBeenCalledTimes(2);
      expect(electionStatusRequestSpy).toHaveBeenCalledTimes(2);
    });

    // Test 3 intervals of 30 seconds each
    for (let i = 1; i <= 3; i++) {
      vi.advanceTimersByTime(30_000);

      await vi.waitFor(() => {
        expect(electionRequestSpy).toHaveBeenCalledTimes(2 + i);
        expect(electionStatusRequestSpy).toHaveBeenCalledTimes(2 + i);
      });
    }

    vi.useRealTimers();
  });

  describe("CSB", () => {
    test("Page render when data entry started but all data entries empty for coordinator", async () => {
      vi.spyOn(useUser, "useUser").mockReturnValue(getCoordinatorUser("csb"));
      server.use(CSBElectionRequestHandler);
      server.use(
        http.get("/api/elections/2/status", () =>
          HttpResponse.json(getElectionStatusMockData([{ status: "empty" }, { status: "empty" }]), {
            status: 200,
          }),
        ),
      );

      await renderPage(2);

      // Test that the data entry started alert is visible with the CSB explanation
      const alert = await screen.findByRole("alert");
      expect(within(alert).getByRole("strong")).toHaveTextContent("Invoerfase gestart");
      expect(within(alert).getByRole("paragraph")).toHaveTextContent(
        "Importeer de tellingsbestanden van de GSB's. Invoerders kunnen daarna processen-verbaal invoeren. Hieronder zie je de voortgang.",
      );
    });

    test("Page render when data entry has completed for coordinator", async () => {
      vi.spyOn(useUser, "useUser").mockReturnValue(getCoordinatorUser("csb"));
      const user = userEvent.setup();
      server.use(CSBElectionRequestHandler);
      server.use(
        http.get("/api/elections/2/status", () =>
          HttpResponse.json(getElectionStatusMockData([{ status: "definitive" }, { status: "definitive" }]), {
            status: 200,
          }),
        ),
      );

      await renderPage(2);

      // Test that the data entry paused alert doesn't exist
      expect(screen.queryByText("Het invoeren van stemmen is gepauzeerd")).not.toBeInTheDocument();
      expect(screen.queryByRole("button", { name: "Invoer hervatten" })).not.toBeInTheDocument();

      // Test that the data entry completed alert is visible
      expect(await screen.findByText("Alle stembureaus zijn twee keer ingevoerd")).toBeVisible();
      expect(
        await screen.findByText(
          "De resultaten van het gemeentelijk stembureau zijn correct ingevoerd. Je kunt de uitkomst nu definitief maken en het proces-verbaal opmaken. Doe dit alleen als er vandaag niks meer herteld hoeft te worden.",
        ),
      ).toBeVisible();
      const finishButton = screen.getByRole("button", { name: "Invoerfase afronden" });
      expect(finishButton).toBeVisible();

      await user.click(finishButton);

      expect(navigate).toHaveBeenCalledWith("../report");
    });
  });
});
