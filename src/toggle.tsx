// Adapted for NSH Design from byok-sdk and repo-harness. See NOTICE.
import { context, signal, type JSX, type ViewRef } from "nsh";
import {
  Recipes,
  Toggle as NativeToggle,
  ToggleGroup as NativeToggleGroup,
} from "nsh-design/native";
import { Foreground, renderContent } from "./utils.tsx";

export type ToggleVariant = "default" | "outline";
export type ToggleSize = "default" | "sm" | "lg";
export type ToggleGroupMode = "single" | "multiple";

const ToggleGroupValuesContext = /* @__PURE__ */ context<(() => readonly string[]) | null>(null);

function normalizeValues(value: string | readonly string[] | null | undefined): string[] {
  if (value === null || value === undefined) return [];
  if (typeof value === "string") return value.length > 0 ? [value] : [];
  return [...value];
}

export interface ToggleProps {
  pressed?: boolean;
  defaultPressed?: boolean;
  onPressedChange?: (pressed: boolean) => void;
  /** Optional value when participating in a managed `ToggleGroup` (`single` or `multiple`). */
  value?: string;
  variant?: ToggleVariant;
  size?: ToggleSize;
  disabled?: boolean;
  accessibilityLabel?: string;
  testID?: string;
  class?: string;
  ref?: ViewRef | ((node: ViewRef) => void);
  children?: JSX.Element;
}

/** shadcn/ui's Toggle on `nsh/base`'s: a two-state button, `accent` while on. */
export function Toggle(props: ToggleProps) {
  const controlled = "pressed" in props;
  const groupValues = ToggleGroupValuesContext();
  const localPressed = signal(Boolean(props.defaultPressed));
  const isPressed = () => {
    if (controlled) return Boolean(props.pressed);
    if (groupValues && props.value) {
      return groupValues().includes(props.value);
    }
    return localPressed();
  };

  const foreground = () => Recipes.toggleForeground(isPressed());
  const labelClass = () => Recipes.toggleText(isPressed());
  const handleChange = (e: { pressed: boolean }) => {
    if (!controlled) localPressed.set(e.pressed);
    props.onPressedChange?.(e.pressed);
  };

  if (controlled) {
    return (
      <NativeToggle
        testID={props.testID}
        class={props.class}
        ref={props.ref}
        pressed={Boolean(props.pressed)}
        value={props.value}
        variant={props.variant}
        size={props.size}
        disabled={Boolean(props.disabled)}
        accessibilityLabel={props.accessibilityLabel}
        onPressedChange={handleChange}
      >
        <Foreground.Provider value={foreground}>
          {() => renderContent(props.children, labelClass())}
        </Foreground.Provider>
      </NativeToggle>
    );
  }

  return (
    <NativeToggle
      testID={props.testID}
      class={props.class}
      ref={props.ref}
      defaultPressed={Boolean(props.defaultPressed)}
      value={props.value}
      variant={props.variant}
      size={props.size}
      disabled={Boolean(props.disabled)}
      accessibilityLabel={props.accessibilityLabel}
      onPressedChange={handleChange}
    >
      <Foreground.Provider value={foreground}>
        {() => renderContent(props.children, labelClass())}
      </Foreground.Provider>
    </NativeToggle>
  );
}

interface ToggleGroupBaseProps {
  axis?: "horizontal" | "vertical";
  disabled?: boolean;
  variant?: ToggleVariant;
  size?: ToggleSize;
  accessibilityLabel?: string;
  testID?: string;
  class?: string;
  ref?: ViewRef | ((node: ViewRef) => void);
  children?: JSX.Element;
}

export interface ToggleGroupSingleProps extends ToggleGroupBaseProps {
  type?: "single";
  value?: string | null;
  defaultValue?: string | null;
  onValueChange?: (value: string) => void;
}

export interface ToggleGroupMultipleProps extends ToggleGroupBaseProps {
  type: "multiple";
  value?: readonly string[] | null;
  defaultValue?: readonly string[] | null;
  onValueChange?: (value: string[]) => void;
}

export type ToggleGroupProps = ToggleGroupSingleProps | ToggleGroupMultipleProps;

/** Toggles in one toolbar (shadcn/ui's ToggleGroup): single/multiple selection and roving arrow keys. */
export function ToggleGroup(props: ToggleGroupProps) {
  const controlled = "value" in props;
  const localValues = signal<string[]>(normalizeValues(props.defaultValue));
  const currentValues = () => (controlled ? normalizeValues(props.value) : localValues());

  const handleChange = (e: { value: string[] }) => {
    if (!controlled) localValues.set(e.value);
    if (props.type === "multiple") {
      props.onValueChange?.(e.value);
    } else {
      props.onValueChange?.(e.value[0] ?? "");
    }
  };

  if (controlled) {
    return (
      <ToggleGroupValuesContext.Provider value={currentValues}>
        <NativeToggleGroup
          testID={props.testID}
          class={props.class}
          ref={props.ref}
          type={props.type ?? "single"}
          value={
            props.value === undefined || props.value === null
              ? null
              : typeof props.value === "string"
                ? props.value
                : [...props.value]
          }
          axis={props.axis}
          disabled={Boolean(props.disabled)}
          variant={props.variant}
          size={props.size}
          accessibilityLabel={props.accessibilityLabel}
          onValueChange={handleChange}
        >
          {props.children}
        </NativeToggleGroup>
      </ToggleGroupValuesContext.Provider>
    );
  }

  const defaultValue = props.defaultValue === undefined || props.defaultValue === null
    ? undefined
    : typeof props.defaultValue === "string"
      ? props.defaultValue
      : [...props.defaultValue];

  return (
    <ToggleGroupValuesContext.Provider value={currentValues}>
      <NativeToggleGroup
        testID={props.testID}
        class={props.class}
        ref={props.ref}
        type={props.type ?? "single"}
        defaultValue={defaultValue}
        axis={props.axis}
        disabled={Boolean(props.disabled)}
        variant={props.variant}
        size={props.size}
        accessibilityLabel={props.accessibilityLabel}
        onValueChange={handleChange}
      >
        {props.children}
      </NativeToggleGroup>
    </ToggleGroupValuesContext.Provider>
  );
}
