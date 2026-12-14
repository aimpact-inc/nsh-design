import { expect, open, test } from "nsh/test";
import { buttonVariants, cardVariants, setControlDefaults, type ControlDefaults } from "nsh-design";
import { iconNames } from "nsh-design/icons";
import { designTheme, glassTokens, mergeTokens, type DesignStyle, type DesignTokens } from "nsh-design/themes";
import rawFixture from "../../fixtures/d0-theme-fixtures.json";

type TokenMap = Record<string, string | number>;

interface ThemeCase {
  name: string;
  style: DesignStyle | null;
  includeGlassTokens: boolean;
  layers: DesignTokens[];
  expectedResolved: Record<"light" | "dark", TokenMap>;
  expectedAbsentFromBuckets: Partial<Record<"light" | "dark", string[]>>;
  expectedColorTokens?: Partial<Record<"light" | "dark", Record<string, string>>>;
}

interface FontFallbackCase {
  name: string;
  kind: "sans" | "mono";
  activeToken: string | null;
  hostStacks: { sans?: string; mono?: string } | null;
  expected: string;
}

interface ControlDefaultCase {
  name: string;
  input: ControlDefaults;
  expected: {
    cardRadius: "lg" | "xl";
    radioIndicator: "solid" | "ring";
    statusColors: "shared" | "separate-text";
    progressColor: "primary" | "progress";
    darkSelection: "accent" | "input";
    statusText: Record<"success" | "warning" | "danger" | "dangerMuted" | "info" | "accent", string>;
  };
}

interface FixtureData {
  themeCases: ThemeCase[];
  fontFallbackCases: FontFallbackCase[];
  controlDefaultCases: ControlDefaultCase[];
  runtimeResetCase: {
    overrideStyle: DesignStyle;
    overrideLayer: DesignTokens;
    hostFontStacks: { sans?: string; mono?: string };
    typedInput: string;
    expectedAfterApply: Record<"light" | "dark", {
      radius: string;
      primary: string;
      hostEmphasisColor: string;
      fontSans: string;
      fontMono: string;
    }>;
    expectedAfterReset: Record<"light" | "dark", {
      radius: string;
      hostEmphasisFallback: string;
      success: string;
      successText: string;
    }>;
  };
  assetContract: {
    lucide: { package: string; version: string; count: number; sampleIcons: string[] };
    fonts: { id: string; family: string; package: string; version: string }[];
  };
}

const fixture = rawFixture as unknown as FixtureData;

function resolveScheme(cssVars: DesignTokens, scheme: "light" | "dark"): TokenMap {
  const merged: TokenMap = { ...(cssVars.theme ?? {}), ...(cssVars[scheme] ?? {}) };
  return Object.fromEntries(Object.keys(merged).sort().map(key => [key, merged[key]!]));
}

function resolveColorToken(tokens: TokenMap, name: string, fallback: string): string {
  let current = name;
  for (let hop = 0; hop < 16; hop++) {
    const value = tokens[current];
    if (typeof value !== "string") return fallback;
    const match = /^var\(\s*--([^\s,)]+)\s*\)$/.exec(value.trim());
    if (!match) return value.startsWith("#") ? value : fallback;
    current = match[1]!;
  }
  return fallback;
}

test("shared D0 fixture resolves identical tokens in TypeScript for every preset and override", () => {
  for (const entry of fixture.themeCases) {
    const layers: DesignTokens[] = [];
    if (entry.includeGlassTokens) layers.push(glassTokens);
    for (const layer of entry.layers) layers.push(layer);

    const cssVars = entry.style === null
      ? mergeTokens(...layers)
      : designTheme(entry.style, ...layers).cssVars;

    for (const scheme of ["light", "dark"] as const) {
      const actual = resolveScheme(cssVars, scheme);
      expect(actual).toEqual(entry.expectedResolved[scheme]);

      const absent = entry.expectedAbsentFromBuckets[scheme] ?? [];
      for (const key of absent) {
        expect(cssVars[scheme]?.[key]).toBe(undefined);
      }

      const expectedColors = entry.expectedColorTokens?.[scheme] ?? {};
      for (const [tokenName, expectedHex] of Object.entries(expectedColors)) {
        expect(resolveColorToken(actual, tokenName, "fallback")).toBe(expectedHex);
      }
    }
  }
});

test("shared D0 fixture control defaults and asset contract match the TSX entries", () => {
  for (const entry of fixture.controlDefaultCases) {
    setControlDefaults(entry.input);
    expect(cardVariants().includes("rounded-xl")).toBe(entry.expected.cardRadius === "xl");
    expect(buttonVariants().includes("dark:selected:bg-input")).toBe(entry.expected.darkSelection === "input");
  }
  setControlDefaults({});

  const icons = iconNames();
  expect(icons.length).toBe(fixture.assetContract.lucide.count);
  for (const sample of fixture.assetContract.lucide.sampleIcons) {
    expect(icons).toContain(sample);
  }

  // Keep the default glass token set free of opt-in liquid/lens parameters.
  expect("glass-depth" in glassTokens.theme).toBe(false);
  expect("glass-index" in glassTokens.theme).toBe(false);
  expect("glass-rim" in glassTokens.theme).toBe(false);
  expect("glass-sheen" in glassTokens.theme).toBe(false);
});

test("shared D0 font fallback fixtures resolve identical CJK stacks in TSX typography", async () => {
  const app = await open("./d0-fixtures.fixture.tsx", {
    colorScheme: "light", width: 640, height: 860,
  });
  for (const entry of fixture.fontFallbackCases) {
    await app.press("id:font-next");
    await app.waitFor("text:FontCase " + entry.name);
    const label = entry.kind === "sans" ? "Body sample" : "Code sample";
    expect(app.spanStyle("text:" + label).fontFamily).toBe(entry.expected);
  }
});

for (const scheme of ["light", "dark"] as const) {
  test("shared D0 runtime reset fixture preserves mounted input, CJK fallback and host extension in " + scheme, async () => {
    const resetCase = fixture.runtimeResetCase;
    const expectedApply = resetCase.expectedAfterApply[scheme];
    const expectedReset = resetCase.expectedAfterReset[scheme];

    const app = await open("./d0-fixtures.fixture.tsx", {
      colorScheme: scheme, width: 640, height: 860,
    });
    const originalPrimary = app.viewStyle("id:apply")?.backgroundColor;

    await app.type("id:field", resetCase.typedInput);
    await app.waitFor("text:Draft " + resetCase.typedInput);

    await app.press("id:apply");
    await app.waitFor("text:Curve 6");
    expect(app.viewStyle("id:apply")?.backgroundColor).toBe(expectedApply.primary + "ff");
    expect(app.shows("text:Focus " + expectedApply.hostEmphasisColor + "ff")).toBe(true);
    expect(app.spanStyle("text:Body sample").fontFamily).toBe(expectedApply.fontSans);
    expect(app.spanStyle("text:Code sample").fontFamily).toBe(expectedApply.fontMono);
    expect(app.shows("text:Draft " + resetCase.typedInput)).toBe(true);

    // Switching to a built-in preset drops the host fallback list and restores bundled CJK fallbacks.
    await app.press("id:preset");
    await app.waitFor("text:Curve 12");
    expect(app.spanStyle("text:Body sample").fontFamily).toBe(fixture.fontFallbackCases[0]!.expected);
    expect(app.spanStyle("text:Code sample").fontFamily).toBe(fixture.fontFallbackCases[1]!.expected);
    expect(app.shows("text:Focus automatic")).toBe(true);
    expect(app.shows("text:Draft " + resetCase.typedInput)).toBe(true);

    // Restoring the host manifest theme preserves the mounted input without losing user edits.
    await app.press("id:restore");
    await app.waitFor("text:Curve 10");
    expect(app.viewStyle("id:apply")?.backgroundColor).toBe(originalPrimary);
    expect(app.shows("text:Focus " + expectedReset.hostEmphasisFallback)).toBe(true);
    expect(app.shows("text:Success " + expectedReset.success + "ff")).toBe(true);
    expect(app.shows("text:SuccessText " + expectedReset.successText + "ff")).toBe(true);
    expect(app.shows("text:Draft " + resetCase.typedInput)).toBe(true);
  });
}

test("the gallery restores the host theme without losing typed input", async () => {
  const app = await open("./App.tsx", { width: 1100, height: 900, colorScheme: "light" });
  const suffix = " v2";
  await app.type("id:name", suffix);
  await app.press("id:theme");
  await app.press("role:option[Grove]");
  await app.waitFor("id:theme >> text:Grove");
  await app.wait(240);
  const grovePrimary = app.viewStyle("id:save")?.backgroundColor;

  await app.press("id:theme");
  await app.press("role:option[Host]");
  await app.waitFor("id:theme >> text:Host");
  await app.wait(240);
  expect(app.viewStyle("id:save")?.backgroundColor).not.toBe(grovePrimary);

  await app.press("id:invite");
  await app.waitFor("id:confirm");
  expect(app.shows("text:Northstar v2 · Editor. This preview sends no invitation.")).toBe(true);
});

