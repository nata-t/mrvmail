// design-ref: inbox-list, inbox-row | dev-only measuring page (?perf=list): the real MessageRow in the virtual list over 200k synthetic rows, no app chrome
import { memo, useEffect, useRef, useState } from "react";

import { hasFlag, MessageFlag } from "@/shared/core-client";
import { ThemeProvider } from "@/shared/design-system";

import { MessageRow } from "../row/message-row";
import { installPerfHarness } from "./perf-harness";
import { PERF_ROWS, perfMessage } from "./perf-transport";
import { useVirtualRows } from "./use-virtual-rows";
import { VirtualRows } from "./virtual-rows";

/** One synthetic row. Memoized, so scrolling draws only the rows that come into view. */
const PerfRow = memo(function PerfRow({ index, now }: { index: number; now: number }) {
  const message = perfMessage(index);
  return (
    <MessageRow
      message={message}
      unread={!hasFlag(message.flags, MessageFlag.Read)}
      selected={false}
      focusable={index === 0}
      now={now}
    />
  );
});

// ANCHOR: perf_list_page
/** B4's page: 200k rows, scrolled by `window.mrvPerf` from the perf script. */
export function PerfListPage() {
  const [now] = useState(Date.now);
  const scrollRef = useRef<HTMLDivElement>(null);
  const virtualizer = useVirtualRows(PERF_ROWS, scrollRef);
  useEffect(() => installPerfHarness(() => scrollRef.current), []);
  return (
    <ThemeProvider>
      <main className="h-screen bg-surface-base">
        <VirtualRows
          virtualizer={virtualizer}
          scrollRef={scrollRef}
          label="Messages"
          renderRow={(index) => <PerfRow index={index} now={now} />}
        />
      </main>
    </ThemeProvider>
  );
}
// ANCHOR_END: perf_list_page
