import { z } from "zod";

import type { ServerPatch, ServerView } from "@/shared/core-client";

// A server's fields, checked as Thunderbird's InputSanitizer does (`hostname`,
// `integerRange(1, 65535)`); unlike the setup form, a saved server needs a port.

const HOSTNAME = /^[A-Za-z0-9.-]+$/;

export const serverFormSchema = z.object({
  host: z.string().trim().regex(HOSTNAME, "Enter a host name of letters, digits, dots and dashes"),
  port: z
    .string()
    .trim()
    .refine((port) => /^\d+$/.test(port) && Number(port) >= 1 && Number(port) <= 65535, {
      error: "Enter a port from 1 to 65535",
    }),
  security: z.enum(["tls", "starttls", "none"]),
  auth: z.enum(["password", "cram-md5", "oauth2", "none"]),
  username: z.string().trim(),
});

export type ServerFormValues = z.infer<typeof serverFormSchema>;

/** The form's starting values. */
export function serverFormValues(server: ServerView): ServerFormValues {
  return {
    host: server.host,
    port: String(server.port),
    security: server.security,
    auth: server.auth,
    username: server.username,
  };
}

/** What the core saves from the form. */
export function serverPatch(server: ServerView, values: ServerFormValues): ServerPatch {
  return {
    server_id: server.id,
    host: values.host,
    port: Number(values.port),
    security: values.security,
    auth: values.auth,
    username: values.username,
  };
}

export const SECURITY_OPTIONS = [
  { value: "tls", label: "SSL/TLS" },
  { value: "starttls", label: "STARTTLS" },
  { value: "none", label: "None" },
] as const;

/** `am-server.xhtml`'s sign-in methods that the core speaks. */
export const AUTH_OPTIONS = [
  { value: "password", label: "Normal password" },
  { value: "cram-md5", label: "Encrypted password" },
  { value: "oauth2", label: "OAuth2 (browser sign-in)" },
  { value: "none", label: "No authentication" },
] as const;
