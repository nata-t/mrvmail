// Our icon names → their source (Phase 2.2.7). `set` names an icon in the
// Notion Icons sample (design/references/figma-export/notion-icons.json).
// `derived` icons are missing from the sample and are built from sample
// strokes by tools/design-refs/export-icons.mjs from the recipes in icon-recipes.mjs;
// `from` names the source.
// This file is the single list: the export tools import it, and so does
// the Icon component through icon-set.ts (over icon-set.generated.json).

export const iconSources = {
  // Mail folders and views
  inbox: { set: "inbox" },
  "all-mail": { set: "inboxes" },
  sent: { set: "paper-plane" },
  drafts: { set: "pen-line" },
  spam: { set: "exclamation" },
  archive: { derived: true, from: "browser + minus" },
  trash: { derived: true, from: "browser + minus" },
  label: { derived: true, from: "delete-left + ellipsis" },
  views: { set: "layout-column" },
  // Message actions
  compose: { set: "pencil" },
  reply: { derived: true, from: "share, mirrored" },
  forward: { set: "share" },
  star: { derived: true, from: "ranking-star" },
  attachment: { derived: true, from: "link stroke style" },
  snooze: { derived: true, from: "chevron-down-circle" },
  mail: { derived: true, from: "browser + chevron-down-circle" },
  // Controls
  search: { derived: true, from: "power-off + minus" },
  settings: { derived: true, from: "drawn gear + chevron-down-circle" },
  filter: { derived: true, from: "minus" },
  refresh: { derived: true, from: "power-off + arrow-left" },
  more: { set: "ellipsis" },
  close: { set: "x" },
  check: { set: "check" },
  "check-double": { set: "double-check" },
  plus: { set: "plus" },
  minus: { set: "minus" },
  "chevron-down": { derived: true, from: "chevron-down-circle" },
  "chevron-up": { derived: true, from: "chevron-up-circle" },
  "chevron-left": { derived: true, from: "chevron-left-circle" },
  "chevron-right": { derived: true, from: "chevron-right-circle" },
  "arrow-left": { set: "arrow-left" },
  "arrow-right": { set: "arrow-right" },
  "arrow-up": { set: "arrow-up" },
  "arrow-down": { set: "arrow-down" },
  "drag-handle": { set: "grip-vertical" },
  sidebar: { set: "sidebar" },
  "side-peek": { set: "side-peek-right" },
  // Status and objects
  bell: { set: "bell" },
  "bell-off": { set: "bell-slash" },
  calendar: { set: "calendar-square" },
  user: { set: "user" },
  users: { set: "users" },
  folder: { set: "folder" },
  link: { set: "link" },
  browser: { set: "browser" },
  // Sign-in provider marks, redrawn in the library's line style
  "provider-google": { derived: true, from: "drawn G outline" },
  "provider-microsoft": { derived: true, from: "drawn four-tile outline" },
  file: { set: "file" },
  // File types, for attachment chips (5.6.4)
  "file-text": { set: "file-text" },
  spreadsheet: { set: "table" },
  video: { set: "video" },
  audio: { set: "microphone" },
  code: { set: "code-slash" },
  "contact-card": { set: "file-user" },
  upload: { set: "file-upload" },
  print: { set: "print" },
  home: { set: "house" },
  list: { set: "list" },
  comment: { set: "comment" },
  info: { set: "info" },
  help: { set: "question" },
  warning: { set: "exclamation-triangle" },
  error: { set: "exclamation-diamond" },
  eye: { derived: true, from: "chevron-down-circle + drawn outline" },
  lock: { derived: true, from: "browser + power-off" },
} as const;

export type IconName = keyof typeof iconSources;
export type IconStyle = "regular" | "duotone";
export const iconStyles: readonly IconStyle[] = ["regular", "duotone"];
