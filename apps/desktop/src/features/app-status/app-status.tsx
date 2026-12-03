// design-ref: app-frame | U4 fig:Ml8zBe:1:132 (page canvas only); shadcn Card, restyled in Phase 2.3
import { Card, CardContent, CardHeader, CardTitle } from "@/shared/design-system";

import { statusRows, type StatusRow } from "./app-status.logic";
import { useCoreInfo } from "./use-core-info";

/** The Core status card: what the Rust core reports about itself. */
export function AppStatus() {
  const coreInfo = useCoreInfo();
  return (
    <Card>
      <CardHeader>
        <CardTitle>Core status</CardTitle>
      </CardHeader>
      <CardContent>
        {coreInfo.isPending && <p className="text-muted-foreground">Reading the core…</p>}
        {coreInfo.isError && (
          <p role="alert" className="text-destructive">
            The core did not answer: {coreInfo.error.message}
          </p>
        )}
        {coreInfo.isSuccess && <StatusList rows={statusRows(coreInfo.data)} />}
      </CardContent>
    </Card>
  );
}

function StatusList({ rows }: { rows: StatusRow[] }) {
  return (
    <dl className="flex flex-col gap-2 text-sm">
      {rows.map((row) => (
        <div key={row.label} className="flex gap-6">
          <dt className="w-32 shrink-0 text-muted-foreground">{row.label}</dt>
          <dd className="min-w-0 break-all">{row.value}</dd>
        </div>
      ))}
    </dl>
  );
}
