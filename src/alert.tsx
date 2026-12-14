// Adapted for NSH Design from byok-sdk and repo-harness. See NOTICE.
import { context, type JSX, type ViewRef } from "nsh";
import {
  Alert as NativeAlert,
  AlertDescription as NativeAlertDescription,
  AlertTitle as NativeAlertTitle,
  Recipes,
} from "nsh-design/native";
import { controlDefaults } from "./controls.ts";
import { type IconName } from "./icon.tsx";
import { renderContent } from "./utils.tsx";

/** shadcn/ui's `default` and `destructive`, plus the kit's `success` and `warning` status tones. */
export type AlertVariant = "default" | "destructive" | "success" | "warning";

const AlertVariantContext = /* @__PURE__ */ context<() => AlertVariant>(() => "default");

export interface AlertProps {
  variant?: AlertVariant;
  /** The leading Lucide icon (by default the variant's: `info`, `circle-alert`, `circle-check`, `triangle-alert`). */
  icon?: IconName;
  /** Announced as it appears (`role="alert"`): for a state that just changed, not a standing note. */
  live?: boolean;
  testID?: string;
  class?: string;
  ref?: ViewRef | ((node: ViewRef) => void);
  /** An `AlertTitle` and an `AlertDescription`. */
  children?: JSX.Element;
}

/** shadcn/ui's Alert: a `card` box with a hairline, an icon of its tone, a title and a description. */
export function Alert(props: AlertProps) {
  const variant = () => props.variant ?? "default";
  return (
    <AlertVariantContext.Provider value={variant}>
      <NativeAlert
        variant={variant()}
        icon={props.icon}
        live={props.live}
        testID={props.testID}
        class={props.class}
        ref={props.ref}
      >
        {props.children}
      </NativeAlert>
    </AlertVariantContext.Provider>
  );
}

/** The title, in the alert's tone (`text-card-foreground` for `default`). */
export function AlertTitle(props: { children: string }) {
  const variant = AlertVariantContext();
  return <NativeAlertTitle variant={variant()}>{props.children}</NativeAlertTitle>;
}

export function AlertDescription(props: { children?: JSX.Element }) {
  const variant = AlertVariantContext();
  const descriptionClass = () =>
    Recipes.alertDescriptionClasses(variant(), controlDefaults().statusColors ?? null);
  return (
    <NativeAlertDescription variant={variant()}>
      {() => renderContent(props.children, descriptionClass())}
    </NativeAlertDescription>
  );
}
