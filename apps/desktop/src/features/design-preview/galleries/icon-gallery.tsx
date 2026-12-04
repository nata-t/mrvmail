// design-ref: * | U1 (Components / Notion Icons, fig:b8rhGY:14363:11)
import { Icon, iconSources, type IconName } from "@/shared/design-system";

import { REFS_URL } from "../overlay/overlay.logic";

const names = Object.keys(iconSources) as IconName[];
const FIGMA_FRAME = `${REFS_URL}figma-export/notion-icons-components.svg`;

// ANCHOR: icon_gallery
/** Every mapped icon in both styles, next to the Figma frame they came from. */
export function IconGallery() {
  return (
    <div className="flex flex-wrap items-start gap-10">
      <table className="text-xs text-text-muted">
        <thead>
          <tr className="text-left">
            <th className="pb-2 font-label">Name</th>
            <th className="pb-2 font-label">Regular 20 / 24</th>
            <th className="pb-2 font-label">Duotone 20 / 24</th>
          </tr>
        </thead>
        <tbody>
          {names.map((name) => (
            <tr key={name} data-icon-row={name}>
              <td className="py-1 pr-6 text-text-secondary">
                {name}
                {"derived" in iconSources[name] && (
                  <span className="pl-2 text-text-faint">derived</span>
                )}
              </td>
              <td className="py-1 pr-6 text-text-primary">
                <span className="flex items-center gap-3">
                  <Icon name={name} size="md" />
                  <Icon name={name} size="lg" />
                </span>
              </td>
              <td className="py-1 text-text-primary">
                <span className="flex items-center gap-3">
                  <Icon name={name} style="duotone" size="md" />
                  <Icon name={name} style="duotone" size="lg" />
                </span>
              </td>
            </tr>
          ))}
        </tbody>
      </table>
      <figure className="flex flex-col gap-2">
        <figcaption className="text-xs text-text-muted">
          Figma: Components / Notion Icons, at its own size (24px icons)
        </figcaption>
        <img src={FIGMA_FRAME} alt="The Notion Icons frame in Figma" className="max-w-none" />
      </figure>
    </div>
  );
}
// ANCHOR_END: icon_gallery
