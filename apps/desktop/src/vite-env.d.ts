/// <reference types="vite/client" />

interface ImportMetaEnv {
  /** "mock" in browser mode (`just dev-web`); unset inside Tauri. */
  readonly VITE_TRANSPORT?: "mock";
  /** "1" in a `--mode perf` build: B4's measuring page is kept (4.8.1). */
  readonly VITE_PERF_PAGE?: "1";
}

interface ImportMeta {
  readonly env: ImportMetaEnv;
}
