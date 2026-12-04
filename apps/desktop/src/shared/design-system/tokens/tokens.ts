// Typed token names, by group (Phase 2.2.8). The Design Preview lists tokens
// from here, and tokens.test.ts checks this list against the CSS files.

export const colorPrimitiveTokens = [
  "--gray-0",
  "--gray-20",
  "--gray-30",
  "--gray-50",
  "--gray-80",
  "--gray-100",
  "--gray-150",
  "--gray-300",
  "--gray-350",
  "--gray-400",
  "--gray-500",
  "--gray-600",
  "--gray-800",
  "--gray-825",
  "--gray-850",
  "--gray-875",
  "--gray-900",
  "--gray-925",
  "--gray-1000",
  "--stone-50",
  "--stone-60",
  "--stone-100",
  "--stone-150",
  "--stone-400",
  "--stone-500",
  "--stone-650",
  "--stone-700",
  "--stone-950",
  "--blue-400",
  "--blue-500",
  "--cyan-500",
  "--red-400",
  "--red-450",
  "--yellow-400",
  "--yellow-500",
  "--green-500",
  "--black-a8",
  "--black-a10",
  "--black-a12",
  "--black-a20",
  "--black-a55",
  "--white-a6",
] as const;

export const colorRoleTokens = [
  "--surface-base",
  "--surface-raised",
  "--surface-sunken",
  "--surface-hover",
  "--surface-selected",
  "--surface-selected-nav",
  "--surface-backdrop",
  "--text-primary",
  "--text-secondary",
  "--text-muted",
  "--text-faint",
  "--text-placeholder",
  "--text-inverted",
  "--border-subtle",
  "--border-strong",
  "--divider",
  "--accent",
  "--accent-text",
  "--unread",
  "--danger",
  "--warning",
  "--success",
  "--focus-ring",
] as const;

// Theme-dependent effects, defined next to the color roles.
export const effectRoleTokens = [
  "--illustration-ink",
  "--illustration-paper",
  "--illustration-tone",
  "--shadow-popover",
  "--shadow-dialog",
] as const;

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
  "--icon-sm",
  "--icon-md",
  "--icon-lg",
  "--illustration-sm",
  "--illustration-md",
  "--illustration-lg",
] as const;

export const typographyTokens = [
  "--font-scale",
  "--font-sans",
  "--font-mono",
  "--text-xs",
  "--text-xs-leading",
  "--text-sm",
  "--text-sm-leading",
  "--text-base",
  "--text-base-leading",
  "--text-lg",
  "--text-lg-leading",
  "--text-xl",
  "--text-xl-leading",
  "--text-2xl",
  "--text-2xl-leading",
  "--font-weight-regular",
  "--font-weight-medium",
  "--font-weight-label",
  "--font-weight-label-strong",
  "--font-weight-semibold",
  "--font-weight-bold",
  "--tracking-normal",
  "--tracking-label",
  "--tracking-tight",
] as const;

export type ColorPrimitiveToken = (typeof colorPrimitiveTokens)[number];
export type ColorRoleToken = (typeof colorRoleTokens)[number];
export type TypographyToken = (typeof typographyTokens)[number];

// shadcn/ui's own variables, defined from our roles in shadcn-bridge.css.
export const shadcnBridgeTokens = [
  "--background",
  "--foreground",
  "--card",
  "--card-foreground",
  "--popover",
  "--popover-foreground",
  "--primary",
  "--primary-foreground",
  "--secondary",
  "--secondary-foreground",
  "--muted",
  "--muted-foreground",
  "--destructive",
  "--border",
  "--input",
  "--ring",
  "--radius",
  "--sidebar",
  "--sidebar-foreground",
  "--sidebar-primary",
  "--sidebar-primary-foreground",
  "--sidebar-accent",
  "--sidebar-accent-foreground",
  "--sidebar-border",
  "--sidebar-ring",
] as const;

// ANCHOR: token_groups
// Every group, in the order the Design Preview shows them (2.6.2).
export const tokenGroups = {
  "Color palette": colorPrimitiveTokens,
  "Color roles": colorRoleTokens,
  Effects: effectRoleTokens,
  Typography: typographyTokens,
  Spacing: spacingTokens,
  Radius: radiusTokens,
  Borders: borderTokens,
  Layers: zIndexTokens,
  Motion: motionTokens,
  Components: componentTokens,
  "shadcn bridge": shadcnBridgeTokens,
} as const;
// ANCHOR_END: token_groups

export type TokenGroup = keyof typeof tokenGroups;
