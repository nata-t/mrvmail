/// <reference types="vite/client" />

interface ImportMetaEnv {
  /** "mock" in browser mode (`just dev-web`); unset inside Tauri. */
  readonly VITE_TRANSPORT?: "mock";
}

interface ImportMeta {
  readonly env: ImportMetaEnv;
}
