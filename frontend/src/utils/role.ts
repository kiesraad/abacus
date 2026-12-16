import type { Role } from "@/types/generated/openapi";

export function isAdministrator(role?: Role) {
  return role === "administrator";
}

export function isCoordinator(role?: Role) {
  return (
    role === "coordinator_gsb" ||
    role === "coordinator_hsb" ||
    role === "coordinator_csb" ||
    role === "coordinator_nbsb"
  );
}

export function isTypist(role?: Role) {
  return role === "typist_gsb" || role === "typist_hsb" || role === "typist_csb" || role === "typist_nbsb";
}
