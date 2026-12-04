import { contrastRatio } from "../../tokens/color-math";

// ANCHOR: readable_text
/**
 * Text for a label with a custom color, as Thunderbird decides it
 * (TagUtils.isColorContrastEnough): black when black reaches AAA (7:1) on
 * the fill, white otherwise.
 */
export function readableTextOn(fill: string): "#000000" | "#ffffff" {
  return contrastRatio(fill, "#000000") >= 7 ? "#000000" : "#ffffff";
}
// ANCHOR_END: readable_text

/** True for a #rrggbb color, the only custom form a label color takes. */
export function isHexColor(value: string): boolean {
  return /^#[0-9a-f]{6}$/i.test(value);
}
