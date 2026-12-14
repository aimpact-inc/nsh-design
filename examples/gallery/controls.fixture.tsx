import { keymap, mount, setTheme, signal, Text, View, type ViewRef } from "nsh";
import { Spinner as NativeSpinner } from "nsh-design/native";
import {
  Badge, Button, Card, Field, FieldError, FieldLabel, Foreground, Icon, Input, Meter,
  ProgressSegments, RadioGroup, RadioGroupItem, Spinner, Switch, buttonVariants, cardVariants,
  setControlDefaults, setUiStrings,
} from "nsh-design";
import { designTheme } from "nsh-design/themes";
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
  const controlledRadio = signal<string | undefined>(undefined);
  const requestedRadio = signal("");
  const email = signal("");
  const changeCount = signal(0);
  const submitLog = signal("");
  const focusCount = signal(0);
  const blurCount = signal(0);
  const activeBrand = signal("soft");
  const emailErrorRef = signal<ViewRef | null>(null);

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

  keymap.bind("mod+shift+b", () => {
    activeBrand.set("blueprint");
    setTheme(designTheme("blueprint"));
  }, { when: "always" });
  keymap.bind("mod+shift+s", () => {
    activeBrand.set("soft");
    setTheme(designTheme("soft"));
  }, { when: "always" });

  loadFonts().then(families => names.set(families.join(" / ")));
  const surface = () => cardVariants({ size: "xs", variant: "muted" });
  return (
    <View testID="controls-page" class="flex-1 gap-3 bg-background p-4">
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
      <RadioGroup
        accessibilityLabel="Controlled undefined"
        value={controlledRadio()}
        onValueChange={(next) => requestedRadio.set(next)}
      >
        <RadioGroupItem testID="ctrl-undef-a" value="a" label="Option A" />
      </RadioGroup>
      <Button testID="commit-radio" onPress={() => controlledRadio.set("a")}>Commit A</Button>
      <Text>{`RadioReq:${requestedRadio()}`}</Text>
      <Field invalid>
        <FieldLabel required>Email</FieldLabel>
        <Input
          testID="email-input"
          invalid
          accessibilityLabel="Email"
          accessibilityDescribedBy={emailErrorRef()}
          submitBehavior="submit"
          value={email()}
          onChange={(e) => {
            email.set(e.value);
            changeCount.set(changeCount() + 1);
          }}
          onSubmit={(e) => submitLog.set(e.text)}
          onFocus={() => focusCount.set(focusCount() + 1)}
          onBlur={() => blurCount.set(blurCount() + 1)}
        />
        <FieldError testID="email-err" ref={(el) => emailErrorRef.set(el)}>Enter a valid email</FieldError>
      </Field>
      <Input testID="ro-input" readonly defaultValue="frozen" accessibilityLabel="Read only" />
      <Input testID="dis-input" disabled defaultValue="locked" accessibilityLabel="Disabled" />
      <Text>{`Form:${email()}|chg=${changeCount()}|sub=${submitLog()}|f=${focusCount()}|b=${blurCount()}|brand=${activeBrand()}`}</Text>
    </View>
  );
}

mount(Fixture);
