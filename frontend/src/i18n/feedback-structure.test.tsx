import { describe, expect, test } from "vitest";
import { committeeCategoryValues } from "@/types/generated/openapi";
import translations from "./locales/nl/nl";

describe("feedback translations structure", () => {
  // TODO #4529: include the NBSB once it has validation feedback
  const categories = committeeCategoryValues.filter((cat) => cat !== "NBSB");

  test.each(categories)("validate feedback_%s.json", (cat) => {
    const feedback = translations[`feedback_${cat}`];
    const feedbackItems = Object.values(feedback);

    for (const entry of feedbackItems) {
      if ("typist" in entry) {
        // No other keys than below allowed
        for (const key of Object.keys(entry.typist)) {
          expect(["title", "content", "actions"]).toContain(key);
        }
      }

      const keys = Object.keys(entry.coordinator);

      // Coordinator title is mandatory
      expect(keys).toContain("title");

      // No other keys than below allowed
      for (const key of keys) {
        expect(["title", "content", "actions"]).toContain(key);
      }
    }
  });

  test("validate feedback_GSB_DSO.json", () => {
    const feedback = translations.feedback_GSB_DSO;
    const feedbackItems = Object.values(feedback);

    for (const entry of feedbackItems) {
      const keys = Object.keys(entry.coordinator);

      // No other keys than below allowed
      for (const key of keys) {
        expect(["title", "content", "actions"]).toContain(key);
      }
    }
  });
});
