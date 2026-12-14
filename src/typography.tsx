// Adapted for NSH Design from nsh-dev-ui. See NOTICE.
import { type TextProps } from "nsh";
import { Input as NativeInput, type InputProps } from "nsh/base";
import { DesignRuntime, Text as NativeText } from "nsh-design/native";
import { controlDefaults } from "./controls.ts";
import { faces, fonts as bundled, native } from "./families.ts";
import { readToken } from "./tokens.ts";

/** Optional warm-up for apps that want to wait for both local faces (registered once per runtime in Rust). */
export function loadFonts(): Promise<string[]> {
  return DesignRuntime.loadFonts();
}

export function ensureFonts(): void {
  DesignRuntime.ensureFonts();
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
  return (
    <NativeText
      mono={/\bfont-mono\b/.test(p.class ?? "")}
      style={p.style}
      activeStyle={p.activeStyle}
      hoverStyle={p.hoverStyle}
      focusStyle={p.focusStyle}
      focusWithinStyle={p.focusWithinStyle}
      focusVisibleStyle={p.focusVisibleStyle}
      disabledStyle={p.disabledStyle}
      allowFontScaling={p.allowFontScaling}
      maxFontSizeMultiplier={p.maxFontSizeMultiplier}
      adjustsFontSizeToFit={p.adjustsFontSizeToFit}
      minimumFontScale={p.minimumFontScale}
      class={p.class}
      classList={p.classList}
      testID={p.testID}
      accessible={p.accessible}
      accessibilityLabel={p.accessibilityLabel}
      accessibilityHint={p.accessibilityHint}
      accessibilityDescription={p.accessibilityDescription}
      role={p.role}
      accessibilityState={p.accessibilityState}
      accessibilityValue={p.accessibilityValue}
      accessibilityElementsHidden={p.accessibilityElementsHidden}
      importantForAccessibility={p.importantForAccessibility}
      accessibilityLiveRegion={p.accessibilityLiveRegion}
      accessibilityActions={p.accessibilityActions}
      accessibilityLevel={p.accessibilityLevel}
      accessibilityActiveDescendant={p.accessibilityActiveDescendant}
      accessibilityControls={p.accessibilityControls}
      accessibilityDescribedBy={p.accessibilityDescribedBy}
      tooltip={p.tooltip}
      focusable={p.focusable}
      onLayout={p.onLayout}
      onFileDragEnter={p.onFileDragEnter}
      onFileDragLeave={p.onFileDragLeave}
      onFileDrop={p.onFileDrop}
      onMouseEnter={p.onMouseEnter}
      onMouseMove={p.onMouseMove}
      onMouseLeave={p.onMouseLeave}
      onMouseUp={p.onMouseUp}
      onContextMenu={p.onContextMenu}
      onAccessibilityAction={p.onAccessibilityAction}
      ios={p.ios}
      android={p.android}
      macos={p.macos}
      windows={p.windows}
      desktop={p.desktop}
      web={p.web}
      ref={p.ref}
    >
      {p.children}
    </NativeText>
  );
}

/** Unstyled font-aware native input (kept distinct from root styled `Input`). */
export function Input(p: InputProps) {
  return <NativeInput {...p} style={[prose(), p.style]} />;
}
