import { mount, signal, Text, View } from "nsh";
import { Spinner as NativeSpinner } from "nsh-design/native";
import {
  Badge, Button, Card, Foreground, Icon, Meter, ProgressSegments, Spinner, Switch,
  buttonVariants, cardVariants, setControlDefaults, setUiStrings,
} from "nsh-design";
import { loadFonts } from "nsh-design/typography";

function Ink() {
  const foreground = Foreground();
  return <Text>{foreground()}</Text>;
}

function Fixture() {
  const selected = signal(false);
  const empty = signal(false);
  const names = signal("");
  const locale = signal<"en" | "zh">("en");
  setUiStrings(() => (
    locale() === "zh"
      ? {
          close: "关闭",
          loading: "加载中",
          select: "请选择",
          dismiss: (title) => `关闭 ${title}`,
        }
      : {
          close: "Close",
          loading: "Loading",
          select: "Select an option",
          dismiss: (title) => `Dismiss ${title}`,
        }
  ));
  loadFonts().then(families => names.set(families.join(" / ")));
  const surface = () => cardVariants({ size: "xs", variant: "muted" });
  return (
    <View class="flex-1 gap-3 bg-background p-4">
      <Text>{names()}</Text>
      <View class="flex-row items-center gap-2">
        <Button testID="configure" onPress={() => setControlDefaults({
          statusColors: "separate-text", cardRadius: "xl", darkSelection: "input",
        })}>Use host defaults</Button>
        <Button testID="reset" onPress={() => setControlDefaults({})}>Reset</Button>
        <Button testID="toggle-locale" onPress={() => locale.set(locale() === "en" ? "zh" : "en")}>
          {locale() === "en" ? "Switch to zh" : "Switch to en"}
        </Button>
      </View>
      <View class="flex-row items-center gap-2">
        <NativeSpinner testID="native-spinner" />
        <Spinner testID="tsx-spinner" />
        <Button testID="loading-button" loading>Saving</Button>
      </View>
      <Button testID="select" selected={selected()} onPress={() => selected.set(!selected())}>
        <Icon testID="check" name="check" />
        <Ink />
      </Button>
      <Badge variant="success">
        <Icon testID="small" name="circle-check" />
        <Icon testID="tinted" class="text-primary" name="star" />
        <Icon testID="large" name="star" size={18} />
        Online
      </Badge>
      <Icon name="activity" size={22} testID="status" accessibilityLabel="Activity" />
      <Switch testID="wide" size="lg" accessibilityLabel="Extra room" checked={selected()} onChange={selected.set} />
      <Card size="xs" variant="muted" testID="card"><Text>Card</Text></Card>
      <View class={surface()} testID="host"><Text>Host</Text></View>
      <Text>{surface().includes("rounded-xl") ? "XL corner" : "LG corner"}</Text>
      <Text>{buttonVariants().includes("dark:selected:bg-input") ? "Input selection" : "Accent selection"}</Text>
      <Button testID="clear" onPress={() => empty.set(true)}>Clear progress</Button>
      <View class="w-[200px]">
        <ProgressSegments testID="runs" segments={[
          { variant: "success", value: empty() ? 0 : 6 },
          { variant: "danger", value: Number.NaN },
          { variant: "warning", value: empty() ? -3 : 2 },
        ]} />
        <Meter testID="meter" value={empty() ? -1 : 123} label="Capacity" />
      </View>
    </View>
  );
}

mount(Fixture);
