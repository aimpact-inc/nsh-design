import { type JSX } from "nsh";
import { Accordion as NativeAccordion, AccordionItem as NativeAccordionItem } from "nsh-design/native";

export interface AccordionProps {
  /** The open items' values. Omit it to let the accordion keep its own from `defaultValue`. */
  value?: string[];
  defaultValue?: string[];
  /** Several items open at once; without it, opening an item closes the one that was. */
  multiple?: boolean;
  disabled?: boolean;
  testID?: string;
  class?: string;
  /** The `AccordionItem`s. */
  children?: JSX.Element;
  onValueChange?: (value: string[]) => void;
}

/** shadcn/ui's Accordion on `nsh/base`'s: stacked sections under a rule each, a chevron turning as one opens. */
export function Accordion(props: AccordionProps) {
  return (
    <NativeAccordion
      testID={props.testID}
      class={props.class}
      value={props.value}
      defaultValue={props.defaultValue ?? []}
      multiple={Boolean(props.multiple)}
      disabled={Boolean(props.disabled)}
      onChange={(e) => props.onValueChange?.(e.value)}
    >
      {props.children}
    </NativeAccordion>
  );
}

export interface AccordionItemProps {
  /** What identifies the item in the accordion's value (not its title, which is translated). */
  value: string;
  /** The title on the trigger. */
  title: string;
  disabled?: boolean;
  /** Heading level for screen readers (default 3). */
  level?: number;
  testID?: string;
  class?: string;
  /** Shown while the item is open, revealed with a height animation (none under reduced motion). */
  children?: JSX.Element;
}

/** One section of an `Accordion`: its title and chevron, and the content under them. */
export function AccordionItem(props: AccordionItemProps) {
  return (
    <NativeAccordionItem
      testID={props.testID}
      class={props.class}
      value={props.value}
      title={props.title}
      disabled={Boolean(props.disabled)}
      level={props.level ?? 3}
    >
      {props.children}
    </NativeAccordionItem>
  );
}
