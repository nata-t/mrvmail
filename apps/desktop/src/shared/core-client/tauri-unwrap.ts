import { CoreRequestError, type CoreError } from "./core-error";

type CommandResult<T> = { status: "ok"; data: T } | { status: "error"; error: CoreError };

/** A command's value, or its `CommandError` thrown as a `CoreRequestError`. */
export function unwrap<T>(result: CommandResult<T>): T {
  if (result.status === "error") {
    throw new CoreRequestError(result.error);
  }
  return result.data;
}
