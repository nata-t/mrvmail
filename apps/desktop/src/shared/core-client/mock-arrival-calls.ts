import type { CoreEventPayload } from "./bindings";
import { ARRIVAL_FOLDER, arrivingMessage } from "./demo/demo-arrivals";
import { DEMO_MESSAGE_COUNT } from "./demo/demo-mail.fixtures";
import type { DemoMailSource } from "./demo/demo-mail-source";
import type { Transport } from "./transport";

export interface ArrivalOptions {
  mail: DemoMailSource;
  emit: (event: CoreEventPayload) => void;
  /** "Check mail now" before arrivals: the demo's scripted sync. */
  syncNowAll: Transport["syncNowAll"];
  /** Whether "Check mail now" also delivers a message (`?mail=arrives`). */
  arrives: boolean;
}

// ANCHOR: mock_arrivals
/**
 * New mail in the demo, as a sync brings it: the message is filed in Work's
 * Inbox, every open view is rebuilt, and the core's events follow.
 */
export function arrivalCalls({ mail, emit, syncNowAll, arrives }: ArrivalOptions) {
  let delivered = 0;
  const deliverMessage = () => {
    delivered += 1;
    const message = arrivingMessage(DEMO_MESSAGE_COUNT + delivered, Date.now());
    const views = mail.deliver(message);
    emit({ kind: "FolderCountsChanged", folder_ids: [ARRIVAL_FOLDER] });
    if (views.length > 0) emit({ kind: "MessagesChanged", view_ids: views });
  };
  return {
    deliverMessage,
    syncNowAll: async () => {
      await syncNowAll();
      if (arrives) deliverMessage();
    },
  };
}
// ANCHOR_END: mock_arrivals
