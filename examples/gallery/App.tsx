import { colorScheme, mount, Scroll, setColorScheme, setTheme, signal, View, windowSize } from "nsh";
import { Icon, IconButton, Select, Tabs, TabsList, TabsTrigger } from "nsh-design";
import { liquidGlassTokens } from "nsh-design/liquid";
import { glassTokens, mergeTokens } from "nsh-design/themes";
import { themes } from "./brands.ts";
import { Materials } from "./Materials.tsx";
import { Text } from "nsh-design/typography";
import { Controls } from "./Controls.tsx";
import { Icons, Type } from "./Foundations.tsx";

const pages = ["Components", "Icons", "Typography", "Glass"];
const choices = [...themes, { value: "host", title: "Host" }];

function App() {
  const page = signal("Components");
  const style = signal(themes[0]!.value);
  const glass = signal(true);
  const depth = signal(0);
  function apply(brand: string | null, enabled: boolean, amount = depth()) {
    if (brand === "host") {
      const material = amount > 0 ? liquidGlassTokens : glassTokens;
      const tuning = amount > 0 ? { theme: { "glass-depth": amount + "px" } } : {};
      setTheme(enabled ? { cssVars: mergeTokens(material, tuning) } : null);
      style.set("host");
      glass.set(enabled);
      depth.set(enabled ? amount : 0);
      return;
    }
    const choice = themes.find(item => item.value === brand);
    if (!choice) return;
    const material = amount > 0 ? liquidGlassTokens : glassTokens;
    const tuning = amount > 0 ? { theme: { "glass-depth": amount + "px" } } : {};
    setTheme({ cssVars: enabled ? mergeTokens(choice.theme.cssVars, material, tuning) : choice.theme.cssVars });
    style.set(choice.value);
    glass.set(enabled);
    depth.set(amount);
  }
  const narrow = () => windowSize().width < 360;
  const wide = () => windowSize().width >= 820;
  const navigation = () => (
    <Tabs value={page()} onValueChange={page.set} class={wide() ? "" : "flex-1"}>
      <TabsList accessibilityLabel="Browse library" class={wide() ? "" : "w-full"}>
        <Each of={pages} key={label => label}>
          {label => (
            <TabsTrigger testID={"page-" + label()} value={label()} accessibilityLabel={label()}>
              {windowSize().width < 440 && label() === "Typography" ? "Type" : label()}
            </TabsTrigger>
          )}
        </Each>
      </TabsList>
    </Tabs>
  );
  return (
    <View class="flex-1 bg-background">
      <View class="border-b border-border bg-card">
        <View class={wide() ? "mx-auto w-full max-w-6xl flex-row items-center gap-6 px-9 py-4" : "flex-row items-center gap-2 px-4 py-3"}>
          <View class={narrow() ? "flex-1 flex-row items-center gap-2" : "flex-1 flex-row items-center gap-2.5"}>
            <View class={narrow() ? "size-6 items-center justify-center rounded-md bg-primary" : "size-8 items-center justify-center rounded-lg bg-primary"}>
              <Icon name="layers" size={narrow() ? 16 : 20} class="text-primary-foreground" />
            </View>
            <Text testID="brand" class={narrow() ? "text-sm font-semibold text-foreground" : "text-base font-semibold text-foreground"}>NSH Design</Text>
          </View>
          <If when={wide()}>{navigation}</If>
          <View class={wide() ? "flex-1 flex-row items-center justify-end gap-2" : "flex-row items-center gap-1"}>
            <Select
              size="sm" class="w-28" accessibilityLabel="Theme" testID="theme" items={choices}
              value={style()} onValueChange={next => apply(next, next === "host" ? false : glass())}
            />
            <IconButton compact testID="scheme" icon={colorScheme() === "dark" ? "sun" : "moon"}
              label={colorScheme() === "dark" ? "Light mode" : "Dark mode"}
              onPress={() => setColorScheme(colorScheme() === "dark" ? "light" : "dark")} />
          </View>
        </View>
        <If when={!wide()}><View class="flex-row px-4 pb-3">{navigation}</View></If>
      </View>
      <If when={page()}>
        {current => (
          <Scroll testID="content" class="flex-1">
            <View class={wide() ? "mx-auto w-full max-w-6xl gap-6 px-9 pt-8 pb-12" : "gap-4 px-4 pt-5 pb-8"}>
              <If when={current() === "Components"}><Controls /></If>
              <If when={current() === "Icons"}><Icons /></If>
              <If when={current() === "Typography"}><Type /></If>
              <If when={current() === "Glass"}>
                <Materials glass={glass()} onChange={enabled => apply(style(), enabled)}
                  depth={depth()} onDepthChange={amount => apply(style(), glass(), amount)} />
              </If>
            </View>
          </Scroll>
        )}
      </If>
    </View>
  );
}

setTheme({ cssVars: mergeTokens(themes[0]!.theme.cssVars, glassTokens) });
mount(App);
