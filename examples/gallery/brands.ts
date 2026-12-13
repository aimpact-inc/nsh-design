import { designTheme, type DesignTokens } from "nsh-design/themes";

// Owned by the example app. A downstream team can replace just this map.
export const grove = {
  theme: { "font-sans": "system-ui", "font-mono": "monospace", radius: "8px", "tracking-body": "0px" },
  light: {
    background: "#f4f7f4", foreground: "#152e25", border: "#d6e3dc", muted: "#e9f1eb",
    "muted-foreground": "#465f53", primary: "#12614a", "primary-foreground": "#ffffff",
    "chart-2": "#91542a", "chart-3": "#5a4cac",
  },
  dark: {
    background: "#0c1815", foreground: "#e2f1ea", card: "#12251f", border: "#314c42",
    muted: "#192f27", "muted-foreground": "#b5ccbf", primary: "#71dcad", "primary-foreground": "#071e18",
    "chart-2": "#fbb579", "chart-3": "#aca1ff",
  },
} satisfies DesignTokens;

export const themes = [
  { value: "soft", title: "Soft", theme: designTheme() },
  { value: "blueprint", title: "Blueprint", theme: designTheme("blueprint") },
  { value: "studio", title: "Studio", theme: designTheme("studio") },
  { value: "lime", title: "Lime", theme: designTheme("lime") },
  { value: "grove", title: "Grove", theme: designTheme("soft", grove) },
];
