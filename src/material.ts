import { platform, type PlatformInfo, type Theme } from "nsh";
import { Recipes, type GlassMaterial } from "nsh-design/native";
import { glassTokensData } from "./generated/design.ts";
import { colorClass, readToken } from "./tokens.ts";

/** Opt-in surface for floating actions. A host can override any part or turn it off with zero blur. */
export const glassTokens = glassTokensData satisfies Theme["cssVars"];

export type Target = Pick<PlatformInfo, "name" | "version" | "idiom">;

export function positive(value: unknown): value is number {
  return typeof value === "number" && Number.isFinite(value) && value > 0;
}

/** Native material, also used while a requested lens is loading or unavailable. */
export function glassMaterial(target: Target = platform, blur = readToken("glass-blur")): GlassMaterial {
  return Recipes.glassMaterial(
    target.name,
    target.version,
    target.idiom === "terminal",
    positive(blur) ? blur : undefined,
  );
}

export function floatingSurface(): string {
  const blur = readToken("glass-blur");
  const material = glassMaterial(platform, blur);
  const edge = colorClass("border", "glass-edge", "border-border");
  const fill = colorClass("bg", "glass-tint", "bg-card/80");
  return Recipes.floatingSurface(material, positive(blur) ? blur : null, edge, fill);
}
