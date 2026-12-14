import { expect, open, test } from "nsh/test";
import parity from "../../fixtures/theme-parity.json";

interface Snapshot {
  active: string;
  tokens: Record<string, string | number | null>;
  resolvedFonts: { sans: string; mono: string };
}

function readSnapshot(texts: string[]): Snapshot {
  const line = texts.find((t) => t.startsWith("SNAPSHOT:"));
  if (!line) throw new Error("Missing SNAPSHOT text in fixture output");
  return JSON.parse(line.slice("SNAPSHOT:".length)) as Snapshot;
}

function expectSubset(
  actual: Record<string, string | number | null>,
  expected: Record<string, string | number | null | undefined>,
) {
  for (const [key, want] of Object.entries(expected)) {
    if (want === undefined) continue;
    const got = actual[key];
    if (typeof want === "number" && typeof got === "number") {
      expect(Math.abs(got - want) < 1e-4).toBe(true);
    } else {
      expect(got).toBe(want);
    }
  }
}

for (const scheme of ["light", "dark"] as const) {
  test("shared theme parity fixtures resolve identically in TSX (" + scheme + ") and restore manifest without losing input", async () => {
    const app = await open("./theme-parity.fixture.tsx", {
      colorScheme: scheme,
      width: 900,
      height: 900,
    });
    await app.type("id:draft", "Keep me");

    for (const entry of parity.cases) {
      await app.press("id:case-" + entry.id);
      const snap = readSnapshot(app.texts());
      expect(snap.active).toBe(entry.id);
      expectSubset(snap.tokens, entry.expected[scheme]);
      expect(snap.resolvedFonts).toEqual(entry.expected.resolvedFonts);
    }

    await app.press("id:reset");
    const restored = readSnapshot(app.texts());
    expect(restored.active).toBe("manifest-reset");
    expectSubset(restored.tokens, parity.manifestResetExpected[scheme]);
    expect(restored.resolvedFonts).toEqual(parity.manifestResetExpected.resolvedFonts);
    expect(app.shows("text:DRAFT:Keep me")).toBe(true);
  });
}

test("shared CJK fontStacks transition sequence matches expected stacks across brand switches and reset", async () => {
  const app = await open("./theme-parity.fixture.tsx", {
    colorScheme: "light",
    width: 900,
    height: 900,
  });
  await app.press("id:enable-cjk-stacks");
  for (let i = 0; i < parity.fontStackSequence.steps.length; i++) {
    const step = parity.fontStackSequence.steps[i]!;
    await app.press("id:font-step-" + i);
    const snap = readSnapshot(app.texts());
    expect(snap.resolvedFonts.sans).toBe(step.expectedSans);
    expect(snap.resolvedFonts.mono).toBe(step.expectedMono);
  }
});
