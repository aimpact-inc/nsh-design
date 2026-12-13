import { platform } from "nsh";

/** The smallest press target of the platform: 44 pt on iOS, 48 on Android. A pointer needs none, so desktops have 0. */
const target = platform.desktop ? 0 : platform.os === "android" ? 48 : 44;

/** The least height of a row a finger presses (a choice, a menu's item). Empty on desktops, which keep compact rows. */
export const touchRow = { 0: "", 44: "min-h-11", 48: "min-h-12" }[target];

/** The hit slop that brings a control drawn `size` points wide up to the platform's target, for one that stands alone. */
export function touchSlop(size: number): number | undefined {
  return target > size ? (target - size) / 2 : undefined;
}

/** The hit slop of any button: no more than the smallest gap between two (`gap-1`), so it never covers part of a neighbor. */
export const buttonSlop = platform.desktop ? undefined : 4;
