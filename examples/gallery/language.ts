import { locale, UrlScheme } from "nsh";

/** `?lang=en` or `?lang=zh` in the page's address, which a site that frames the gallery sets. */
const asked = UrlScheme.url()?.match(/[?&]lang=(en|zh)(?![\w-])/)?.[1];

/** The gallery's language: the address's, else the device's, with English for every language but Chinese. */
export const lang: "en" | "zh" = (asked ?? locale()).startsWith("zh") ? "zh" : "en";
export const t = (en: string, zh: string) => (lang === "en" ? en : zh);
