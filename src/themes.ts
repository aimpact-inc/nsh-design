// Adapted for NSH Design from nsh-dev-ui. See NOTICE.
import type { Theme } from "nsh";
import { fonts } from "./families.ts";

export type DesignStyle = "soft" | "blueprint" | "studio";

const light = {
  background: "#f5f6fa", foreground: "#1b2031", card: "#ffffff",
  border: "#dfe2ec", muted: "#f0f2f7", "muted-foreground": "#596176",
  primary: "#5642cc", "primary-foreground": "#ffffff",
  success: "#0f6953", warning: "#884d08", destructive: "#a82938",
};
const dark = {
  background: "#101117", foreground: "#f0f1fa", card: "#191b24",
  border: "#333643", muted: "#242733", "muted-foreground": "#b0b6cb",
  primary: "#ac9aff", "primary-foreground": "#15102f",
  success: "#65dabb", warning: "#ffc46d", destructive: "#ff8594",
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

/** Pass this to NSH setTheme in the host. Importing nsh-design never sets a global theme. */
export function designTheme(style: DesignStyle): Theme {
  const preset = styles[style];
  const base = {
    ring: "var(--primary)", link: "var(--primary)", progress: "var(--primary)",
    info: "var(--primary)", "brand-text": "var(--primary)",
    accent: "var(--muted)", "accent-foreground": "var(--foreground)",
    secondary: "var(--muted)", "secondary-foreground": "var(--foreground)",
    input: "var(--border)", popover: "var(--card)", "popover-foreground": "var(--foreground)",
    "card-foreground": "var(--foreground)", "chart-1": "var(--primary)",
  };
  return {cssVars: {
    theme: {"font-sans": fonts.sans, "font-mono": fonts.mono, radius: preset.radius + "px"},
    light: {...base, ...light, ...preset.light},
    dark: {...base, ...dark, ...preset.dark},
  }};
}
