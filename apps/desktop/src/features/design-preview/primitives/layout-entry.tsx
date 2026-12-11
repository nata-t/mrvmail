// design-ref: app-frame, sidebar, reader-split, settings-modal | reader-split__selected__light__01 (list | reader split, header divider, account avatar)
import {
  Avatar,
  AvatarFallback,
  ResizableHandle,
  ResizablePanel,
  ResizablePanelGroup,
  ScrollArea,
  Separator,
  Tabs,
  TabsContent,
  TabsList,
  TabsTrigger,
} from "@/shared/design-system";

import { PreviewEntry, PreviewRow } from "./preview-grid";

const demoSubjects = Array.from({ length: 24 }, (_, i) => `Message ${String(i + 1)}`);

function SplitDemo() {
  return (
    <div className="h-48 w-xl overflow-hidden rounded-sm border border-border-subtle">
      <ResizablePanelGroup orientation="horizontal">
        <ResizablePanel defaultSize="40" minSize="25">
          <ScrollArea className="h-full" aria-label="Message list">
            <ul className="flex flex-col py-1 text-sm">
              {demoSubjects.map((subject) => (
                <li key={subject} className="px-3 py-1.5 text-text-primary">
                  {subject}
                </li>
              ))}
            </ul>
          </ScrollArea>
        </ResizablePanel>
        <ResizableHandle />
        <ResizablePanel minSize="30">
          <div className="flex h-full flex-col">
            <p className="px-4 py-3 text-sm font-medium text-text-primary">Message 1</p>
            <Separator />
            <p className="px-4 py-3 text-sm text-text-muted">Drag the line to resize.</p>
          </div>
        </ResizablePanel>
      </ResizablePanelGroup>
    </div>
  );
}

function TabsDemo() {
  return (
    <Tabs defaultValue="general" className="w-xl">
      <TabsList aria-label="Settings sections">
        <TabsTrigger value="general">General</TabsTrigger>
        <TabsTrigger value="accounts">Accounts</TabsTrigger>
        <TabsTrigger value="shortcuts">Shortcuts</TabsTrigger>
      </TabsList>
      <TabsContent value="general" className="text-sm text-text-muted">
        Theme, density and text size.
      </TabsContent>
      <TabsContent value="accounts" className="text-sm text-text-muted">
        Connected mail accounts.
      </TabsContent>
      <TabsContent value="shortcuts" className="text-sm text-text-muted">
        Keyboard shortcuts.
      </TabsContent>
    </Tabs>
  );
}

/** Tab triggers with hover, focus and disabled forced on. */
function TabStates() {
  return (
    <Tabs defaultValue="active">
      <TabsList aria-label="Tab states">
        <TabsTrigger value="active">active</TabsTrigger>
        <TabsTrigger value="hover" className="force-hover">
          hover
        </TabsTrigger>
        <TabsTrigger value="focus" className="force-focus">
          focus
        </TabsTrigger>
        <TabsTrigger value="disabled" disabled>
          disabled
        </TabsTrigger>
      </TabsList>
    </Tabs>
  );
}

export function LayoutEntry() {
  return (
    <PreviewEntry title="Layout">
      <PreviewRow label="resizable">
        <SplitDemo />
      </PreviewRow>
      <PreviewRow label="separator">
        <span className="flex h-6 w-60 items-center gap-3 text-sm text-text-muted">
          Inbox
          <Separator orientation="vertical" tone="border" />
          Sent
        </span>
      </PreviewRow>
      <PreviewRow label="tabs">
        <TabsDemo />
      </PreviewRow>
      <PreviewRow label="tab states">
        <TabStates />
      </PreviewRow>
      <PreviewRow label="avatar">
        <Avatar size="sm">
          <AvatarFallback>AP</AvatarFallback>
        </Avatar>
        <Avatar>
          <AvatarFallback>AP</AvatarFallback>
        </Avatar>
        <Avatar size="lg">
          <AvatarFallback>AP</AvatarFallback>
        </Avatar>
        <Avatar shape="square">
          <AvatarFallback>R</AvatarFallback>
        </Avatar>
      </PreviewRow>
    </PreviewEntry>
  );
}
