// design-ref: loading-state, message-card | the document-body line skeleton of U5 (Page 1 fig:Ml8zBe:1:132, body column; figma-values.md § Document body) with the Skeleton primitive; no loading-state capture (missing-reference)
import { Skeleton } from "@/shared/design-system";

export interface BodyLoadingProps {
  /** The body is still on the server: say so, the wait may be a network round trip. */
  downloading?: boolean | undefined;
}

// ANCHOR: body_loading
/**
 * Where the body will be: four text lines of skeleton at the body column's
 * width, announced to screen readers. While a body downloads (9.7) the label
 * says so; a local body just loads.
 */
export function BodyLoading({ downloading = false }: BodyLoadingProps) {
  return (
    <div
      role="status"
      aria-label={downloading ? "Downloading the message" : "Loading the message"}
      className="flex flex-col gap-3"
    >
      <Skeleton className="h-3 w-11/12" />
      <Skeleton className="h-3 w-4/5" />
      <Skeleton className="h-3 w-5/6" />
      <Skeleton className="h-3 w-2/3" />
    </div>
  );
}
// ANCHOR_END: body_loading
