// design-ref: account-connect, settings-row | U10 figma-export/contact-sales-page; server-fields.tsx for the incoming side
import { ServerFields, type ServerFieldsProps } from "./server-fields";

const INCOMING_AUTH = [
  ["password", "Normal password"],
  ["cram-md5", "Encrypted password"],
] as const;

/** The IMAP server (`email-manual-incoming-form.mjs`). TODO(phase-20.5.1): POP3. */
export function IncomingForm(props: Omit<ServerFieldsProps, "side" | "title" | "authOptions">) {
  return (
    <ServerFields
      side="incoming"
      title="Incoming server (IMAP)"
      authOptions={INCOMING_AUTH}
      {...props}
    />
  );
}
