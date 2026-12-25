# HASHOUT_LOG · src-tauri · formskills

Living log for formskills' desktop shell. Source files stay comment-free; what they would have said lives here.

Current build version: v0.17.2
Last updated: 2026-12-25 · v0.17.2 the window waits for the last save before it closes; 2026-12-23 · v0.17.1 no browser menu on right-click inside a demo or an extension's panel; 2026-12-21 · v0.17.0 version bump only; 2026-12-15 · v0.16.0 the titlebar, the macOS menu bar, agent start and the provider commands; 2026-12-11 · v0.15.1 version bump only; v0.15.0 FormPortal opens on Windows without cmd.exe; the AppImage's Wayland libraries; the interface size engine; the applications menu entry; the opener is waited for; 2026-11-30 · v0.14.0 version bump only; 2026-11-20 · v0.13.0 version bump only; v0.12.0 version bump only; 2026-11-19 · v0.11.0 version bump only; 2026-11-11 · the unused BACKGROUND colour removed; 2026-11-10 · install_remove for a project folder that is gone; 2026-11-03 · v0.7.5 the bundle names the publisher and the licence; 2026-10-25 · the install commands; one app at a time, pins, your own skills; search and the check commands; the edit commands; read_file and download; library and refresh; the shell

## v0.17.2 · closing the window {#v0-17-2}

### chrome.rs, lib.rs · the window waits for the last save
- refers-to: src-tauri/src/chrome.rs :: hold_close, close_held, close_ready, forward_menu, QUIT · src-tauri/src/lib.rs :: run
- kind: decision
- logged: v0.17.2 · 2026-12-25

`CloseRequested` on the main window is always held, and the page is asked to save first. A page that is stuck must not keep the window open for ever, so the shell closes it after three seconds unless `close_held` came. `CLOSE_ASK` counts asks and answers, so a timer left over from an earlier close never ends a window that has answered since. `close_ready` destroys the window, which does not ask again; the program ends with its last window. The splash is not held.

On macOS the system's own Quit item ends the program without asking a window, so the app menu has its own Quit item with the same name and `Cmd+Q`, which closes the main window. Quitting from the Dock or at log out still goes the system's way. Not run on macOS.

## v0.17.1 · right-click inside frames {#v0-17-1}

### browser_menu.rs, lib.rs · no browser menu inside a demo or an extension's panel
- refers-to: src-tauri/src/browser_menu.rs :: FRAMES · src-tauri/src/lib.rs :: run
- kind: fix
- logged: v0.17.1 · 2026-12-23

The demo frame and the extension frames are sandboxed without `allow-same-origin`, so `browser-menu.ts` in the window's page cannot reach into them. The shell runs the family's `FRAMES` script in every frame instead: the browser's menu opens only where text is typed. The windows come from `tauri.conf.json`, so there is no window builder to give the script to; a plugin named `browser-menu` with no commands carries it, and needs no capability. The script does nothing in the window's own page. No sandbox or content security policy changed, and nothing is written into the framed pages.

## v0.16.0 · the Android suite update {#v0-16-0}

### chrome.rs · titlebar, menu bar, agents and providers
- refers-to: src-tauri/src/chrome.rs · src-tauri/src/lib.rs :: run · src-tauri/capabilities/default.json
- kind: feature
- logged: v0.16.0 · 2026-12-15

`apply` turns the main window's decorations off at start on Windows, and on Linux unless `window.desktop_titlebar` is set in `settings.json`; macOS keeps its decorations and traffic lights. The setting is read at start only, so changing it says "the next time FormSkills opens" instead of rebuilding the titlebar under the person. `menu_set` builds the macOS menu bar from the window's command list, with the app menu (About, Services, Hide, Quit) first and the platform's own Undo, Cut, Copy, Paste, Select All, Minimise and Zoom items where the list asks for them; on other systems it does nothing. `agent_start` opens a terminal in the chosen folder: Terminal through a `.command` script on macOS, `cmd /c start` on Windows, the first of eight terminals found on Linux; Cursor and Antigravity are editors and get the folder as their argument. The provider commands are thin calls into `formskills_core::providers`. Capabilities add the window calls the titlebar needs (minimise, toggle maximise, close, start dragging and resize dragging, is maximised).

## v0.15.0 · the FormAI suite update {#v0-15-0}

### src/extensions.rs · FormPortal opens on Windows without cmd.exe
- refers-to: src-tauri/src/extensions.rs :: open_portal, PORTAL
- kind: fix
- logged: v0.15.0 · 2026-12-11

The shell starts one outside program: the system's handler for the `formai://extensions?product=formskills` link that opens FormPortal. On Windows it went through `cmd /C start "" <link>`, so cmd.exe parsed words the app made (a link with `&`, `^` or `%` would be split or changed) and a console window flashed. It now hands the link to `rundll32.exe url.dll,FileProtocolHandler`, which asks the shell to open it with no command interpreter in between and no console; the link goes through as one word. macOS (`open`) and Linux (`xdg-open`) start their opener directly as before. formskills starts no agent program, has no terminal tab and no Chat, so the family's other launch rules have nothing else to cover here.

### src/system_wayland.rs, src/main.rs · the AppImage uses the system's Wayland libraries
- refers-to: src-tauri/src/system_wayland.rs :: use_system_wayland · src-tauri/src/main.rs :: main
- kind: fix
- logged: v0.15.0 · 2026-12-11

The Linux AppImage carries the build machine's libwayland copies; on a newer desktop the system's Mesa EGL driver needs the newer copy and WebKitGTK stops at start with "Could not create default EGL display: EGL_BAD_PARAMETER". `system_wayland.rs` is the family's file from FormVis 2.10.1 with the app's names put in: when the program runs from an AppImage that carries its own libwayland and the system has its own copies for this processor, it starts itself once more with the system's copies in `LD_PRELOAD`, which the web view's processes inherit. `FORMSKILLS_BUNDLED_WAYLAND=1` keeps the AppImage's copies. It is the first call in `main()`, before the shell's `run()` reads anything, so nothing runs twice; it does nothing outside an AppImage, so deb and rpm are not affected, and it is compiled only on Linux.

### src/ui_scale.rs, src/lib.rs, capabilities/default.json, Cargo.toml · the interface size engine
- refers-to: src-tauri/src/ui_scale.rs :: saved, apply, ui_scale_get, ui_scale_set · src-tauri/src/lib.rs :: run (on_page_load, invoke_handler) · src-tauri/capabilities/default.json :: permissions · src-tauri/Cargo.toml :: serde_json
- kind: feature
- logged: v0.15.0 · 2026-12-11

The family's `ui_scale.rs`, copied as it is. The scale, 50 to 200%, is kept in `ui-scale.json` in the app's config folder and applied with the web view's own page zoom, so text stays sharp and each monitor's scaling still applies. `on_page_load` applies the saved value to the main window as its page loads, before the body is shown (the window reveals itself only after `main.ts` has built every node), so no frame paints at the wrong size; the splash card is a fixed 360 by 200 picture and stays at 100%. `ui_scale_get` and `ui_scale_set` are registered beside the other commands (the app's own commands need no permission file here); `core:webview:allow-set-webview-zoom` is listed in the capability as the family does. `serde_json` becomes a direct dependency of the shell; it was already in the lock through the engine, so nothing new ships.

### src/desktop_entry.rs, src/lib.rs, Cargo.toml · the AppImage adds FormSkills to the applications menu
- refers-to: src-tauri/src/desktop_entry.rs :: Spec, sync, status, set_enabled · src-tauri/src/lib.rs :: DESKTOP, desktop_entry_status, desktop_entry_set, run (setup, invoke_handler) · src-tauri/Cargo.toml :: serde
- kind: feature
- logged: v0.15.0 · 2026-12-11

The family's `desktop_entry.rs`, copied as it is. On Linux, `setup` manages its state and runs `sync` before anything else: from an AppImage (the `APPIMAGE` variable names a real file) it writes `ai.nodemode.formskills.desktop` with the AppImage's icons under the user's applications folder, or rewrites it when the AppImage moved, unless the person turned it off (a `desktop-entry-off` file in the config folder). The Wayland restart has already happened in `main()` by then, so the entry is written once. `DESKTOP` names FormSkills with the catalogue's summary and the Development and Utility categories. `desktop_entry_status` and `desktop_entry_set` answer the window; on macOS and Windows they answer `{ "outcome": "none", "appimage": false, "enabled": false, "path": "" }`, and a deb or rpm install, which has its own entry, never sees `APPIMAGE`, so nothing is written there. `serde`, already in the lock, becomes a direct dependency for the status's derive.

### src/extensions.rs · the opener started for FormPortal is waited for
- refers-to: src-tauri/src/extensions.rs :: open_portal
- kind: fix
- logged: v0.15.0 · 2026-12-11

`open_portal` started `open`, `xdg-open` or `rundll32.exe` and dropped the child without waiting for it, so on macOS and Linux every press of Manage in FormPortal left one finished opener behind as a zombie process until formskills quit. A short thread now waits for the opener to end; the command still returns as soon as it has started, and a start that fails is still reported to the window.

## Unreleased · third-party notices {#unreleased-third-party-notices}

### src/notices.rs, tauri.conf.json · the bundle carries THIRD-PARTY-NOTICES.txt and the window can read it
- refers-to: src-tauri/src/notices.rs :: notices, located · src-tauri/src/lib.rs :: run · tauri.conf.json :: bundle.resources
- kind: feature
- logged: unreleased · 2026-11-29

The bundle resources carry `THIRD-PARTY-NOTICES.txt` beside `LICENSE` and `NOTICE.md`, so the build stops when it is missing. The `notices` command reads it from the resource folder, or in a debug build from the repository root when the resource folder has none, off the main thread, and refuses a file over 16 MiB (the file is about 0.9 MiB). It takes no argument and reads one fixed file. `core:default` already lets the window call the app's own commands.

## v0.10.4 · QA fixes {#v0-10-4}

### src/reveal.rs · BACKGROUND removed
- refers-to: src-tauri/src/reveal.rs :: BACKGROUND
- kind: removed-code
- logged: v0.10.4 · 2026-11-11

Nothing read `BACKGROUND`, so the shell build warned that it was never used. The window's background colour is set in tauri.conf.json, so the constant is removed rather than kept behind a cfg. Its value was:

```rust
pub const BACKGROUND: tauri::window::Color = tauri::window::Color(10, 10, 10, 255);
```

`cargo check --locked -p formskills` builds with no warning on macOS.

## v0.10.3 · review fixes {#v0-10-3}

### src/lib.rs · install_remove finds the record of a project that is gone
- refers-to: src-tauri/src/lib.rs :: install_remove · core/src/install.rs :: Target::recorded
- kind: fix
- logged: v0.10.3 · 2026-11-10

`install_remove` built its target with `Target::new`, which canonicalizes the project path and fails once the project folder is deleted or moved, so Remove on a "No longer in the folder" row could never clear it. It now uses `Target::recorded`, which falls back to the exact recorded project string (see the core log, v0.10.3). `install_update` keeps `Target::new`, so "Install again" on such a row reports the missing folder instead of recreating it. Not compiled here (the shell needs system WebKit, which this machine lacks); the call has the same signature as `Target::new` and was read twice.

## v0.9.0 · the formext:// protocol and the extension commands {#v0-9-0}

### src/extensions.rs, src/lib.rs, tauri.conf.json · formext://
- refers-to: src-tauri/src/extensions.rs :: SCHEME, base, prefix, split, decode, serve, extensions_list, extensions_stamp, extension_requests, extension_answer, extension_save, open_portal · src-tauri/src/lib.rs :: run · src-tauri/tauri.conf.json :: app.security.csp
- kind: decision
- logged: v0.9.0 · 2026-11-07

formskills has no HTTP server, so extension files are served on an asynchronous URI scheme protocol, `formext`, in the contract's shape `formext://{id}/{version}/{path}`. macOS and Linux webviews keep the id as the host; Windows webviews reach a custom scheme as `http://formext.localhost/{id}/{version}/{path}`, so `split` takes either form and `base` gives the window the one its platform uses. Every answer, 404 included, carries the contract's headers from `extensions::headers_for`; HTML gets the CSP with the extension's own absolute prefix as BASE (`formext://{id}/{version}/`), since a sandboxed frame's opaque origin never matches `'self'`. The list is resolved again for every file, so a reload in FormPortal is seen at once and a refused or removed extension serves nothing. The window CSP adds `frame-src formext: http://formext.localhost`. Each request runs on its own thread so a large file never holds the webview. The commands are thin: `extensions_list` (the listing with this base), `extensions_stamp`, `extension_requests` and `extension_answer` (the command line's queue), `extension_save` (Downloads), `open_portal` (the fixed `formai://extensions?product=formskills` through `open`, `cmd /C start` or `xdg-open`; no other address). Not compiled here (no GTK in the round's machine); read against Tauri 2.12.5's `register_asynchronous_uri_scheme_protocol` and `UriSchemeResponder::respond`.

## v0.8.2 · the splash, the rounded corners and the reveal {#v0-8-2}

### src/reveal.rs, src/lib.rs, tauri.conf.json · splash window, reveal contract
- refers-to: src-tauri/src/reveal.rs :: mark_launch, conceal, app_ready, show_main, set_seen, round_splash · src-tauri/src/lib.rs :: run · src-tauri/tauri.conf.json :: app.windows, app.macOSPrivateApi
- kind: decision
- logged: v0.8.2 · 2026-11-07

The owner asked for every Form desktop app to carry formvis's splash. `reveal.rs` is formvis's file with the traffic-light call dropped (formskills has the native title bar) and the done hook named `formskillsSplashDone`. The splash stays up until the page has painted and 2.6 s have passed since launch, its bar finishes in 220 ms, then the main window appears whole and the splash closes; after 20 s the main window is shown anyway. On macOS the main window is on screen at alpha 0 and lets clicks through until then, because a hidden web view stops its animation frames; elsewhere it is built hidden by the config and shown at once by `setup` (formvis builds it visible there), so it is up while the page paints. `round_splash` makes the splash window non-opaque with a clear background and masks the content layer to a 16 px radius; that needs `macOSPrivateApi` and tauri's `macos-private-api` feature, plus objc2 and objc2-app-kit on macOS only. Both windows are listed in the capability. The page calls `app_ready` through `withGlobalTauri`; the command needs no permission row because `build.rs` declares no app manifest. The splash's inline script runs under the CSP because Tauri adds the hash of an inline script in a frontend HTML file to `script-src` at build. Differences from formvis: the main window comes from the config rather than a builder (the windows have no sidecar to wait for), and its `backgroundColor` is the reveal's `#0a0a0a` instead of the old `#14161b`. Not compiled here: `cargo check` was skipped on the shared machine; the Rust was read line by line against formvis's `reveal.rs` and `main.rs`. The splash page was rendered at 360 by 200 with a transparent page background.

## v0.7.5 · the publisher and the licence in the bundle {#publisher}

### tauri.conf.json, Cargo.toml · publisher, copyright, license, licenseFile, authors
- refers-to: src-tauri/tauri.conf.json :: bundle.publisher, bundle.copyright, bundle.license, bundle.licenseFile; Cargo.toml :: workspace.package.authors
- kind: decision
- logged: v0.7.5 · 2026-11-03

The launch punch list (2026-11-03): the About of a downloaded app says NodeAgentc, Inc., not nodemode-ai, and lists the licence. formskills has no About of its own: on macOS the application menu's About panel reads the bundle's copyright, and Tauri's default About metadata takes its authors from `bundle.publisher`; tauri-build writes `CompanyName` from `bundle.publisher` into the Windows version resource, and the .deb's Maintainer is the crate's `authors`. The bundle now names the publisher, `licenseFile` points at the LICENSE at the root (`../LICENSE` from `src-tauri`) beside the `license` (GPL-3.0-only) it already named, and `authors` is the company. Checked here: the JSON parses; no build was run.

## v0.7.0 · the install commands {#v0-7-0}

### lib.rs · install_skills, installed, install_update, install_remove
- refers-to: src-tauri/src/lib.rs :: install_skills, installed, install_update, install_remove
- kind: decision
- logged: v0.7.0 · 2026-10-25

The page sends an app id (or `yours`), a skill folder or none, the agent names, an optional project path and the copy and force flags; the shell passes the library it holds to `install::install_many` and returns the typed outcomes, so the batch logic and its JSON shape live in core (the shell has no serde_json). Update and remove build a `Target` from the agent and project, which checks both. Checked in the real window: Install all for formcut into Claude Code wrote both skills into the scratch home's `.claude/skills`, and Installed listed them.

## v0.6.0 · one app at a time, pins, your own skills {#v0-6-0}

### lib.rs · read_one, refresh_app, pin, own_list, own_new
- refers-to: src-tauri/src/lib.rs :: read_one, refresh_app, pin, own_list, own_new
- kind: decision
- logged: v0.6.0 · 2026-10-25

`read_one` loads a single app (with or without a fresh download) and puts it into the library the shell holds, then returns the whole library, so the page's one render path stays the same. `pin` refuses a version the app's current releases list does not hold before writing `pins.json`. Your own skills need no root in the library: they are read and written through the edit commands with the app name `yours`. Checked in the real window: a pin chosen in the Release row wrote `pins.json` and downloaded 1.97.1 from the signed loopback catalogue.

## v0.5.0 · search and the check commands {#v0-5-0}

### lib.rs · search, check_skill, edit_check
- refers-to: src-tauri/src/lib.rs :: search, check_skill, edit_check
- kind: decision
- logged: v0.5.0 · 2026-10-25

`search` runs over the library the shell already holds (the last `library` or `refresh`), so it never reads the catalogue or the network; before the first read it says so. `check_skill` takes an app id and a skill folder, refuses a folder the app's index does not list, and checks inside the app's skills folder. `edit_check` checks your copy through `edits::validate`, which applies the same plain-name check as every edit command. All three run off the main thread and send no path to the page.

## v0.4.0 · the edit commands {#v0-4-0}

### lib.rs · edits, edit_start, edit_read, edit_write, edit_seen, edit_discard, edit_download
- refers-to: src/lib.rs :: original, library_apps, edits, edit_start, edit_read, edit_write, edit_seen, edit_discard, edit_download
- kind: decision
- logged: v0.4.0 · 2026-10-24

Each passes an app id, a skill folder and, for files, a path in the skill to `edits.rs`, off the main thread; the original (for the flag) comes from the managed library, so the page never names a folder. `edit_start` and `edit_seen` need the original read; the others work without it. Checked in the real window under Xvfb driven with xdotool: FormCut, a skill, Edit a copy, typing (saved to the copy on disk; the original file unchanged); the app quit, the original changed on disk, the app started again: the skill card reads "Your copy · original updated".

## v0.3.0 · read_file and download {#v0-3-0}

### lib.rs · the window asks by app id and path, never by folder
- refers-to: src/lib.rs :: Shown, read, entry, read_file, download, run
- kind: decision
- logged: v0.3.0 · 2026-10-24

The last library read is kept in managed state (`Shown`), with each app's skills folder, which is never sent to the page. `read_file` takes an app id and a path in the set and reads it through `library::read_text` in that folder; `download` packs one skill or the app's set through `pack::archive` into the Downloads folder and returns the saved path. Both run off the main thread. So the page cannot name a folder on disk, only a file the library already listed. Checked in the real window under Xvfb, driven with xdotool: the FormCut chip, Download all (the zip appeared in the downloads folder), and opening a skill.

## v0.2.0 · library and refresh {#v0-2-0}

### lib.rs · two commands, off the main thread
- refers-to: src/lib.rs :: read, library, refresh, run
- kind: decision
- logged: v0.2.0 · 2026-10-24

`library` returns the engine's `Library` (the catalogue's note, the dev mode and its folders, and for each app its source and skills); `refresh` is the same with every asset downloaded again. Both run in `spawn_blocking`, because the catalogue may wait 8 s and each asset up to 60 s. Checked in the real window under Xvfb in dev mode against 17 checkouts: the status line and every card show the real counts and sources. This file was rewritten whole for v0.2.0 instead of edited by region (it was 15 lines); recorded in the sidecar's BUILD_NOTES.

## v0.1.0 · the shell {#v0-1-0}

### lib.rs · check the list, then open the window
- refers-to: src/lib.rs :: run · src/main.rs :: main
- kind: decision
- logged: v0.1.0 · 2026-10-24

`run` reads the bundled list first and exits with the reason if it is not valid, so a broken build never opens an empty window; then it starts Tauri. `main` returns that exit code. No commands yet: the page needs none until v0.2.0 fetches skills.

### tauri.conf.json · one window, no plugins
- refers-to: tauri.conf.json, capabilities/default.json
- kind: rationale
- logged: v0.1.0 · 2026-10-24

One `main` window, 1040 by 720, resizable down to 640 by 480, `backgroundColor` set to the dark ground so the native window never shows white before the page paints. Capability `core:default` only. Identifier `ai.nodemode.formskills` (family plan, Q5); dev URL `localhost:5630`. Bundle resources carry `LICENSE` and `NOTICE.md` (the build stops when either is missing). Icons in `icons/` are generated from `assets/formskills_icon.png` with `npx tauri icon` (desktop sizes kept; the Android and iOS folders it also writes were removed).

Checked: `cargo build --workspace --locked` with no warnings; the debug window under Xvfb against the dev server, alive after 18 seconds, showing the chips, the cards, the empty detail pane and the source line.
