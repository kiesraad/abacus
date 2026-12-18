import { t } from "@/i18n/translate";
import type { CommitteeCategory, CommitteeDistrict, ElectionCategory } from "@/types/generated/openapi";

export function isLocalElection(electionCategory: ElectionCategory): boolean {
  switch (electionCategory) {
    case "Municipal":
      return true;
    case "HouseOfRepresentatives":
    case "Provincial":
    case "WaterAuthority":
      return false;
  }
}

export function getDistrictNumber(district: Extract<CommitteeDistrict, { district: "Specific" }>) {
  if (!district.key.number) {
    return "";
  }
  if (district.roman_numerals) {
    switch (district.key.number) {
      case 1:
        return "I";
      case 2:
        return "II";
      default:
        // There are no districts with roman numerals higher than 2
        return "";
    }
  } else {
    return district.key.number;
  }
}

export function getDistrictLabel(
  district: Extract<CommitteeDistrict, { district: "Specific" }>,
  withDistrictPrefix: boolean = false,
) {
  let prefix = "";
  if (withDistrictPrefix) {
    prefix += `${t("election.district")} `;
  }
  const districtNumber = getDistrictNumber(district);
  if (districtNumber !== "") {
    prefix += `${districtNumber} - `;
  }
  return `${prefix}${district.name}`;
}

export function formatAreaDesignation(
  authority_id: string,
  authority_name: string,
  category?: CommitteeCategory,
): string {
  switch (category) {
    case "GSB":
    case "CSB":
      return `${category} ${authority_id} - ${authority_name}`;
    case "HSB":
      return `${category} ${t("election.district")} ${authority_id} - ${authority_name}`;
    case "NBSB":
      return t("voters_outside_the_Netherlands");
    default:
      if (authority_name === "NBSB") {
        return t("voters_outside_the_Netherlands");
      }
      return `${authority_id} - ${authority_name}`;
  }
}

// Function to be used to render the election type for administrators and coordinators
export function formatElectionTypeLabel(
  authority_id: string,
  authority_name: string,
  category: CommitteeCategory,
): string {
  switch (category) {
    case "GSB":
      return `${category} ${authority_id} ${authority_name}`;
    case "NBSB":
      return `${category} ${t("voters_outside_the_Netherlands")}`;
    case "CSB":
    case "HSB":
      return `${category} ${authority_name}`;
  }
}

// Function to be used to render the election type for typists
export function formatElectionTypeLabelForTypist(authority_region: string, category: CommitteeCategory): string {
  switch (category) {
    case "NBSB":
      return t("voters_outside_the_Netherlands");
    case "GSB":
    case "HSB":
    case "CSB":
      return authority_region;
  }
}
