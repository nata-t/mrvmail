import { useCallback } from "react";

import { useTransport } from "@/shared/core-client";
import { commandRegistry, createHandlerSlot, type CommandRegistry } from "@/shared/keyboard";

/** Asks every account to check now; provided by `useCheckMailCommand`. */
const checkMail = createHandlerSlot<() => void>();

// ANCHOR: check_mail_command
/** "Check mail now" (F5, Thunderbird's `key_getNewMessages`): every account polls at once. */
export function registerCheckMailCommands(commands: CommandRegistry = commandRegistry): void {
  commands.register({
    id: "mail.getNewMessages",
    title: "Check mail now",
    group: "Mail",
    keywords: ["get messages", "sync", "refresh", "new mail"],
    run: () => checkMail.get()?.(),
    isEnabled: () => checkMail.get() !== null,
  });
}
// ANCHOR_END: check_mail_command

/** Provides "Check mail now" with the transport; mounted once with the providers. */
export function useCheckMailCommand(): void {
  const transport = useTransport();
  const run = useCallback(() => {
    void transport.syncNowAll().catch(() => undefined);
  }, [transport]);
  checkMail.useProvide(run);
}

/** Renders nothing; keeps "Check mail now" provided while the app runs. */
export function CheckMailCommand() {
  useCheckMailCommand();
  return null;
}
