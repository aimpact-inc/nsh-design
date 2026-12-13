import { colorScheme, mount, Scroll, setColorScheme, setTheme, signal, View, windowSize } from "nsh";
import { Icon, IconButton, Select, Tabs, TabsList, TabsTrigger } from "nsh-design";
import { designTheme, type DesignStyle } from "nsh-design/themes";
import { Text } from "nsh-design/typography";
import { Controls } from "./Controls.tsx";
import { Icons, Type } from "./Foundations.tsx";

const themes = [
  { value: "soft", title: "Soft" },
  { value: "blueprint", title: "Blueprint" },
  { value: "studio", title: "Studio" },
];
const pages = ["Components", "Icons", "Typography"];

function App() {
  const page = signal("Components");
  const style = signal<DesignStyle>("soft");
  const narrow = () => windowSize().width < 360;
  const wide = () => windowSize().width >= 760;
  const navigation = () => (
    <Tabs value={page()} onValueChange={page.set} class={wide() ? "" : "flex-1"}>
      <TabsList accessibilityLabel="Browse library" class={wide() ? "" : "w-full"}>
        <Each of={pages} key={label => label}>
          {label => <TabsTrigger testID={"page-" + label()} value={label()}>{label()}</TabsTrigger>}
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
              size="sm" class="w-28" accessibilityLabel="Theme" testID="theme" items={themes}
              value={style()} onValueChange={next => {
                if (next === "soft" || next === "studio" || next === "blueprint") {
                  style.set(next);
                  setTheme(designTheme(next));
                }
              }}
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
            </View>
          </Scroll>
        )}
      </If>
    </View>
  );
}

setTheme(designTheme("soft"));
mount(App);
