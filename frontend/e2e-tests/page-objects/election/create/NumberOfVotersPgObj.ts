import type { Locator, Page } from "@playwright/test";

export class NumberOfVotersPgObj {
  readonly hint: Locator;
  readonly error: Locator;
  readonly input: Locator;
  readonly next: Locator;

  constructor(protected readonly page: Page) {
    this.hint = page.getByText("Ingelezen uit bestand met stembureaus");
    this.error = page.getByText("Vul het aantal kiesgerechtigden in");
    this.input = page.getByRole("textbox", { name: "Aantal kiesgerechtigden" });
    this.next = page.getByRole("button", { name: "Volgende" });
  }

  getHeaderByName(name: string) {
    return this.page.getByRole("heading", { level: 2, name: name });
  }
}
