// design-ref: inbox-row, message-header | no capture shows sender avatars (missing-reference): the account avatar circle (reader-split__selected__light__01) filled from the label-pill palette (tags.css)
import { cn } from "../../cn";
import { Avatar, AvatarFallback, AvatarImage } from "../../primitives/avatar";
import type { TagHue } from "../../tokens/tokens.tags";
import { hueFor, initialsFor } from "./sender-avatar.logic";

// Literal classes, so Tailwind sees every one.
const hueClasses: Record<TagHue, string> = {
  gray: "bg-tag-gray text-tag-gray-text",
  brown: "bg-tag-brown text-tag-brown-text",
  orange: "bg-tag-orange text-tag-orange-text",
  yellow: "bg-tag-yellow text-tag-yellow-text",
  green: "bg-tag-green text-tag-green-text",
  blue: "bg-tag-blue text-tag-blue-text",
  pink: "bg-tag-pink text-tag-pink-text",
  red: "bg-tag-red text-tag-red-text",
};

export type SenderAvatarSize = "xs" | "sm" | "md";

export interface SenderAvatarProps {
  email: string;
  name?: string;
  /** A picture for the sender; the initials show until it loads, or if it fails. */
  src?: string;
  size?: SenderAvatarSize;
  className?: string;
}

/** A sender's initials on a color derived from their address (16, 20 or 24). */
export function SenderAvatar({ email, name, src, size = "sm", className }: SenderAvatarProps) {
  const hue = hueFor(email);
  return (
    <Avatar
      size={size}
      data-slot="sender-avatar"
      data-hue={hue}
      className={cn(hueClasses[hue], className)}
    >
      {src && <AvatarImage src={src} alt="" />}
      <AvatarFallback aria-hidden>{initialsFor(name, email, size === "xs" ? 1 : 2)}</AvatarFallback>
    </Avatar>
  );
}
