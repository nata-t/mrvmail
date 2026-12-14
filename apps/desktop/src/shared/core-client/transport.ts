import type {
  CoreEventPayload,
  CoreInfo,
  FolderNode,
  ThreadId,
  Value,
  ViewHandle,
  ViewOptions,
  ViewSpec,
  ViewWindow,
} from "./bindings";

/** Stops a listener. Calling it twice is harmless. */
export type Unsubscribe = () => void;

/** A stored setting: any JSON value. */
export type JsonValue = Value;

/** Where a setting lives: `app`, or one account as `account:<id>`. */
export type SettingScope = "app" | `account:${number}`;

// ANCHOR: transport_interface
/**
 * Everything the UI can ask of mrv-core. It grows by one method per command.
 * The desktop app talks to Rust through Tauri; browser mode, tests and the
 * design preview use fixtures. Features never know which one they have.
 */
export interface Transport {
  coreInfo(): Promise<CoreInfo>;
  /** The stored value, or `null` if it was never set. */
  settingsGet(scope: SettingScope, key: string): Promise<JsonValue | null>;
  /** Stores a value; the core then emits `SettingChanged`. */
  settingsSet(scope: SettingScope, key: string, value: JsonValue): Promise<void>;
  /** Hears every core event until the returned function is called. */
  onEvent(listener: (event: CoreEventPayload) => void): Unsubscribe;
  /** One root node per account, named after it, with its folders as children. */
  listFolders(): Promise<FolderNode[]>;
  openView(spec: ViewSpec, options: ViewOptions): Promise<ViewHandle>;
  /** New sort or grouping; resolves to the view's new row count. */
  updateView(handle: ViewHandle, options: ViewOptions): Promise<number>;
  /** Opens or closes one thread; resolves to the new row count. */
  setThreadExpanded(handle: ViewHandle, thread: ThreadId, expanded: boolean): Promise<number>;
  /** Opens or closes every thread; resolves to the new row count. */
  setAllThreadsExpanded(handle: ViewHandle, expanded: boolean): Promise<number>;
  /** Up to `limit` rows starting at `offset`. */
  viewWindow(handle: ViewHandle, offset: number, limit: number): Promise<ViewWindow>;
  viewCount(handle: ViewHandle): Promise<number>;
  closeView(handle: ViewHandle): Promise<void>;
}
// ANCHOR_END: transport_interface
