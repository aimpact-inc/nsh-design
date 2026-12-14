// Adapted for NSH Design from byok-sdk and repo-harness. See NOTICE.
import { cleanup, effect, signal, untracked } from "nsh";
import { OverlayTracker } from "nsh-design/native";

const openOverlays = signal(0);

// Authoritative open-overlay count pushed from Rust's single-owner per-runtime `OverlayCounter`,
// combined with in-flight TSX `trackOverlay` transitions so synchronous TSX readers never observe
// stale values or double-counting while still reflecting live Rust-native overlay openings.
let rustCount = 0;
let tsxOpen = 0;
let canceledAcquires = 0;
const pendingReleases = new Set<number>();
let subscribed = false;

function syncMirror(): void {
  const adjusted = Math.max(0, rustCount - pendingReleases.size - canceledAcquires);
  openOverlays.set(Math.max(tsxOpen, adjusted));
}

function ensureSubscribed(): void {
  if (subscribed) return;
  subscribed = true;
  void OverlayTracker.subscribe((count, releasedToken) => {
    if (releasedToken !== 0) {
      pendingReleases.delete(releasedToken);
    }
    if (count === 0) {
      pendingReleases.clear();
    }
    rustCount = count;
    syncMirror();
  }).catch(() => {
    subscribed = false;
  });
}

ensureSubscribed();

/**
 * True while any kit overlay (`Dialog`, `AlertDialog`, `Sheet`, `DropdownMenu`, `ContextMenu`, `Popover`, a `Select`’s popup) is open. Escape closes the
 * topmost overlay first, so an app action bound to Escape stays disabled meanwhile.
 */
export const overlayOpen = () => openOverlays() > 0;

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
            canceledAcquires = Math.max(0, canceledAcquires - 1);
            if (tok !== 0) {
              pendingReleases.add(tok);
              OverlayTracker.release(tok);
            }
          } else if (tok !== 0) {
            token = tok;
          }
          syncMirror();
        },
        () => {
          if (!held || gen !== generation) {
            canceledAcquires = Math.max(0, canceledAcquires - 1);
          }
          syncMirror();
        },
      );
    } else {
      tsxOpen = Math.max(0, tsxOpen - 1);
      if (token !== null) {
        const toRelease = token;
        token = null;
        pendingReleases.add(toRelease);
        OverlayTracker.release(toRelease);
      } else {
        canceledAcquires += 1;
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
