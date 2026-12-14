import type { ImportSource } from "@/shared/core-client";
import type { IconName } from "@/shared/design-system";

export type SourceKind = ImportSource["kind"];

/** One choice in the dialog, and how its path is picked. */
export interface SourceOption {
  kind: SourceKind;
  title: string;
  description: string;
  icon: IconName;
  /** The open dialog picks a folder, not a file. */
  directory: boolean;
}

const THUNDERBIRD: SourceOption = {
  kind: "TbLocalFolders",
  title: "Thunderbird folders",
  description: "Local Folders, or an account's folder in a Thunderbird profile, with its tree.",
  icon: "all-mail",
  directory: true,
};

export const SOURCE_OPTIONS: readonly SourceOption[] = [
  THUNDERBIRD,
  {
    kind: "Mbox",
    title: "Mbox file",
    description: "One mailbox file, as most mail programs export. It becomes one folder.",
    icon: "file",
    directory: false,
  },
  {
    kind: "Maildir",
    title: "Maildir",
    description: "A folder holding cur and new. It becomes one folder.",
    icon: "folder",
    directory: true,
  },
  {
    kind: "Eml",
    title: "Saved messages",
    description: "A folder of .eml files. It becomes one folder.",
    icon: "mail",
    directory: true,
  },
];

export function sourceOption(kind: SourceKind): SourceOption {
  return SOURCE_OPTIONS.find((option) => option.kind === kind) ?? THUNDERBIRD;
}
