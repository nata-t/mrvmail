// design-ref: app-frame | U4 fig:Ml8zBe:1:132 (page canvas and column only, Phase 1)
import { Providers } from "@/app/providers";
import { AppStatus } from "@/features/app-status";

export function App() {
  return (
    <Providers>
      <main className="min-h-screen bg-background text-foreground">
        <div className="mx-auto max-w-3xl px-6 pt-16">
          <AppStatus />
        </div>
      </main>
    </Providers>
  );
}
