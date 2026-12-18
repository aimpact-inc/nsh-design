import { Command as NativeCommand, CommandDialog as NativeCommandDialog, type CommandItem } from "nsh-design/native";

export type { CommandItem };

export interface CommandProps {
  /** The commands in order; adjacent items with the same `group` show under one heading. */
  items: CommandItem[];
  /** The query. Omit it to let the search field keep its own. */
  query?: string;
  defaultQuery?: string;
  /** Default "Type a command or search…". */
  placeholder?: string;
  /** Default "No results found.". */
  emptyText?: string;
  autoFocus?: boolean;
  /** A search is under way: the empty state waits. */
  loading?: boolean;
  /** What screen readers call the list and the search field (default "Commands"). */
  accessibilityLabel?: string;
  testID?: string;
  class?: string;
  onSelect?: (id: string) => void;
  onQueryChange?: (query: string) => void;
  /** Escape with an empty query. */
  onCancel?: () => void;
}

/** gpui-kit's command palette on `nsh/base`'s Command: a search bar with a search icon over grouped rows with their shortcuts in `Kbd`s. */
export function Command(props: CommandProps) {
  return (
    <NativeCommand
      testID={props.testID}
      class={props.class}
      items={props.items}
      query={props.query}
      defaultQuery={props.defaultQuery}
      placeholder={props.placeholder}
      emptyText={props.emptyText}
      autoFocus={Boolean(props.autoFocus)}
      loading={Boolean(props.loading)}
      accessibilityLabel={props.accessibilityLabel}
      onSelect={(e) => props.onSelect?.(e.id)}
      onQueryChange={(e) => props.onQueryChange?.(e.query)}
      onCancel={() => props.onCancel?.()}
    />
  );
}

export interface CommandDialogProps {
  open: boolean;
  /** Escape, the backdrop or a choice asks to close it. */
  onOpenChange: (open: boolean) => void;
  items: CommandItem[];
  placeholder?: string;
  emptyText?: string;
  /** What screen readers call the dialog (default "Command palette"). */
  accessibilityLabel?: string;
  /** On the dialog. */
  testID?: string;
  /** A choice: the dialog asks to close too. */
  onSelect?: (id: string) => void;
}

/** The `Command` palette in `Dialog`'s styling: its search field takes the focus as it opens. */
export function CommandDialog(props: CommandDialogProps) {
  return (
    <NativeCommandDialog
      open={props.open}
      dialogTestId={props.testID}
      items={props.items}
      placeholder={props.placeholder}
      emptyText={props.emptyText}
      accessibilityLabel={props.accessibilityLabel}
      onSelect={(e) => props.onSelect?.(e.id)}
      onOpenChange={(e) => props.onOpenChange(e.open)}
    />
  );
}
