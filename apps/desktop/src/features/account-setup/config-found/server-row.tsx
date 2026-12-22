// design-ref: account-connect | U10 figma-export/contact-sales-page (a row of the warm-gray card: check icon, then the text); label-pill badges for the security, red for "Not encrypted"; U1 check, warning
import type { ServerConfig } from "@/shared/core-client";
import { Badge, Icon } from "@/shared/design-system";

import { securityLabel, serverAddress } from "./config-found.logic";

export interface ServerRowProps {
  /** "Incoming" or "Outgoing". */
  side: string;
  server: ServerConfig;
}

/** One server on the "Configuration found" card: protocol, address and encryption. */
export function ServerRow({ side, server }: ServerRowProps) {
  const plain = server.security === "none";
  return (
    <li className="flex items-start gap-3 py-3">
      <Icon name="check" size="sm" className="mt-0.5 text-text-secondary" />
      <div className="flex min-w-0 flex-1 flex-col">
        <span className="text-xs text-text-muted">
          {side} · {server.protocol.toUpperCase()}
        </span>
        <span className="truncate text-sm text-text-primary">{serverAddress(server)}</span>
      </div>
      <Badge variant={plain ? "danger" : "neutral"}>
        {plain && <Icon name="warning" size="xs" />}
        {securityLabel(server.security)}
      </Badge>
    </li>
  );
}
