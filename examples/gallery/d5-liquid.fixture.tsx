import { mount, setTheme, signal, Text, View } from "nsh";
import { Button } from "nsh-design";
import { canRefract, liquidGlassTokens } from "nsh-design/liquid";
import { designTheme, mergeTokens } from "nsh-design/themes";

function Fixture() {
  const blurOff = signal(false);
  const lensActive = signal(false);

  const applyLiquid = (disableBlur: boolean) => {
    blurOff.set(disableBlur);
    setTheme({
      cssVars: mergeTokens(
        designTheme("soft").cssVars,
        liquidGlassTokens,
        disableBlur ? { theme: { "glass-blur": "0px" } } : {},
      ),
    });
  };
  applyLiquid(false);

  return (
    <View testID="d5-liquid-root" class="flex-1 gap-3 bg-background p-6">
      <Button
        testID="liquid-floating-btn"
        variant="floating"
        onRefractionChange={(active) => lensActive.set(active)}
      >
        Liquid action
      </Button>
      <Button testID="liquid-disable-blur" variant="outline" size="sm" onPress={() => applyLiquid(true)}>
        Disable blur
      </Button>
      <Text testID="liquid-status">
        {`Liquid:can=${canRefract()}|active=${lensActive()}|blurOff=${blurOff()}|hasDepth=${"glass-depth" in liquidGlassTokens.theme}`}
      </Text>
    </View>
  );
}

mount(Fixture);
