import { mount, setTheme, signal, token, View } from "nsh";
import { Button, Card, setControlDefaults } from "nsh-design";
import { Input, Text } from "nsh-design/typography";
import { colorToken, designTheme, type DesignStyle, type DesignTokens } from "nsh-design/themes";
import fixture from "../../fixtures/d0-theme-fixtures.json";

const resetCase = fixture.runtimeResetCase;
const overrideStyle = resetCase.overrideStyle as DesignStyle;
const overrideLayer = resetCase.overrideLayer as DesignTokens;

mount(() => {
  const draft = signal("");
  const fontIndex = signal(-1);

  function nextFontCase() {
    const next = fontIndex() + 1;
    const item = fixture.fontFallbackCases[next];
    if (!item) return;
    setControlDefaults(item.hostStacks ? { fontStacks: item.hostStacks } : {});
    const tokenKey = item.kind === "sans" ? "font-sans" : "font-mono";
    setTheme({
      cssVars: item.activeToken === null
        ? { theme: {} }
        : { theme: { [tokenKey]: item.activeToken } },
    });
    fontIndex.set(next);
  }

  return (
    <View class="flex-1 gap-4 bg-background p-4">
      <Card testID="card">
        <Text>Body sample</Text>
        <Text class="font-mono">Code sample</Text>
        <Text>{"Curve " + token("radius")}</Text>
        <Text>{"Focus " + colorToken("host-emphasis", "automatic")}</Text>
        <Text>{"Success " + colorToken("success", "missing")}</Text>
        <Text>{"SuccessText " + colorToken("success-text", "missing")}</Text>
        <Text>{"FontCase " + (fontIndex() < 0 ? "none" : fixture.fontFallbackCases[fontIndex()]!.name)}</Text>
        <Input
          testID="field"
          accessibilityLabel="Draft note"
          value={draft()}
          onChange={e => draft.set(e.value)}
        />
        <Text>{"Draft " + draft()}</Text>
      </Card>
      <Button
        testID="apply"
        onPress={() => {
          setControlDefaults({ fontStacks: resetCase.hostFontStacks });
          setTheme(designTheme(overrideStyle, overrideLayer));
        }}
      >
        Apply host override
      </Button>
      <Button
        testID="preset"
        onPress={() => setTheme(designTheme("soft"))}
      >
        Soft preset
      </Button>
      <Button
        testID="restore"
        onPress={() => {
          setTheme(null);
          setControlDefaults({});
        }}
      >
        Restore host theme
      </Button>
      <Button testID="font-next" onPress={nextFontCase}>
        Next font case
      </Button>
    </View>
  );
});
