import type { EmailAddress } from "./bindings";

/** `"Ana Lee" <ana@x>` as an address; a bare address has no name. */
export function parseAddress(text: string): EmailAddress {
  const match = /^(.*)<([^>]+)>\s*$/.exec(text);
  if (!match) return { name: null, address: text.trim() };
  const name = (match[1] ?? "").trim().replace(/^"|"$/g, "");
  return { name: name || null, address: (match[2] ?? "").trim() };
}

/** A stored address list (`sender`, `recipients`), comma-separated. */
export function parseAddressList(list: string | null): EmailAddress[] {
  return list
    ? list
        .split(",")
        .filter((part) => part.trim())
        .map(parseAddress)
    : [];
}
