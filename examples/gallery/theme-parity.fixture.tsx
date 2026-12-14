import { mount, setTheme, signal, token, View } from "nsh";
import { Button, setControlDefaults } from "nsh-design";
import { Input, Text, fonts } from "nsh-design/typography";
import { designTheme, glassTokens, mergeTokens, type DesignStyle, type DesignTokens } from "nsh-design/themes";
import { liquidGlassTokens } from "nsh-design/liquid";
import parity from "../../fixtures/theme-parity.json";

const readToken = token as (name: string) => string | number | undefined;

type FixtureCase = (typeof parity.cases)[number];

function layersFor(entry: FixtureCase): DesignTokens[] {
  const layers: DesignTokens[] = [];
  if ("includeGlass" in entry && entry.includeGlass) layers.push(glassTokens);
  if ("includeLiquidGlass" in entry && entry.includeLiquidGlass) layers.push(liquidGlassTokens);
  for (const layer of entry.layers) {
    layers.push(layer as DesignTokens);
  }
  return layers;
}

function applyCase(entry: FixtureCase) {
  setControlDefaults(
    "fontStacks" in entry && entry.fontStacks
      ? { fontStacks: entry.fontStacks }
      : {},
  );
  const layers = layersFor(entry);
  if (entry.style === null) {
    setTheme({ cssVars: mergeTokens(...layers) });
  } else {
    setTheme(designTheme(entry.style as DesignStyle, ...layers));
  }
}

function readKeys(keys: readonly string[]) {
  const out: Record<string, string | number | null> = {};
  for (const key of keys) {
    const value = readToken(key);
    out[key] = value === undefined ? null : value;
  }
  return out;
}

const ALL_KEYS = Array.from(
  new Set([
    ...parity.cases.flatMap((c) => Object.keys(c.expected.light)),
    ...Object.keys(parity.manifestResetExpected.light),
  ]),
).sort();

mount(() => {
  const active = signal("initial");
  const draft = signal("");
  const snapshot = () => JSON.stringify({
    active: active(),
    tokens: readKeys(ALL_KEYS),
    resolvedFonts: { sans: fonts.sans, mono: fonts.mono },
  });

  return (
    <View class="flex-1 gap-1 bg-background p-2">
      <Input testID="draft" accessibilityLabel="Draft" value={draft()} onChange={(e) => draft.set(e.value)} />
      <Text testID="draft-echo">{"DRAFT:" + draft()}</Text>
      <Text testID="snapshot">{"SNAPSHOT:" + snapshot()}</Text>
      <View class="flex-row flex-wrap gap-1">
        {parity.cases.map((entry) => (
          <Button
            testID={"case-" + entry.id}
            size="xs"
            onPress={() => {
              applyCase(entry);
              active.set(entry.id);
            }}
          >
            {entry.id}
          </Button>
        ))}
        <Button
          testID="reset"
          size="xs"
          onPress={() => {
            setControlDefaults({});
            setTheme(null);
            active.set("manifest-reset");
          }}
        >
          Reset
        </Button>
        <Button
          testID="enable-cjk-stacks"
          size="xs"
          onPress={() => {
            setControlDefaults({ fontStacks: parity.fontStackSequence.fontStacks });
            active.set("stacks-enabled");
          }}
        >
          CJK stacks
        </Button>
        {parity.fontStackSequence.steps.map((step, index) => (
          <Button
            testID={"font-step-" + index}
            size="xs"
            onPress={() => {
              if (step.caseId === null) {
                setTheme(null);
                active.set("font-step-" + index);
              } else {
                const found = parity.cases.find((c) => c.id === step.caseId)!;
                const layers = layersFor(found);
                if (found.style === null) {
                  setTheme({ cssVars: mergeTokens(...layers) });
                } else {
                  setTheme(designTheme(found.style as DesignStyle, ...layers));
                }
                active.set("font-step-" + index);
              }
            }}
          >
            {"step-" + index}
          </Button>
        ))}
      </View>
    </View>
  );
});
