/**
 * URLs for message content served by the core through `mrv://`
 * (`crates/mrv-core/src/content/route.rs` reads them). Tauri on Linux serves
 * a custom scheme as `mrv://localhost/<path>`; the plan writes
 * `mrv://message/…` for short.
 */

export const CONTENT_ORIGIN = "mrv://localhost";

export type ReaderTheme = "light" | "dark";

export interface BodyUrlOptions {
  theme: ReaderTheme;
  /** Changes when the body must reload, such as after remote content is allowed. */
  version?: number;
}

/** `message/<id>/body?theme=…&v=…` */
export function messageBodyPath(id: number, options: BodyUrlOptions): string {
  const query = new URLSearchParams({ theme: options.theme });
  if (options.version !== undefined) query.set("v", String(options.version));
  return `message/${String(id)}/body?${query.toString()}`;
}

/** `message/<id>/part/<partId>`, with `$` (a nested message's body) escaped. */
export function messagePartPath(id: number, partId: string): string {
  return `message/${String(id)}/part/${partId.replaceAll("$", "%24")}`;
}

/** `attachment/<id>` */
export function attachmentPath(id: number): string {
  return `attachment/${String(id)}`;
}

/** The URL the webview loads for a content path. */
export function contentUrl(path: string): string {
  return `${CONTENT_ORIGIN}/${path}`;
}
