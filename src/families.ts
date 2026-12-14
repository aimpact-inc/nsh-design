// Adapted for NSH Design from nsh-dev-ui. See NOTICE.
import { BODY_TRACKING, FONT_FACES, FONT_STACKS, NATIVE_FONTS } from "./generated/themes.ts";

export const faces = FONT_FACES;
export const native = NATIVE_FONTS;
export const fonts = {
  sans: FONT_STACKS.sans,
  mono: FONT_STACKS.mono,
};
export const tracking = BODY_TRACKING;
