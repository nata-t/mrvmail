// design-ref: settings-row, settings-modal | U9/U11 Enterprise security sections (a short explanation over a list of controls); settings-row (14px label, 12px muted description, control on the right, --divider between rows); U5 document column
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { z } from "zod";

import { useSetting, useTransport, type RemotePermissionView } from "@/shared/core-client";
import { Button, Switch } from "@/shared/design-system";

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
        Images and other content from the web can tell a sender when and where you read their
        message. They stay hidden unless you allow them, here for every message or below for one
        sender.
      </p>
      <LoadAllRow />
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

const flag = z.boolean();

// ANCHOR: load_all_row
/** "Load remote content" for every message (`privacy.remote_content.load_all`, off by default). */
function LoadAllRow() {
  const [on, setOn] = useSetting("privacy.remote_content.load_all", flag, false);
  return (
    <SettingsRow
      label="Load remote content"
      description="Show images from the web in every message. Senders you set to Block stay blocked."
      control={(labelId) => (
        <Switch aria-labelledby={labelId} checked={on} onCheckedChange={setOn} />
      )}
    />
  );
}
// ANCHOR_END: load_all_row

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
