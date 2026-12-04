// design-ref: sidebar-item, inbox-row, contact-card | scale.css spacing (measured in 2.2.5) and density.css; bars change with the density control
import { useRef } from "react";

import { spacingTokens } from "@/shared/design-system";

import { PreviewEntry, PreviewRow } from "../primitives/preview-grid";
import { useComputed } from "../token-value/use-token-value";

const readWidth = (style: CSSStyleDeclaration) => style.width;

function SpaceBar({ token }: { token: string }) {
  const ref = useRef<HTMLSpanElement>(null);
  const width = useComputed(ref, readWidth);
  return (
    <PreviewRow label={token}>
      <span
        ref={ref}
        data-token={token}
        className="block h-2 rounded-xs bg-primary"
        style={{ width: `var(${token})` }}
      />
      <span className="text-xs text-text-muted">{width}</span>
    </PreviewRow>
  );
}

export function SpaceSection() {
  return (
    <PreviewEntry title="Spacing">
      <p className="text-sm text-text-muted">
        Compact and relaxed density (toolbar) change the steps marked in density.css.
      </p>
      {spacingTokens.map((token) => (
        <SpaceBar key={token} token={token} />
      ))}
    </PreviewEntry>
  );
}
