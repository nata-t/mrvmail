// design-ref: list-header, dropdown-menu | inbox-list__default__light__01 and reader-split__selected__light__01 (top bar: title 14px / 542 in --text-primary on the left, icon buttons on the right); U4 fig:Ml8zBe:1:132 Top bar (padding 16, icons 20 → 52 tall); dropdown-menu.tsx (radio groups with muted labels); count in --text-muted like the sidebar's counts
import type { ViewOptions } from "@/shared/core-client";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuLabel,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
  IconButton,
} from "@/shared/design-system";

import { GROUPINGS, isGrouping, isSortColumn, SORT_COLUMNS, withSort } from "./list-header.logic";

export interface ListHeaderProps {
  title: string;
  /** How many messages the view holds. */
  count: number;
  options: ViewOptions;
  onOptionsChange: (options: ViewOptions) => void;
}

// ANCHOR: list_header
/** The bar above the list: the folder's name and count, and the sort menu. */
export function ListHeader({ title, count, options, onOptionsChange }: ListHeaderProps) {
  return (
    <header className="flex shrink-0 items-center gap-2 px-4 py-3">
      <h2 className="min-w-0 truncate text-sm font-label text-text-primary">{title}</h2>
      <span className="text-sm text-text-muted tabular-nums">{count}</span>
      <div className="ms-auto">
        <SortMenu options={options} onOptionsChange={onOptionsChange} />
      </div>
    </header>
  );
}
// ANCHOR_END: list_header

function SortMenu({
  options,
  onOptionsChange,
}: Pick<ListHeaderProps, "options" | "onOptionsChange">) {
  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild>
        <IconButton icon="list" label="Sort and view" />
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end">
        <DropdownMenuLabel>Sort by</DropdownMenuLabel>
        <DropdownMenuRadioGroup
          value={options.sort}
          onValueChange={(value) => {
            if (isSortColumn(value)) onOptionsChange(withSort(options, value));
          }}
        >
          {SORT_COLUMNS.map(({ column, label }) => (
            <DropdownMenuRadioItem key={column} value={column}>
              {label}
            </DropdownMenuRadioItem>
          ))}
        </DropdownMenuRadioGroup>
        <DropdownMenuSeparator />
        <DropdownMenuRadioGroup
          value={options.descending ? "descending" : "ascending"}
          onValueChange={(value) => {
            onOptionsChange({ ...options, descending: value === "descending" });
          }}
        >
          <DropdownMenuRadioItem value="ascending">Ascending</DropdownMenuRadioItem>
          <DropdownMenuRadioItem value="descending">Descending</DropdownMenuRadioItem>
        </DropdownMenuRadioGroup>
        <DropdownMenuSeparator />
        <DropdownMenuRadioGroup
          value={options.grouping}
          onValueChange={(value) => {
            if (isGrouping(value)) onOptionsChange({ ...options, grouping: value });
          }}
        >
          {GROUPINGS.map(({ grouping, label }) => (
            <DropdownMenuRadioItem key={grouping} value={grouping}>
              {label}
            </DropdownMenuRadioItem>
          ))}
        </DropdownMenuRadioGroup>
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
