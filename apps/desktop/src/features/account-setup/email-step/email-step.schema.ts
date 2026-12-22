import { z } from "zod";

// What the email step accepts before the core is asked (`views/email.mjs`
// checks the name and the address before "Continue" enables).
export const emailStepSchema = z.object({
  realName: z.string().trim().min(1, "Enter the name people see when you write"),
  email: z
    .string()
    .trim()
    .regex(/^[^@\s]+@[^@\s]+\.[^@\s]+$/, "Enter an address like name@example.com"),
});

export type EmailStepValues = z.infer<typeof emailStepSchema>;
