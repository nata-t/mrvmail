import { z } from "zod";

import { useSetting } from "@/shared/core-client";

/** The System tray switches (10.5.5), all in scope `app`. */
export const TRAY_SWITCHES = {
  /** `mail.biff.show_tray_icon`: on by default. */
  showIcon: { key: "notifications.show_tray_icon", fallback: true },
  /** `mail.closeToTray`: off by default. */
  closeToTray: { key: "general.close_to_tray", fallback: false },
  /** Start at login with only the tray icon: on by default (the user's choice, 2026-12-30). */
  startAtLogin: { key: "general.start_at_login", fallback: true },
} as const;

export type TraySwitch = keyof typeof TRAY_SWITCHES;

const flag = z.boolean();

/** One tray switch, with its default until the user changes it. */
export function useTraySwitch(name: TraySwitch): readonly [boolean, (on: boolean) => void] {
  const { key, fallback } = TRAY_SWITCHES[name];
  const [on, setOn] = useSetting(key, flag, fallback);
  return [on, setOn] as const;
}
