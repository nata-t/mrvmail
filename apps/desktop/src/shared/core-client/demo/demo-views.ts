import type {
  MessageRow,
  ViewHandle,
  ViewOptions,
  ViewRow,
  ViewSpec,
  ViewWindow,
} from "../bindings";
import { CoreRequestError } from "../core-error";
import { rowMessageId } from "./demo-arrivals";
import type { DemoMessage } from "./demo-mail.fixtures";
import { expandThreads, noExpansion, setExpanded, type Expansion } from "./demo-expansion.logic";
import { buildViewRows, matchesSpec } from "./demo-view.logic";

interface DemoView {
  spec: ViewSpec;
  options: ViewOptions;
  expansion: Expansion;
  rows: ViewRow[];
}

/** Open demo views by handle, with the same operations as the core's registry. */
export class DemoViews {
  private readonly views = new Map<ViewHandle, DemoView>();
  private lastHandle = 0;

  constructor(private readonly messages: DemoMessage[]) {}

  open(spec: ViewSpec, options: ViewOptions): ViewHandle {
    const view: DemoView = { spec, options, expansion: noExpansion(), rows: [] };
    this.rebuild(view);
    this.lastHandle += 1;
    this.views.set(this.lastHandle, view);
    return this.lastHandle;
  }

  update(handle: ViewHandle, options: ViewOptions): number {
    return this.change(handle, (view) => (view.options = options));
  }

  setThreadExpanded(handle: ViewHandle, thread: number, expanded: boolean): number {
    return this.change(handle, (view) => {
      setExpanded(view.expansion, thread, expanded);
    });
  }

  setAllThreadsExpanded(handle: ViewHandle, expanded: boolean): number {
    return this.change(handle, (view) => (view.expansion = { all: expanded, toggled: new Set() }));
  }

  window(handle: ViewHandle, offset: number, limit: number): ViewWindow {
    const rows = this.viewOf(handle).rows;
    return { offset, rows: rows.slice(offset, offset + limit), total: rows.length };
  }

  count(handle: ViewHandle): number {
    return this.viewOf(handle).rows.length;
  }

  /** Where `messageId`'s row is now, as `view_position` answers. */
  position(handle: ViewHandle, messageId: number): number | null {
    const index = this.viewOf(handle).rows.findIndex((row) => rowMessageId(row) === messageId);
    return index < 0 ? null : index;
  }

  /** Rebuilds every open view after the messages changed; returns their handles. */
  rebuildAll(): ViewHandle[] {
    this.views.forEach((view) => this.rebuild(view));
    return [...this.views.keys()];
  }

  close(handle: ViewHandle): void {
    this.views.delete(handle);
  }

  private viewOf(handle: ViewHandle): DemoView {
    const view = this.views.get(handle);
    if (!view) {
      throw new CoreRequestError({
        kind: "InvalidInput",
        message: `view ${String(handle)} is not open`,
      });
    }
    return view;
  }

  private change(handle: ViewHandle, edit: (view: DemoView) => void): number {
    const view = this.viewOf(handle);
    edit(view);
    return this.rebuild(view);
  }

  private rebuild(view: DemoView): number {
    const members: MessageRow[] = this.messages
      .filter((m) => matchesSpec(m, view.spec))
      .map((m) => m.row);
    const rows = buildViewRows(this.messages, view.spec, view.options);
    view.rows = expandThreads(rows, members, view.expansion);
    return view.rows.length;
  }
}
