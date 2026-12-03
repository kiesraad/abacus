import type { Locator, Page } from "@playwright/test";

export class SelectRegionPgObj {
  readonly regionList: Locator;
  readonly regions: Locator;

  constructor(protected readonly page: Page) {
    this.regionList = page.getByTestId("region_list");
    this.regions = this.regionList.locator("tbody").getByRole("row");
  }

  getHeaderByName(name: string) {
    return this.page.getByRole("heading", { level: 2, name: name });
  }

  async clickRegionFromList(number: string) {
    await this.regionList.getByTestId(`region-${number}`).click();
  }
}
