import { fileURLToPath } from "node:url";
import process from "node:process";

import tailwindcss from "@tailwindcss/vite";
import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";

import { serveReferences } from "./vite.serve-references";

const host = process.env.TAURI_DEV_HOST;

// https://v2.tauri.app/start/frontend/vite/
export default defineConfig(({ mode }) => ({
  plugins: [react(), tailwindcss(), serveReferences()],
  // `vite --mode web` runs the UI in a plain browser against MockTransport.
  // `vite build --mode perf` keeps B4's measuring page in a production build
  // (4.8.1), so the scroll is timed with the React that ships.
  define: {
    ...(mode === "web" ? { "import.meta.env.VITE_TRANSPORT": JSON.stringify("mock") } : {}),
    ...(mode === "perf" ? { "import.meta.env.VITE_PERF_PAGE": JSON.stringify("1") } : {}),
  },
  resolve: {
    alias: { "@": fileURLToPath(new URL("./src", import.meta.url)) },
  },
  // Keep Rust compile errors visible in the terminal.
  clearScreen: false,
  server: {
    // Tauri loads the dev server from a fixed port, so fail instead of moving.
    port: 1420,
    strictPort: true,
    host: host ?? false,
    ws: host ? { protocol: "ws", host, port: 1421 } : undefined,
    watch: { ignored: ["**/src-tauri/**"] },
  },
}));
