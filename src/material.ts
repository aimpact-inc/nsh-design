import { platform, shadersAvailable, type PlatformInfo, type Theme } from "nsh";
import { colorClass, readToken } from "./tokens.ts";

/** Opt-in surface for floating actions. A host can override any part or turn it off with zero blur. */
export const glassTokens = {
  theme: {
    "glass-blur": "12px",
    "glass-tint": "color-mix(in srgb, var(--card) 62%, transparent)",
    "glass-edge": "color-mix(in srgb, #ffffff 60%, transparent)",
    "glass-foreground": "var(--card-foreground)",
  },
  dark: {
    "glass-tint": "color-mix(in srgb, var(--card) 70%, transparent)",
    "glass-edge": "color-mix(in srgb, #ffffff 32%, transparent)",
  },
} satisfies Theme["cssVars"];

/** Same fallback as glassTokens, with an opt-in lens on capable renderers. */
export const liquidGlassTokens = {
  ...glassTokens,
  theme: {
    ...glassTokens.theme,
    "glass-depth": "13px",
    "glass-index": 1.48,
    "glass-rim": "1.35px",
    "glass-sheen": 0.88,
  },
} satisfies Theme["cssVars"];

type Target = Pick<PlatformInfo, "name" | "version" | "idiom">;

function positive(value: unknown): value is number {
  return typeof value === "number" && Number.isFinite(value) && value > 0;
}

/** Native material, also used while a requested lens is loading or unavailable. */
export function glassMaterial(target: Target = platform, blur = readToken("glass-blur")) {
  if (!positive(blur) || target.idiom === "terminal") return "solid";
  const version = Number.parseInt(target.version, 10);
  switch (target.name) {
    case "ios":
    case "macos":
      return version >= 26 ? "native" : "blur";
    case "android":
      return version >= 31 ? "blur" : "solid";
    case "web":
    case "windows":
      return "blur";
    default:
      return "solid";
  }
}

/** Whether to offer a custom lens. Apple platforms keep their system materials. */
export function canRefract(target: Target = platform, shaders = shadersAvailable()): boolean {
  if (!shaders || target.idiom === "terminal") return false;
  switch (target.name) {
    // NSH's Android backdrop reader requires HardwareRenderer and ImageReader.
    case "android": return Number.parseInt(target.version, 10) >= 29;
    case "linux":
    case "web":
    case "windows": return true;
    // NSH 0.9 on iOS captures the whole window except the shader itself,
    // which could include a second copy of the button's label.
    default: return false;
  }
}

export function wantsRefraction() {
  return positive(readToken("glass-depth")) && positive(readToken("glass-blur")) && canRefract();
}

export function floatingSurface() {
  const blur = readToken("glass-blur");
  const material = glassMaterial(platform, blur);
  if (material === "solid") return "border-border bg-card shadow-sm";
  // Keep the label sharp. NSH paints the material behind the original control.
  if (material === "native") return "glass";
  const edge = colorClass("border", "glass-edge", "border-border");
  const fill = colorClass("bg", "glass-tint", "bg-card/80");
  return `backdrop-blur-[${blur}px] ${edge} ${fill} shadow-sm`;
}
