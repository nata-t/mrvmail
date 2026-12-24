import { z } from "zod";

// What the email step accepts before the core is asked (`views/email.mjs`
// checks the name and the address before "Continue" enables). The domain is
// whole labels, as the browser's type="email" check wants: no trailing dot,
// which the lookup would accept but the login name would then carry.

const LABEL = String.raw`[\p{L}\p{N}](?:[\p{L}\p{N}-]*[\p{L}\p{N}])?`;
const ADDRESS = new RegExp(String.raw`^[^@\s]+@(?:${LABEL}\.)+${LABEL}$`, "u");
export const emailStepSchema = z.object({
  realName: z.string().trim().min(1, "Enter the name people see when you write"),
  email: z.string().trim().regex(ADDRESS, "Enter an address like name@example.com"),
});

export type EmailStepValues = z.infer<typeof emailStepSchema>;
