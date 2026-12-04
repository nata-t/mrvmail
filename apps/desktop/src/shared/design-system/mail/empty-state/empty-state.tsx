// design-ref: empty-state | U2 / U3 drawings (illustration-uses.ts) in the shared state layout; no empty-state capture (missing-reference)
import { StateLayout, type StateLayoutProps } from "../state-layout";

export type EmptyStateProps = Omit<StateLayoutProps, "moment"> & {
  /** Defaults to inbox zero. */
  moment?: StateLayoutProps["moment"];
};

/** Nothing to show: inbox zero, an empty folder, no search results. */
export function EmptyState({ moment = "inbox-zero", ...props }: EmptyStateProps) {
  return <StateLayout slot="empty-state" moment={moment} {...props} />;
}
