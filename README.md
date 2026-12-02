# Letterwick

Letterwick is an offline mail and calendar prototype for Windows. Its Teal & Ochre interface pairs a searchable mailbox with a five-day calendar. The SQLite fixture contains 10,000 fictional messages. All data stays on the device.

## Try the workflow

1. Open Mara Chen’s **Studio walkthrough** email in Inbox.
2. Choose **Create event**, adjust the suggested Thursday appointment, and save.
3. The week view opens with the appointment highlighted. Select **Back to email** to return to the same message. Select a calendar event to edit it.

The program remembers saved appointments, installed actions, pane widths and density. Open **Preferences** to manage them. macOS and Linux builds are unverified.

## Develop

Install Node.js 24, stable Rust for your platform, and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/). Windows builds need MSVC C++ build tools, the Windows SDK and WebView2. Run `npm ci` once, then **`npm run tauri dev`**. This launches the seeded desktop preview with no account setup. To use a separate fixture, set `LETTERWICK_FIXTURE_DIR` to an empty directory.

Run `npm run check`, `npm test`, `npm run build`, and `cargo test --release --manifest-path src-tauri/Cargo.toml` to check a change. Build the installer with `npm run tauri build -- --bundles nsis`.

## Add a message action

Copy [the sample manifest](extensions/create-event.json), give it a unique ID and label, and install the JSON file in Preferences. Version 1 supports the message context and the draft-event host action. Reinstalling an ID replaces its definition. Disabling or removing a manifest preserves saved appointments. The built-in sample goes through the same validator on first launch.

## Windows verification

The Windows workflow builds an installer on a clean runner, installs it, and drives the release through WebView2. To reproduce locally, install Python packages `playwright` and `psutil` and run `python tools/verify.py PATH_TO_INSTALLED_EXE OUTPUT_DIRECTORY`. The report records MiB as pairs of private working set and private bytes, including WebView2 descendants. The harness uses three independent database/WebView profiles, enables a loopback debugging endpoint for automation, and puts the page offline during the measured interaction. Screenshots show the installed application. Fixture directories are left available for inspection.

GPL-3.0-only. See [LICENSE](LICENSE).
