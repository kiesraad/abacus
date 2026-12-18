import type { Locator, Page } from "@playwright/test";

export class CheckPollingStationDefinitionPgObj {
  readonly showMore: Locator;
  readonly next: Locator;
  readonly table: Locator;
  readonly stations: Locator;

  constructor(protected readonly page: Page) {
    this.showMore = page.getByRole("button", { name: /Toon alle \d+ stembureaus/ });
    this.next = page.getByRole("button", { name: "Volgende" });
    this.table = page.getByTestId("overview");
    this.stations = this.table.locator("tbody").getByRole("row");
  }

  getHeaderByName(name: string) {
    return this.page.getByRole("heading", { level: 2, name: name });
  }

  getFieldsetByName(name: string) {
    return this.page.getByRole("group", { name: name });
  }
}
