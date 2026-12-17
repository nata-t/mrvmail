// design-ref: remote-content-banner, dropdown-menu | remote-content-banner__feature-cards__light__01 (Wikis feature card: warm --surface-sunken fill, no border, accent icon, semibold 14 title, muted 14 text); remote-content-banner__card-with-pill__light__01 (outlined pill for the count); U21 (duotone U1 icon for banners); dropdown-menu__open__dark__01 for the menu
import type { RemoteScope, RemoteSummary } from "@/shared/core-client";
import { useReaderInset } from "../reader-inset";
import {
  Button,
  cn,
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
  Icon,
  IconButton,
} from "@/shared/design-system";

export interface RemoteContentBannerProps {
  remote: RemoteSummary;
  onAllow: (scope: RemoteScope) => void;
}

// ANCHOR: remote_content_banner
/** "Remote content blocked (12 items)", with Show once and a menu to always allow. */
export function RemoteContentBanner({ remote, onAllow }: RemoteContentBannerProps) {
  const inset = useReaderInset();
  if (!remote.blocked) return null;
  const items = remote.count === 1 ? "1 item" : `${String(remote.count)} items`;
  return (
    <div
      role="status"
      aria-label="Remote content blocked"
      className={cn(
        "mb-4 flex items-center gap-3 rounded-md bg-surface-sunken px-4 py-3 text-sm",
        inset.mx,
      )}
    >
      <Icon name="lock" style="duotone" size="md" className="shrink-0 text-danger" />
      <div className="min-w-0 flex-1">
        <p className="font-semibold text-text-primary">
          Remote content blocked{" "}
          <span className="ml-1 rounded-full border border-border-strong px-2 py-px text-xs font-normal text-text-muted">
            {items}
          </span>
        </p>
        <p className="text-text-muted">
          Images and other content from the web are hidden, so the sender can't tell you read this.
        </p>
      </div>
      <Button
        variant="secondary"
        size="sm"
        onClick={() => {
          onAllow("once");
        }}
      >
        Show once
      </Button>
      <AllowMenu remote={remote} onAllow={onAllow} />
    </div>
  );
}
// ANCHOR_END: remote_content_banner

function AllowMenu({ remote, onAllow }: RemoteContentBannerProps) {
  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild>
        <IconButton icon="chevron-down" label="More remote content choices" size="sm" />
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end" className="w-72">
        {remote.sender && (
          <DropdownMenuItem
            onSelect={() => {
              onAllow("sender");
            }}
          >
            Always for {remote.sender}
          </DropdownMenuItem>
        )}
        {remote.domain && (
          <DropdownMenuItem
            onSelect={() => {
              onAllow("domain");
            }}
          >
            Always for @{remote.domain}
          </DropdownMenuItem>
        )}
        <DropdownMenuSeparator />
        <DropdownMenuLabel>Blocked from</DropdownMenuLabel>
        {remote.hosts.map((host) => (
          <DropdownMenuItem key={host} disabled>
            {host}
          </DropdownMenuItem>
        ))}
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
