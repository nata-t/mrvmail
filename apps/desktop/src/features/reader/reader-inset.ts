import { createContext, useContext } from "react";

/**
 * How far the reader's parts sit from its sides: a single message spans the
 * page (Page 1's 56 px), a message inside a conversation card sits 24 px in.
 */
export type ReaderInset = "page" | "card";

const InsetContext = createContext<ReaderInset>("page");

/** Sets the inset for everything inside it (a conversation card). */
export const ReaderInsetProvider = InsetContext.Provider;

// Whole class names, so Tailwind sees them.
const INSETS = {
  page: {
    px: "px-14",
    mx: "mx-14",
    headerY: "py-6",
    bodyEnd: "pb-10",
    attachmentsY: "mt-6 mb-10",
  },
  card: {
    px: "px-6",
    mx: "mx-6",
    headerY: "pt-5 pb-4",
    bodyEnd: "pb-6",
    attachmentsY: "mt-2 mb-6",
  },
} as const;

/** The side padding and margins for the reader part being drawn. */
export function useReaderInset() {
  return INSETS[useContext(InsetContext)];
}

/** Whether the part is drawn inside a conversation card. */
export function useInCard(): boolean {
  return useContext(InsetContext) === "card";
}
