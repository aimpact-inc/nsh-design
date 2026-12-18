import { ColorPicker as NativeColorPicker, type ColorFormat } from "nsh-design/native";

export type { ColorFormat };

export interface ColorPickerProps {
  /** A CSS color (`"#3b82f6"`). Omit it to let the picker keep its own. */
  value?: string;
  /** Default opaque black. */
  defaultValue?: string;
  /** How the field and `onChange` write the color (default `hex`). */
  format?: ColorFormat;
  /** An alpha slider under the hue's. */
  alpha?: boolean;
  /** The hex field (default true). */
  showField?: boolean;
  /** Preset swatches under the field. */
  presets?: string[];
  disabled?: boolean;
  /** What screen readers call the parts (default "Color"). */
  accessibilityLabel?: string;
  testID?: string;
  class?: string;
  /** As often as it changes during a drag: the color, and the color as `format` writes it. */
  onChange?: (value: string, formatted: string) => void;
  /** Once, as a change ends. */
  onChangeEnd?: (value: string, formatted: string) => void;
}

/** gpui-kit's ColorPicker on `nsh/base`'s parts: a saturation and brightness area, hue (and alpha) sliders, a hex field beside a preview, and preset swatches. */
export function ColorPicker(props: ColorPickerProps) {
  return (
    <NativeColorPicker
      testID={props.testID}
      class={props.class}
      value={props.value}
      defaultValue={props.defaultValue ?? "#000000"}
      format={props.format ?? "hex"}
      alpha={Boolean(props.alpha)}
      showField={props.showField ?? true}
      presets={props.presets ?? []}
      disabled={Boolean(props.disabled)}
      accessibilityLabel={props.accessibilityLabel}
      onChange={(e) => props.onChange?.(e.value, e.formatted)}
      onChangeEnd={(e) => props.onChangeEnd?.(e.value, e.formatted)}
    />
  );
}
