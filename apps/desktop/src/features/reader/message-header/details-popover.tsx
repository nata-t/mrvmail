// design-ref: message-header, settings-row | U6 Page 2 right panel properties fig:Ml8zBe:1:174 (section title 12 / semibold muted; property rows: label column 14 medium --text-muted, value column 14 medium --text-primary, equal columns 10 apart, rows ≈ 20 apart); dropdown-menu__open__dark__01 popover surface; switch row from settings-row
import { z } from "zod";

import { useSetting, type EmailAddress, type HeaderView } from "@/shared/core-client";
import {
  Button,
  IconButton,
  Label,
  Popover,
  PopoverContent,
  PopoverTrigger,
  Separator,
  Switch,
  toast,
} from "@/shared/design-system";
import { fullTime } from "@/shared/format";

import { detailFields, type DetailField } from "./detail-fields.logic";

const SHOW_ALL = "reading.show_all_headers";
const showAllSchema = z.boolean();

// ANCHOR: details_popover
/** Every header field, a switch for the less common ones, and copyable addresses. */
export function DetailsPopover({ header }: { header: HeaderView }) {
  const [showAll, setShowAll] = useSetting(SHOW_ALL, showAllSchema, false);
  const fields = detailFields(header, fullTime(header.date));
  return (
    <Popover>
      <PopoverTrigger asChild>
        <IconButton icon="more" label="Message details" size="xs" />
      </PopoverTrigger>
      <PopoverContent align="end" className="w-96 p-0">
        <p className="px-4 pt-4 pb-2 text-xs font-semibold text-text-muted">Details</p>
        <dl className="flex max-h-96 flex-col gap-3 overflow-y-auto px-4 pb-4 text-sm">
          {fields.map((field) => (
            <FieldRow key={field.label} field={field} />
          ))}
        </dl>
        <Separator />
        <div className="flex items-center justify-between px-4 py-3">
          <Label htmlFor="show-all-headers" className="text-sm text-text-primary">
            Show all headers
          </Label>
          <Switch id="show-all-headers" checked={showAll} onCheckedChange={setShowAll} />
        </div>
      </PopoverContent>
    </Popover>
  );
}
// ANCHOR_END: details_popover

function FieldRow({ field }: { field: DetailField }) {
  return (
    <div className="grid grid-cols-3 gap-2.5">
      <dt className="font-medium text-text-muted">{field.label}</dt>
      <dd className="col-span-2 min-w-0 font-medium text-text-primary">
        {field.kind === "addresses"
          ? field.addresses.map((address) => (
              <AddressLine key={address.address} address={address} />
            ))
          : field.lines.map((line) => (
              <p key={line} className="wrap-break-word">
                {line}
              </p>
            ))}
      </dd>
    </div>
  );
}

function AddressLine({ address }: { address: EmailAddress }) {
  const copy = () => {
    void navigator.clipboard.writeText(address.address).then(() => toast("Address copied"));
  };
  return (
    <div className="group flex items-center justify-between gap-2">
      <p className="min-w-0 truncate">
        {address.name ? `${address.name} ` : ""}
        <span className="text-text-muted">
          {address.name ? `<${address.address}>` : address.address}
        </span>
      </p>
      <Button
        variant="ghost"
        size="xs"
        onClick={copy}
        aria-label={`Copy address ${address.address}`}
      >
        Copy
      </Button>
    </div>
  );
}
