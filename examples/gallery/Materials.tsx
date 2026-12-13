import { Canvas, signal, token, View, windowSize } from "nsh";
import { Button, Card, Icon, Switch } from "nsh-design";
import { glassMaterial } from "nsh-design/themes";
import { Text } from "nsh-design/typography";
import { Snippet } from "./Snippet.tsx";

const finishes = { native: "Liquid Glass", blur: "Backdrop blur", solid: "Solid surface" };

export function Materials(props: { glass: boolean; onChange: (enabled: boolean) => void }) {
  const scene = signal(0);
  const wide = () => windowSize().width >= 820;
  return (
    <View class="gap-5">
      <Text role="header" class="text-3xl font-semibold tracking-tight text-foreground">Glass</Text>
      <View class={wide() ? "flex-row gap-5" : "gap-4"}>
        <View class={wide() ? "min-h-96 flex-1 items-center justify-center rounded-xl overflow-hidden" :
          "h-60 items-center justify-center rounded-xl overflow-hidden"}>
          <Canvas class="absolute inset-0" draw={(cx, { width: w, height: h }) => {
            const ink = [token("primary"), token("chart-2"), token("chart-3"), token("chart-4"), token("chart-5")];
            const color = (i: number) => ink[(i + scene() * 2) % ink.length]!;
            cx.fillStyle = color(0);
            cx.fillRect(0, 0, w, h);
            // Static ribbons make the blur visible without a frame loop.
            for (let i = 0; i < 8; i++) {
              const y = (i / 8 - 0.2) * h;
              const gradient = cx.createLinearGradient(0, y, w, y + h * 0.52);
              gradient.addColorStop(0, color(i));
              gradient.addColorStop(0.48, color(i + 1));
              gradient.addColorStop(1, token("background"));
              cx.fillStyle = gradient;
              cx.beginPath();
              cx.moveTo(0, y + h * 0.6);
              cx.bezierCurveTo(w * 0.45, y + h * 0.6, w * 0.42, y - h * 0.22, w, y);
              cx.lineTo(w, h);
              cx.lineTo(0, h);
              cx.closePath();
              cx.fill();
            }
          }} />
          <Button testID="float" variant="floating" size="lg" class="h-12"
            onPress={() => scene.set((scene() + 1) % 5)}>
            <Icon name="refresh-cw" size={17} />Change scene
          </Button>
        </View>
        <Card class={wide() ? "w-96 gap-5" : "gap-4"}>
          <View class="flex-row items-center gap-3">
            <Text role="header" class="flex-1 text-lg font-semibold text-card-foreground">Floating button</Text>
            <Switch testID="glass" size="lg" accessibilityLabel="Use glass" checked={props.glass} onChange={props.onChange} />
          </View>
          <View class="gap-2">
            <View class="flex-row items-center justify-between">
              <Text testID="material" class="text-sm font-medium text-card-foreground">{finishes[glassMaterial()]}</Text>
              <Text class="text-sm tabular-nums text-muted-foreground">{"Scene " + (scene() + 1) + " of 5"}</Text>
            </View>
            <Text class="text-sm leading-relaxed text-muted-foreground">
              {props.glass && glassMaterial() === "solid" ? "This renderer uses a solid fill. Try the web preview to see background blur." :
                "Switch the material or change the theme. The button stays in place and keeps the current scene."}
            </Text>
          </View>
          <Snippet code={props.glass ? "setTheme({ cssVars: mergeTokens(brand, glassTokens) })" : "setTheme({ cssVars: brand })"} />
          <Snippet code={'<Button variant="floating" onPress={next}>Change scene</Button>'} />
        </Card>
      </View>
    </View>
  );
}
