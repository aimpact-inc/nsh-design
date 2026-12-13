import { mount, setTheme, signal, Text, View } from "nsh";
import { Button, Icon } from "nsh-design";
import { canRefract, liquidGlassTokens } from "nsh-design/liquid";
import { designTheme, type DesignTokens } from "nsh-design/themes";

const brand = { theme: { "glass-foreground": "#082c35", "glass-tint": "#bceeebb0" } };
function apply(overrides: DesignTokens = {}) {
  setTheme(designTheme("soft", liquidGlassTokens, brand, overrides));
}

apply();
mount(() => {
  const active = signal(false);
  const selected = signal(false);
  const calls = signal(0);
  return (
    <View class="flex-1 items-center gap-3 bg-background p-4">
      <Text>{active() ? "Refracting" : canRefract() ? "Inactive" : "Unavailable"}</Text>
      <Text>{"Presses " + calls()}</Text>
      <Button testID="action" variant="floating" selected={selected()}
        onRefractionChange={active.set} onPress={() => calls.update(n => n + 1)}>
        <Icon name="plus" />Add
      </Button>
      <Button testID="select" onPress={() => selected.update(value => !value)}>Toggle selection</Button>
      <Button testID="flat" onPress={() => apply({ theme: { "glass-depth": 0 } })}>Use platform</Button>
      <Button testID="solid" onPress={() => apply({ theme: { "glass-blur": 0 } })}>Reduce transparency</Button>
      <Button testID="missing" onPress={() => setTheme(designTheme("soft", { theme: { "glass-depth": "7px" } }))}>
        Omit blur
      </Button>
      <Button testID="reset" onPress={() => apply()}>Restore</Button>
    </View>
  );
});
