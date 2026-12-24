# Design

The new screens extend Phase 6's Add Account flow and settings, from the same
references: the Notion Mail sign-in screen
(`screenshots/onboarding-welcome__sign-in__light__01.webp`, U7) and the
settings rows.

| Screen | Built from | Notes |
|---|---|---|
| Provider button (`account-connect`) | The capture's outlined "Continue with Google / Microsoft" buttons: full width, icon left, label centred | Shown on the found card in place of Continue; the library has no provider marks, so U1 `browser` stands in (`missing-reference`) |
| Waiting (`oauth-waiting`) | The sign-in column: drawing, heading over a faint subtitle, full-width buttons | U2 `browser-sign-in` (Office Club *on-the-laptop*); **Open the browser again** waits for the 3 s cooldown |
| Errors (`error-state`) | The password step's danger `Alert` | "The sign-in didn't finish" as the title |
| App password | The capture's accent link and faint helper line | Provider-specific advice |
| Sign-in section (`settings-row`) | Settings rows with a secondary button, as "Change password" | Sign in again, Test connection, Use an app password instead |
| Sidebar mark (`sidebar-item`) | Where the references put counts | U1 `warning` in `--danger`; a toast offers **Sign in** |

![The sign-in section in settings](images/oauth-settings.png)

![A denied consent](images/oauth-denied-dark.png)
