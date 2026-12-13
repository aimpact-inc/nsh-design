import { mount, setTheme, signal, token, View } from "nsh";
import { Button, Card, setControlDefaults } from "nsh-design";
import { Input, Text } from "nsh-design/typography";
import { colorToken, designTheme, glassMaterial, glassTokens, mergeTokens, type DesignTokens } from "nsh-design/themes";
import { grove } from "./brands.ts";

// A host may also supply its entire NSH theme, independent of the presets.
const own: DesignTokens = {
  theme: { "font-sans": "Georgia", "font-mono": "monospace", radius: "6px", "tracking-body": "0.4px" },
  light: { primary: "#86401d", "primary-foreground": "#ffffff" },
  dark: { primary: "#fbc596", "primary-foreground": "#311609" },
};
const capability = { theme: { "review-focus": "var(--primary)", "destructive-foreground": "#25101e" } };

mount(() => {
  const title = signal("");
  return (
    <View class="flex-1 gap-4 bg-background p-4">
      <Card testID="surface">
        <Text>Body sample</Text>
        <Text class="font-mono">Code sample</Text>
        <Text style={{ fontFamily: "Fixed face" }}>Local style</Text>
        <Text>{"Curve " + token("radius")}</Text>
        <Text>{"Focus " + colorToken("review-focus", "automatic")}</Text>
        <Input testID="field" accessibilityLabel="Title" value={title()} onChange={e => title.set(e.value)} />
        <Text>{"Title " + title()}</Text>
      </Card>
      <Button testID="official" onPress={() => setTheme(designTheme())}>Official</Button>
      <Button testID="custom" onPress={() => setTheme(designTheme("soft", grove))}>Custom</Button>
      <Button testID="own" onPress={() => setTheme({ cssVars: mergeTokens(capability, own) })}>Host only</Button>
      <Button variant="destructive">Remove</Button>
      <Button testID="restore" onPress={() => setTheme(null)}>Manifest</Button>
      <Button testID="stacks" onPress={() => setControlDefaults({
        fontStacks: { sans: '"Georgia", "PingFang SC", serif', mono: "'Example Mono', monospace" },
      })}>Host font stacks</Button>
      <Button testID="float" variant="floating">{glassMaterial()}</Button>
      <View class="flex-row gap-2">
        <Button testID="tinted" onPress={() => setTheme(designTheme("soft", glassTokens, {
          theme: { "glass-tint": "#bceeebb0", "glass-foreground": "#082c35", "glass-blur": "8px" },
        }))}>Host tint</Button>
        <Button testID="opaque" onPress={() => setTheme(designTheme("soft", glassTokens, {
          theme: { "glass-blur": 0 },
        }))}>Reduce transparency</Button>
      </View>
    </View>
  );
});
