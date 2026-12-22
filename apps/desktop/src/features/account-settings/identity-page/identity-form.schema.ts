import { z } from "zod";

import type { IdentityPatch, IdentityView } from "@/shared/core-client";

// `am-identity-edit.js` `validEmail`: an address is needed; Reply-To may be empty.
const ADDRESS = /^[^@\s]+@[^@\s]+$/;

export const identityFormSchema = z.object({
  name: z.string().trim(),
  email: z.string().trim().regex(ADDRESS, "Enter an email address like name@example.com"),
  replyTo: z
    .string()
    .trim()
    .refine((text) => text === "" || ADDRESS.test(text), {
      error: "Enter an email address, or leave it empty",
    }),
  organization: z.string().trim(),
});

export type IdentityFormValues = z.infer<typeof identityFormSchema>;

export function identityFormValues(identity: IdentityView): IdentityFormValues {
  return {
    name: identity.name,
    email: identity.email,
    replyTo: identity.reply_to,
    organization: identity.organization,
  };
}

export function identityPatch(identity: IdentityView, values: IdentityFormValues): IdentityPatch {
  return {
    identity_id: identity.id,
    name: values.name,
    email: values.email,
    reply_to: values.replyTo,
    organization: values.organization,
  };
}
