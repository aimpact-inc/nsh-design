import { Canvas, signal, token, View, windowSize } from "nsh";
import { Slider } from "nsh/base";
import { Button, Card, Icon, Switch } from "nsh-design";
import { canRefract, liquidGlassTokens } from "nsh-design/liquid";
import { glassMaterial } from "nsh-design/themes";
import { Text } from "nsh-design/typography";
import { Snippet } from "./Snippet.tsx";

const finishes = { native: "Liquid Glass", blur: "Backdrop blur", solid: "Solid surface" };

export function Materials(props: {
  glass: boolean;
  onChange: (enabled: boolean) => void;
  depth: number;
  onDepthChange: (amount: number) => void;
}) {
  const scene = signal(0);
  const active = signal(false);
  const requested = () => props.glass && props.depth > 0;
  const explanation = () => {
    if (!props.glass) return "The button uses an opaque surface. No background sampling is needed.";
    if (active()) return "Adjust the depth to bend the lines at the edge of the button.";
    if (glassMaterial() === "native") return "This device uses Apple’s built-in Liquid Glass.";
    if (!canRefract()) return "This renderer uses the platform surface. Custom refraction is unavailable.";
    if (requested()) return "The platform surface stays in use until a lens can draw.";
    return "Turn on refraction to see the lines bend through the button.";
  };
  const wide = () => windowSize().width >= 820;
  return (
    <View class="gap-5">
      <Text role="header" class="text-3xl font-semibold tracking-tight text-foreground">Glass</Text>
      <View class={wide() ? "flex-row gap-5" : "gap-4"}>
        <View testID="art" class={wide() ? "min-h-[28rem] flex-1 items-center justify-center rounded-xl overflow-hidden" :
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
            // Fine lines make the displacement at the curved edge easy to see.
            cx.translate(w / 2, h / 2);
            cx.rotate(Math.PI / 7);
            cx.fillStyle = token("card");
            cx.globalAlpha = 0.55;
            for (let x = -Math.ceil((w + h) / 32) * 16; x < (w + h) / 2; x += 16) {
              cx.fillRect(x, -w - h, 1, 2 * (w + h));
            }
          }} />
          <Button testID="float" variant="floating" size="lg" class="h-12"
            onRefractionChange={active.set}
            onPress={() => scene.set((scene() + 1) % 5)}>
            <Icon name="refresh-cw" size={17} />Change scene
          </Button>
        </View>
        <Card class={wide() ? "w-96 gap-5" : "gap-4"}>
          <View class="flex-row items-center gap-3">
            <Text role="header" class="flex-1 text-lg font-semibold text-card-foreground">Floating button</Text>
            <Switch testID="glass" size="lg" accessibilityLabel="Use glass" checked={props.glass} onChange={props.onChange} />
          </View>
          <View class="gap-1">
            <View class="flex-row items-center justify-between">
              <Text class="text-sm font-medium text-card-foreground">Refraction</Text>
              <Switch testID="refraction" size="lg" accessibilityLabel="Use refraction" disabled={!props.glass || !canRefract()}
                checked={requested()} onChange={on => props.onDepthChange(on ? Number.parseFloat(liquidGlassTokens.theme["glass-depth"]) : 0)} />
            </View>
            <If when={active()}>
              <View class="flex-row items-center gap-3">
                <Slider testID="depth" value={props.depth} min={1} max={24} step={1} accessibilityLabel="Lens depth"
                  trackClass="h-11 flex-1 px-3 justify-center cursor-pointer"
                  indicatorClass="h-1.5 bg-border rounded-full" rangeClass="bg-primary rounded-full"
                  thumbClass="size-6 bg-card rounded-full border-2 border-primary shadow-sm focus-visible:outline-2 focus-visible:outline-ring/60"
                  onChange={({value}) => { if (typeof value === "number") props.onDepthChange(value); }} />
                <Text testID="amount" class="text-sm font-medium text-card-foreground tabular-nums">{props.depth + " pt"}</Text>
              </View>
            </If>
          </View>
          <View class="gap-2">
            <View class="flex-row items-center justify-between">
              <Text testID="material" class="text-sm font-medium text-card-foreground">{active() ? "Lens refraction" : finishes[glassMaterial()]}</Text>
              <Text class="text-sm tabular-nums text-muted-foreground">{"Scene " + (scene() + 1) + " of 5"}</Text>
            </View>
            <Text class="text-sm leading-relaxed text-muted-foreground">
              {explanation()}
            </Text>
          </View>
          <Snippet code={requested() ? "setTheme({ cssVars: mergeTokens(brand, liquidGlassTokens) })" :
            props.glass ? "setTheme({ cssVars: mergeTokens(brand, glassTokens) })" : "setTheme({ cssVars: brand })"} />
          <Snippet code={'<Button variant="floating" onPress={next}>Change scene</Button>'} />
        </Card>
      </View>
    </View>
  );
}
