import "@testing-library/jest-dom/vitest";

import { cleanup } from "@testing-library/react";
import { afterEach } from "vitest";

afterEach(() => {
  cleanup();
});

// jsdom has no matchMedia; the ThemeProvider asks it for the system theme.
// Tests that need a specific answer replace it with vi.stubGlobal.
if (typeof window.matchMedia !== "function") {
  Object.defineProperty(window, "matchMedia", {
    writable: true,
    value: (query: string) => ({
      matches: false,
      media: query,
      addEventListener: () => undefined,
      removeEventListener: () => undefined,
    }),
  });
}

// jsdom lacks the pointer-capture and scrolling APIs Radix Select calls.
const missingElementApis = {
  hasPointerCapture: () => false,
  releasePointerCapture: () => undefined,
  scrollIntoView: () => undefined,
};
for (const [name, value] of Object.entries(missingElementApis)) {
  if (!(name in Element.prototype)) {
    Object.defineProperty(Element.prototype, name, { value, writable: true, configurable: true });
  }
}

// jsdom has no ResizeObserver; cmdk (the command palette) observes its list.
if (typeof globalThis.ResizeObserver !== "function") {
  class NoopResizeObserver {
    observe(): void {}
    unobserve(): void {}
    disconnect(): void {}
  }
  globalThis.ResizeObserver = NoopResizeObserver;
}

// jsdom lays nothing out, so every element is 0×0 and a virtual list would
// show no rows. The virtual list's scroller gets a window-sized box instead
// (TanStack Virtual reads clientWidth and clientHeight); other elements keep 0.
const VIRTUAL_BOX = { clientWidth: 1024, clientHeight: 960 } as const;
for (const [name, size] of Object.entries(VIRTUAL_BOX)) {
  const jsdom = Object.getOwnPropertyDescriptor(Element.prototype, name);
  Object.defineProperty(HTMLElement.prototype, name, {
    configurable: true,
    get(this: HTMLElement) {
      if (this.hasAttribute("data-virtual-list")) return size;
      return (jsdom?.get?.call(this) as number | undefined) ?? 0;
    },
  });
}
