import { keymap, mount, setTheme, signal, token, View, type ViewRef } from "nsh";
import {
  Badge,
  Button,
  Card,
  CardContent,
  CardHeader,
  CardTitle,
  Icon as RootIcon,
  IconButton,
  Input as RootInput,
  Meter,
  Switch,
} from "nsh-design";
import { Icon as SubpathIcon, iconNames, type IconName } from "nsh-design/icons";
import { motion } from "nsh-design/motion";
import { DesignRuntime } from "nsh-design/native";
import { colorToken, designTheme, mergeTokens, type DesignStyle, type DesignTokens } from "nsh-design/themes";
import {
  Input as TypographyInput,
  Text as TypographyText,
  ensureFonts,
  fonts,
  loadFonts,
} from "nsh-design/typography";

/**
 * Simulated `nsh-dev-ui` transitive adapter layer importing the exact surface used by
 * `aimpact-inc/nsh-dev-ui` (`IconButton`, `Meter`, `Switch`, `Icon`/`iconNames`, typography
 * `Text` + unstyled `Input`, `fonts`/`loadFonts`/`ensureFonts`, `designTheme`/`mergeTokens`,
 * and `motion`), mounted alongside direct host `nsh-design` imports in one runtime.
 */
function DevUiSurface(props: {
  enabled: boolean;
  onEnabledChange: (next: boolean) => void;
  meterValue: number;
  note: string;
  onNoteChange: (next: string) => void;
  noteRef: (el: ViewRef | null) => void;
  iconActionCount: number;
  onIconAction: () => void;
}) {
  ensureFonts();
  const glyph: IconName = "check";
  return (
    <View testID="dev-ui-surface" class={`gap-2 rounded-lg border border-border bg-card p-3 ${motion.color}`}>
      <View class="flex-row items-center gap-2">
        <SubpathIcon testID="dev-ui-icon-check" name={glyph} />
        <SubpathIcon testID="dev-ui-icon-star" name="star" />
        <IconButton
          testID="dev-ui-icon-btn"
          icon="check"
          label="Verify step"
          shortcut="⌘V"
          compact
          active={props.enabled}
          onPress={props.onIconAction}
        />
        <Switch
          testID="dev-ui-switch"
          size="lg"
          checked={props.enabled}
          accessibilityLabel="Auto trace"
          onChange={props.onEnabledChange}
        />
        <TypographyText testID="dev-ui-count" class="text-sm text-foreground">
          {`DevUI:act=${props.iconActionCount}|sw=${props.enabled}|icons=${iconNames().length}`}
        </TypographyText>
      </View>
      <View class="w-48">
        <Meter testID="dev-ui-meter" value={props.meterValue} label="Quota" />
      </View>
      <TypographyInput
        testID="dev-ui-typo-input"
        ref={props.noteRef}
        accessibilityLabel="Unstyled note"
        class="text-sm text-foreground"
        value={props.note}
        onChange={(e) => props.onNoteChange(e.value)}
      />
    </View>
  );
}

const FINANCE_AND_NARRATIVE: DesignTokens = {
  light: {
    "fin-up": "#097030",
    "fin-down": "#bc102c",
    "ai-narrative": "#f3effa",
    "ai-narrative-foreground": "#3b2f63",
    "ai-narrative-rule": "#8c7ac2",
  },
  dark: {
    "fin-up": "#3fe07f",
    "fin-down": "#ff5a5f",
    "ai-narrative": "#26213a",
    "ai-narrative-foreground": "#d9d0f5",
    "ai-narrative-rule": "#7a68b8",
  },
};

function Fixture() {
  const brand = signal<DesignStyle | "host">("soft");
  const enabled = signal(true);
  const iconActionCount = signal(0);
  const rootText = signal("alpha");
  const noteText = signal("prose-note");
  const focusState = signal("none");
  const cacheStats = signal("pending");
  let rootInputRef: ViewRef | null = null;
  let noteInputRef: ViewRef | null = null;

  // Apply initial theme combining soft preset + finance direction colors + ai-narrative* tokens.
  const applyPreset = (style: DesignStyle) => {
    const merged = mergeTokens(designTheme(style).cssVars, FINANCE_AND_NARRATIVE);
    brand.set(style);
    setTheme({ cssVars: merged });
  };
  applyPreset("soft");
  ensureFonts();

  const inspectCaches = async () => {
    const [a, b] = await Promise.all([loadFonts(), loadFonts()]);
    const regCount = await DesignRuntime.fontRegistrationCount();
    const iconCount = await DesignRuntime.cachedIconCount();
    cacheStats.set(`fonts=${a.join("+")}|same=${a.join(",") === b.join(",")}|reg=${regCount}|cached=${iconCount}`);
  };

  keymap.bind("mod+shift+b", () => applyPreset("blueprint"), { when: "always" });
  keymap.bind("mod+shift+r", () => {
    brand.set("host");
    setTheme(null);
  }, { when: "always" });

  return (
    <View testID="d5-consumers-root" class="flex-1 gap-3 bg-background p-4">
      <View class="flex-row flex-wrap items-center gap-2">
        <Button testID="btn-check-caches" size="sm" onPress={() => void inspectCaches()}>
          Check caches
        </Button>
        <Button testID="btn-switch-blueprint" variant="outline" size="sm" onPress={() => applyPreset("blueprint")}>
          Blueprint
        </Button>
        <Button
          testID="btn-reset-host"
          variant="outline"
          size="sm"
          onPress={() => {
            brand.set("host");
            setTheme(null);
          }}
        >
          Reset theme
        </Button>
        <Button testID="btn-focus-root" variant="ghost" size="sm" onPress={() => rootInputRef?.focus()}>
          Focus root
        </Button>
        <Button testID="btn-focus-typo" variant="ghost" size="sm" onPress={() => noteInputRef?.focus()}>
          Focus typo
        </Button>
      </View>

      {/* Direct host nsh-design surface sharing "check" & "star" icons + Inter/JetBrains Mono */}
      <Card testID="host-direct-card" size="xs">
        <CardHeader>
          <CardTitle>Direct host surface</CardTitle>
        </CardHeader>
        <CardContent class="gap-2">
          <View class="flex-row items-center gap-2">
            <RootIcon testID="host-icon-check" name="check" />
            <Badge variant="success">
              <RootIcon testID="host-icon-star" name="star" />
              Live
            </Badge>
          </View>
          <RootInput
            testID="host-root-input"
            ref={(el) => { rootInputRef = el; }}
            accessibilityLabel="Styled input"
            value={rootText()}
            onChange={(e) => rootText.set(e.value)}
            onFocus={() => focusState.set("root")}
            onBlur={() => focusState.set("blur-root")}
          />
        </CardContent>
      </Card>

      <DevUiSurface
        enabled={enabled()}
        onEnabledChange={(next) => enabled.set(next)}
        meterValue={140}
        note={noteText()}
        onNoteChange={(next) => noteText.set(next)}
        noteRef={(el) => { noteInputRef = el; }}
        iconActionCount={iconActionCount()}
        onIconAction={() => iconActionCount.set(iconActionCount() + 1)}
      />

      <TypographyText testID="d5-cache-summary" class="text-xs text-muted-foreground">
        {cacheStats()}
      </TypographyText>
      <TypographyText testID="d5-tokens-summary" class="text-xs text-foreground">
        {`Tokens:brand=${brand()}|up=${colorToken("fin-up", "none")}|down=${colorToken("fin-down", "none")}|ai=${colorToken("ai-narrative", "none")}|rule=${colorToken("ai-narrative-rule", "none")}|sans=${fonts.sans.includes("Inter")}|mono=${fonts.mono.includes("JetBrains Mono")}`}
      </TypographyText>
      <TypographyText testID="d5-state-summary" class="text-xs text-foreground">
        {`Values:root=${rootText()}|typo=${noteText()}|focus=${focusState()}|primary=${String(token("primary") ?? "none")}`}
      </TypographyText>
    </View>
  );
}

mount(Fixture);
