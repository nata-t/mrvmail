// Scale token names: spacing, radius, border, z-index, motion and component
// sizes (scale.css). Re-exported from tokens.ts.

export const spacingTokens = [
  "--space-0_5",
  "--space-1",
  "--space-1_5",
  "--space-2",
  "--space-2_5",
  "--space-3",
  "--space-4",
  "--space-5",
  "--space-6",
  "--space-8",
  "--space-10",
  "--space-14",
  "--space-20",
] as const;

export const radiusTokens = [
  "--radius-xs",
  "--radius-sm",
  "--radius-md",
  "--radius-lg",
  "--radius-full",
] as const;

export const borderTokens = ["--border-width", "--border-width-thick"] as const;

export const zIndexTokens = [
  "--z-base",
  "--z-sticky",
  "--z-dropdown",
  "--z-backdrop",
  "--z-dialog",
  "--z-popover",
  "--z-toast",
  "--z-tooltip",
] as const;

export const motionTokens = [
  "--duration-fast",
  "--duration-normal",
  "--duration-slow",
  "--ease-standard",
  "--ease-out",
] as const;

export const componentTokens = [
  "--row-height",
  "--row-height-compact",
  "--sidebar-row-height",
  "--sidebar-width",
  "--list-min-width",
  "--reader-min-width",
  "--tab-min-width",
  "--tab-max-width",
  "--list-sender-width",
  "--pane-min-height",
  "--menu-item-height",
  "--command-palette-width",
  "--command-list-max-height",
  "--scrollbar-size",
  "--document-width",
  "--side-panel-width",
  "--onboarding-width",
  "--form-width",
  "--radius-button",
  "--icon-xs",
  "--icon-sm",
  "--icon-md",
  "--icon-lg",
  "--illustration-sm",
  "--illustration-md",
  "--illustration-lg",
] as const;
