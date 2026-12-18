import { DescriptionList as NativeDescriptionList } from "nsh-design/native";

export interface DescriptionListItem {
  label: string;
  value: string;
}

export interface DescriptionListProps {
  items: readonly DescriptionListItem[];
  /** Pairs side by side, 1 to 3 (default 1). */
  columns?: 1 | 2 | 3;
  /** `horizontal` (default: the label left of its value) or `vertical` (the label above). */
  layout?: "horizontal" | "vertical";
  /** A rounded border around the list and rules between its pairs. */
  bordered?: boolean;
  testID?: string;
  class?: string;
}

/** Label / value pairs after gpui-kit's description list: muted labels, each pair read as "Label: value". */
export function DescriptionList(props: DescriptionListProps) {
  return (
    <NativeDescriptionList
      testID={props.testID}
      class={props.class}
      items={props.items.map((item) => ({ label: item.label, value: item.value }))}
      columns={props.columns ?? 1}
      layout={props.layout ?? "horizontal"}
      bordered={Boolean(props.bordered)}
    />
  );
}
