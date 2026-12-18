import { type JSX } from "nsh";
import { Carousel as NativeCarousel, CarouselItem as NativeCarouselItem } from "nsh-design/native";

export interface CarouselProps {
  /** The slide shown, from 0. Omit it to let the carousel keep its own from `defaultIndex`. */
  index?: number;
  defaultIndex?: number;
  /** Past the last slide comes the first; read when the carousel is made. */
  loop?: boolean;
  /** Previous / next buttons over the viewport's edges (default true). */
  showControls?: boolean;
  /** The dots under the viewport (default true). */
  showIndicators?: boolean;
  /** What screen readers call the carousel: what its slides are (default "Carousel"). */
  accessibilityLabel?: string;
  testID?: string;
  class?: string;
  /** The `CarouselItem`s. */
  children?: JSX.Element;
  /** A swipe came to rest, a button, a dot or an arrow key: the new slide. */
  onIndexChange?: (index: number) => void;
}

/** shadcn/ui's Carousel on `nsh/base`'s: full-width slides that snap, round previous / next buttons and dots, arrow keys; animated unless reduced motion. */
export function Carousel(props: CarouselProps) {
  return (
    <NativeCarousel
      testID={props.testID}
      class={props.class}
      index={props.index}
      defaultIndex={props.defaultIndex ?? 0}
      looping={Boolean(props.loop)}
      showControls={props.showControls ?? true}
      showIndicators={props.showIndicators ?? true}
      accessibilityLabel={props.accessibilityLabel}
      onChange={(e) => props.onIndexChange?.(e.index)}
    >
      {props.children}
    </NativeCarousel>
  );
}

export interface CarouselItemProps {
  /** What the slide shows, after "Slide i of n" for screen readers ("Ocean view"). */
  accessibilityLabel?: string;
  testID?: string;
  class?: string;
  children?: JSX.Element;
}

/** One slide of a `Carousel`: its full width, "Slide i of n" for screen readers. */
export function CarouselItem(props: CarouselItemProps) {
  return (
    <NativeCarouselItem testID={props.testID} class={props.class} accessibilityLabel={props.accessibilityLabel}>
      {props.children}
    </NativeCarouselItem>
  );
}
