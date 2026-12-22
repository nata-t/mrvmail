// design-ref: account-connect | U10 figma-export/contact-sales-page (left column: bold heading, subtitle, the warm-gray rounded card of check-marked rows split by hairline dividers; left-aligned primary button), select with a chevron; U1 info
import type { AccountConfig } from "@/shared/core-client";
import {
  Alert,
  AlertDescription,
  Button,
  Icon,
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
  Skeleton,
} from "@/shared/design-system";

import { FormField } from "../form-field";
import { SetupColumn } from "../setup-column";
import {
  chooseIncoming,
  needsBrowserSignIn,
  serverAddress,
  sourceLabel,
} from "./config-found.logic";
import { ServerRow } from "./server-row";

export interface ConfigFoundProps {
  /** `null` while it is being fetched. */
  config: AccountConfig | null;
  onChange: (config: AccountConfig) => void;
  onContinue: () => void;
  onEditManually: () => void;
  onBack: () => void;
}

/** The other incoming servers the config lists, to pick instead. */
function Alternatives({
  config,
  onChange,
}: Pick<ConfigFoundProps, "onChange"> & { config: AccountConfig }) {
  const all = [config.incoming, ...config.incoming_alternatives];
  return (
    <FormField id="setup-incoming-choice" label="Incoming server">
      <Select
        value="0"
        onValueChange={(index) => {
          onChange(chooseIncoming(config, Number(index)));
        }}
      >
        <SelectTrigger id="setup-incoming-choice" className="w-full">
          <SelectValue />
        </SelectTrigger>
        <SelectContent>
          {all.map((server, index) => (
            <SelectItem key={serverAddress(server)} value={String(index)}>
              {server.protocol.toUpperCase()} · {serverAddress(server)}
            </SelectItem>
          ))}
        </SelectContent>
      </Select>
    </FormField>
  );
}

// ANCHOR: config_found
/** "Configuration found": both servers, where they came from, and the way on. */
export function ConfigFound({
  config,
  onChange,
  onContinue,
  onEditManually,
  onBack,
}: ConfigFoundProps) {
  const oauth = config !== null && needsBrowserSignIn(config);
  return (
    <SetupColumn
      title="Configuration found"
      subtitle={config ? sourceLabel(config.source) : "Reading it…"}
      width="form"
      onBack={onBack}
    >
      {config ? (
        <ul className="flex flex-col divide-y divide-border-subtle rounded-md bg-surface-sunken px-4">
          <ServerRow side="Incoming" server={config.incoming} />
          <ServerRow side="Outgoing" server={config.outgoing} />
        </ul>
      ) : (
        <Skeleton className="h-32 w-full rounded-md" />
      )}
      {config && config.incoming_alternatives.length > 0 && (
        <Alternatives config={config} onChange={onChange} />
      )}
      {oauth && (
        // TODO(phase-7.5.1): sign in through the browser here.
        <Alert>
          <Icon name="info" size="sm" />
          <AlertDescription>
            Browser sign-in required. It arrives in a later version.
          </AlertDescription>
        </Alert>
      )}
      <div className="flex items-center gap-2">
        <Button disabled={!config || oauth} onClick={onContinue}>
          Continue
        </Button>
        <Button variant="ghost" onClick={onEditManually}>
          Configure manually
        </Button>
      </div>
    </SetupColumn>
  );
}
// ANCHOR_END: config_found
