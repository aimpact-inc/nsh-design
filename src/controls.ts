import { signal } from "nsh";
import { defaultControlSettings, statusTextClasses } from "./generated/design.ts";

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
const shared = statusTextClasses.shared;
const separate: typeof shared = statusTextClasses.separateText;

/** Read inside reactive expressions so mounted controls follow the host's text palette. */
export function statusText() {
  return (defaults().statusColors ?? defaultControlSettings.statusColors) === "separate-text" ? separate : shared;
}
