import { userEvent } from "@testing-library/user-event";
import { HttpResponse, http } from "msw";
import * as ReactRouter from "react-router";
import { within } from "storybook/test";
import { beforeEach, describe, expect, test, vi } from "vitest";
import { MessagesProvider } from "@/hooks/messages/MessagesProvider";
import { ElectionListRequestHandler } from "@/testing/api-mocks/RequestHandlers";
import { server } from "@/testing/server";
import { TestUserProvider } from "@/testing/TestUserProvider";
import { renderReturningRouter, screen, spyOnHandler, waitFor } from "@/testing/test-utils";
import type { ElectionListResponse, Role } from "@/types/generated/openapi";
import { OverviewPage } from "./OverviewPage";

const navigate = vi.fn();

function renderOverviewPage(userRole: Role) {
  return renderReturningRouter(
    <MessagesProvider>
      <TestUserProvider userRole={userRole}>
        <OverviewPage />
      </TestUserProvider>
    </MessagesProvider>,
  );
}

describe("OverviewPage", () => {
  beforeEach(() => {
    server.use(ElectionListRequestHandler);
    vi.spyOn(ReactRouter, "useNavigate").mockImplementation(() => navigate);
  });

  test("Renders elections for typist", async () => {
    const user = userEvent.setup();
    renderOverviewPage("typist_gsb");

    // Wait for the page to be loaded
    expect(await screen.findByRole("heading", { level: 1, name: "Verkiezingen" })).toBeVisible();
    expect(screen.queryByRole("link", { name: "Verkiezing toevoegen" })).not.toBeInTheDocument();

    const table = await screen.findByRole("table");
    expect(table).toBeVisible();
    expect(table).toHaveTableContent([
      ["Verkiezing", "Gebied", "Status"],
      ["Gemeenteraad Heemdamseburg 2026", "Heemdamseburg", "Je kan invoeren"],
      ["Gemeenteraad Heemdamseburg 2026", "Heemdamseburg", ""],
      ["Waterschap Rivier en Polder 2027", "Juinen", ""],
      ["Waterschap Rivier en Polder 2027", "Rivier en Polder", ""],
      ["Provinciale Staten Oost-Holland 2027", "Juinen", ""],
      ["Tweede Kamer 2025", "Juinen", ""],
      ["Tweede Kamer 2025", "Juinen", ""],
      ["Tweede Kamer 2025", "Kiezers buiten Nederland", ""],
    ]);

    const tableRows = within(table).queryAllByRole("row");
    await user.click(tableRows[1]!);

    await waitFor(() => {
      expect(navigate).toHaveBeenCalledExactlyOnceWith("/elections/1/data-entry");
    });
  });

  test("Renders elections and does not show create election link for coordinator", async () => {
    const user = userEvent.setup();
    renderOverviewPage("coordinator_gsb");

    // Wait for the page to be loaded
    expect(await screen.findByRole("heading", { level: 1, name: "Verkiezingen" })).toBeVisible();
    expect(screen.queryByRole("link", { name: "Verkiezing toevoegen" })).not.toBeInTheDocument();

    const table = await screen.findByRole("table");
    expect(table).toBeVisible();
    expect(table).toHaveTableContent([
      ["Verkiezing", "Type stembureau", "Status"],
      ["Gemeenteraad Heemdamseburg 2026", "GSB 0035 Heemdamseburg", "Invoer bezig — Eerste zitting"],
      ["Gemeenteraad Heemdamseburg 2026", "CSB Heemdamseburg", ""],
      ["Waterschap Rivier en Polder 2027", "GSB 0037 Juinen", ""],
      ["Waterschap Rivier en Polder 2027", "CSB Rivier en Polder", ""],
      ["Provinciale Staten Oost-Holland 2027", "GSB 0036 Juinen", ""],
      ["Tweede Kamer 2025", "GSB 0037 Juinen", ""],
      ["Tweede Kamer 2025", "HSB Juinen", ""],
      ["Tweede Kamer 2025", "NBSB Kiezers buiten Nederland", ""],
    ]);

    const tableRows = within(table).queryAllByRole("row");
    await user.click(tableRows[1]!);

    await waitFor(() => {
      expect(navigate).toHaveBeenCalledExactlyOnceWith("/elections/1");
    });
  });

  test("Renders elections and create election link for administrator", async () => {
    const user = userEvent.setup();
    renderOverviewPage("administrator");

    // Wait for the page to be loaded
    expect(await screen.findByRole("heading", { level: 1, name: "Verkiezingen beheren" })).toBeVisible();
    expect(await screen.findByRole("link", { name: "Verkiezing toevoegen" })).toBeVisible();

    const table = await screen.findByRole("table");
    expect(table).toBeVisible();
    expect(table).toHaveTableContent([
      ["Verkiezing", "Type stembureau", "Status"],
      ["Gemeenteraad Heemdamseburg 2026", "GSB 0035 Heemdamseburg", "Invoer bezig — Eerste zitting"],
      ["Gemeenteraad Heemdamseburg 2026", "CSB Heemdamseburg", ""],
      ["Waterschap Rivier en Polder 2027", "GSB 0037 Juinen", ""],
      ["Waterschap Rivier en Polder 2027", "CSB Rivier en Polder", ""],
      ["Provinciale Staten Oost-Holland 2027", "GSB 0036 Juinen", ""],
      ["Tweede Kamer 2025", "GSB 0037 Juinen", ""],
      ["Tweede Kamer 2025", "HSB Juinen", ""],
      ["Tweede Kamer 2025", "NBSB Kiezers buiten Nederland", ""],
    ]);

    const tableRows = within(table).queryAllByRole("row");
    await user.click(tableRows[1]!);

    await waitFor(() => {
      expect(navigate).toHaveBeenCalledExactlyOnceWith("/elections/1");
    });
  });

  test("Shows no elections message for typist", async () => {
    server.use(
      http.get("/api/elections", () =>
        HttpResponse.json(
          {
            committee_sessions: [],
            elections: [],
          } satisfies ElectionListResponse,
          { status: 200 },
        ),
      ),
    );

    renderOverviewPage("typist_gsb");

    // Wait for the page to be loaded
    expect(await screen.findByRole("heading", { level: 1, name: "Verkiezingen" })).toBeVisible();
    expect(screen.queryByRole("link", { name: "Verkiezing toevoegen" })).not.toBeInTheDocument();

    expect(await screen.findByText(/Abacus is nog niet klaar voor gebruik/)).toBeVisible();
    expect(await screen.findByText(/De configuratie van Abacus is nog niet afgerond./)).toBeVisible();
    expect(await screen.findByText(/Je kan nog geen telresultaten invoeren./)).toBeVisible();
    expect(screen.queryByRole("table")).toBeNull();
  });

  test("Shows no elections message for coordinator", async () => {
    server.use(
      http.get("/api/elections", () =>
        HttpResponse.json(
          {
            committee_sessions: [],
            elections: [],
          } satisfies ElectionListResponse,
          { status: 200 },
        ),
      ),
    );

    renderOverviewPage("coordinator_gsb");

    // Wait for the page to be loaded
    expect(await screen.findByRole("heading", { level: 1, name: "Verkiezingen" })).toBeVisible();
    expect(screen.queryByRole("link", { name: "Verkiezing toevoegen" })).not.toBeInTheDocument();

    expect(await screen.findByText(/Abacus is nog niet klaar voor gebruik/)).toBeVisible();
    expect(await screen.findByText(/De configuratie van Abacus is nog niet afgerond./)).toBeVisible();
    expect(screen.queryByText(/Je kan nog geen telresultaten invoeren./)).not.toBeInTheDocument();
    expect(screen.queryByRole("table")).toBeNull();
  });

  test("Shows no elections message for the administrator", async () => {
    const user = userEvent.setup();
    server.use(
      http.get("/api/elections", () =>
        HttpResponse.json(
          {
            committee_sessions: [],
            elections: [],
          } satisfies ElectionListResponse,
          { status: 200 },
        ),
      ),
    );

    const router = renderOverviewPage("administrator");

    // Wait for the page to be loaded
    expect(await screen.findByRole("heading", { level: 1, name: "Verkiezingen beheren" })).toBeVisible();

    expect(await screen.findByText(/Nog geen verkiezingen ingesteld/)).toBeVisible();
    expect(
      await screen.findByText(
        /Om Abacus in te richten voor het invoeren van telresultaten, heb je de volgende bestanden nodig:/,
      ),
    ).toBeVisible();
    expect(screen.queryByRole("table")).toBeNull();

    const button = await screen.findByRole("link", { name: "Verkiezing toevoegen" });
    await user.click(button);

    expect(router.state.location.pathname).toEqual("/create");
  });

  test("Refetches data every 30 seconds", async () => {
    // Only fake the polling interval, MSW needs real timers to handle requests
    vi.useFakeTimers({ toFake: ["setInterval", "clearInterval"] });
    const electionListRequestSpy = spyOnHandler(ElectionListRequestHandler);
    renderOverviewPage("typist_gsb");

    // Wait for the page to be loaded
    await vi.waitFor(() => {
      expect(screen.getByRole("heading", { level: 1, name: "Verkiezingen" })).toBeVisible();
      expect(electionListRequestSpy).toHaveBeenCalledTimes(1);
    });

    // Test 3 intervals of 30 seconds each
    for (let i = 1; i <= 3; i++) {
      vi.advanceTimersByTime(30_000);

      await vi.waitFor(() => {
        expect(electionListRequestSpy).toHaveBeenCalledTimes(1 + i);
      });
    }

    vi.useRealTimers();
  });

  describe("Alert on first login", () => {
    const alertHeader = "Je account is ingesteld";
    const alertBody = "Zodra je een proces-verbaal van een stembureau hebt gekregen kan je beginnen met invoeren.";

    async function render(role: Role) {
      const router = renderOverviewPage(role);
      await router.navigate({ hash: "new-account" });
    }

    test("Typist is shown alert with instructions", async () => {
      await render("typist_gsb");

      const alert = await screen.findByRole("alert");
      expect(within(alert).getByRole("strong")).toHaveTextContent(alertHeader);
      expect(within(alert).getByRole("paragraph")).toHaveTextContent(alertBody);
    });
    test("Non-typist is shown plain alert", async () => {
      await render("coordinator_gsb");

      const alert = await screen.findByRole("alert");
      expect(within(alert).getByRole("strong")).toHaveTextContent(alertHeader);
      expect(alert).not.toHaveTextContent(alertBody);
    });
  });
});
