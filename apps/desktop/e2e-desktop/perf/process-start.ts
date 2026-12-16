import { execSync } from "node:child_process";
import { readFileSync } from "node:fs";

/** Linux counts process start times in clock ticks since boot. */
const TICKS_PER_SECOND = Number(execSync("getconf CLK_TCK").toString().trim()) || 100;

/** The newest process named `name`, or undefined. */
export function newestPid(name: string): number | undefined {
  try {
    return Number(execSync(`pgrep -n -x ${name}`).toString().trim()) || undefined;
  } catch {
    return undefined;
  }
}

// ANCHOR: process_start
/**
 * When process `pid` started, in Unix milliseconds: boot time (`btime` in
 * /proc/stat) plus its start time in ticks since boot (field 22 of
 * /proc/<pid>/stat). Good to 10 ms, the tick length.
 */
export function processStartMs(pid: number): number {
  const boot = /^btime (\d+)$/m.exec(readFileSync("/proc/stat", "utf8"))?.[1];
  const stat = readFileSync(`/proc/${String(pid)}/stat`, "utf8");
  // The command name (field 2) may hold spaces, so count from after its ")".
  const fields = stat.slice(stat.lastIndexOf(")") + 2).split(" ");
  const ticks = Number(fields[19]);
  if (!boot || !Number.isFinite(ticks)) throw new Error(`can't read the start of ${String(pid)}`);
  return Number(boot) * 1000 + (ticks / TICKS_PER_SECOND) * 1000;
}
// ANCHOR_END: process_start
