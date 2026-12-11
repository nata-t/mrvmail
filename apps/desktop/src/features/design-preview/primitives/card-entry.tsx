// design-ref: app-frame | card.tsx as Phase 1 left it (shadcn default, not yet matched to a reference; checked in the 2.6.5 pixel pass)
import {
  Button,
  Card,
  CardAction,
  CardContent,
  CardDescription,
  CardFooter,
  CardHeader,
  CardTitle,
} from "@/shared/design-system";

import { PreviewEntry, PreviewRow } from "./preview-grid";

const sizes = ["default", "sm"] as const;

/** The card in both sizes, with every part: header, action, content and footer. */
export function CardEntry() {
  return (
    <PreviewEntry title="Card">
      <PreviewRow label="sizes">
        {sizes.map((size) => (
          <Card key={size} size={size} className="w-72" aria-label={`${size} card`}>
            <CardHeader>
              <CardTitle>Storage</CardTitle>
              <CardDescription>2.1 GB of 15 GB used.</CardDescription>
              <CardAction>
                <Button variant="ghost" size="xs">
                  Manage
                </Button>
              </CardAction>
            </CardHeader>
            <CardContent className="text-text-muted">Attachments take the most space.</CardContent>
            <CardFooter>
              <Button variant="secondary" size="sm">
                Free up space
              </Button>
            </CardFooter>
          </Card>
        ))}
      </PreviewRow>
    </PreviewEntry>
  );
}
