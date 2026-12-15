// Interface language. The setting ("auto" | "it" | "en") is resolved by the
// Rust side ("auto": Italian if Windows is in Italian, English otherwise), so
// the bar, the panels and the Rust messages always agree.
//
//   import { t, locale } from "$lib/i18n/index.svelte";
//   t("bar.search")                    -> "Cerca" / "Search"
//   t("tray.open", { name: "Teams" })  -> "Apri Teams" / "Open Teams"
//   date.toLocaleDateString(locale())  -> dates in the same language

import { api, isTauri, listen } from "$lib/api";
import { en } from "./en";
import { it, type Key } from "./it";

export type Lang = "it" | "en";

const dict: Record<Lang, Record<Key, string>> = { it, en };

const state = $state({ lang: "it" as Lang });

/** Current interface language (reactive). */
export function lang(): Lang {
  return state.lang;
}

/** Translated text for `key`, with `{name}` placeholders filled from `vars`. */
export function t(key: Key, vars?: Record<string, string | number>): string {
  let s = dict[state.lang][key] ?? it[key];
  if (vars) for (const [k, v] of Object.entries(vars)) s = s.replaceAll(`{${k}}`, String(v));
  return s;
}

/** Locale for dates, times and numbers, matching the interface language. */
export function locale(): string {
  if (state.lang === "it") return "it-IT";
  // English: the user's own English variant if they have one, else British
  // (24-hour clock and day-month dates, like the rest of Europe)
  const own = typeof navigator !== "undefined" ? navigator.languages.find((l) => l.toLowerCase().startsWith("en")) : null;
  return own ?? "en-GB";
}

function apply(l: string) {
  state.lang = l === "en" ? "en" : "it";
  document.documentElement.lang = state.lang;
}

/** Every window (bar, panels, previews) follows the language setting. */
export function followLanguage() {
  const load = () => api.uiLanguage().then(apply).catch(() => {});
  load();
  const un = listen("settings-changed", load);
  return () => {
    un.then((f) => f());
  };
}

// design mode (`npm run dev`): `?lang=en` previews the English interface
if (!isTauri && typeof location !== "undefined") {
  const q = new URLSearchParams(location.search).get("lang");
  if (q) apply(q);
}
