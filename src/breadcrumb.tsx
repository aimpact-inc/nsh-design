import { Breadcrumb as NativeBreadcrumb } from "nsh-design/native";

export interface BreadcrumbProps {
  /** The path from the root to the current page, which is the last item. */
  items: string[];
  /** What screen readers call the navigation (default "Breadcrumb"). */
  accessibilityLabel?: string;
  testID?: string;
  class?: string;
  /** A link was pressed: its index in `items` (never the current page's). */
  onSelect?: (index: number) => void;
}

/** shadcn/ui's Breadcrumb as one control: muted links between chevrons, the last item the current page. */
export function Breadcrumb(props: BreadcrumbProps) {
  return (
    <NativeBreadcrumb
      testID={props.testID}
      class={props.class}
      items={props.items}
      accessibilityLabel={props.accessibilityLabel}
      onSelect={(e) => props.onSelect?.(e.index)}
    />
  );
}
