// design-ref: settings-modal, settings-row, loading-state, error-state | U5 fig:Ml8zBe:1:174 document column; settings-row.tsx rows (the account name over its address and "IMAP account" in --text-muted, an Edit button on the right); list-skeleton.tsx while loading; error-state.tsx when the account can't be read
import { openAccountSetup, useAccounts } from "@/features/account-setup";
import { SettingsRow } from "@/features/settings";
import { toCoreError, type AccountId } from "@/shared/core-client";
import { Button, ErrorState, Icon, ListSkeleton } from "@/shared/design-system";

import { AccountPage } from "../account-page/account-page";
import { accountTitle } from "../account-name/account-name.logic";
import { useAccountDetails } from "../account-settings.queries";
import { useSelectedAccount } from "../selected-account.store";

function AccountList({ onOpen }: { onOpen: (id: AccountId) => void }) {
  const accounts = useAccounts();
  const mail = (accounts.data ?? []).filter((account) => account.kind !== "local");
  return (
    <section aria-label="Mail accounts" className="flex flex-col gap-2">
      <p className="text-sm text-text-secondary">
        Change an account's servers, identity, folders and password, or remove it.
      </p>
      <div>
        {mail.map((account) => {
          const { name, address } = accountTitle(account);
          return (
            <SettingsRow
              key={account.id}
              label={name}
              description={address ? `${address} · IMAP account` : "IMAP account"}
              control={() => (
                <Button
                  variant="secondary"
                  size="sm"
                  aria-label={`Edit ${name}`}
                  onClick={() => {
                    onOpen(account.id);
                  }}
                >
                  Edit
                </Button>
              )}
            />
          );
        })}
      </div>
      <div>
        <Button
          variant="ghost"
          size="sm"
          onClick={() => {
            openAccountSetup();
          }}
        >
          <Icon name="plus" size="sm" />
          Add account
        </Button>
      </div>
    </section>
  );
}

function SelectedAccount({ id, onBack }: { id: AccountId; onBack: () => void }) {
  const details = useAccountDetails(id);
  if (details.isPending)
    return <ListSkeleton rows={4} shape="folder" label="Loading the account" />;
  if (details.isError) {
    return (
      <ErrorState
        size="inline"
        title="Couldn't open this account"
        body={toCoreError(details.error).message}
        action={
          <Button variant="secondary" onClick={onBack}>
            All accounts
          </Button>
        }
      />
    );
  }
  return <AccountPage account={details.data} onBack={onBack} />;
}

// ANCHOR: accounts_page
/** Settings → Accounts: the mail accounts, or the one picked from here or the sidebar. */
export function AccountsPage() {
  const { accountId, select } = useSelectedAccount();
  if (accountId === null) return <AccountList onOpen={select} />;
  return (
    <SelectedAccount
      id={accountId}
      onBack={() => {
        select(null);
      }}
    />
  );
}
// ANCHOR_END: accounts_page
