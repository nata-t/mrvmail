/** What a window shows, from its URL: the app, or one message (5.8.2). */
export type WindowRoute = { kind: "main" } | { kind: "reader"; messageId: number };

// ANCHOR: window_route
/** `?window=reader&message=7` is a reader window (`open_reader_window`); anything else is the app. */
export function windowRoute(search: string): WindowRoute {
  const params = new URLSearchParams(search);
  const messageId = Number(params.get("message"));
  if (params.get("window") === "reader" && Number.isSafeInteger(messageId) && messageId > 0) {
    return { kind: "reader", messageId };
  }
  return { kind: "main" };
}
// ANCHOR_END: window_route
