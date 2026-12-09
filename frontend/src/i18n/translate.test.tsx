import { renderToString } from "react-dom/server";

import { describe, expect, test } from "vitest";

import { locale, translations } from "./i18n";
import { hasTranslation, t, tOrDefault, translate, tx, txOrDefault } from "./translate";

function updateTestTranslation(value: string) {
  translations[locale].test = value;
}

describe("i18n", () => {
  test("Use translation functions", () => {
    expect(hasTranslation("election.title.singular")).toEqual(true);
    expect(hasTranslation("foo.bar")).toEqual(false);

    expect(translate("election.title.singular")).toEqual("Verkiezing");

    // we need to disable the linter to test the method with an unknown translation key
    // eslint-disable-next-line @typescript-eslint/ban-ts-comment
    // @ts-expect-error
    expect(translate("foo.bar")).toEqual("foo.bar");

    // simple translation
    expect(t("election.title.singular")).toEqual("Verkiezing");

    // variable interpolation
    updateTestTranslation("Hello {item}!");
    expect(t("test", { item: "World" })).toEqual("Hello World!");

    // multiple variable interpolation
    updateTestTranslation("Hello {item}! {pov} are my {thing}.");
    expect(t("test", { item: "World", pov: "You", thing: "sunshine" })).toEqual("Hello World! You are my sunshine.");

    // key does not exist, return fallback
    expect(tOrDefault("foo.bar", undefined, t("election.title.singular"))).toEqual("Verkiezing");
    // key does not exist, return fallback which is undefined
    expect(tOrDefault("foo.bar", undefined, undefined)).toEqual(undefined);
    // key does exist, with vars provided
    expect(tOrDefault("test", { item: "World", pov: "You", thing: "sunshine" }, t("election.title.singular"))).toEqual(
      "Hello World! You are my sunshine.",
    );

    // element interpolation
    {
      updateTestTranslation("Visit my homepage <link>here</link>");
      const expected = 'Visit my homepage <a href="https://www.kiesraad.nl/">here</a>';
      const translated = tx("test", { link: (title) => <a href="https://www.kiesraad.nl/">{title}</a> });
      expect(renderToString(translated)).toEqual(expected);
    }

    // basic HTML support
    {
      updateTestTranslation("That's a <strong>bold</strong> statement!");
      const expected = "That&#x27;s a <strong>bold</strong> statement!";
      const translated = tx("test");
      expect(renderToString(translated)).toEqual(expected);
    }

    // only allowed tags
    {
      updateTestTranslation("That's a <article>bold</article> statement!");
      const expected = "That&#x27;s a &lt;article&gt;bold&lt;/article&gt; statement!";
      const translated = tx("test");
      expect(renderToString(translated)).toEqual(expected);
    }

    // combine!
    {
      updateTestTranslation("That's a <italic>{what}</italic> statement!");
      const expected = "That&#x27;s a <em>nice</em> statement!";
      const translated = tx("test", { italic: (content) => <em>{content}</em> }, { what: "nice" });
      expect(renderToString(translated)).toEqual(expected);
    }

    {
      const expected = "That&#x27;s a <em>nice</em> statement!";
      const translated = tx("test", { italic: (content) => <em>{content}</em> }, { what: "nice" });
      // key does not exist, return fallback
      expect(
        renderToString(
          txOrDefault("foo.bar", { italic: (content) => <em>{content}</em> }, { what: "nice" }, translated),
        ),
      ).toEqual(expected);
      // key does not exist, return fallback which is undefined
      expect(
        renderToString(
          txOrDefault("foo.bar", { italic: (content) => <em>{content}</em> }, { what: "nice" }, undefined),
        ),
      ).toEqual("");
      // key does exist
      expect(
        renderToString(txOrDefault("test", { italic: (content) => <em>{content}</em> }, { what: "nice" }, undefined)),
      ).toEqual(expected);
    }
  });

  test("t() inserts variable values literally", () => {
    updateTestTranslation("Hello {name}, {name}!");
    expect(t("test", { name: "$& $' $$" })).toEqual("Hello $& $' $$, $& $' $$!");

    updateTestTranslation("{list} and {options}");
    expect(t("test", { list: "{options}", options: "A, B" })).toEqual("{options} and A, B");

    updateTestTranslation("Hello {constructor} {unknown}");
    expect(t("test", { name: "x" })).toEqual("Hello {constructor} {unknown}");
  });

  test("tx() renders markup in variable values as plain text", () => {
    updateTestTranslation("Doorgaan met invoer van <strong>{name}</strong>");
    expect(renderToString(tx("test", undefined, { name: "<h2>Jan</h2>" }))).toEqual(
      "Doorgaan met invoer van <strong>&lt;h2&gt;Jan&lt;/h2&gt;</strong>",
    );

    updateTestTranslation("Stembureau {name}");
    expect(renderToString(tx("test", undefined, { name: '<Link to="https://example.com">Klik</Link>' }))).toEqual(
      "Stembureau &lt;Link to=&quot;https://example.com&quot;&gt;Klik&lt;/Link&gt;",
    );

    updateTestTranslation("Pad: <code>{path}</code>");
    expect(renderToString(tx("test", undefined, { path: "" }))).toEqual("Pad: ");

    updateTestTranslation("Bekijk <link>hier</link> {name}");
    expect(
      renderToString(
        tx("test", { link: (content) => <a href="/overview">{content}</a> }, { name: "<link>nep</link>" }),
      ),
    ).toEqual('Bekijk <a href="/overview">hier</a> &lt;link&gt;nep&lt;/link&gt;');

    updateTestTranslation("Fout:\n{error}");
    expect(renderToString(tx("test", undefined, { error: "regel 1\nregel 2" }))).toEqual("Fout:<br/>regel 1\nregel 2");
  });

  test("translations only use supported placeholders", () => {
    const strings: string[] = [];
    const collect = (value: unknown) => {
      if (typeof value === "string") {
        strings.push(value);
      } else if (value && typeof value === "object") {
        Object.values(value).forEach(collect);
      }
    };
    collect(translations[locale]);

    expect(strings.length).toBeGreaterThan(0);
    // no placeholder inside a tag, e.g. `<Link to="{url}">`
    expect(strings.filter((s) => /<[^<>]*\{\w+\}[^<>]*>/.test(s))).toEqual([]);
    // placeholder names only contain letters, digits and _, so no `{election-name}` or `{ name }`
    expect(strings.filter((s) => /\{(?!\w+\})|(?<!\{\w+)\}/.test(s))).toEqual([]);
  });
});
