// design-ref: command-palette, composer-full, dropdown-menu, label-pill | scale.css radii and the shadow roles (light shadows, dark 1px edges) measured in 2.2.5
import { effectRoleTokens, radiusTokens, ThemePair } from "@/shared/design-system";

import { PreviewEntry } from "../primitives/preview-grid";

const radii = [...radiusTokens, "--radius-button"];
const shadows = effectRoleTokens.filter((token) => token.startsWith("--shadow-"));

export function RadiusShadowSection() {
  return (
    <div className="flex flex-col gap-14">
      <PreviewEntry title="Radius">
        <ul className="flex flex-wrap gap-6">
          {radii.map((token) => (
            <li key={token} data-token={token} className="flex flex-col items-center gap-2">
              <span
                className="size-14 border border-border-strong bg-surface-hover"
                style={{ borderRadius: `var(${token})` }}
              />
              <code className="font-mono text-xs text-text-muted">{token}</code>
            </li>
          ))}
        </ul>
      </PreviewEntry>
      <PreviewEntry title="Shadows">
        <ThemePair>
          <ul className="flex flex-wrap gap-6 p-2">
            {shadows.map((token) => (
              <li
                key={token}
                data-token={token}
                className="flex h-20 w-40 items-end rounded-md bg-surface-raised p-3"
                style={{ boxShadow: `var(${token})` }}
              >
                <code className="font-mono text-xs text-text-muted">{token}</code>
              </li>
            ))}
          </ul>
        </ThemePair>
      </PreviewEntry>
    </div>
  );
}
