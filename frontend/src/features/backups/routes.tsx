import type { RouteObject } from "react-router";

import { BackupsPage } from "./components/BackupsPage";

export const backupsRoutes: RouteObject[] = [
  {
    index: true,
    Component: BackupsPage,
    handle: { roles: ["administrator", "coordinator_csb", "coordinator_hsb", "coordinator_gsb", "coordinator_nbsb"] },
  },
];
