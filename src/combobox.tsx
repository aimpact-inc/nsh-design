import { type ViewRef } from "nsh";
import { Combobox as NativeCombobox, type SelectItem } from "nsh-design/native";

export interface ComboboxProps {
  /** The items in order; adjacent items with the same `group` show under one header. */
  items: SelectItem[];
  /** The chosen values (one at most without `multiple`). Omit it to let the combobox keep its own. */
  value?: string[];
  defaultValue?: string[];
  /** A choice toggles its item and the list stays open. */
  multiple?: boolean;
  /** Shown in the empty input (default "Search…"). */
  placeholder?: string;
  /** Shown when nothing matches (default "No results."). */
  emptyText?: string;
  clearable?: boolean;
  size?: "default" | "sm";
  invalid?: boolean;
  disabled?: boolean;
  accessibilityLabel?: string;
  accessibilityDescribedBy?: ViewRef | null;
  /** On the input, with `<testID>-clear` and `<testID>-chevron` on its buttons. */
  testID?: string;
  class?: string;
  onChange?: (value: string[]) => void;
  onQueryChange?: (query: string) => void;
  onOpenChange?: (open: boolean) => void;
}

/** gpui-kit's searchable select on `nsh/base`'s Combobox: an input in `Input`'s frame with a chevron, and `Select`'s list, filtered as the user types, in a popover. */
export function Combobox(props: ComboboxProps) {
  return (
    <NativeCombobox
      class={props.class}
      inputTestId={props.testID}
      items={props.items}
      value={props.value}
      defaultValue={props.defaultValue ?? []}
      multiple={Boolean(props.multiple)}
      placeholder={props.placeholder}
      emptyText={props.emptyText}
      clearable={Boolean(props.clearable)}
      size={props.size ?? "default"}
      invalid={Boolean(props.invalid)}
      disabled={Boolean(props.disabled)}
      accessibilityLabel={props.accessibilityLabel}
      accessibilityDescribedBy={props.accessibilityDescribedBy}
      onChange={(e) => props.onChange?.(e.value)}
      onQueryChange={(e) => props.onQueryChange?.(e.query)}
      onOpenChange={(e) => props.onOpenChange?.(e.open)}
    />
  );
}
