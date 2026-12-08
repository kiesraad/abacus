import { render as rtlRender } from "@testing-library/react";
import type { ReactNode } from "react";
import * as ReactRouter from "react-router";
import { beforeEach, describe, expect, test, vi } from "vitest";

import { ApiProvider } from "@/api/ApiProvider";
import { ErrorBoundary } from "@/components/error/ErrorBoundary";
import { ElectionProvider } from "@/hooks/election/ElectionProvider";
import { ElectionStatusProvider } from "@/hooks/election/ElectionStatusProvider";
import { getHSBElectionMockData } from "@/testing/api-mocks/ElectionMockData";
import { HSBElectionRequestHandler, HSBElectionStatusRequestHandler } from "@/testing/api-mocks/RequestHandlers";
import { getRouter, type Router } from "@/testing/router";
import { overrideOnce, server } from "@/testing/server";
import { TestUserProvider } from "@/testing/TestUserProvider";
import { expectNotFound, setupTestRouter } from "@/testing/test-utils";
import { electionManagementRoutes } from "../../routes";

const navigate = vi.fn();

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
      <TestUserProvider userRole="coordinator_hsb">
        <ElectionProvider electionId={7}>
          <ElectionStatusProvider electionId={7}>
            <ReactRouter.RouterProvider router={router} />
          </ElectionStatusProvider>
        </ElectionProvider>
      </TestUserProvider>
    </ApiProvider>
  );
};

describe("HSBElectionReportSection", () => {
  beforeEach(() => {
    vi.spyOn(ReactRouter, "useNavigate").mockImplementation(() => navigate);
    vi.spyOn(ReactRouter, "Navigate").mockImplementation((props) => {
      navigate(props.to);
      return null;
    });
    server.use(HSBElectionRequestHandler, HSBElectionStatusRequestHandler);
    vi.spyOn(ReactRouter, "useParams").mockReturnValue({ committeeSessionId: "3" });
  });

  test("Shows not found page when election district is incorrect", async () => {
    // error is expected
    vi.spyOn(console, "error").mockImplementation(() => {});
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

    overrideOnce(
      "get",
      "/api/elections/7",
      200,
      getHSBElectionMockData(
        { district: { district: "None" } },
        { status: "completed", location: "Den Haag", start_date_time: "2026-03-18T21:36:00" },
      ),
    );

    await router.navigate("/elections/7/report/committee-session/3/download");

    rtlRender(<Providers router={router} />);

    await expectNotFound();
    expect(console.error).toHaveBeenCalled();
  });
});
