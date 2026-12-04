// design-ref: loading-state, inbox-row | list-skeleton.tsx: five rows at --row-height
import { ThemePair } from "../theme-pair";
import { ListSkeleton } from "./list-skeleton";

export function ListSkeletonPreview() {
  return (
    <ThemePair>
      <ListSkeleton rows={5} />
    </ThemePair>
  );
}
