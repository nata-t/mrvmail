# Design

The Add Account screens come from two references: the Notion Mail sign-in
screen (`screenshots/onboarding-welcome__sign-in__light__01.webp`, usage row
U7) for the narrow column, and the Contact Sales page
(`figma-export/contact-sales-page.png`, U10) for the wider forms and the
card of servers. There is no dark capture of either; the dark screens are
built from the dark tokens.

| Screen | Built from | Notes |
|---|---|---|
| Welcome (`onboarding-welcome`) | Sign-in column: drawing, bold heading over a faint subtitle, full-width buttons | `--onboarding-width` 330; the Office Club "growing" drawing (U2 `first-run`) in place of Notion's mark; no provider buttons until Phase 7 |
| Email step | Sign-in column without the provider buttons; "Email" label and helper text | Accent **Continue**, disabled until valid |
| Looking up | Contact Sales card, as still skeleton blocks (`loading-state`) | No progress bar: the lookup has no measurable progress |
| Configuration found | Contact Sales left column: heading, subtitle, warm-gray card of check-marked rows with hairline dividers | Security as label pills; red pill for "Not encrypted" (new `Badge` variant) |
| Manual form | Contact Sales form: labels above fields, two per row, selects with a chevron, left-aligned buttons | `--form-width` 440; "Couldn't find settings" uses `ErrorState` with the U2 `sync-error` drawing |
| Password and errors | Sign-in column; inline `Alert` (danger) | Copy from `verify-error.logic.ts` |
| Certificate | The design system's dialog (2.4.3) | Fingerprint in the mono type on the sunken fill |
| Success | Sign-in column with the U2 `send-success` drawing | **Open inbox** closes the tab |
| Sidebar accounts | `sidebar__default__light__01` footer rows; `sidebar-section`, `sidebar-item` | New `SidebarItem` row; "Add account" with the `plus` icon; an account row opens its settings |
| Account settings | `settings-modal`, `settings-row`: the Notion document column of rows (label over a muted description, control on the right, divider between rows); U10 Contact Sales fields | Thunderbird's account pages as segmented tabs; fields 224 wide; **Save** for server and identity rows, switches and selects save at once |
| Remove account | `dialog` (the alert-dialog panel), `toast` | "Also remove the saved password" checked; a `danger` confirm; "Account removed" |

![Welcome, light and dark](images/welcome.png)
![Welcome in the dark theme](images/welcome-dark.png)
![Configuration found in the dark theme](images/add-account-found-dark.png)
![Account settings in the dark theme](images/account-settings-dark.png)
![Removing an account, light](images/remove-account.png)

Accepted differences are in `design/references/catalog.md` under
`onboarding-welcome`, `account-connect`, `settings-modal`, `settings-row`,
`dialog` and `toast`.
