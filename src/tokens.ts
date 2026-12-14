import { token } from "nsh";
import { tokenDefaults } from "./generated/design.ts";

// A consuming manifest determines keyof Tokens. A host can also load optional
// names at runtime with setTheme. An absent token resolves to undefined.
export const readToken = token as (name: string) => string | number | undefined;

/** Read a host extension within a render or Canvas draw, with a domain default. */
export function colorToken(name: string, fallback: string): string {
  const value = readToken(name);
  return typeof value === "string" && value.startsWith("#") ? value : fallback;
}

// A class can briefly outlive its theme when setTheme removes an optional token.
// Resolve to NSH's computed color so that class remains valid through the change.
export function colorClass(property: "bg" | "text" | "border", name: string, fallback: string) {
  const color = colorToken(name, "");
  return color ? `${property}-[${color}]` : fallback;
}

export function destructiveText() {
  return colorClass("text", tokenDefaults.token, tokenDefaults.fallbackClass);
}
