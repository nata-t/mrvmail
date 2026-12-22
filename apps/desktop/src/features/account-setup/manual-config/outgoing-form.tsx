// design-ref: account-connect, settings-row | U10 figma-export/contact-sales-page; server-fields.tsx for the outgoing side
import { ServerFields, type ServerFieldsProps } from "./server-fields";

const OUTGOING_AUTH = [
  ["password", "Normal password"],
  ["cram-md5", "Encrypted password"],
  ["none", "No authentication"],
] as const;

/** The SMTP server (`email-manual-outgoing-form.mjs`); it may need no sign-in. */
export function OutgoingForm(props: Omit<ServerFieldsProps, "side" | "title" | "authOptions">) {
  return (
    <ServerFields
      side="outgoing"
      title="Outgoing server (SMTP)"
      authOptions={OUTGOING_AUTH}
      {...props}
    />
  );
}
