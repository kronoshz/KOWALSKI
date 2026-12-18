/**
 * Dois idiomas: português do Brasil e inglês. Cada frase é escrita nas duas línguas no próprio
 * lugar onde aparece, `t("Jogar", "Play")`, para nenhuma ficar sem tradução.
 * As mensagens que vêm do backend já chegam no idioma escolhido (src-tauri/src/lang.rs).
 */
export type Lang = "pt-BR" | "en";
export type T = (pt: string, en: string) => string;

export function systemLang(): Lang {
  return navigator.language.toLowerCase().startsWith("pt") ? "pt-BR" : "en";
}

export function makeT(lang: Lang): T {
  return (pt, en) => (lang === "en" ? en : pt);
}

export function localeOf(lang: Lang): string {
  return lang === "en" ? "en-US" : "pt-BR";
}

export function number(lang: Lang, n: number, digits = 0): string {
  return n.toLocaleString(localeOf(lang), { minimumFractionDigits: digits, maximumFractionDigits: digits });
}

export function gigabytes(lang: Lang, mb: number | null | undefined, digits = 1): string {
  return mb == null ? "—" : `${number(lang, mb / 1024, digits)} GB`;
}

export function dateTime(lang: Lang, iso: string): string {
  const date = new Date(iso);
  if (Number.isNaN(date.getTime())) return "—";
  return date.toLocaleString(localeOf(lang), { day: "2-digit", month: "2-digit", year: "numeric", hour: "2-digit", minute: "2-digit" });
}
