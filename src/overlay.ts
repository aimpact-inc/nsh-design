// Adapted for NSH Design from byok-sdk and repo-harness. See NOTICE.
import { cleanup, effect, signal, type Signal, untracked } from "nsh";
import { OverlayTracker } from "nsh-design/native";

let openOverlays: Signal<number> | null = null;

// Rust-owned overlay count pushed from Rust's single-owner per-runtime `OverlayCounter`,
// summed with the synchronous count of currently open TSX `trackOverlay` owners so rapid
// TSX open/close cancellations can never undercount concurrent Rust-native overlays and
// importing `"nsh-design"` executes zero eager top-level side effects.
let rustOnlyCount = 0;
let tsxOpen = 0;
let subscribed = false;

function counter(): Signal<number> {
  return (openOverlays ??= signal(0));
}

function syncMirror(): void {
  counter().set(rustOnlyCount + tsxOpen);
}

function ensureSubscribed(): void {
  if (subscribed) return;
  subscribed = true;
  void OverlayTracker.subscribe((_totalCount, rustCount) => {
    rustOnlyCount = rustCount;
    syncMirror();
  }).catch(() => {
    subscribed = false;
  });
}

/**
 * True while any kit overlay (`Dialog`, `AlertDialog`, `Sheet`, `DropdownMenu`, `ContextMenu`, `Popover`, a `Select`’s popup) is open. Escape closes the
 * topmost overlay first, so an app action bound to Escape stays disabled meanwhile.
 */
export const overlayOpen = (): boolean => {
  ensureSubscribed();
  return counter()() > 0;
};

/** Counts the caller's overlay as open while `open()` is true, until its owner goes. */
export function trackOverlay(open: () => boolean): void {
  ensureSubscribed();
  let held = false;
  let generation = 0;
  let token: number | null = null;

  const count = (next: boolean) => {
    if (next === held) return;
    held = next;
    const gen = ++generation;
    if (next) {
      tsxOpen += 1;
      syncMirror();
      void OverlayTracker.acquire().then(
        (tok) => {
          if (!held || gen !== generation) {
            if (tok !== 0) {
              OverlayTracker.release(tok);
            }
          } else if (tok !== 0) {
            token = tok;
          }
        },
        () => {},
      );
    } else {
      tsxOpen = Math.max(0, tsxOpen - 1);
      if (token !== null) {
        const toRelease = token;
        token = null;
        OverlayTracker.release(toRelease);
      }
      syncMirror();
    }
  };

  effect(() => {
    const next = open();
    untracked(() => count(next));
  });
  cleanup(() => count(false));
}
