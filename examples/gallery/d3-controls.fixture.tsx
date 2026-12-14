import { keymap, mount, setTheme, signal, Text, View, type ViewRef } from "nsh";
import {
  Button,
  Collapsible,
  CollapsibleTrigger,
  Foreground,
  Icon,
  IconButton,
  ResizablePanel,
  ResizablePanelGroup,
  ScrollArea,
  Select,
  Separator,
  Tabs,
  TabsContent,
  TabsList,
  TabsTrigger,
  Toggle,
  ToggleGroup,
  Tooltip,
  overlayOpen,
  scrollbarTheme,
  setUiStrings,
  type SelectOption,
  type TabsListVariant,
} from "nsh-design";
import { designTheme } from "nsh-design/themes";

const MODEL_ITEMS: SelectOption[] = [
  { value: "openai:default", title: "Default", group: "OpenAI" },
  { value: "openai:mini", title: "Mini", group: "OpenAI" },
  { value: "anthropic:default", title: "Default", group: "Anthropic" },
  { value: "legacy:locked", title: "Legacy", group: "Anthropic", disabled: true },
];

function TabInk() {
  const fg = Foreground();
  return <View testID="tab-fg-probe"><Text>{fg()}</Text></View>;
}

function Fixture() {
  const locale = signal<"en" | "zh">("en");
  const brand = signal<"soft" | "blueprint">("soft");

  // Select state (controlled + uncontrolled + cleared)
  const selectedModel = signal<string | null>("openai:default");
  const selectChanges = signal(0);
  const uncontrolledModel = signal<string | null>(null);

  // Tabs state
  const activeTab = signal("overview");
  const tabVariant = signal<TabsListVariant>("default");
  const tabChanges = signal(0);
  let metricsTabRef: ViewRef | null = null;

  // Toggle & ToggleGroup state
  const bold = signal(false);
  const boldChanges = signal(0);
  const align = signal("left");
  const alignChanges = signal(0);
  const flags = signal<string[]>(["wrap"]);
  const flagChanges = signal(0);

  // Collapsible state
  const detailsOpen = signal(false);
  const detailsChanges = signal(0);

  // Resizable state
  const splitSizes = signal<number[]>([]);

  // IconButton state
  const pinned = signal(false);
  const pinCount = signal(0);

  setUiStrings(() =>
    locale() === "zh"
      ? { close: "关闭", loading: "加载中", select: "请选择模型", dismiss: (t) => `关闭 ${t}` }
      : { close: "Close", loading: "Loading", select: "Choose a model", dismiss: (t) => `Dismiss ${t}` },
  );

  keymap.bind("mod+shift+b", () => {
    brand.set("blueprint");
    setTheme(designTheme("blueprint"));
  }, { when: "always" });

  return (
    <View testID="d3-root" class="flex-1 gap-3 bg-background p-4">
      <View class="flex-row flex-wrap items-center gap-2">
        <Button
          testID="switch-theme"
          variant="outline"
          size="sm"
          onPress={() => {
            const next = brand() === "soft" ? "blueprint" : "soft";
            brand.set(next);
            setTheme(designTheme(next));
          }}
        >
          Switch theme
        </Button>
        <Button
          testID="switch-locale"
          variant="outline"
          size="sm"
          onPress={() => locale.set(locale() === "en" ? "zh" : "en")}
        >
          {locale() === "en" ? "Locale: en" : "Locale: zh"}
        </Button>
        <Button testID="clear-select" variant="ghost" size="sm" onPress={() => selectedModel.set(null)}>
          Clear select
        </Button>
        <Button testID="variant-line" variant="ghost" size="sm" onPress={() => tabVariant.set("line")}>
          Line tabs
        </Button>
        <Button testID="variant-chips" variant="ghost" size="sm" onPress={() => tabVariant.set("chips")}>
          Chips tabs
        </Button>
        <Button testID="focus-metrics-tab" variant="ghost" size="sm" onPress={() => metricsTabRef?.focus()}>
          Focus metrics
        </Button>
        <Tooltip content="Pin this view" shortcut="⌘P" delay={0}>
          <IconButton
            testID="pin-icon-btn"
            icon="star"
            label="Pin view"
            shortcut="⌘P"
            compact
            active={pinned()}
            expanded={pinned()}
            onPress={() => {
              pinned.set(!pinned());
              pinCount.set(pinCount() + 1);
            }}
          />
        </Tooltip>
        <IconButton testID="disabled-icon-btn" icon="lock" label="Locked" disabled onPress={() => pinCount.set(pinCount() + 100)} />
      </View>

      {/* Select: grouped options with duplicate titles, disabled option, controlled + uncontrolled */}
      <View class="flex-row items-center gap-3">
        <Select
          testID="grouped-select"
          class="w-60"
          accessibilityLabel="Model selector"
          items={MODEL_ITEMS}
          value={selectedModel()}
          onValueChange={(next) => {
            selectedModel.set(next);
            selectChanges.set(selectChanges() + 1);
          }}
        />
        <Select
          testID="uncontrolled-select"
          class="w-48"
          size="sm"
          accessibilityLabel="Quick model"
          items={MODEL_ITEMS}
          onValueChange={(next) => uncontrolledModel.set(next)}
        />
      </View>
      <Text>{`Select:${selectedModel() ?? "none"}|chg=${selectChanges()}|u=${uncontrolledModel() ?? "none"}|ov=${overlayOpen()}`}</Text>

      <Separator testID="sep-horiz" decorative={false} />

      {/* Tabs: default / line / chips variants, custom JSX children + Foreground, panel agreement */}
      <Tabs
        testID="d3-tabs"
        value={activeTab()}
        onValueChange={(next) => {
          activeTab.set(next);
          tabChanges.set(tabChanges() + 1);
        }}
      >
        <TabsList testID="d3-tabs-list" variant={tabVariant()} accessibilityLabel="Sections">
          <TabsTrigger testID="tab-overview" value="overview">
            <Icon name="sparkles" />
            Overview
            <TabInk />
          </TabsTrigger>
          <TabsTrigger testID="tab-metrics" value="metrics" ref={(el) => { metricsTabRef = el; }}>Metrics</TabsTrigger>
          <TabsTrigger testID="tab-locked" value="locked" disabled>Locked</TabsTrigger>
        </TabsList>
        <TabsContent testID="panel-overview" value="overview">
          <Text>Overview panel body</Text>
        </TabsContent>
        <TabsContent testID="panel-metrics" value="metrics">
          <Text>Metrics panel body</Text>
        </TabsContent>
      </Tabs>
      <Text>{`Tabs:${activeTab()}|chg=${tabChanges()}|var=${tabVariant()}|brand=${brand()}|loc=${locale()}`}</Text>

      {/* Tooltip standalone + Toggle + ToggleGroup */}
      <View class="flex-row flex-wrap items-center gap-3">
        <Tooltip content="Run diagnostics" shortcut="⌘D" delay={0}>
          <Button testID="tip-trigger" variant="outline" size="sm">Diagnostics</Button>
        </Tooltip>
        <Separator testID="sep-vert" orientation="vertical" decorative={false} class="h-6" />
        <Toggle
          testID="toggle-bold"
          variant="outline"
          pressed={bold()}
          accessibilityLabel="Bold"
          onPressedChange={(next) => {
            bold.set(next);
            boldChanges.set(boldChanges() + 1);
          }}
        >
          Bold
        </Toggle>
        <Toggle testID="toggle-disabled" disabled accessibilityLabel="Disabled toggle">Off</Toggle>
        <ToggleGroup
          testID="align-group"
          type="single"
          value={align()}
          accessibilityLabel="Alignment"
          onValueChange={(next) => {
            align.set(next);
            alignChanges.set(alignChanges() + 1);
          }}
        >
          <Toggle testID="align-left" value="left">Left</Toggle>
          <Toggle testID="align-right" value="right">Right</Toggle>
        </ToggleGroup>
        <ToggleGroup
          testID="flags-group"
          type="multiple"
          value={flags()}
          accessibilityLabel="Editor flags"
          onValueChange={(next) => {
            flags.set(next);
            flagChanges.set(flagChanges() + 1);
          }}
        >
          <Toggle testID="flag-wrap" value="wrap">Wrap</Toggle>
          <Toggle testID="flag-lint" value="lint">Lint</Toggle>
        </ToggleGroup>
      </View>
      <Text>{`Toggles:bold=${bold()}(${boldChanges()})|align=${align()}(${alignChanges()})|flags=${flags().join(",")}(${flagChanges()})|pin=${pinned()}(${pinCount()})`}</Text>

      {/* Collapsible: controlled button look + uncontrolled heading look */}
      <View class="flex-row gap-4">
        <Collapsible
          testID="coll-ctrl"
          open={detailsOpen()}
          onOpenChange={(next) => {
            detailsOpen.set(next);
            detailsChanges.set(detailsChanges() + 1);
          }}
          trigger={
            <CollapsibleTrigger testID="coll-ctrl-trigger" open={detailsOpen()} onOpenChange={(next) => {
              detailsOpen.set(next);
              detailsChanges.set(detailsChanges() + 1);
            }}>
              Release notes
            </CollapsibleTrigger>
          }
        >
          <Text testID="coll-ctrl-body">Controlled collapsible content</Text>
        </Collapsible>
        <Collapsible
          testID="coll-heading"
          trigger={<CollapsibleTrigger testID="coll-heading-trigger" look="heading">Sidebar group</CollapsibleTrigger>}
        >
          <Text testID="coll-heading-body">Heading collapsible content</Text>
        </Collapsible>
      </View>
      <Text>{`Collapsible:open=${detailsOpen()}|chg=${detailsChanges()}`}</Text>

      {/* ResizablePanelGroup + ScrollArea */}
      <ResizablePanelGroup
        testID="split-group"
        class="h-24 w-[480px] rounded-md border border-border"
        handleAccessibilityLabel="Resize split panes"
        handleTestID="split-handle"
        keyboardStep={20}
        withHandle
        onResize={(sizes) => splitSizes.set(sizes)}
      >
        <ResizablePanel testID="split-left" size={200} minSize={120} maxSize={340}>
          <ScrollArea testID="d3-scroll" class="h-full" contentClass="gap-1 p-2">
            <Text>{`ScrollTheme:${Boolean(scrollbarTheme.vertical?.thumbClass && scrollbarTheme.horizontal?.thumbClass)}`}</Text>
            <Text>Scrollable item one</Text>
            <Text>Scrollable item two</Text>
          </ScrollArea>
        </ResizablePanel>
        <ResizablePanel testID="split-right" minSize={120}>
          <View class="p-2">
            <Text>{`Split:${splitSizes().map((n) => Math.round(n)).join(",")}`}</Text>
          </View>
        </ResizablePanel>
      </ResizablePanelGroup>
    </View>
  );
}

mount(Fixture);
