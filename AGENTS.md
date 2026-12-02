# Working on Letterwick

Letterwick is a Windows-first, offline Tauri 2 mail and calendar prototype. Keep application code portable for Linux and macOS. Windows packaging and process-memory measurement live at the platform boundary.

## Local development

From the repository root, install dependencies with `npm ci` and launch the full desktop application with `npm run tauri dev`. It needs Node.js 24, stable Rust, and the platform prerequisites listed in README.md. On Windows, if Rust is installed but Cargo is missing from the current PowerShell session, run `$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"`. For an independent seeded mailbox, point `LETTERWICK_FIXTURE_DIR` at a new empty directory before launch.

## Where to make changes

- The Svelte/TypeScript interface is in `src/routes/`. Calendar date arithmetic and overlap layout live in `src/lib/calendar.ts`.
- The Rust commands, SQLite store, and first-launch fixtures are in `src-tauri/src/lib.rs`. Page mailbox summaries and fetch message bodies on selection. Preserve user changes across restarts.
- Message actions use declarative manifests. See `extensions/create-event.json`. The bundled example and user-installed actions use the same validator. Removing an action must preserve appointments created with it.
- Preserve the offline reading boundary when changing HTML mail rendering. Exercise the newsletter fixture with its inline image and check that displaying it makes no external requests.

## Verification

Use the checks that cover the change. The Windows CI sequence includes `npm run check`, `npm test`, `npm run build`, and `cargo test --locked --release --manifest-path src-tauri/Cargo.toml`. Build the Windows installer with `npm run tauri build -- --bundles nsis`.

The defining interaction starts in Mara Chen’s *Studio walkthrough* email. Create an event, change its time, save it, and verify its position in the week view. Back to email must restore the folder, search, selected message, and scroll position. Also exercise cancellation and reopening the saved event after restart.

For packaged-app or memory work, use `tools/verify.py` with the installed executable and a fresh output directory. The harness counts WebView2 descendants. Compare the same workload and memory metric with the baseline in `results/README.md`.

## Working conventions

Inspect the owning code before changing behaviour. Keep commits focused and independently reviewable where practical. For library, framework, and tool documentation, use the Context7 CLI outside the default sandbox: resolve the official library name with `npx ctx7@latest library`, then query the returned ID with `npx ctx7@latest docs`. Use at most three commands per question and report quota failures. General programming questions and repository inspection do not need a documentation lookup.
