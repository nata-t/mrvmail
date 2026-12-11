// design-ref: thread-view | U5 (Page 1 document column: blocks 56 apart)
import { ButtonEntry } from "./button-entry";
import { CardEntry } from "./card-entry";
import { FeedbackEntry } from "./feedback-entry";
import { FormEntry } from "./form-entry";
import { LayoutEntry } from "./layout-entry";
import { MenuEntry } from "./menu-entry";
import { OverlayEntry } from "./overlay-entry";
import { ToggleEntry } from "./toggle-entry";

/** Every shadcn primitive in shared/design-system/primitives/, in each variant and state. */
export function PrimitivesSection() {
  return (
    <div className="flex flex-col gap-14">
      <ButtonEntry />
      <ToggleEntry />
      <FormEntry />
      <OverlayEntry />
      <MenuEntry />
      <FeedbackEntry />
      <LayoutEntry />
      <CardEntry />
    </div>
  );
}
