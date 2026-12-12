import type { MessageRow } from "../bindings";
import { FolderFlag, MessageFlag } from "../mail-flags";
import { DEMO_ACCOUNTS, DEMO_FOLDERS, type DemoFolder } from "./demo-folders";
import { createRandom, type Random } from "./demo-random";
import { DEMO_PEOPLE, DEMO_SNIPPETS, DEMO_SUBJECTS } from "./demo-text";

/** A demo message and the folder it lives in. */
export interface DemoMessage {
  folderId: number;
  row: MessageRow;
}

/** "Now" for the demo: fixed, so lists and screenshots never drift. */
export const DEMO_NOW = Date.UTC(2026, 11, 1, 9, 30);
export const DEMO_MESSAGE_COUNT = 2_000;
const DEMO_SEED = 20_261_201;
const MINUTE = 60_000;
const DAY = 86_400_000;

interface ThreadSeed {
  id: number;
  subject: string;
}

/** Message dates over about 14 months, oldest first, denser near `DEMO_NOW`. */
function demoDates(random: Random, count: number): number[] {
  const age = () => Math.floor((random.next() ** 1.6 * 420 * DAY) / MINUTE) * MINUTE;
  return Array.from({ length: count }, () => DEMO_NOW - age()).sort((a, b) => a - b);
}

function pickFolder(random: Random): DemoFolder {
  const total = DEMO_FOLDERS.reduce((sum, folder) => sum + folder.weight, 0);
  let roll = random.next() * total;
  for (const folder of DEMO_FOLDERS) {
    roll -= folder.weight;
    if (roll < 0) {
      return folder;
    }
  }
  return random.pick(DEMO_FOLDERS);
}

function demoFlags(random: Random, folder: DemoFolder, date: number): number {
  const written = FolderFlag.SentMail | FolderFlag.Drafts | FolderFlag.Templates;
  const ownMail = (folder.flags & written) !== 0;
  const readChance = ownMail ? 1 : DEMO_NOW - date > 30 * DAY ? 0.97 : 0.55;
  let flags = random.chance(readChance) ? MessageFlag.Read : 0;
  flags |= random.chance(0.06) ? MessageFlag.Marked : 0;
  flags |= random.chance(0.1) ? MessageFlag.Replied : 0;
  return flags;
}

/** Joins a recent thread in the same folder about a third of the time. */
function pickThread(
  random: Random,
  threads: ThreadSeed[],
  nextId: () => number,
): { thread: ThreadSeed; isReply: boolean } {
  const recent = threads.slice(-8);
  if (recent.length > 0 && random.chance(0.35)) {
    return { thread: random.pick(recent), isReply: true };
  }
  const thread = { id: nextId(), subject: random.pick(DEMO_SUBJECTS) };
  threads.push(thread);
  return { thread, isReply: false };
}

function demoRow(random: Random, folder: DemoFolder, id: number, date: number): MessageRow {
  const account = DEMO_ACCOUNTS.find((a) => a.id === folder.accountId) ?? DEMO_ACCOUNTS[0];
  const person = random.pick(DEMO_PEOPLE);
  const outgoing = (folder.flags & FolderFlag.SentMail) !== 0;
  return {
    id,
    thread_id: null,
    date,
    sender: outgoing ? (account?.email ?? null) : person.email,
    sender_name: outgoing ? "Me" : person.name,
    recipients: outgoing ? person.email : (account?.email ?? null),
    subject: null,
    snippet: random.pick(DEMO_SNIPPETS),
    flags: demoFlags(random, folder, date),
    has_attachments: random.chance(0.12),
  };
}

// ANCHOR: generate_demo_mail
/** 2,000 messages across the demo folders, with threads, from a fixed seed. */
export function generateDemoMessages(seed = DEMO_SEED): DemoMessage[] {
  const random = createRandom(seed);
  const threadsByFolder = new Map<number, ThreadSeed[]>();
  let lastThreadId = 0;
  return demoDates(random, DEMO_MESSAGE_COUNT).map((date, index) => {
    const folder = pickFolder(random);
    const threads = threadsByFolder.get(folder.id) ?? [];
    threadsByFolder.set(folder.id, threads);
    const { thread, isReply } = pickThread(random, threads, () => ++lastThreadId);
    const row = demoRow(random, folder, index + 1, date);
    row.thread_id = thread.id;
    row.subject = isReply ? `Re: ${thread.subject}` : thread.subject;
    return { folderId: folder.id, row };
  });
}
// ANCHOR_END: generate_demo_mail
