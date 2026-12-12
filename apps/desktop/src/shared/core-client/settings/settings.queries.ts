import { registerInvalidation } from "../events/invalidation-registry";
import { defineQueryKeys } from "../query/query-keys";
import type { SettingScope } from "../transport";

export const settingsKeys = defineQueryKeys("settings", {
  value: (scope: SettingScope, key: string) => [scope, key],
});

// ANCHOR: setting_changed_rule
registerInvalidation("SettingChanged", (event, queryClient) => {
  const scope = event.scope as SettingScope;
  void queryClient.invalidateQueries({ queryKey: settingsKeys.value(scope, event.key) });
});
// ANCHOR_END: setting_changed_rule
