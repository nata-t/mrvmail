// design-ref: thread-view | a message in its own window: the reader alone, no tab bar or sidebar (TB messageWindow.xhtml)
import { ReaderWindow } from "@/features/reader";

import type { Boot } from "./boot";
import { Providers } from "./providers";

/** The page of a reader window (`?window=reader&message=<id>`). */
export function ReaderWindowApp({ boot, messageId }: { boot: Boot; messageId: number }) {
  return (
    <Providers transport={boot.transport} queryClient={boot.queryClient} theme={boot.theme}>
      <ReaderWindow messageId={messageId} />
    </Providers>
  );
}
