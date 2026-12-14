import { signal } from "nsh";
import { DesignRuntime } from "nsh-design/native";
import { STATUS_TEXT_CLASSES } from "./generated/controls.ts";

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

/** Replaces the defaults in this runtime and syncs them into native Rust controls. Never installs a theme or registers fonts. */
export function setControlDefaults(value: ControlDefaults): void {
  const next = { ...value };
  defaults.set(next);
  DesignRuntime.setControlDefaults({
    titleFont: next.titleFont,
    fieldFont: next.fieldFont,
    fontStacks: next.fontStacks
      ? { sans: next.fontStacks.sans, mono: next.fontStacks.mono }
      : undefined,
    cardRadius: next.cardRadius,
    radioIndicator: next.radioIndicator,
    statusColors: next.statusColors,
    progressColor: next.progressColor,
    darkSelection: next.darkSelection,
  });
}

export function controlDefaults(): ControlDefaults {
  return defaults();
}

const shared = STATUS_TEXT_CLASSES.shared;
const separate = STATUS_TEXT_CLASSES.separateText;

/** Read inside reactive expressions so mounted controls follow the host's text palette. */
export function statusText() {
  return defaults().statusColors === "separate-text" ? separate : shared;
}
