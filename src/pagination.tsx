import { type JSX } from "nsh";
import { Pagination as NativePagination } from "nsh-design/native";

export interface PaginationProps {
  /** The current page, from 1. */
  page: number;
  totalPages: number;
  /** The most page buttons at once, the first and last included (at least 5; default 7). */
  visiblePages?: number;
  /** Only Previous, the children and Next: a pager for a narrow screen. */
  compact?: boolean;
  disabled?: boolean;
  /** What screen readers call the navigation: what it pages through. */
  accessibilityLabel?: string;
  previousLabel?: string;
  nextLabel?: string;
  testID?: string;
  class?: string;
  /** After the pages, before Next: "3 of 12" while `compact`. */
  children?: JSX.Element;
  onPageChange?: (page: number) => void;
}

/** shadcn/ui's Pagination on `nsh/base`'s: 32 pt ghost pages, the current one outlined, chevrons and ellipses. */
export function Pagination(props: PaginationProps) {
  return (
    <NativePagination
      testID={props.testID}
      class={props.class}
      page={props.page}
      totalPages={props.totalPages}
      visiblePages={props.visiblePages ?? 7}
      compact={Boolean(props.compact)}
      disabled={Boolean(props.disabled)}
      accessibilityLabel={props.accessibilityLabel}
      previousAccessibilityLabel={props.previousLabel}
      nextAccessibilityLabel={props.nextLabel}
      onChange={(e) => props.onPageChange?.(e.page)}
    >
      {props.children}
    </NativePagination>
  );
}
