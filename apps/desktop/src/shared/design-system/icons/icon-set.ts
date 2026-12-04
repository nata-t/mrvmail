// Typed access to the generated icon data (tools/design-refs/icons-to-ts.mjs).
import type { IconName } from "./icon-names";
import data from "./icon-set.generated.json";

export interface IconEntry {
  viewBox: { regular: string; duotone: string };
  regular: string;
  duotone: string;
  derived: boolean;
}

export const iconSet: Record<IconName, IconEntry> = data;
