/** Pane sizes from the layout tokens, in pixels; `undefined` when a token isn't set. */
export interface PaneMetrics {
  sidebarWidth: number | undefined;
  listMinWidth: number | undefined;
  readerMinWidth: number | undefined;
  paneMinHeight: number | undefined;
}

/** `"244px"` → 244; anything else → undefined. */
export function parsePx(value: string): number | undefined {
  const match = /^\s*(\d+(?:\.\d+)?)px\s*$/.exec(value);
  return match?.[1] === undefined ? undefined : Number(match[1]);
}

export function readPaneMetrics(style: Pick<CSSStyleDeclaration, "getPropertyValue">): PaneMetrics {
  const px = (token: string) => parsePx(style.getPropertyValue(token));
  return {
    sidebarWidth: px("--sidebar-width"),
    listMinWidth: px("--list-min-width"),
    readerMinWidth: px("--reader-min-width"),
    paneMinHeight: px("--pane-min-height"),
  };
}
