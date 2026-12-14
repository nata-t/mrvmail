// design-ref: import-wizard, dialog | fig:SMhKvO:2:21066 side-by-side option cards (two columns, 20 apart) above a path field and the dialog footer; U1 icons
import { useState } from "react";

import { useTransport, type ImportSource } from "@/shared/core-client";
import {
  Button,
  DialogClose,
  DialogFooter,
  Input,
  Label,
  RadioGroup,
} from "@/shared/design-system";

import { SOURCE_OPTIONS, sourceOption, type SourceKind } from "./import-sources";
import { SourceCard } from "./source-card";

export interface ImportFormProps {
  onStart: (source: ImportSource) => void;
}

/** Pick what to import and where it is, then Start. */
export function ImportForm({ onStart }: ImportFormProps) {
  const transport = useTransport();
  const [kind, setKind] = useState<SourceKind>("TbLocalFolders");
  const [path, setPath] = useState("");
  const option = sourceOption(kind);

  const choose = async () => {
    const picked = await transport.pickPath({ directory: option.directory, title: option.title });
    if (picked !== null) setPath(picked);
  };

  return (
    <form
      className="flex flex-col gap-4"
      onSubmit={(event) => {
        event.preventDefault();
        onStart({ kind, path: path.trim() });
      }}
    >
      <RadioGroup
        aria-label="What to import"
        value={kind}
        onValueChange={(value) => {
          setKind(value as SourceKind);
        }}
        className="grid-cols-2 gap-3"
      >
        {SOURCE_OPTIONS.map((each) => (
          <SourceCard key={each.kind} option={each} selected={each.kind === kind} />
        ))}
      </RadioGroup>
      <div className="flex flex-col gap-1.5">
        <Label htmlFor="import-path">{option.directory ? "Folder" : "File"}</Label>
        <div className="flex gap-2">
          <Input
            id="import-path"
            value={path}
            placeholder={option.directory ? "/path/to/folder" : "/path/to/file"}
            onChange={(event) => {
              setPath(event.target.value);
            }}
          />
          <Button type="button" variant="secondary" onClick={() => void choose()}>
            Choose…
          </Button>
        </div>
      </div>
      <DialogFooter>
        <DialogClose asChild>
          <Button type="button" variant="ghost">
            Close
          </Button>
        </DialogClose>
        <Button type="submit" disabled={path.trim() === ""}>
          Start import
        </Button>
      </DialogFooter>
    </form>
  );
}
