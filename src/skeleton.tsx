// Adapted for NSH Design from byok-sdk and repo-harness. See NOTICE.
import { type ViewRef } from "nsh";
import { Skeleton as NativeSkeleton } from "nsh-design/native";

export interface SkeletonProps {
  class?: string;
  testID?: string;
  ref?: ViewRef | ((node: ViewRef) => void);
}

/** shadcn/ui's Skeleton: an `accent` block pulsing while content loads (still under reduced motion). */
export function Skeleton(props: SkeletonProps) {
  return <NativeSkeleton testID={props.testID} class={props.class} ref={props.ref} />;
}
