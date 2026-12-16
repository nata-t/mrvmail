/** The most a body may claim to be: past this a message is lying. */
export const MAX_FRAME_HEIGHT = 200_000;

/** What the height reporter posts (`frame_height_reporter.js`). */
export const FRAME_HEIGHT_MESSAGE = "mrv:frame-height";

/** The height in a reporter message, or `null` if it isn't one we trust. */
export function readFrameHeight(data: unknown): number | null {
  if (typeof data !== "object" || data === null) return null;
  const { type, height } = data as { type?: unknown; height?: unknown };
  if (type !== FRAME_HEIGHT_MESSAGE || typeof height !== "number") return null;
  if (!Number.isFinite(height) || height < 0 || height > MAX_FRAME_HEIGHT) return null;
  return Math.ceil(height);
}
