// design-ref: loading-state, inbox-row, sidebar-item | list-skeleton.tsx: five message rows at --row-height, five folder rows at --sidebar-row-height
import { ThemePair } from "../theme-pair";
import { ListSkeleton } from "./list-skeleton";

export function ListSkeletonPreview() {
  return (
    <ThemePair>
      <ListSkeleton rows={5} />
      <ListSkeleton
        rows={5}
        shape="folder"
        label="Loading folders"
        className="w-(--sidebar-width)"
      />
    </ThemePair>
  );
}
