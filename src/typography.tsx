// Adapted for NSH Design from nsh-dev-ui. See NOTICE.
import { fonts } from "./families.ts";
export { fonts } from "./families.ts";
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

const prose = { fontFamily: fonts.sans, fontSmoothing: "antialiased", letterSpacing: -0.12 } as const;
const code = { fontFamily: fonts.mono } as const;

export function Text(p: TextProps) {
  ensureFonts();
  return <NativeText {...p} style={[/\bfont-mono\b/.test(p.class ?? "") ? code : prose, p.style]}>{p.children}</NativeText>;
}

export function Input(p: InputProps) {
  ensureFonts();
  return <NativeInput {...p} style={[prose, p.style]} />;
}
