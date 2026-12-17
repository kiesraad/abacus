import type { RouteObject } from "react-router";

import { DetailIndexPage } from "./components/DetailIndexPage";
import { DetailLayout } from "./components/DetailLayout";
import { DetailSectionPage } from "./components/DetailSectionPage";

export const detailRoutes: RouteObject[] = [
  {
    Component: DetailLayout,
    children: [
      {
        index: true,
        Component: DetailIndexPage,
        handle: { roles: ["coordinator_csb", "coordinator_hsb", "coordinator_gsb", "coordinator_nbsb"] },
      },
      {
        path: ":sectionId",
        Component: DetailSectionPage,
        handle: { roles: ["coordinator_csb", "coordinator_hsb", "coordinator_gsb", "coordinator_nbsb"] },
      },
    ],
  },
];
