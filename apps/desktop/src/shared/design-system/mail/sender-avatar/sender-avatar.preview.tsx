// design-ref: inbox-row, message-header | sender-avatar.tsx variants: every tag hue, three sizes, name or address only
import { ThemePair } from "../theme-pair";
import { SenderAvatar, type SenderAvatarSize } from "./sender-avatar";

// One sender per tag hue (checked in sender-avatar.test.tsx).
export const demoSenders = [
  { name: "Hedy Lamarr", email: "hedy@example.com" },
  { name: "Linus Torvalds", email: "linus@example.com" },
  { name: "Ada Lovelace", email: "ada@example.com" },
  { name: "Dennis Ritchie", email: "dennis@example.com" },
  { name: "Ken Thompson", email: "ken@example.com" },
  { name: "Priya Raman", email: "priya@example.com" },
  { name: "Alan Turing", email: "alan@example.com" },
  { name: "Margaret Hamilton", email: "margaret@example.com" },
];

const sizes: SenderAvatarSize[] = ["xs", "sm", "md"];

export function SenderAvatarPreview() {
  return (
    <ThemePair>
      {sizes.map((size) => (
        <div key={size} className="flex items-center gap-2">
          <span className="w-8 text-xs text-text-muted">{size}</span>
          {demoSenders.map((sender) => (
            <SenderAvatar key={sender.email} {...sender} size={size} />
          ))}
        </div>
      ))}
      <div className="flex items-center gap-2">
        <span className="w-8 text-xs text-text-muted">email</span>
        <SenderAvatar email="noreply@example.com" />
        <span className="text-sm text-text-muted">no display name: the address's first letter</span>
      </div>
    </ThemePair>
  );
}
