import { execSync } from "node:child_process";
import { readdirSync, readFileSync } from "node:fs";

/**
 * The power state during a run: on a laptop, battery and the "balanced"
 * profile cost B4 about 4 fps (bench/B4-attempts.md), so every number carries it.
 */
export function powerState(): { on_ac: boolean | null; profile: string | null } {
  let onAc: boolean | null = null;
  try {
    const supplies = readdirSync("/sys/class/power_supply").filter((n) => /^(AC|ADP)/.test(n));
    const online = supplies.map((n) => readFileSync(`/sys/class/power_supply/${n}/online`, "utf8"));
    if (online.length > 0) onAc = online.some((v) => v.trim() === "1");
  } catch {
    // Not a laptop, or no sysfs.
  }
  let profile: string | null = null;
  try {
    profile = execSync("powerprofilesctl get", { stdio: ["ignore", "pipe", "ignore"] })
      .toString()
      .trim();
  } catch {
    // power-profiles-daemon isn't installed.
  }
  return { on_ac: onAc, profile };
}
