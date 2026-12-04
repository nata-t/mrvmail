// design-ref: app-frame | catalog.md § Color measurements; both themes side by side as in the Mail blocks section
import { useRef } from "react";

import {
  colorPrimitiveTokens,
  colorRoleTokens,
  effectRoleTokens,
  tagTokens,
  ThemePair,
} from "@/shared/design-system";

import { PreviewEntry } from "../primitives/preview-grid";
import { useComputed } from "../token-value/use-token-value";
import { ColorSwatch } from "./color-swatch";

const readBackground = (style: CSSStyleDeclaration) => style.backgroundColor;

// Effect roles that are colors (the rest are shadows, in Radius & Shadow).
const colorEffects = effectRoleTokens.filter((token) => token.startsWith("--illustration-"));

/** Swatches on --surface-base, each with its contrast against that surface. */
function ColorGrid({ tokens }: { tokens: readonly string[] }) {
  const ref = useRef<HTMLUListElement>(null);
  const surface = useComputed(ref, readBackground);
  return (
    <ul ref={ref} className="grid grid-cols-1 gap-3 bg-surface-base lg:grid-cols-2">
      {tokens.map((token) => (
        <ColorSwatch key={token} token={token} surface={surface} />
      ))}
    </ul>
  );
}

export function ColorsSection() {
  return (
    <div className="flex flex-col gap-14">
      <PreviewEntry title="Color roles">
        <ThemePair>
          <ColorGrid tokens={[...colorRoleTokens, ...colorEffects]} />
        </ThemePair>
      </PreviewEntry>
      <PreviewEntry title="Tag palette">
        <ThemePair>
          <ColorGrid tokens={tagTokens} />
        </ThemePair>
      </PreviewEntry>
      <PreviewEntry title="Color palette">
        <p className="text-sm text-text-muted">
          Raw values, the same in both themes. Components use the roles above.
        </p>
        <ColorGrid tokens={colorPrimitiveTokens} />
      </PreviewEntry>
    </div>
  );
}
