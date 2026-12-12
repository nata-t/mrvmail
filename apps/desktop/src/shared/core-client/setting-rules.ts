import type { CoreError } from "./core-error";
import type { JsonValue } from "./transport";

/** The core's key rule (`SettingKey::parse` in mrv-core), mirrored for the mock. */
const KEY_PATTERN = /^[a-z][a-z0-9_]*(\.[a-z0-9_]+)*$/;
const MAX_KEY_BYTES = 128;
/** The core's value limit (`MAX_SETTING_BYTES`): 256 KiB of JSON. */
export const MAX_SETTING_BYTES = 256 * 1024;

const encoder = new TextEncoder();

/** What the core would answer for a bad key or value, or `null` if it's fine. */
export function checkSetting(key: string, value?: JsonValue): CoreError | null {
  if (encoder.encode(key).length > MAX_KEY_BYTES || !KEY_PATTERN.test(key)) {
    return { kind: "InvalidInput", message: `\`${key}\` is not a valid setting key` };
  }
  const bytes = value === undefined ? 0 : encoder.encode(JSON.stringify(value)).length;
  if (bytes > MAX_SETTING_BYTES) {
    return {
      kind: "InvalidInput",
      message: `the value for setting \`${key}\` is ${String(bytes)} bytes, over the 256 KiB limit`,
    };
  }
  return null;
}
