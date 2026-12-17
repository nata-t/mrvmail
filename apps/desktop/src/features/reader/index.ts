export { Reader, type ReaderProps } from "./reader";
export { messageTabType, type MessageTabState } from "./message-tab.definition";
export { ReaderWindow } from "./reader-window/reader-window";
export {
  readerPanels,
  registerReaderPanel,
  type ReaderPanel,
  type ReaderPanelContext,
} from "./side-panel/reader-panels";

export { registerReaderCommands } from "./side-panel/reader-panel.commands";

import { detailsPanel } from "./side-panel/details-panel";
import { registerReaderPanel } from "./side-panel/reader-panels";

// Phase 5's own panel; the summary (36) and chat (39) register theirs.
registerReaderPanel(detailsPanel);
