import type { RouteObject } from "react-router";

import { LogsHomePage } from "./components/LogsHomePage";

export const logsRoutes: RouteObject[] = [
  {
    index: true,
    Component: LogsHomePage,
    handle: { roles: ["administrator", "coordinator_csb", "coordinator_hsb", "coordinator_gsb", "coordinator_nbsb"] },
  },
];
