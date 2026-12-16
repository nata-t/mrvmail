import { describe, expect, it } from "vitest";

import type { JobState, JobSummary } from "@/shared/core-client";

import { IMPORT_JOB } from "./import.queries";
import { unfinishedImport } from "./use-resumed-import";

function job(id: number, state: JobState, kind = IMPORT_JOB): JobSummary {
  return { id, kind, state, progress_done: null, progress_total: null, last_error: null };
}

describe("unfinishedImport", () => {
  it("finds a queued or running import", () => {
    expect(unfinishedImport([job(1, "Done"), job(2, "Queued")])?.id).toBe(2);
    expect(unfinishedImport([job(3, "Running")])?.id).toBe(3);
  });

  it("ignores finished imports and other kinds of job", () => {
    expect(unfinishedImport([job(1, "Done"), job(2, "Failed")])).toBeUndefined();
    expect(unfinishedImport([job(3, "Running", "index_messages")])).toBeUndefined();
    expect(unfinishedImport([])).toBeUndefined();
  });
});
