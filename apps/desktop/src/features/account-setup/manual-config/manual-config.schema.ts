import { z } from "zod";

// The manual form's fields, checked as Thunderbird's InputSanitizer does:
// a host name of letters, digits, dots and dashes (`hostname`), a port in
// 1–65535 or empty for "detect" (`integerRange`).

const HOSTNAME = /^[A-Za-z0-9.-]*$/;

export const serverFieldsSchema = z.object({
  host: z.string().trim().regex(HOSTNAME, "Use only letters, digits, dots and dashes"),
  port: z
    .string()
    .trim()
    .refine(
      (port) => port === "" || (/^\d+$/.test(port) && Number(port) >= 1 && Number(port) <= 65535),
      {
        error: "Enter a port from 1 to 65535, or leave it empty to detect it",
      },
    ),
  security: z.enum(["tls", "starttls", "none"]),
  auth: z.enum(["password", "cram-md5", "oauth2", "none"]),
  username: z.string().trim(),
});

export const manualConfigSchema = z.object({
  incoming: serverFieldsSchema,
  outgoing: serverFieldsSchema,
});

export type ServerFieldValues = z.infer<typeof serverFieldsSchema>;
export type ManualConfigValues = z.infer<typeof manualConfigSchema>;
export type ServerSide = keyof ManualConfigValues;
