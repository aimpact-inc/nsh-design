// Adapted for NSH Design from nsh-dev-ui. See NOTICE.
import { faces, fonts as bundled, native } from "./families.ts";
import { controlDefaults } from "./controls.ts";
import { readToken } from "./tokens.ts";
import { registerFont, Text as NativeText, type TextProps } from "nsh";
import { Input as NativeInput, type InputProps } from "nsh/base";
import { Inter, JetBrainsMono } from "./generated/fonts.ts";

let loading: Promise<string[]> | undefined;
function register(data: string) {
  const bytes = Uint8Array.from(atob(data), c => c.charCodeAt(0));
  return registerFont(bytes).then(font => font.family);
}

/** Optional warm-up for apps that want to wait for both local faces. */
export function loadFonts() {
  return loading ??= Promise.all([register(Inter), register(JetBrainsMono)]);
}

export function ensureFonts() {
  if (!loading) loadFonts().catch(e => console.warn("nsh-design uses the system font", e));
}

// NSH resolves the first family. A system font can have no explicit name.
function family(kind: keyof typeof bundled) {
  const name = readToken(kind === "sans" ? "font-sans" : "font-mono");
  const stack = controlDefaults().fontStacks?.[kind];
  // Use the host's full fallback list only while its primary face is active.
  // A switch to a different brand must drop the previous list.
  if (stack && stack.split(",", 1)[0]?.trim().replace(/^(["'])(.*)\1$/, "$2") === name) return stack;
  if (name === faces[kind]) return bundled[kind];
  return typeof name === "string" && name ? name : native[kind];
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

export function Text(p: TextProps) {
  return <NativeText {...p} style={[/\bfont-mono\b/.test(p.class ?? "") ? face("mono") : prose(), p.style]}>{p.children}</NativeText>;
}

export function Input(p: InputProps) {
  return <NativeInput {...p} style={[prose(), p.style]} />;
}
