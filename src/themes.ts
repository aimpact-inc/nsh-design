// Adapted for NSH Design from nsh-dev-ui. See NOTICE.
import type { Theme } from "nsh";
import { fonts, tracking } from "./families.ts";
import {
  baseTokens,
  darkDefaults,
  defaultDesignStyle,
  lightDefaults,
  stylePresets,
} from "./generated/design.ts";
export { colorToken } from "./tokens.ts";
export { glassTokens, glassMaterial } from "./material.ts";

export type DesignStyle = keyof typeof stylePresets;
/** The same maps used by nsh.json. Applications may include their own semantic tokens. */
export type DesignTokens = Theme["cssVars"];

/** Merge native NSH token maps from left to right. No preset is implied. */
export function mergeTokens(...layers: DesignTokens[]): DesignTokens {
  const theme: Record<string, string | number> = {};
  const light: Record<string, string | number> = {};
  const dark: Record<string, string | number> = {};
  for (const layer of layers) {
    // A shared host token replaces both earlier palette values. A value for
    // one appearance in this same layer is more specific and still wins.
    for (const name of Object.keys(layer.theme ?? {})) {
      delete light[name];
      delete dark[name];
    }
    Object.assign(theme, layer.theme);
    Object.assign(light, layer.light);
    Object.assign(dark, layer.dark);
  }
  return { theme, light, dark };
}

/** Compose a fresh NSH theme. Only the host decides when to call setTheme. */
export function designTheme(style: DesignStyle = defaultDesignStyle, ...layers: DesignTokens[]): Theme {
  const preset = stylePresets[style];
  return { cssVars: mergeTokens({
    theme: {
      "font-sans": fonts.sans, "font-mono": fonts.mono, "tracking-body": tracking + "px",
      radius: preset.radius + "px",
    },
    light: { ...baseTokens, ...lightDefaults, ...preset.light },
    dark: { ...baseTokens, ...darkDefaults, ...preset.dark },
  }, ...layers) };
}
