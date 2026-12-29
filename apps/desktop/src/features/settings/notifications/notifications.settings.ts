import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useCallback } from "react";
import { z } from "zod";

import { settingsKeys, useSetting, useTransport, type SettingScope } from "@/shared/core-client";

/** The app-wide notification switches (`mail.biff.show_alert`, `mail.biff.alert.*`, `mail.biff.play_sound`), all on by default. */
export const ALERT_SWITCHES = [
  {
    key: "notifications.show_alert",
    label: "Show notifications",
    description: "A desktop notification when new mail arrives.",
  },
  {
    key: "notifications.show_sender",
    label: "Show the sender",
    description: "Who the newest message is from.",
  },
  {
    key: "notifications.show_subject",
    label: "Show the subject",
    description: "The newest message's subject.",
  },
  {
    key: "notifications.show_preview",
    label: "Show a preview",
    description: "The first words of the newest message.",
  },
  {
    key: "notifications.play_sound",
    label: "Play a sound",
    description: "Your desktop's new-mail sound; quiet in Do Not Disturb.",
  },
] as const;

const flag = z.boolean();

/** One app-wide switch, on unless turned off. */
export function useAlertSwitch(key: string): readonly [boolean, (on: boolean) => void] {
  const [on, setOn] = useSetting(key, flag, true);
  return [on, setOn] as const;
}

// ANCHOR: use_account_notify
/** `biff.notify` in `account:<id>`: whether this account's mail notifies (on by default). */
export function useAccountNotify(account: number): readonly [boolean, (on: boolean) => void] {
  const transport = useTransport();
  const queryClient = useQueryClient();
  // The lint rule wants String() in templates; the type wants a number there.
  const scope = `account:${String(account)}` as SettingScope;
  const queryKey = settingsKeys.value(scope, "biff.notify");
  const query = useQuery({ queryKey, queryFn: () => transport.settingsGet(scope, "biff.notify") });
  const set = useCallback(
    (on: boolean) => {
      queryClient.setQueryData(queryKey, on);
      void transport
        .settingsSet(scope, "biff.notify", on)
        .catch(() => queryClient.invalidateQueries({ queryKey }));
    },
    [queryClient, queryKey, scope, transport],
  );
  return [query.data !== false, set] as const;
}
// ANCHOR_END: use_account_notify
