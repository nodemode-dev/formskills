# HASHOUT_LOG (android)

Last updated: 2026-12-25 (US Eastern) · large files in a skill, and a pinned release (v0.17.2); 2026-12-15 · the Android build, Termux installs, FormSlot (v0.16.0)

## 2026-12-25 · A large file in pieces, and a pinned release (v0.17.2)

`TermuxSkills.write` splits a file's base64 text every 60,000 characters and Termux decodes each piece on its own. `Base64.DEFAULT` puts a line break after every 76 characters, so a piece did not hold whole groups of four and a file over about 44 KB failed to install. `Base64.NO_WRAP` leaves the breaks out. `CHUNK` must stay a multiple of four. The digests in the install records are of the file, not of the base64, so earlier installs are not touched.

`Engine.installed` sets `behind` instead of `update` when the app is pinned, the rule the desktop has in `core/src/install.rs`.

Neither was built or run on Android. The split was tried with coreutils' `base64`, the decoder Termux ships.

## 2026-12-15 · Why FormSkills on Android installs through Termux (v0.16.0)

The rule for this sprint (plan section 2.4, Q36): a real Android build only if FormSkills can do its job there as on the desktop, which is putting skill packs where an agent reads them.

- Android's app sandbox gives every app a private folder that other apps cannot read or write (developer.android.com, data and file storage overview: app-specific internal storage). An APK therefore cannot write `~/.claude/skills` for another app by itself.
- Coding agents on Android (Claude Code, Codex, OpenCode, Grok Build) run inside Termux and read skills from Termux's home, `/data/data/com.termux/files/home`.
- Termux's `RUN_COMMAND` intent (termux-app wiki, RUN_COMMAND Intent; constants from `TermuxConstants.java`) lets an app holding `com.termux.permission.RUN_COMMAND`, with `allow-external-apps=true` in `~/.termux/termux.properties`, run a command as Termux in its home, pass a script on stdin (`com.termux.RUN_COMMAND_STDIN`) and get stdout, stderr and the exit code back through a `PendingIntent` (bundle `result`: `stdout`, `stderr`, `exitCode`, `err`, `errmsg`). Extras should stay under about 500 KB and returned output is cut to 100 KB.

So it can work, and only this way. FormSkills writes each skill as a shell script of base64 blocks in runs of at most 60,000 characters of stdin per `RUN_COMMAND` intent (Android's binder buffer is about 1 MB for every transaction in flight, so one intent stays far under it; a large file is appended across runs), into `.<folder>.formskills-part` beside the target, and renames it into place in the last run. It reads the installed state back with `sha256sum` over the folder. Executable bits come from the file ending, as the desktop's zip records them (`.py`, `.sh` and the other script endings) because `java.util.zip` does not expose Unix modes.

## 2026-12-15 · TermuxSkills.kt and the shared Termux.kt (v0.16.0)

Contract C5 names one shared `Termux.kt`, the same in every app (`/home/claude/sprint/shared/Termux.kt`, by formVFX's lead). It is copied here unchanged except its package line, and it does what every app needs: whether Termux is installed and permitted, the two setup steps, which of `claude`, `codex`, `opencode` and `grok` Termux finds (`probe`), and starting one in a Termux session (`start`, in Termux's home). `TermuxSkills.kt` keeps only what installing skills needs on top of it: its own `RUN_COMMAND` runner with stdin, whose result comes back the way the shared file's does: a receiver registered in code (not exported) and a one-shot broadcast `PendingIntent`, because a service started from a `PendingIntent` is blocked while the app is in the background (the shared probe passes a one-line script as arguments, which cannot carry a skill's files), the records, the writes and the state read back. The Agents menu on Android lists only the agents the probe reports; with none, it offers the setup steps instead. An agent starts in Termux's home, not the install pane's project folder, because the shared `start` takes no folder.

## 2026-12-15 · EngineProvider (contract C9) (v0.16.0)

`EngineProvider.kt` is the family's shared file (`/home/claude/sprint/shared/EngineProvider.kt`, by formMCP's lead), copied unchanged except its package line, with the launcher query and the exported provider from `engine-provider.xml` (the custom permission elements were removed after review: the provider itself answers only callers signed with the same key, and a declared permission broke installing a second Form app). `EngineProvider.clear()` runs when the activity is destroyed. FormSkills on Android has no engine that keeps running and no HTTP address: its engine is the command line, started once per request, and it has no MCP server. So it never calls `publish`, and the provider answers with no row, which C9 defines as "not running". formMCP therefore finds FormSkills installed and reachable by package name only, which matches the desktop, where formMCP carries nothing about skills.

## 2026-12-15 · Engine per request (v0.16.0)

The engine is the same `formskills-cli` the desktop's dev bridge (`frontend/vite.engine.ts`) drives, so `Engine.kt` maps each window command to a command line the way that bridge does. A long-lived server was not needed: every command is short, and the catalogue and skills are kept on disk between runs. The binary ships as `libformskills_cli.so` with `extractNativeLibs`, because Android only allows running files from the app's native library folder.

## 2026-12-15 · Keys (v0.16.0)

The keyring crate has no Android back end. Provider keys are sealed with an AES-GCM key held in the Android Keystore and kept in the app's private preferences; `Engine.kt` hands the active provider's key to the engine for one request in `FORMSKILLS_PROVIDER_KEY`, which `core/src/providers.rs` reads before the keychain.

## 2026-12-15 · FormSlot (v0.16.0)

Contract C8: FormSlot is built for `aarch64-linux-android` from `nodemode-dev/formslot` (tag `v0.19.1` unless `FORMSLOT_REF` or `FORMSLOT_SRC` says otherwise), shipped as `libformslot.so`, started with `mcp` and spoken to over stdio (`FormSlot.kt` sends `initialize` and `tools/list`). It is never linked into FormSkills. The notices in the APK and the repository's NOTICE carry the GPL-3.0 line and FormSlot's licence text.
