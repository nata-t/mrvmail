// design-ref: settings-row | settings-row.tsx (label, muted description, control on the right); U10 fig:SMhKvO:2:26722 Contact Sales (a select beside its label); select.tsx; the account's real folders from folder-tree (U1 icons via their names only)
import { useAccountFolders, type FolderTreeNode } from "@/features/folder-tree";
import { SettingsRow } from "@/features/settings";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/shared/design-system";

/** The select's value for "the account's own folder of this kind". */
const OWN = "__own__";

export interface FolderPickerProps {
  accountId: number;
  label: string;
  description?: string;
  /** "Sent": names the account's own folder in the first choice. */
  kind: string;
  /** The chosen server path, or `null` for the account's own folder. */
  value: string | null;
  onChange: (path: string | null) => void;
}

interface Choice {
  path: string;
  label: string;
}

/** Every selectable folder, parents before children, indented by depth. */
export function folderChoices(nodes: readonly FolderTreeNode[], depth = 0): Choice[] {
  return nodes.flatMap((node) => {
    const own: Choice[] =
      node.selectable && node.remote_path !== null
        ? [{ path: node.remote_path, label: `${" ".repeat(depth)}${node.name}` }]
        : [];
    return [...own, ...folderChoices(node.children, depth + 1)];
  });
}

// ANCHOR: folder_picker
/** A copies setting's folder: the account's own one, or any selectable folder it has. */
export function FolderPicker({
  accountId,
  label,
  description,
  kind,
  value,
  onChange,
}: FolderPickerProps) {
  const folders = useAccountFolders(accountId, { showUnsubscribed: true });
  const choices = folderChoices(folders.data ?? []);
  const known = value !== null && choices.some((choice) => choice.path === value);
  return (
    <SettingsRow
      label={label}
      {...(description ? { description } : {})}
      control={(labelId) => (
        <Select
          value={value === null ? OWN : value}
          onValueChange={(next) => {
            onChange(next === OWN ? null : next);
          }}
        >
          <SelectTrigger aria-labelledby={labelId} className="w-56">
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value={OWN}>{kind} on this account</SelectItem>
            {value !== null && !known && <SelectItem value={value}>{value}</SelectItem>}
            {choices.map((choice) => (
              <SelectItem key={choice.path} value={choice.path}>
                {choice.label}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
      )}
    />
  );
}
// ANCHOR_END: folder_picker
