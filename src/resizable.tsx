// Adapted for NSH Design from byok-sdk and repo-harness. See NOTICE.
import { type JSX, type ViewRef } from "nsh";
import {
  ResizableHandle as NativeResizableHandle,
  ResizablePanel as NativeResizablePanel,
  ResizablePanelGroup as NativeResizablePanelGroup,
} from "nsh-design/native";

export type ResizableDirection = "horizontal" | "vertical";

export interface ResizablePanelGroupProps {
  direction?: ResizableDirection;
  disabled?: boolean;
  /** What screen readers call each handle. */
  handleAccessibilityLabel: string;
  handleTestID?: string;
  keyboardStep?: number;
  withHandle?: boolean;
  /** Hides the lines until they are hovered, dragged or focused. */
  quiet?: boolean;
  testID?: string;
  class?: string;
  ref?: ViewRef | ((node: ViewRef) => void);
  onResize?: (sizes: number[]) => void;
  /** `ResizablePanel`s (and optional explicit `ResizableHandle`s). */
  children?: JSX.Element;
}

/**
 * shadcn/ui's ResizablePanelGroup on native Rust: handles between panels are drawn as a 1 pt `border`
 * rule that turns `ring` under the pointer, while dragged, and on keyboard focus, supporting both
 * pointer dragging and keyboard arrow/Home/End resizing.
 */
export function ResizablePanelGroup(props: ResizablePanelGroupProps) {
  return (
    <NativeResizablePanelGroup
      testID={props.testID}
      class={props.class}
      ref={props.ref}
      direction={props.direction ?? "horizontal"}
      disabled={Boolean(props.disabled)}
      handleAccessibilityLabel={props.handleAccessibilityLabel}
      handleTestId={props.handleTestID}
      keyboardStep={props.keyboardStep}
      withHandle={Boolean(props.withHandle)}
      quiet={Boolean(props.quiet)}
      onResize={props.onResize ? (e) => props.onResize?.(e.sizes) : undefined}
    >
      {props.children}
    </NativeResizablePanelGroup>
  );
}

export interface ResizablePanelProps {
  size?: number;
  minSize?: number;
  maxSize?: number;
  fixed?: boolean;
  visible?: boolean;
  testID?: string;
  class?: string;
  ref?: ViewRef | ((node: ViewRef) => void);
  onResize?: (e: { size: number }) => void;
  children?: JSX.Element;
}

export function ResizablePanel(props: ResizablePanelProps) {
  return (
    <NativeResizablePanel
      testID={props.testID}
      class={props.class}
      ref={props.ref}
      size={props.size}
      minSize={props.minSize}
      maxSize={props.maxSize}
      fixed={Boolean(props.fixed)}
      visible={props.visible ?? true}
      onResize={props.onResize}
    >
      {props.children}
    </NativeResizablePanel>
  );
}

export interface ResizableHandleProps {
  direction?: ResizableDirection;
  edge?: "leading" | "trailing";
  withHandle?: boolean;
  disabled?: boolean;
  accessibilityLabel?: string;
  keyboardStep?: number;
  testID?: string;
  class?: string;
  ref?: ViewRef | ((node: ViewRef) => void);
  onDragStart?: () => void;
  onDragMove?: (offset: number) => void;
  onDragEnd?: (offset: number) => void;
  onStep?: (delta: number) => void;
}

export function ResizableHandle(props: ResizableHandleProps) {
  return (
    <NativeResizableHandle
      testID={props.testID}
      class={props.class}
      ref={props.ref}
      direction={props.direction}
      edge={props.edge}
      withHandle={Boolean(props.withHandle)}
      disabled={Boolean(props.disabled)}
      accessibilityLabel={props.accessibilityLabel}
      keyboardStep={props.keyboardStep}
      onDragStart={props.onDragStart}
      onDragMove={props.onDragMove ? (e) => props.onDragMove?.(e.offset) : undefined}
      onDragEnd={props.onDragEnd ? (e) => props.onDragEnd?.(e.offset) : undefined}
      onStep={props.onStep ? (e) => props.onStep?.(e.delta) : undefined}
    />
  );
}
