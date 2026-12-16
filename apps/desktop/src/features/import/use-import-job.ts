import {
  useCallback,
  useRef,
  useState,
  type Dispatch,
  type RefObject,
  type SetStateAction,
} from "react";

import {
  toCoreError,
  useCoreEvent,
  useTransport,
  type CoreEventOf,
  type ImportSource,
  type JobId,
} from "@/shared/core-client";
import { toast } from "@/shared/design-system";

import { finishedMessage, totalMessages, type ImportPhase } from "./import-dialog.logic";
import { IMPORT_JOB } from "./import.queries";
import { useImportDialogStore } from "./import.store";
import { useResumedImport, type Follow } from "./use-resumed-import";

type Finished = CoreEventOf<"JobFinished">;
type Finish = (event: Finished, before: number) => Promise<void>;
type SetPhase = Dispatch<SetStateAction<ImportPhase>>;
interface Running {
  jobId: JobId;
  /** Messages in every folder before the import. */
  before: number;
}

export interface ImportJob {
  phase: ImportPhase;
  start: (source: ImportSource) => Promise<void>;
  cancel: () => void;
  /** Back to choosing a source after a failure. */
  reset: () => void;
}

/** Ends the run: a failure stays on screen, anything else is a toast and `onEnd`. */
function useFinish(onEnd: () => void, setPhase: SetPhase): Finish {
  const transport = useTransport();
  return useCallback(
    async (event, before) => {
      const cancelled = event.error === "cancelled";
      if (!event.ok && !cancelled) {
        // A failed job retries by itself; here the user decides instead.
        void transport.cancelJob(event.job_id);
        const message = event.error ?? "The import failed.";
        setPhase({ step: "failed", message });
        // Nobody may be watching: a resumed import, or one left running.
        if (!useImportDialogStore.getState().open) toast(`The import stopped: ${message}`);
        return;
      }
      const added = totalMessages(await transport.listFolders()) - before;
      toast(finishedMessage(Math.max(0, added), cancelled));
      setPhase({ step: "choose" });
      onEnd();
    },
    [transport, onEnd, setPhase],
  );
}

/** Follows the running job's progress and ending. Endings of other imports are kept too. */
function useJobEvents(
  runningRef: RefObject<Running | null>,
  endings: Map<JobId, Finished>,
  finish: Finish,
  setPhase: SetPhase,
): void {
  useCoreEvent("JobFinished", (event) => {
    if (event.job_kind !== IMPORT_JOB) return;
    endings.set(event.job_id, event);
    const job = runningRef.current;
    if (job?.jobId !== event.job_id) return;
    runningRef.current = null;
    void finish(event, job.before);
  });
  useCoreEvent("JobProgress", (event) => {
    setPhase((now) =>
      now.step === "running" && now.jobId === event.job_id
        ? { ...now, done: event.done, total: event.total }
        : now,
    );
  });
}

/** Shows a job's progress, and ends the run at once if the job already ended. */
function useFollow(
  runningRef: RefObject<Running | null>,
  endings: Map<JobId, Finished>,
  finish: Finish,
  setPhase: SetPhase,
): Follow {
  return useCallback(
    async (jobId, before, progress) => {
      const done = progress?.progress_done ?? 0;
      const total = progress?.progress_total ?? 0;
      const resumed = progress !== undefined;
      setPhase({ step: "running", jobId, done, total, before, resumed });
      const early = endings.get(jobId);
      if (early) await finish(early, before);
      else runningRef.current = { jobId, before };
    },
    [runningRef, endings, finish, setPhase],
  );
}

// ANCHOR: use_import_job
/**
 * Runs one import at a time: starts the job, follows its progress, and when
 * it ends counts the new messages for a toast. `onEnd` runs after a success
 * or a cancel (the dialog closes); a failure stays on screen instead.
 */
export function useImportJob(onEnd: () => void): ImportJob {
  const transport = useTransport();
  const [phase, setPhase] = useState<ImportPhase>({ step: "choose" });
  // A small import can end before `startImport` resolves, so endings are kept.
  const [endings] = useState(() => new Map<JobId, Finished>());
  const runningRef = useRef<Running | null>(null);
  const finish = useFinish(onEnd, setPhase);
  useJobEvents(runningRef, endings, finish, setPhase);

  const follow = useFollow(runningRef, endings, finish, setPhase);
  useResumedImport(follow);

  const start = async (source: ImportSource) => {
    try {
      const before = totalMessages(await transport.listFolders());
      await follow(await transport.startImport(source), before);
    } catch (error) {
      setPhase({ step: "failed", message: toCoreError(error).message });
    }
  };
  const cancel = () => {
    if (runningRef.current) void transport.cancelJob(runningRef.current.jobId);
  };
  const reset = () => {
    setPhase({ step: "choose" });
  };
  return { phase, start, cancel, reset };
}
// ANCHOR_END: use_import_job
