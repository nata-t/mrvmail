# Data model

No new tables or migrations. Refresh tokens live in the keychain under `oauth://<issuer>/<username>`; the granted scope is stored in `settings` scope `account:<id>`, key `oauth.granted_scope`; the server row uses `auth = 'oauth2'`.
