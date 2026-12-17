import { fireEvent, screen, waitFor } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { createMockTransport, type AttachmentView } from "@/shared/core-client";
import { Toaster } from "@/shared/design-system";
import { renderWithCore } from "@/test/render-with-core";

import { AttachmentList } from "./attachment-list";

function attachment(id: number, file_name: string, content_type: string, size: number) {
  return {
    id,
    part_id: String(id),
    file_name,
    content_type,
    size,
    content_id: null,
    is_inline: false,
  };
}

/** IDs follow the mock's catalogue: `n % 10` picks the file the mock knows. */
const ATTACHMENTS: AttachmentView[] = [
  attachment(10, "Q4 planning notes.pdf", "application/pdf", 248_312),
  attachment(11, "site-visit.png", "image/png", 1_204_118),
  { ...attachment(12, "logo.png", "image/png", 2_000), is_inline: true },
  attachment(13, "setup.sh", "application/x-sh", 912),
];

function renderList(transport = createMockTransport()) {
  renderWithCore(
    <>
      <AttachmentList
        messageId={1}
        attachments={ATTACHMENTS}
        thumbnailUrl={(id) => `mrv://localhost/attachment/${String(id)}`}
      />
      <Toaster />
    </>,
    transport,
  );
  return transport;
}

function openMenu(fileName: string) {
  const trigger = screen.getByRole("button", { name: `More actions for ${fileName}` });
  fireEvent.pointerDown(trigger, { button: 0, ctrlKey: false });
}

describe("AttachmentList", () => {
  it("shows the count, total size and one chip per listed attachment", () => {
    renderList();
    const list = screen.getByRole("region", { name: "Attachments" });
    expect(list).toHaveTextContent("3 attachments · 1.4 MB");
    expect(screen.getAllByRole("listitem")).toHaveLength(3);
    expect(screen.queryByText("logo.png")).not.toBeInTheDocument();
    expect(screen.getByText("242 KB")).toBeInTheDocument();
  });

  it("shows images as thumbnails and other files by icon", () => {
    renderList();
    const image = screen.getByRole("button", { name: /^site-visit\.png/ }).querySelector("img");
    expect(image).toHaveAttribute("src", "mrv://localhost/attachment/11");
    const pdf = screen.getByRole("button", { name: /^Q4 planning notes\.pdf/ });
    expect(pdf.querySelector("img")).toBeNull();
  });

  it("renders nothing when every attachment is inline", () => {
    renderWithCore(
      <AttachmentList
        messageId={1}
        attachments={[ATTACHMENTS[2] as AttachmentView]}
        thumbnailUrl={String}
      />,
    );
    expect(screen.queryByRole("region", { name: "Attachments" })).not.toBeInTheDocument();
  });

  it("opens on click", async () => {
    const transport = renderList();
    fireEvent.click(screen.getByRole("button", { name: /^Q4 planning notes\.pdf/ }));
    await waitFor(() => {
      expect(transport.attachments.opened).toEqual([10]);
    });
  });

  it("asks before opening a program, and opens only on yes", async () => {
    const transport = renderList();
    fireEvent.click(screen.getByRole("button", { name: /^setup\.sh/ }));
    const dialog = await screen.findByRole("alertdialog", { name: "Open setup.sh?" });
    expect(transport.attachments.opened).toEqual([]);
    fireEvent.click(screen.getByRole("button", { name: "Open" }));
    await waitFor(() => {
      expect(transport.attachments.opened).toEqual([13]);
    });
    expect(dialog).not.toBeInTheDocument();
  });

  it("saves one through the save dialog and confirms with a toast", async () => {
    const transport = renderList();
    openMenu("Q4 planning notes.pdf");
    fireEvent.click(await screen.findByRole("menuitem", { name: "Save as…" }));
    const path = "/home/me/Archive/Q4 planning notes.pdf";
    expect(await screen.findByText(`Saved to ${path}`)).toBeInTheDocument();
    expect(transport.attachments.saved).toEqual([path]);
  });

  it("saves all into the picked folder, from the header or a menu", async () => {
    const transport = renderList();
    fireEvent.click(screen.getByRole("button", { name: "Save all" }));
    expect(await screen.findByText("Saved to /home/me/Archive")).toBeInTheDocument();
    openMenu("site-visit.png");
    fireEvent.click(await screen.findByRole("menuitem", { name: "Save all" }));
    await waitFor(() => {
      expect(transport.attachments.saved).toEqual(["/home/me/Archive", "/home/me/Archive"]);
    });
  });

  it("does nothing when the dialog is closed", async () => {
    const transport = renderList(createMockTransport({ pickedPath: null }));
    fireEvent.click(screen.getByRole("button", { name: "Save all" }));
    await new Promise((resolve) => setTimeout(resolve, 20));
    expect(transport.attachments.saved).toEqual([]);
  });
});
