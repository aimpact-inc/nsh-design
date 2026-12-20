// Adapted for NSH Design from nsh-dev-ui. See NOTICE.
import { Text as HostText, type TextProps } from "nsh";
import { Input as HostInput, type InputProps } from "nsh/base";
import { DesignRuntime } from "nsh-design/native";
import { controlDefaults } from "./controls";
import { faces, fonts as bundled, native } from "./families";
import { readToken } from "./tokens";

/** Optional warm-up for apps that want to wait for both local faces (registered once per runtime in Rust). */
export function loadFonts(): Promise<string[]> {
  return DesignRuntime.loadFonts();
}

export function ensureFonts(): void {
  DesignRuntime.ensureFonts();
}

/** Mirrors `primary_family` in `src/families.rs`. */
function primaryFamily(stack: string) {
  return stack.split(",", 1)[0]!.trim().replace(/^(["'])(.*)\1$/, "$2");
}

// The token is the theme's full family list. A system font can have no explicit name.
function family(kind: keyof typeof bundled) {
  const name = readToken(kind === "sans" ? "font-sans" : "font-mono");
  if (typeof name !== "string" || !name) return native[kind];
  const primary = primaryFamily(name);
  const stack = controlDefaults().fontStacks?.[kind];
  // Use the host's full fallback list only while its primary face is active.
  // A switch to a different brand must drop the previous list.
  if (stack && primaryFamily(stack) === primary) return stack;
  return primary === faces[kind] ? bundled[kind] : name;
}

/** Read the current theme in the render expression, including after a live change. */
export const fonts = {
  get sans() { return family("sans"); },
  get mono() { return family("mono"); },
};

function face(kind: keyof typeof bundled) {
  const fontFamily = fonts[kind];
  if (fontFamily === bundled[kind]) ensureFonts();
  return { fontFamily };
}

function prose() {
  const spacing = readToken("tracking-body");
  return {
    ...face("sans"),
    fontSmoothing: "antialiased" as const,
    ...(typeof spacing === "number" ? { letterSpacing: spacing } : {}),
  };
}

function base(className: string | undefined) {
  return /\bfont-mono\b/.test(className ?? "") ? face("mono") : prose();
}

// Both accept every prop of the host element. An NSH Rust component receives only its declared
// props and `ComponentHostProps`, so it would silently drop presses, gestures and key events.
// The native `Text` and `TypographyInput` serve Rust callers.

export function Text(p: TextProps) {
  return <HostText {...p} style={[base(p.class), p.style]}>{p.children}</HostText>;
}

/** Unstyled font-aware input (kept distinct from root styled `Input`). */
export function Input(p: InputProps) {
  return <HostInput {...p} style={[base(p.class), p.style]} />;
}
