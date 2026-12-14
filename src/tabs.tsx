// Adapted for NSH Design from byok-sdk and repo-harness. See NOTICE.
import { context, type JSX, type ViewRef } from "nsh";
import {
  Recipes,
  Tabs as NativeTabs,
  TabsContent as NativeTabsContent,
  TabsList as NativeTabsList,
  TabsTrigger as NativeTabsTrigger,
} from "nsh-design/native";
import { Foreground, renderContent } from "./utils.tsx";

/**
 * `default`: shadcn/ui's segmented list (a `muted` track, the chosen tab a raised `background` thumb sliding between
 * them). `line`: shadcn/ui's underline tabs. `chips`: the same track without its fill for a panel's tab strip.
 */
export type TabsListVariant = "default" | "line" | "chips";

interface TabsState {
  value: () => string | undefined;
  select: (value: string) => void;
}

const TabsContext = /* @__PURE__ */ context<TabsState>({ value: () => undefined, select: () => {} });
const ListVariant = /* @__PURE__ */ context<() => TabsListVariant>(() => "default");

export interface TabsProps {
  value: string | undefined;
  onValueChange: (value: string) => void;
  testID?: string;
  class?: string;
  children?: JSX.Element;
}

/** shadcn/ui's Tabs: the chosen tab's `value`; holds a `TabsList` and the `TabsContent` of each tab. */
export function Tabs(props: TabsProps) {
  const select = (next: string) => {
    if (props.value === next) return;
    props.onValueChange(next);
  };
  return (
    <TabsContext.Provider value={{ value: () => props.value, select }}>
      <NativeTabs
        testID={props.testID}
        value={props.value ?? null}
        onValueChange={(e) => select(e.value)}
        class={props.class}
      >
        {props.children}
      </NativeTabs>
    </TabsContext.Provider>
  );
}

export interface TabsListProps {
  variant?: TabsListVariant;
  accessibilityLabel?: string;
  testID?: string;
  /** Layout only (`w-full` makes the tabs share the width). */
  class?: string;
  children?: JSX.Element;
}

/** The row of `TabsTrigger`s on `nsh/base`'s `Tabs` (a WAI-ARIA tab list: arrows move, the indicator slides). */
export function TabsList(props: TabsListProps) {
  const variant = () => props.variant ?? "default";
  return (
    <ListVariant.Provider value={variant}>
      <NativeTabsList
        testID={props.testID}
        variant={variant()}
        accessibilityLabel={props.accessibilityLabel}
        class={props.class}
      >
        {props.children}
      </NativeTabsList>
    </ListVariant.Provider>
  );
}

export interface TabsTriggerProps {
  value: string;
  disabled?: boolean;
  accessibilityLabel?: string;
  testID?: string;
  ref?: ViewRef | ((node: ViewRef) => void);
  /** Size and spacing over the variant's (shadcn/ui's `className`): room for a close button, a maximum width. */
  class?: string;
  /** Text on one line, optionally with a Lucide `Icon` and a count `Badge`. */
  children?: JSX.Element;
}

export function TabsTrigger(props: TabsTriggerProps) {
  const tabs = TabsContext();
  const variant = ListVariant();
  const selected = () => tabs.value() === props.value;
  const color = () => Recipes.tabsTriggerForeground(selected());
  return (
    <NativeTabsTrigger
      testID={props.testID}
      ref={props.ref}
      value={props.value}
      selected={selected()}
      variant={variant()}
      disabled={Boolean(props.disabled)}
      accessibilityLabel={props.accessibilityLabel}
      class={props.class}
    >
      <Foreground.Provider value={color}>
        {/* A function, so the label's color follows the selection. */}
        {() => renderContent(props.children, Recipes.tabsTriggerText(selected()))}
      </Foreground.Provider>
    </NativeTabsTrigger>
  );
}

export interface TabsContentProps {
  value: string;
  testID?: string;
  class?: string;
  children?: JSX.Element;
}

/** A tab's panel: shown while its tab is chosen. */
export function TabsContent(props: TabsContentProps) {
  const tabs = TabsContext();
  return (
    <If when={tabs.value() === props.value}>
      <NativeTabsContent value={props.value} active={true} testID={props.testID} class={props.class}>
        {props.children}
      </NativeTabsContent>
    </If>
  );
}
