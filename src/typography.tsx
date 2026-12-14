// Adapted for NSH Design from nsh-dev-ui. See NOTICE.
import { faces, fonts as bundled, native } from "./families.ts";
import { controlDefaults } from "./controls.ts";
import { readToken } from "./tokens.ts";
import { registerFont, Text as NativeText, type TextProps } from "nsh";
import { Input as NativeInput, type InputProps } from "nsh/base";
import { DesignRuntime, Text as NativeDesignText } from "nsh-design/native";
import { Inter, JetBrainsMono } from "./generated/fonts.ts";

let loading: Promise<string[]> | undefined;
function register(data: string) {
  const bytes = Uint8Array.from(atob(data), c => c.charCodeAt(0));
  return registerFont(bytes).then(font => font.family);
}

/** Optional warm-up for apps that want to wait for both local faces. */
export function loadFonts() {
  DesignRuntime.ensureFonts();
  return loading ??= Promise.all([register(Inter), register(JetBrainsMono)]);
}

export function ensureFonts() {
  DesignRuntime.ensureFonts();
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

/** Strips standalone `font-mono`/`font-sans` so Tailwind's single-family token substitution does not clobber the native CJK fallback stack. */
function stripFontFamilyUtility(cls: string | undefined): string | undefined {
  if (!cls) return undefined;
  const cleaned = cls.replace(/(^|\s)font-(?:mono|sans)(?=\s|$)/g, " ").trim();
  return cleaned || undefined;
}

export function Text(p: TextProps) {
  const isMono = () => /\bfont-mono\b/.test(p.class ?? "");
  if (
    p.onTextLayout !== undefined
    || p.adjustsFontSizeToFit !== undefined
    || p.minimumFontScale !== undefined
    || p.onPress !== undefined
    || p.onLongPress !== undefined
    || p.ref !== undefined
  ) {
    return <NativeText {...p} style={[isMono() ? face("mono") : prose(), p.style]}>{p.children}</NativeText>;
  }
  return (
    <NativeDesignText
      testID={p.testID}
      class={stripFontFamilyUtility(p.class)}
      classList={p.classList}
      style={p.style}
      mono={isMono()}
      allowFontScaling={p.allowFontScaling}
      maxFontSizeMultiplier={p.maxFontSizeMultiplier}
      accessible={p.accessible}
      accessibilityLabel={p.accessibilityLabel}
      accessibilityHint={p.accessibilityHint}
      accessibilityDescription={p.accessibilityDescription}
      role={p.role}
      accessibilityState={p.accessibilityState}
      accessibilityValue={p.accessibilityValue}
      accessibilityElementsHidden={p.accessibilityElementsHidden}
      accessibilityLevel={p.accessibilityLevel}
      accessibilityLiveRegion={p.accessibilityLiveRegion}
    >
      {p.children}
    </NativeDesignText>
  );
}

export function Input(p: InputProps) {
  return <NativeInput {...p} style={[prose(), p.style]} />;
}
