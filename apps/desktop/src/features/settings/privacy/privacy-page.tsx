// design-ref: settings-row, settings-modal | U9/U11 Enterprise security sections (a short explanation over a list of controls); settings-row (14px label, 12px muted description, control on the right, --divider between rows); U5 document column
import { useQuery, useQueryClient } from "@tanstack/react-query";

import { useTransport, type RemotePermissionView } from "@/shared/core-client";
import { Button } from "@/shared/design-system";

import { SettingsRow } from "../settings-page/settings-row";
import { privacyKeys } from "./privacy.queries";

// ANCHOR: privacy_page
/** Senders and domains allowed to load remote content, each with Remove. */
export function PrivacyPage() {
  const transport = useTransport();
  const queryClient = useQueryClient();
  const permissions = useQuery({
    queryKey: privacyKeys.remotePermissions(),
    queryFn: () => transport.listRemotePermissions(),
  });
  const remove = (pattern: string) => {
    void transport
      .removeRemotePermission(pattern)
      .then(() => queryClient.invalidateQueries({ queryKey: privacyKeys.all }));
  };
  const rows = permissions.data ?? [];
  return (
    <section aria-labelledby="remote-content-heading" className="flex flex-col gap-2">
      <h2 id="remote-content-heading" className="text-base font-semibold text-text-primary">
        Remote content
      </h2>
      <p className="text-sm text-text-secondary">
        Messages can't load images or other content from the web unless you allow it. These senders
        and domains are allowed.
      </p>
      {rows.length === 0 ? (
        <p className="py-4 text-sm text-text-muted">
          No senders yet. Choose "Always for …" in a message's banner to add one.
        </p>
      ) : (
        <div>
          {rows.map((row) => (
            <PermissionRow key={row.pattern} permission={row} onRemove={remove} />
          ))}
        </div>
      )}
    </section>
  );
}
// ANCHOR_END: privacy_page

function PermissionRow({
  permission,
  onRemove,
}: {
  permission: RemotePermissionView;
  onRemove: (pattern: string) => void;
}) {
  const what = permission.pattern.startsWith("@") ? "Every sender at this domain" : "This sender";
  return (
    <SettingsRow
      label={permission.pattern}
      description={`${what} ${permission.allowed ? "may" : "may not"} load remote content`}
      control={() => (
        <Button
          variant="secondary"
          size="sm"
          aria-label={`Remove ${permission.pattern}`}
          onClick={() => {
            onRemove(permission.pattern);
          }}
        >
          Remove
        </Button>
      )}
    />
  );
}
