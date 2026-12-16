import type { ReactElement } from "react";

import { DEFAULT_ALLOWED_TAGS, interpolate, interpolateAst, parse, renderAst } from "./format";
import { locale, translations } from "./i18n";
import type { RenderFunction, TranslationPath } from "./i18n.types";

// get the translation for the given path key, return undefined if not found
function getTranslation(path: string): string | undefined {
  const segments = path.split(".");

  const value = segments.reduce((o: unknown, k: string) => {
    if (o && typeof o === "object" && k in o) {
      // eslint-disable-next-line @typescript-eslint/no-unsafe-type-assertion
      return o[k as keyof typeof o];
    } else {
      return undefined;
    }
  }, translations[locale]);

  if (typeof value === "string") {
    return value;
  }

  return undefined;
}

// check if the given path key exists in the translations
export function hasTranslation(path: string): path is TranslationPath {
  const value = getTranslation(path);

  return typeof value === "string";
}

// get the translation for the given path key, return the path key if not found
export function translate(path: TranslationPath): string {
  const value = getTranslation(path);

  return typeof value === "string" ? value : path;
}

// Try to translate the given key. If the translation key is not found,
// print a warning to the console and return the
// Use this function when translations are desired, but not strictly
// required.
export function translateOrWarn(path: string): string {
  const value = getTranslation(path);

  if (typeof value !== "string") {
    console.warn("No translation key found for", path);
    return path;
  } else {
    return value;
  }
}

/**
 * Translate a text and optionally interpolate variables
 *
 * @param k translation key
 * @param vars variables to interpolate
 * @returns a translated string
 * @example
 *
 * return (
 *  <div>
 *    <h1>{t("elections")}</h1>
 *    <p>{t('elections_count', { count: numberOfElections })}</p>
 *  </div>
 * );
 */
export function t(k: TranslationPath, vars?: Record<string, string | number>): string {
  return vars ? interpolate(translate(k), vars) : translate(k);
}

// get translation for a given key, return fallback if not found
export function tOrDefault<T>(k: string, vars: Record<string, string | number> | undefined, fallback: T): string | T {
  return hasTranslation(k) ? t(k, vars) : fallback;
}

/**
 * Translate a text and optionally interpolate variables and elements
 *
 * @param k translation key
 * @param elements React elements to interpolate
 * @param vars variables to interpolate
 * @returns a ReactElement with translation
 *
 * Variables are substituted after parsing, so their values are always rendered as plain text.
 *
 * @example
 *
 * return (
 *  <div>
 *    <h1>{t("internal_error")}</h1>
 *    <p>{tx('check_manual_instruction', { link: (title) => <a href="/manual">{title}</a> })}</p>
 *  </div>
 * );
 */
export function tx(
  k: TranslationPath,
  elements?: Record<string, RenderFunction>,
  vars?: Record<string, string | number>,
): ReactElement {
  const allowed = elements ? [...DEFAULT_ALLOWED_TAGS, ...Object.keys(elements)] : DEFAULT_ALLOWED_TAGS;

  const ast = parse(translate(k), allowed);

  return renderAst(vars ? interpolateAst(ast, vars) : ast, elements);
}

// get ReactElement with translation for a given key, return fallback if not found
export function txOrDefault<T>(
  k: string,
  elements: Record<string, RenderFunction> | undefined,
  vars: Record<string, string | number> | undefined,
  fallback: T,
): ReactElement | T {
  return hasTranslation(k) ? tx(k, elements, vars) : fallback;
}
