import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogTitle,
} from "./alert-dialog";

function pressEscape() {
  fireEvent.keyDown(document.activeElement ?? document.body, { key: "Escape" });
}

function renderAlert() {
  render(
    <AlertDialog defaultOpen>
      <AlertDialogContent>
        <AlertDialogTitle>Empty the trash?</AlertDialogTitle>
        <AlertDialogDescription>12 messages will be deleted for good.</AlertDialogDescription>
        <AlertDialogCancel>Cancel</AlertDialogCancel>
        <AlertDialogAction variant="danger">Empty trash</AlertDialogAction>
      </AlertDialogContent>
    </AlertDialog>,
  );
}

describe("AlertDialog", () => {
  it("is an alertdialog that focuses Cancel first", async () => {
    renderAlert();
    expect(screen.getByRole("alertdialog", { name: "Empty the trash?" })).toBeInTheDocument();
    await waitFor(() => {
      expect(screen.getByRole("button", { name: "Cancel" })).toHaveFocus();
    });
    expect(screen.getByRole("button", { name: "Empty trash" })).toHaveAttribute(
      "data-variant",
      "danger",
    );
  });

  it("closes with Escape", async () => {
    renderAlert();
    pressEscape();
    await waitFor(() => {
      expect(screen.queryByRole("alertdialog")).not.toBeInTheDocument();
    });
  });
});
