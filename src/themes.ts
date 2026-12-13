// Adapted for NSH Design from nsh-dev-ui. See NOTICE.
import type { Theme } from "nsh";
import { fonts, tracking } from "./families.ts";
export { colorToken } from "./tokens.ts";
export { glassTokens, glassMaterial } from "./material.ts";

export type DesignStyle = "soft" | "blueprint" | "studio";
/** The same maps used by nsh.json. Applications may include their own semantic tokens. */
export type DesignTokens = Theme["cssVars"];

const light = {
  background: "#f7f7f7", foreground: "#1f1f1f", card: "#ffffff",
  border: "#e0e0e0", muted: "#f0f0f0", "muted-foreground": "#5c5c5c",
  primary: "#3b74d4", "primary-foreground": "#ffffff",
  success: "#0f6953", warning: "#884d08", destructive: "#a82938",
  "chart-2": "#087c65", "chart-3": "#965205", "chart-4": "#bf3357", "chart-5": "#5b7414",
};
const dark = {
  background: "#141414", foreground: "#f2f2f2", card: "#1e1e1e",
  border: "#3a3a3a", muted: "#2b2b2b", "muted-foreground": "#b8b8b8",
  primary: "#7eabf0", "primary-foreground": "#0c1a30",
  success: "#65dabb", warning: "#ffc46d", destructive: "#ff8594",
  "chart-2": "#5cdec1", "chart-3": "#ffc776", "chart-4": "#ff93af", "chart-5": "#bcd36f",
};

const styles = {
  soft: {radius: 12, light: {}, dark: {}},
  blueprint: {
    radius: 5,
    light: {
      background: "#f0f6ff", foreground: "#142e50", border: "#c8d8ef", muted: "#e7f0fc",
      "muted-foreground": "#435e7e", primary: "#1351c5",
    },
    dark: {
      background: "#0c1729", foreground: "#eff6ff", card: "#122239", border: "#314561",
      muted: "#192d48", "muted-foreground": "#a4bedf", primary: "#80b8ff", "primary-foreground": "#07182b",
    },
  },
  studio: {
    radius: 16,
    light: {
      background: "#f5f4f0", foreground: "#242520", border: "#dfded6", muted: "#eeede8",
      "muted-foreground": "#62625b", primary: "#262824", success: "#0c674a",
    },
    dark: {
      background: "#161714", foreground: "#faf9f5", card: "#20211e", border: "#3a3c35",
      muted: "#292a26", "muted-foreground": "#bebfb6", primary: "#f5f5eb", "primary-foreground": "#20221d",
    },
  },
};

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
export function designTheme(style: DesignStyle = "soft", ...layers: DesignTokens[]): Theme {
  const preset = styles[style];
  const base = {
    ring: "var(--primary)", link: "color-mix(in srgb, var(--primary) 70%, var(--foreground))", progress: "var(--primary)",
    info: "var(--primary)", "brand-text": "var(--primary)",
    accent: "var(--muted)", "accent-foreground": "var(--foreground)",
    secondary: "var(--muted)", "secondary-foreground": "var(--foreground)",
    input: "var(--border)", popover: "var(--card)", "popover-foreground": "var(--foreground)",
    "card-foreground": "var(--foreground)", "chart-1": "var(--primary)",
    "destructive-foreground": "#ffffff", "switch-thumb": "#ffffff", scrim: "#00000080",
  };
  return { cssVars: mergeTokens({
    theme: {
      "font-sans": fonts.sans, "font-mono": fonts.mono, "tracking-body": tracking + "px",
      radius: preset.radius + "px",
    },
    light: { ...base, ...light, ...preset.light },
    dark: { ...base, ...dark, ...preset.dark },
  }, ...layers) };
}
