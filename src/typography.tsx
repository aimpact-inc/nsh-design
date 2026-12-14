// Adapted for NSH Design from nsh-dev-ui. See NOTICE.
import { type TextProps, type ViewRef } from "nsh";
import { type InputProps } from "nsh/base";
import {
  DesignRuntime,
  Text as NativeText,
  TypographyInput as NativeTypographyInput,
} from "nsh-design/native";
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
  return (
    <NativeTypographyInput
      mono={/\bfont-mono\b/.test(p.class ?? "")}
      style={p.style}
      value={p.value}
      defaultValue={p.defaultValue}
      placeholder={p.placeholder}
      masked={p.masked}
      multiline={p.multiline}
      readonly={p.readonly}
      disabled={p.disabled}
      autoFocus={p.autoFocus}
      selectTextOnFocus={p.selectTextOnFocus}
      caret={p.caret}
      scrollbar={p.scrollbar}
      maxLength={p.maxLength}
      keyboardType={p.keyboardType}
      keyboardAppearance={p.ios?.keyboardAppearance}
      returnKeyType={p.returnKeyType}
      autoCapitalize={p.autoCapitalize}
      autoCorrect={p.autoCorrect}
      autoComplete={p.autoComplete ?? p.ios?.textContentType}
      submitBehavior={p.submitBehavior}
      pasteBehavior={p.pasteBehavior}
      pasteMaxSize={p.pasteMaxSize}
      inputAccessoryViewID={p.ios?.inputAccessoryViewID}
      selectedRange={p.selectedRange}
      activeStyle={p.activeStyle}
      hoverStyle={p.hoverStyle}
      focusStyle={p.focusStyle}
      focusWithinStyle={p.focusWithinStyle}
      focusVisibleStyle={p.focusVisibleStyle}
      disabledStyle={p.disabledStyle}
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
      onChange={p.onChange}
      onSubmit={p.onSubmit}
      onKeyPress={p.onKeyPress}
      onFocus={p.onFocus}
      onBlur={p.onBlur}
      onSelectionChange={p.onSelectionChange}
      onCaretMove={p.onCaretMove}
      onPaste={p.onPaste}
      onCompositionChange={p.onCompositionChange}
      onContentSizeChange={p.onContentSizeChange}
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
      ref={p.ref as ((ref: ViewRef) => void) | ViewRef | undefined}
    />
  );
}
