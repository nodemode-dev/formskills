# Android

FormSkills for Android (new in v0.16.0) is the same window and the same Rust engine as the desktop app, on Android 14 (API 34) or later, arm64 only. There is no Python and no Chaquopy here: the engine is `formskills-cli`, built for `aarch64-linux-android` and shipped as a program inside the APK. The app is experimental: formcompiler builds it as an experimental extra, and this repository records no check on a device.

## Layout

| Path | What lives there |
| --- | --- |
| `android/app/src/main/java/ai/nodemode/formskills/MainActivity.kt` | The WebView, serving the built window (frontend/dist, made by the build) from the APK's assets at `https://appassets.androidplatform.net/`, `window.__FORM_PLATFORM__`, and the page bridge `FormSkillsAndroid` (`invoke`) |
| `android/app/src/main/java/ai/nodemode/formskills/Engine.kt` | Starts `formskills-cli` once per request with a private data folder (`FORMSKILLS_HOME`), a private downloads folder (`FORMSKILLS_DOWNLOADS`, in the app's cache) and FormPortal's root |
| `android/app/src/main/java/ai/nodemode/formskills/TermuxSkills.kt` | Installs, updates and removes skills in Termux's home through Termux's `com.termux.RUN_COMMAND` service, with the desktop's checks |
| `android/app/src/main/java/ai/nodemode/formskills/Termux.kt`, `android/app/src/main/java/ai/nodemode/formskills/EngineProvider.kt` | The family's shared files |
| `android/app/src/main/java/ai/nodemode/formskills/Keys.kt` | Provider keys, protected by the Android Keystore |
| `android/app/src/main/java/ai/nodemode/formskills/FormSlot.kt` | Starts FormSlot, built from nodemode-dev/formslot and shipped as its own program, reached over MCP on stdio (Help > FormSlot) |
| `android/app/src/main/java/ai/nodemode/formskills/Files.kt` | The app's folders |
| `android/app/src/main/AndroidManifest.xml` | The activity and Termux's run-command permission |
| `setup/build_android` | The whole build |
| `android/README.md`, `android/HASHOUT_LOG.md` | The Android notes and decisions |

## How it is built

```sh
setup/build_android [VERSION]
```

It writes release-dist/formskills-VERSION-android-arm64.apk. Versions: AGP 8.13.2, Kotlin 2.2.21, Gradle 8.14.3, NDK 28.2.13676358, Java 17, minSdk 34, targetSdk and compileSdk 35, ABI `arm64-v8a`. It needs Rust with the `aarch64-linux-android` target for the CLI. The APK is signed with the family's release key when `FORMAI_ANDROID_KEYSTORE`, `FORMAI_ANDROID_KEYSTORE_PASSWORD`, `FORMAI_ANDROID_KEY_ALIAS` and `FORMAI_ANDROID_KEY_PASSWORD` are set (`FORMPDF_ANDROID_*` also work), with Android's debug key otherwise.

For releases, formcompiler's experimental `android` extra runs `setup/build_android "$FORMCOMPILER_VERSION"` on ubuntu-24.04 with Node 22, Python 3.13, Java 17 and Rust, and uploads the APK ([[Releasing]]). It is a heavy build: run it under the shared build lock on a shared machine.

## What works and what does not

| Area | On Android |
| --- | --- |
| The list, fetching and checking releases, reading, search, the format check, edited copies, your own skills, pins | The desktop's code, through the CLI |
| Installing skills | Into Termux's home (`~/.claude/skills`, `~/.agents/skills`, `~/.grok/skills`, or a project inside Termux's home), with the same checks and refusals as on the desktop |
| Language model providers and the assistant | Work inside the app |
| Agent programs | Claude Code, Codex, OpenCode and Grok Build start in a Termux session when installed there; Ollama by its address; Cursor and Antigravity never appear |
| Layout | Desktop layout with a menu bar on a wide window with a pointer, touch-sized on a tablet, one column with an overflow menu on a phone |

None of these rows has a recorded device check in this repository.

## Saving: a known gap

The family rule is that every Android save goes through ACTION_CREATE_DOCUMENT. FormSkills does not do this yet. Download skill, Download all of this app and Download your copy write their zip into the downloads folder the engine is given, which on Android is a folder in the app's own cache (`FORMSKILLS_DOWNLOADS` in `Engine.kt`). Other apps cannot see it, and Android may clear a cache folder. `MainActivity.kt` has no ACTION_CREATE_DOCUMENT call and the manifest takes no shared files. This is a known gap: downloads on Android should go through ACTION_CREATE_DOCUMENT.

## Termux, set up once

1. Install Termux.
2. In Android's settings for FormSkills, Permissions: allow "Run commands in Termux environment".
3. In Termux: `echo allow-external-apps=true >> ~/.termux/termux.properties`, then restart Termux.

Help > Termux Setup says which step is missing.

## The contract

1. The engine is the same Rust code; nothing Android-only goes into `core/` except what the CLI needs to run there.
2. `TermuxSkills.kt` checks every skill exactly as the desktop does (signed release, digest), writes through a temporary folder renamed into place, never replaces a folder it did not write, a link, or a changed install without force.
3. The shared files stay identical to the family's except the package line.
4. The version comes from the workspace `Cargo.toml` and `src-tauri/tauri.conf.json`.

## Related

[[Architecture]] · [[Agents-and-MCP]] · [[Releasing]] · [[Manual-Android]]
