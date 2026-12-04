# What's next

**Phase 2: Design language and component preview** turns the user's reference
library into a design system: tokens taken from the Figma references, the Notion
Icons set behind an `<Icon>` component, the Club illustrations, restyled shadcn
primitives, and a Design Preview that shows every component next to its
reference.

It builds directly on this phase:

- The status card's plain shadcn `Card` gets its real look.
- The `design-system` folder and the boundary rules decide where every new
  component lives.
- `MockTransport` and browser mode power the Design Preview.
- The design lint rules (`no-raw-design-values`, `require-design-ref`) join the
  ESLint setup from 1.4.
