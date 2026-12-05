# The talogic channel signing key

The channel tool signs every plugin package and the channel index with one Ed25519 key.
daygic has the public key built in (`TALOGIC_PUBLIC_KEY` in daygic,
`features/plugin_channels/plugin_channels_config.rs`) and refuses an index or a package that
this key did not sign. ADR 0037 in daygic records the design.

Never put the private key in a repository, an issue, a pull request, a log or a chat.

## Where the key is kept

| Copy | Holder | Place |
|---|---|---|
| Signing copy | GitHub | The `CHANNEL_SIGNING_KEY` secret of this repository. GitHub never shows it again. |
| Backup | Ed (the repository owner) | Ed's password manager, in a secure note named "daygic channel signing key" with the public key next to it. |
| Working copy | Ed | `~/.config/daygic/channel-signing.key` on Ed's PC, outside every repository. |

The public key is in `channel/keys/talogic.pub`, and the channel site publishes it.

Check the backup once a year: the public key in the note must match `channel/keys/talogic.pub`.

## How daygic gets a new key

Only a new daygic release changes the talogic key. daygic does not read the key from the
channel site, because a person who takes over the site could then replace the key.

A daygic version trusts one talogic key. After a rotation, older daygic versions refuse the
new index and the new packages until the person updates daygic. Installed plugins keep running.

## Rotation runbook

### A planned rotation

1. Make a new key pair outside the repository:
   `cargo run -q -p daygic-channel-tool -- keygen --private <path outside the repo> --public channel/keys/talogic.pub`
2. Put the new private key in the password manager note. Keep the old key in the note, marked
   "retired", until step 6 is done.
3. Release daygic with the new public key in `TALOGIC_PUBLIC_KEY`.
4. Replace the `CHANNEL_SIGNING_KEY` secret with the new private key.
5. Commit `channel/keys/talogic.pub`, then release a new patch of every plugin, so that each
   package is signed with the new key. The channel workflow signs the index and runs
   `verify` before it publishes.
6. Install one plugin in the new daygic release to check it. Then delete the retired key from
   the password manager and from `~/.config/daygic`.

### A leaked key

A person with the key can sign a package that daygic trusts, but daygic reads only the
talogic channel site, so the person also needs the site or the GitHub account.

1. Check the GitHub account and this repository: sign-ins, deploy keys, Actions secrets and
   recent Pages deployments. Remove what you do not know.
2. Do the planned rotation at once, steps 1 to 5.
3. Delete the leaked key from every place at once. Do not keep a "retired" copy.
4. Tell the people who use daygic to update, and say which daygic version has the new key.

### A lost key

1. If the password manager note has the key, copy it back to `~/.config/daygic` and to the
   `CHANNEL_SIGNING_KEY` secret. Nothing else changes.
2. If the secret still works but no other copy exists, the channel keeps working. Do a planned
   rotation soon, because the secret cannot be read back.
3. If no copy works, the channel cannot publish. Do the planned rotation.
