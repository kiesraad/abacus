import { Link, NavLink } from "react-router";

import { IconChevronRight } from "@/components/generated/icons";
import { useElection } from "@/hooks/election/useElection";
import { useUserRole } from "@/hooks/user/useUserRole";
import { t } from "@/i18n/translate";
import type { Election } from "@/types/generated/openapi";
import { committeeSessionLabel } from "@/utils/committeeSession";
import { formatElectionTypeLabel, formatElectionTypeLabelForTypist } from "@/utils/election";
import { NavBarMenuButton } from "./NavBarMenu";

type NavBarLinksProps = { location: { pathname: string } };

const DATA_ENTRY_IMPORT_PATH = /^\/elections\/\d+\/data-entry\/import$/;

function ElectionBreadcrumb({ election }: { election: Election }) {
  const { isTypist } = useUserRole();

  return (
    <>
      <span className="bold">
        {isTypist
          ? formatElectionTypeLabelForTypist(election.authority_region, election.committee_category)
          : formatElectionTypeLabel(election.authority_id, election.authority_name, election.committee_category)}
      </span>
      <span>&mdash;</span>
      <span>{election.name}</span>
    </>
  );
}

function DataEntryLinks({ location }: NavBarLinksProps) {
  const { election } = useElection();

  return (
    <>
      <Link to="/elections">{t("election.title.plural")}</Link>
      <IconChevronRight />
      {location.pathname.includes("/data-entry/") ? (
        // Within the data entry, link back to the polling station choice page
        <Link to={`/elections/${election.id}/data-entry`}>
          <ElectionBreadcrumb election={election} />
        </Link>
      ) : (
        // On the polling station choice page, display the election breadcrumb without linking
        <span>
          <ElectionBreadcrumb election={election} />
        </span>
      )}
    </>
  );
}

function ElectionManagementLinks({ location }: NavBarLinksProps) {
  const { currentCommitteeSession, election } = useElection();

  if (location.pathname.match(/^\/elections\/\d+\/?$/)) {
    return null;
  }

  // Pages accessed from the election status page need a breadcrumb back to the election status page.
  const linksBackToStatus =
    /^\/elections\/\d+\/status\/\d+\/(resolve-differences|detail(\/\w+)?)$/.test(location.pathname) ||
    DATA_ENTRY_IMPORT_PATH.test(location.pathname);

  return (
    <>
      <NavBarMenuButton />
      <Link to={`/elections/${election.id}`}>
        <ElectionBreadcrumb election={election} />
      </Link>
      {location.pathname.match(/^\/elections\/\d+\/sub-committees\/\d+\/?$/) && (
        <>
          <IconChevronRight />
          <Link to={`/elections/${election.id}/sub-committees`}>{t("sub_committee_keys.title")}</Link>
        </>
      )}
      {location.pathname.match(/^\/elections\/\d+\/polling-stations\/(create|\d+\/update)$/) && (
        <>
          <IconChevronRight />
          <Link to={`/elections/${election.id}/polling-stations`}>{t("polling_station.title.plural")}</Link>
        </>
      )}
      {location.pathname.match(
        /^\/elections\/\d+\/apportionment\/(\d+|details-full-seats|details-residual-seats|drawing-lots)$/,
      ) && (
        <>
          <IconChevronRight />
          <Link to={`/elections/${election.id}/apportionment`}>{t("apportionment.title")}</Link>
        </>
      )}
      {linksBackToStatus && (
        <>
          <IconChevronRight />
          <Link to={`/elections/${election.id}/status`}>
            {committeeSessionLabel(election.committee_category, currentCommitteeSession.number)}
          </Link>
        </>
      )}
      {location.pathname.match(/^\/elections\/\d+\/investigations\/add/) && (
        <>
          <IconChevronRight />
          <Link to={`/elections/${election.id}/investigations`}>{t("investigations.title")}</Link>
        </>
      )}
    </>
  );
}

function TopLevelManagementLinks() {
  return (
    <>
      <NavLink to="/elections">{t("election.title.plural")}</NavLink>
      <NavLink to="/users">{t("users.users")}</NavLink>
      <NavLink to="/logs">{t("logs")}</NavLink>
      <NavLink to="/backups">{t("backups.backups")}</NavLink>
    </>
  );
}

export function NavBarLinks({ location }: NavBarLinksProps) {
  const { isAdministrator, isCoordinator } = useUserRole();

  if (
    (location.pathname.match(/^\/elections(\/\d+)?$/) && (isAdministrator || isCoordinator)) ||
    location.pathname.startsWith("/elections/create") ||
    location.pathname.startsWith("/users") ||
    location.pathname === "/logs" ||
    location.pathname === "/backups" ||
    (location.pathname === "/privacy-statement" && (isAdministrator || isCoordinator))
  ) {
    return <TopLevelManagementLinks />;
  }

  if (
    location.pathname.match(/^\/elections\/\d+\/data-entry/) &&
    // Exception under /data-entry: only accessible for a coordinator, so it should
    // get ElectionManagementLinks instead of DataEntryLinks.
    !DATA_ENTRY_IMPORT_PATH.test(location.pathname)
  ) {
    return <DataEntryLinks location={location} />;
  }

  if (location.pathname.match(/^\/elections\/\d+/)) {
    return <ElectionManagementLinks location={location} />;
  }

  return null;
}
