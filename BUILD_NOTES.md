# BUILD_NOTES · formskills

Build and decision notes for v0.16.0, the Android suite update. The repository's own rule keeps planning documents in the sidecar; this file is here because the sprint's contract (C7) asks for it in the tree. Times are US Eastern.

## v0.16.0 · 2026-12-15

### Decisions

- Android (plan section 2.4, Q36): a real Android build exists, and it installs skills only through Termux. Android keeps each app's files private, and agents on Android run in Termux, so FormSkills writes into Termux's home through Termux's `RUN_COMMAND` service, with the desktop's checks, records and refusals. The reasoning and the Termux facts are in `android/HASHOUT_LOG.md`.
- FormSlot in the APK (contract C8, owner's Q29): FormSlot keeps GPL-3.0 and ships as its own program, `lib/arm64-v8a/libformslot.so`, started over MCP on stdio and never linked into FormSkills. This is the owner's explicit exception to the dev-rules ban on GPL in distributed builds. NOTICE.md and the APK's notices say: "The FormSlot code in Android builds of this app is licensed under GPL-3.0. Source: https://github.com/nodemode-dev/formslot". FormSkills itself is GPL-3.0-only as before.
- Provider keys (contract C2): formskills had neither a keychain nor a secrets file, so keys go to the system keychain through keyring 3 (the family's choice in FormPortal and formMCP); on Android an Android Keystore key seals them.
- The dock (contract C3) is the Agents menu, because formskills had no dock and no terminal or workspace items to keep.
- The thirteen apps were added to the spec copy by hand from formcompiler's registry 0.34.8, formadaptor's ids and each app's repository, as the work list asked; formadaptor's next spec replaces the copy.

### Built and checked here

- `cargo check` and `cargo build` for the host (core, cli, the Tauri shell) on Linux x86_64.
- `npm ci`, `npx tsc --noEmit` and `npm run build` in `frontend/`; the three demos type-check.
- `formskills-cli` and FormSlot v0.19.1 built for `aarch64-linux-android` with NDK 28.2.13676358 (API 34 clang).
- `setup/build_android 0.16.0` ran steps 1 to 4 (window, engine, FormSlot, staging) under the shared APK lock; Gradle then stopped on the workspace's own `/root/.gradle/init.d/mirror.gradle` ("Cannot add a repository with name 'maven'"). The sprint's policy then changed: only named proof repos build APKs here, so the APK was not built here; formcompiler builds it. The Kotlin sources are therefore not compiled here.
- Every app's skills installed from the checkouts into a scratch project for all four agents in dev mode: 47 apps, executable bits compared with the sources; the folder clashes between form.ext and ten apps are listed in `core/HASHOUT_LOG.md`.
- The window in Chrome headless with a stand-in shell: the Linux titlebar, the menus, the Agents menu, Settings with providers, and the assistant panel.

### Not checked here

- The macOS menu bar and the Windows titlebar (no macOS or Windows machine).
- The APK on a device: Termux, `RUN_COMMAND` results and the layouts on a phone, a tablet and a desktop-mode screen.
- Live provider calls (no keys in this workspace) and the system keychain (no Secret Service running here; the error path was checked).
