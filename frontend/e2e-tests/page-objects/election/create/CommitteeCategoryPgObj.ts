import type { Locator, Page } from "@playwright/test";

export class CommitteeCategoryPgObj {
  readonly header: Locator;
  readonly gsb: Locator;
  readonly nbsb: Locator;
  readonly hsb: Locator;
  readonly csb: Locator;
  readonly next: Locator;

  constructor(protected readonly page: Page) {
    this.header = page.getByRole("heading", { level: 2, name: "Type stembureau" });
    this.gsb = page.getByRole("radio", { name: "Gemeentelijk stembureau (GSB)" });
    this.nbsb = page.getByRole("radio", { name: "Nationaal briefstembureau (NBSB)" });
    this.hsb = page.getByRole("radio", { name: "Hoofdstembureau (HSB)" });
    this.csb = page.getByRole("radio", { name: "Centraal stembureau (CSB)" });
    this.next = page.getByRole("button", { name: "Volgende" });
  }
}
