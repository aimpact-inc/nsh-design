import { computed, signal, View, windowSize } from "nsh";
import { Button, Card, Icon, Input, Tabs, TabsList, TabsTrigger, iconNames, type IconName } from "nsh-design";
import { fonts, Text } from "nsh-design/typography";
import { Snippet } from "./Snippet.tsx";

export function Icons() {
  const glyphs = iconNames();
  const choice = signal<IconName>("layers");
  const query = signal("");
  const size = signal("20");
  const compact = (s: string) => s.toLowerCase().replace(/[\s_-]/g, "");
  const matches = computed(() => {
    const needle = compact(query());
    return needle ? glyphs.filter(key => compact(key).includes(needle)) : glyphs;
  });
  const wide = () => windowSize().width >= 760;
  return (
    <View class="gap-5">
      <View class="flex-row items-center gap-3">
        <Text role="header" class="flex-1 text-3xl font-semibold tracking-tight text-foreground">Icons</Text>
        <Text class="text-sm text-muted-foreground">{matches().length + " of " + glyphs.length + " Lucide"}</Text>
      </View>
      <Card size="sm">
        <View class={wide() ? "flex-row items-center gap-5" : "gap-3"}>
          <View class="flex-row items-center gap-3">
            <View class="size-12 items-center justify-center rounded-lg border border-border">
              <Icon name={choice()} size={Number(size())} testID="chosen" class="text-primary" />
            </View>
            <Text testID="chosen-name" class="text-sm font-medium text-foreground">{choice()}</Text>
          </View>
          <Tabs class={wide() ? "ml-auto" : ""} value={size()} onValueChange={size.set}>
            <TabsList accessibilityLabel="Icon size">
              <Each of={["16", "20", "24", "32"]} key={v => v}>
                {v => <TabsTrigger testID={"size-" + v()} value={v()}>{v()}</TabsTrigger>}
              </Each>
            </TabsList>
          </Tabs>
        </View>
        <Snippet code={'<Icon name="' + choice() + '" size={' + size() + '} />'} />
      </Card>
      <Input testID="query" accessibilityLabel="Search icons" placeholder="Search icons" value={query()} onChange={e => query.set(e.value)} />
      <If when={matches().length === 0}>
        <View class="items-center gap-3 py-6">
          <Text class="text-sm text-muted-foreground">No matching icons</Text>
          <Button testID="clear" size="sm" variant="outline" onPress={() => query.set("")}>Clear search</Button>
        </View>
      </If>
      <View class="flex-row flex-wrap gap-2">
        <Each of={matches()} key={key => key}>
          {key => (
            <Button testID={"icon-" + key()} accessibilityLabel={key()} selected={choice() === key()}
              variant="outline" size="icon-lg" onPress={() => choice.set(key())}>
              <Icon name={key()} size={20} class={choice() === key() ? "text-primary" : undefined} />
            </Button>
          )}
        </Each>
      </View>
    </View>
  );
}

export function Type() {
  return (
    <View class="gap-5">
      <Text role="header" class="text-3xl font-semibold tracking-tight text-foreground">Typography</Text>
      <Card>
        <Text class="text-xs font-medium text-muted-foreground">{fonts.sans.split(",")[0]} · UI text</Text>
        <Text testID="heading" class="text-3xl font-semibold tracking-tight text-foreground">The shape of a good idea.</Text>
        <Text class="text-base leading-relaxed text-foreground">Review the changes, then start a new build.</Text>
        <Text class="text-base leading-relaxed text-foreground">審閱變更，確認後再開始建置。</Text>
        <Text class="text-sm tabular-nums text-muted-foreground">0123456789 · 24.68% · ±0.25</Text>
        <Snippet code={'<Text class="text-base font-semibold text-foreground">Title</Text>'} />
      </Card>
      <Card>
        <Text class="text-xs font-medium text-muted-foreground">{fonts.mono.split(",")[0]?.replace(/['"]/g, "")} · Code</Text>
        <Text testID="mono" class="font-mono text-lg text-primary">const scale = 1.25</Text>
        <Text class="font-mono text-base text-foreground">0O 1lI + - ( ) [ ] // 6 × 8</Text>
        <Snippet code={'<Text class="font-mono text-sm">const scale = 1.25</Text>'} />
      </Card>
    </View>
  );
}
