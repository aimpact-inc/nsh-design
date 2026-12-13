// Adapted for NSH Design from byok-sdk and repo-harness. See NOTICE.
import { reduceMotion } from "nsh";

/** Motion shared by the kit: color washes, press, popups coming in from their trigger (all off under reduced motion). */
export const motion = {
  color: "transition-colors duration-100 ease-out motion-reduce:transition-none",
  press: "transition-all duration-150 ease-out active:scale-[0.98] motion-reduce:transition-none motion-reduce:active:scale-100",
  thumb: "transition-transform duration-200 ease-in-out motion-reduce:transition-none",
  popup: "transition-all duration-150 ease-out motion-reduce:transition-none",
  popupHidden: "opacity-0 scale-95",
} as const;

/** How a `Dialog` or a `Sheet` comes in: its layer (backdrop and panel) fades, none under reduced motion. */
export function dialogAnimation(): "fade" | "none" {
  return reduceMotion() ? "none" : "fade";
}
