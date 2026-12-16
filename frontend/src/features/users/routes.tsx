import type { RouteObject } from "react-router";
import { UsersLayout } from "@/features/users/components/UsersLayout";
import { UserCreateCommitteeCategoryPage } from "./components/create/UserCreateCommitteeCategoryPage";
import { UserCreateDetailsPage } from "./components/create/UserCreateDetailsPage";
import { UserCreateLayout } from "./components/create/UserCreateLayout";
import { UserCreateRolePage } from "./components/create/UserCreateRolePage";
import { UserCreateTypePage } from "./components/create/UserCreateTypePage";
import { UserListPage } from "./components/UserListPage";
import { UserUpdatePage } from "./components/update/UserUpdatePage";

export const usersRoutes: RouteObject[] = [
  {
    Component: UsersLayout,
    children: [
      {
        index: true,
        Component: UserListPage,
        handle: {
          roles: ["administrator", "coordinator_csb", "coordinator_hsb", "coordinator_gsb", "coordinator_nbsb"],
        },
      },
      {
        path: "create",
        Component: UserCreateLayout,
        children: [
          {
            index: true,
            Component: UserCreateRolePage,
            handle: {
              roles: ["administrator", "coordinator_csb", "coordinator_hsb", "coordinator_gsb", "coordinator_nbsb"],
            },
          },
          {
            path: "type",
            Component: UserCreateTypePage,
            handle: {
              roles: ["administrator", "coordinator_csb", "coordinator_hsb", "coordinator_gsb", "coordinator_nbsb"],
            },
          },
          {
            path: "committee",
            Component: UserCreateCommitteeCategoryPage,
            handle: {
              roles: ["administrator", "coordinator_csb", "coordinator_hsb", "coordinator_gsb", "coordinator_nbsb"],
            },
          },
          {
            path: "details",
            Component: UserCreateDetailsPage,
            handle: {
              roles: ["administrator", "coordinator_csb", "coordinator_hsb", "coordinator_gsb", "coordinator_nbsb"],
            },
          },
        ],
      },
      {
        path: ":userId/update",
        Component: UserUpdatePage,
        handle: {
          roles: ["administrator", "coordinator_csb", "coordinator_hsb", "coordinator_gsb", "coordinator_nbsb"],
        },
      },
    ],
  },
];
