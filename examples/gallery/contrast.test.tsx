import { expect, open, test } from "nsh/test";
import { themes } from "./brands";

// NSH returns resolved sRGB colors in #rrggbbaa. Composite each translucent
// control on its actual surface before calculating WCAG relative luminance.
function luminance(color: string, surface = "#ffffffff") {
  if (!/^#[\da-f]{8}$/i.test(color) || !/^#[\da-f]{6}ff$/i.test(surface)) {
    throw new Error("Expected resolved colors, received " + color + " over " + surface);
  }
  const byte = (hex: string, i: number) => parseInt(hex.slice(i, i + 2), 16) / 255;
  const alpha = byte(color, 7);
  const linear = (i: number) => {
    const channel = byte(color, i) * alpha + byte(surface, i) * (1 - alpha);
    return channel <= 0.04045 ? channel / 12.92 : ((channel + 0.055) / 1.055) ** 2.4;
  };
  return 0.2126 * linear(1) + 0.7152 * linear(3) + 0.0722 * linear(5);
}

// The largest change of one RGBA channel, 0 to 255.
function channelStep(from: string, to: string) {
  const bytes = (color: string) => [1, 3, 5, 7].map((i) => parseInt(color.slice(i, i + 2), 16));
  const target = bytes(to);
  return Math.max(...bytes(from).map((value, i) => Math.abs(value - target[i])));
}

for (const scheme of ["light", "dark"] as const) {
  test("preset status and action text reaches 4.5 to 1 in " + scheme + " mode", async () => {
    const app = await open("./contrast.fixture.tsx", {
      platform: "macos", width: 760, height: 640, colorScheme: scheme,
    });
    const background = (id: string) => app.viewStyle("id:" + id)?.backgroundColor ?? "";
    const failures: string[] = [];
    for (const { value: style } of themes) {
      await app.hover("id:" + style);
      await app.press("id:" + style);
      await app.wait(180);
      const check = (label: string, id?: string, state = "rest") => {
        const ink = luminance(app.spanStyle("text:" + label).color);
        for (const surface of ["page", "card", "muted"]) {
          const base = background(surface);
          const fill = luminance(id ? background(id) : base, base);
          const ratio = (Math.max(ink, fill) + 0.05) / (Math.min(ink, fill) + 0.05);
          if (ratio < 4.5) failures.push([style, label, state, surface, ratio.toFixed(2)].join(" "));
        }
      };
      check("Secondary text");
      // For the blur renderer, even a completely black or white backdrop should
      // leave enough contrast. Native Apple glass chooses its own material.
      const tint = background("float");
      if (tint) {
        const ink = luminance(app.spanStyle("text:Floating action").color);
        for (const surface of ["#000000ff", "#ffffffff"]) {
          const fill = luminance(tint, surface);
          const ratio = (Math.max(ink, fill) + 0.05) / (Math.min(ink, fill) + 0.05);
          if (ratio < 4.5) failures.push([style, "Floating action", surface, ratio.toFixed(2)].join(" "));
        }
      }
      for (const variant of ["success", "warning", "danger", "info", "destructive"]) {
        check("Badge " + variant, "badge-" + variant);
      }
      for (const [label, id] of [["Continue", "primary"], ["Discard", "destructive"]] as const) {
        check(label, id);
        const rest = background(id);
        await app.hover("id:" + id);
        await app.wait(160);
        check(label, id, "hover");
        // A near-black or near-white fill must still change when the pointer is over it.
        const step = channelStep(rest, background(id));
        if (step < 8) failures.push([style, label, "hover step", step].join(" "));
      }
    }
    expect(failures).toEqual([]);
  });
}
