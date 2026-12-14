import type { ImportSource, JobId, JobSummary } from "./bindings";
import type { Transport } from "./transport";

type JobCalls = Pick<Transport, "startImport" | "cancelJob" | "listJobs" | "pickPath">;

/** Job calls in browser mode and tests: jobs are recorded, never run. */
export interface MockJobs {
  /** Every import started, in order; a job's ID is its position plus one. */
  readonly started: ImportSource[];
  readonly cancelled: JobId[];
}

/**
 * Starting an import only records it: tests then drive its progress with
 * `emit`. `pickedPath` is what the file dialog "picks" (`null`: the user
 * closed it).
 */
export function jobCalls(pickedPath: string | null): JobCalls & { jobs: MockJobs } {
  const jobs = { started: [] as ImportSource[], cancelled: [] as JobId[] };
  return {
    jobs,
    startImport: (source) => {
      jobs.started.push(source);
      return Promise.resolve(jobs.started.length);
    },
    cancelJob: (id) => {
      const known = id >= 1 && id <= jobs.started.length && !jobs.cancelled.includes(id);
      if (known) jobs.cancelled.push(id);
      return Promise.resolve(known);
    },
    listJobs: () => Promise.resolve<JobSummary[]>([]),
    pickPath: () => Promise.resolve(pickedPath),
  };
}
