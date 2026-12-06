# Security policy

Ignition is a local-first desktop app for X. This policy covers the X layer this
repository adds: `crates/x_core`, `crates/x_cli`, the desktop X panel, the
Ignition surface in the Termy XL desk, and the `ignition` binary that opens that
desk on its own. `termy-xcli` is the headless CLI over the same files.

The terminal engine underneath them is upstream Termy (MIT, © the Termy
authors). Bugs in tabs, panes, the PTY, the renderer, plugins, or the installer
belong with that project.

## Reporting a vulnerability

Open a private security advisory:

<https://github.com/jpanasuk-netizen/Ignition/security/advisories/new>

If that form is not available, open a normal issue that says only that you have
a security report, with no details, and a private channel will be opened.

Include what you did, what happened, the commit or version, and your platform.
Every report is read. This is a personal project: there is no bounty and no
response-time guarantee. Please give a fix a reasonable window before
publishing.

## What it reads

With the official API off, which is the default, reads never use an X API key.
In order:

| Path | What it uses | What it needs from you |
| --- | --- | --- |
| OpenCLI | your own logged-in Chrome session, through the Browser Bridge extension | Chrome signed in to X, and `@jackwener/opencli` on `PATH` |
| twitter-cli | your own X cookie | `TWITTER_AUTH_TOKEN` and `TWITTER_CT0`, or the browser cookie jar |
| mock | bundled fixtures | nothing, and no network |

The OpenCLI path runs `--window background`: it drives the tab you are already
signed in to and does not open a login form. Ignition never automates an X
login and never asks for your X password. `x doctor` only reports whether each
path is `working`, `missing`, or `not logged in`; it does not log in and does
not post.

A cookie you export is a live credential for your account. Keep it in the
environment of the shell that runs the CLI. There is no setting that reads it
from `x.toml`.

## What it stores

Secrets go to the operating-system credential store. Everything else stays in
plain local files.

**Secrets** use the OS keychain (Credential Manager, Keychain, Secret Service)
under the service name `termy-x`. Plugin secrets belong to the terminal and use
a different service. Under `termy-x`:

| Secret | Written when |
| --- | --- |
| X OAuth 2.0 tokens | `x auth` exchanges a code, official API only |
| Supabase anon key | you configure account sync |
| Supabase session token | you sign in to account sync |
| Grok (xAI) API key | you save one to draft takes |
| Treg token | you save one to draft takes |

If the keychain is unavailable, the same value is written to `x-tokens.json`,
`supabase-secrets.json`, or `reply-guy-secrets.json` in the config directory,
created `0600` on macOS and Linux. Windows has no POSIX mode bits, so there the
file relies on the permissions of your `%APPDATA%` profile.

**The Supabase password is used once and not kept.** It is sent to
`{url}/auth/v1/token` with `grant_type=password`, then discarded. It is not
stored, not written to `x.toml`, not logged, and error text that would echo it
back is scrubbed. Only the returned session is kept.

**Everything else** stays on the machine, in `%APPDATA%\termy` on Windows or
`~/.config/termy` elsewhere:

| File | Holds |
| --- | --- |
| `x.toml` | preferences: provider, limits, art, `official_api.enabled` |
| `x-action-state.db` | handles, post ids, and short receipts for likes, follows, and reposts |
| `desk.db` | fetched public posts, drafts, replied ids, and metric snapshots |
| `x-drafts.json`, `x-reply-queue.json`, and other `x-*.json` | drafts, the reply queue, saved feeds, cached follower lists, and the inbox |

OAuth tokens and sync secrets are never written to `x.toml`. An AI or Hermes key
that you save in settings is, so treat that file as private. Termy XL keeps its
own reports and drafts in `%APPDATA%\Termy XL` (or `TERMY_XL_DATA_DIR`).

**Account sync is optional and off.** It stays off until three things exist on
that machine: `supabase_url` in `x.toml`, an anon key in the secret store, and a
signed-in session. Until then the app runs from the local database and the
status line reads `off`. Sync copies likes, follows, reposts, and receipts to
your other signed-in PCs. It never posts, likes, or follows on X. The anon key
is publishable by design: row level security, not secrecy, is what scopes a row
to its owner. The SQL in `supabase/migrations/` turns it on for both tables, so
a signed-in user can read and write only their own rows.

**To revoke.** Sign out of account sync to forget the session on this PC.
Delete the `termy-x` item in your OS credential manager to remove the stored
tokens and anon key. Delete `%APPDATA%\termy` (or `~/.config/termy`) to remove
the local databases, drafts, and settings. Signing out of X in the browser, or
unsetting `TWITTER_AUTH_TOKEN` and `TWITTER_CT0`, ends the read path.

## What it never does

- **Never posts on its own.** Every write path stops at a confirmation. The CLI
  prints every part and its weighted count, then waits for you to type `yes`, or
  takes `--confirm yes` as a non-interactive approval for one write. That run
  does not retry. The panel opens a dialog with the exact text of each part.
  `--dry-run` prints the same plan and sends nothing. The mock and preview
  providers cannot post at all. A write that cannot be confirmed is reported
  as unconfirmed, never as done, and is not retried.
- **Never uses the official X API by default.** `official_api.enabled = false`
  is the default, and a test asserts it. With it off there is no X API call, no
  X API key, and no per-call billing. Turning it on takes a manual edit plus
  `x auth`. The cost figures in the status line are labelled estimates, not a
  bill.
- **Never logs in for you.** No X password is collected, stored, or automated.
- **Never runs a scheduler.** `desk.db` has a `scheduled_posts` table, but
  nothing in the UI or the CLI drains it. Nothing posts while you are away.
- **No telemetry, analytics, or crash reporting** in the X layer.
- **No paid xAI search path is built in.** It and its key file were removed from
  the Trends Desk and are not read here. Takes are separate: a Grok or Treg key
  you save is used for draft text only, and the next table says where that text
  goes.

## What leaves the machine

| Action | Goes to |
| --- | --- |
| timeline, search, thread, lookup, trends, publishing | x.com, through your own browser session or cookie |
| research | Reddit and YouTube search, a web reader, RSS, `yt-dlp` |
| AI drafts | the endpoint you configured; the default is a local Ollama at `http://127.0.0.1:11434/v1` |
| takes and Ask here | a local `grok` or Hermes CLI by default, `treg.to` with a saved Treg key, otherwise your AI endpoint |
| account sync, only while signed in | the Supabase project named in `x.toml` |
| update check | GitHub releases |

Takes and Ask here send the source post text along with the prompt.

A release build can compile in a default Supabase project URL and publishable
key. The placeholder `REPLACE_WITH_TERMY_X_SUPABASE_DEFAULT_ANON_KEY` in the
source is not a key, and without a real one sync stays off.

## What this does not protect against

This is a local-first app, so the boundary is your user account, not a server.

- Anything running as you can read the same files and drive the same browser
  profile. The confirmation dialog protects you from the app posting by
  mistake, not from malware on your machine.
- A file named `x.exe` is not this app, and this policy cannot vouch for one.
  The packaged CLI is `termy-xcli`.
- A cookie in your environment is visible to anything that can read your shell
  environment. The browser-session path avoids that.
- Plugins are trusted code. They run through Bun with your account's file,
  network, and process access; the manifest checks are not a sandbox. Install
  plugins whose source you trust.
- Reads go through your real browser session, so X sees them as your normal
  activity. Rate limits and X's terms are yours to keep.

## Not in scope

- The terminal engine, PTY, renderer, plugins, and installer from upstream
  [Termy](https://github.com/lassejlv/termy). Report those upstream.
- OpenCLI, twitter-cli, Chrome, Ollama, Supabase, and X itself.
- Anything you built with your own keys, or a fork you edited.

## Versions

There are no tagged releases yet, so `main` is the only supported version. A
report against an old commit is still welcome; it may be fixed on `main` only.
