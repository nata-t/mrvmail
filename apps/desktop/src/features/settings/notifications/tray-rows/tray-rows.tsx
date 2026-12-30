// design-ref: settings-row, settings-modal | reuses SettingsRow and Switch as the New mail section does (U9/U11 Enterprise security sections: a short explanation over a list of controls; settings-row: 14px label, 12px muted description, switch on the right, --divider between rows)
import { Switch } from "@/shared/design-system";

import { SettingsRow } from "../../settings-page/settings-row";
import { useTraySwitch, type TraySwitch } from "./tray-rows.settings";

interface TrayRowProps {
  name: TraySwitch;
  label: string;
  description: string;
  disabled?: boolean;
}

function TrayRow({ name, label, description, disabled = false }: TrayRowProps) {
  const [on, setOn] = useTraySwitch(name);
  return (
    <SettingsRow
      label={label}
      description={description}
      control={(labelId) => (
        <Switch
          aria-labelledby={labelId}
          checked={on && !disabled}
          disabled={disabled}
          onCheckedChange={setOn}
        />
      )}
    />
  );
}

// ANCHOR: tray_rows
/** The System tray section (10.5.5): the icon, close to tray, start at login. */
export function TrayRows() {
  const [iconShown] = useTraySwitch("showIcon");
  return (
    <section aria-labelledby="tray-heading" className="flex flex-col gap-2">
      <h2 id="tray-heading" className="text-base font-semibold text-text-primary">
        System tray
      </h2>
      <p className="text-sm text-text-secondary">
        The tray icon shows how many messages are unread in your inboxes.
      </p>
      <div>
        <TrayRow
          name="showIcon"
          label="Show the tray icon"
          description="Needs a desktop with a system tray; on GNOME, the AppIndicator extension."
        />
        <TrayRow
          name="closeToTray"
          label="Close to tray"
          description={
            iconShown
              ? "Closing the window keeps mrvmail running in the tray."
              : "Turn on the tray icon first, so the window can come back."
          }
          disabled={!iconShown}
        />
        <TrayRow
          name="startAtLogin"
          label="Start at login"
          description="mrvmail starts in the tray when you log in, and checks your mail."
        />
      </div>
    </section>
  );
}
// ANCHOR_END: tray_rows
