// design-ref: app-frame | U4 (window background and padding only, Phase 1)
import { Providers } from "@/app/providers";
import { Card, CardHeader, CardTitle } from "@/shared/design-system";

export function App() {
  return (
    <Providers>
      <main className="min-h-screen bg-background p-6 text-foreground">
        <Card>
          <CardHeader>
            <CardTitle>mrvmail</CardTitle>
          </CardHeader>
        </Card>
      </main>
    </Providers>
  );
}
