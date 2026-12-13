import { signal } from "nsh";

/** Set in the app's UI entry. Color and spacing values still belong in the app theme. */
export interface ControlDefaults {
  /** Optional title class for dialogs and sheets, e.g. the host's registered serif. */
  readonly titleFont?: string;
  /** Class for editable text when it needs a different family from the window. */
  readonly fieldFont?: string;
  /** Full host design tokens. NSH 0.9 exposes only their first family through token(). */
  readonly fontStacks?: { readonly sans?: string; readonly mono?: string };
  readonly cardRadius?: "lg" | "xl";
  readonly radioIndicator?: "solid" | "ring";
  readonly statusColors?: "shared" | "separate-text";
  readonly progressColor?: "primary" | "progress";
  /** Use the input fill in dark mode when the accent blends into surrounding surfaces. */
  readonly darkSelection?: "accent" | "input";
}

const defaults = signal<ControlDefaults>({});

/** Replaces the defaults in this JS runtime. It never installs a theme or registers fonts. */
export function setControlDefaults(value: ControlDefaults): void {
  defaults.set({ ...value });
}

export function controlDefaults(): ControlDefaults {
  return defaults();
}

// Small text on a tint needs more contrast than the fill of the same color.
const accentText = "text-[color-mix(in_srgb,var(--primary)_70%,var(--foreground))]";
const infoText = "text-[color-mix(in_srgb,var(--info)_70%,var(--foreground))]";
const shared = {
  success: "text-success",
  warning: "text-warning",
  danger: "text-destructive",
  dangerMuted: "text-destructive/90",
  info: infoText,
  accent: accentText,
};

const separate: typeof shared = {
  success: "text-success-text",
  warning: "text-warning-text",
  danger: "text-danger-text",
  dangerMuted: "text-danger-text/90",
  info: "text-info-text",
  accent: "text-brand-text",
};

/** Read inside reactive expressions so mounted controls follow the host's text palette. */
export function statusText() {
  return defaults().statusColors === "separate-text" ? separate : shared;
}
