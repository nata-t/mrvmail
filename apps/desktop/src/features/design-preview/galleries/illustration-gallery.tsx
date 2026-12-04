// design-ref: empty-state, error-state, onboarding-welcome | U2, U3 (Notion, Office and Ecommerce Club)
import { Illustration, illustrationUses, type IllustrationMoment } from "@/shared/design-system";

const moments = Object.keys(illustrationUses) as IllustrationMoment[];

function ThemeBox({ theme, moment }: { theme: "light" | "dark"; moment: IllustrationMoment }) {
  return (
    <div
      data-theme={theme}
      className="flex gap-4 rounded-sm border border-border-subtle bg-surface-base p-4"
    >
      <Illustration name={moment} size="sm" />
      <Illustration name={moment} style="duotone" size="sm" />
    </div>
  );
}

/** Each app moment's drawing, regular and duotone, in both themes side by side. */
export function IllustrationGallery() {
  return (
    <ul className="flex flex-col gap-8">
      {moments.map((moment) => {
        const { set, name, why } = illustrationUses[moment];
        return (
          <li key={moment} data-moment={moment} className="flex flex-col gap-2">
            <p className="text-sm font-label text-text-primary">
              {moment}
              <span className="pl-2 text-xs text-text-muted">
                {set}/{name}: {why}
              </span>
            </p>
            <div className="flex flex-wrap gap-4">
              <ThemeBox theme="light" moment={moment} />
              <ThemeBox theme="dark" moment={moment} />
            </div>
          </li>
        );
      })}
    </ul>
  );
}
