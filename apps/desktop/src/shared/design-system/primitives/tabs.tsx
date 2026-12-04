// design-ref: tab-bar, settings-modal, list-header | no tab capture (missing-reference): the segmented control look (U19, toggle.tsx): muted labels, hover fill, the selected-nav fill on the active tab
import * as React from "react";
import { Tabs as TabsPrimitive } from "radix-ui";

import { cn } from "../cn";
import { toggleVariants } from "./toggle";

function Tabs({ className, ...props }: React.ComponentProps<typeof TabsPrimitive.Root>) {
  return (
    <TabsPrimitive.Root
      data-slot="tabs"
      className={cn("flex gap-3 data-[orientation=horizontal]:flex-col", className)}
      {...props}
    />
  );
}

function TabsList({ className, ...props }: React.ComponentProps<typeof TabsPrimitive.List>) {
  return (
    <TabsPrimitive.List
      data-slot="tabs-list"
      className={cn(
        "flex w-fit items-center gap-1 data-[orientation=vertical]:flex-col data-[orientation=vertical]:items-stretch",
        className,
      )}
      {...props}
    />
  );
}

// ANCHOR: tabs_trigger
/** A tab is a toggle: same sizes and hover, and "on" while it is active. */
function TabsTrigger({ className, ...props }: React.ComponentProps<typeof TabsPrimitive.Trigger>) {
  return (
    <TabsPrimitive.Trigger
      data-slot="tabs-trigger"
      className={cn(
        toggleVariants({ size: "sm" }),
        "data-[state=active]:bg-surface-selected-nav data-[state=active]:text-text-primary data-[orientation=vertical]:justify-start",
        className,
      )}
      {...props}
    />
  );
}
// ANCHOR_END: tabs_trigger

function TabsContent({ className, ...props }: React.ComponentProps<typeof TabsPrimitive.Content>) {
  return (
    <TabsPrimitive.Content
      data-slot="tabs-content"
      className={cn("flex-1 outline-none", className)}
      {...props}
    />
  );
}

export { Tabs, TabsContent, TabsList, TabsTrigger };
