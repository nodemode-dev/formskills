# FormSkills for Android

`setup/build_android [VERSION]` builds `release-dist/formskills-VERSION-android-arm64.apk` (Android 14 or newer, arm64).

## What runs where

- The window is FormSkills' own (`frontend/dist`), served from the APK's assets in an Android WebView at `https://appassets.androidplatform.net/`. It reads `window.__FORM_PLATFORM__` (`os: "android"`, `form: "desktop" | "tablet" | "phone"`) and lays itself out for the form: the desktop layout with a menu bar on a wide window with a pointer, a touch-sized version of it on a tablet, one column with an overflow menu on a phone.
- The engine is `formskills-cli`, built for `aarch64-linux-android` and shipped as `lib/arm64-v8a/libformskills_cli.so`. `Engine.kt` starts it once per request, the way the desktop's dev bridge does, and gives it a private data folder. Fetching, signature and digest checks, edits, your own skills, search, providers and the assistant are the desktop's code.
- Installing skills goes into Termux. Android keeps each app's files private, so an APK cannot write into another app's folders; coding agents on Android run inside Termux and read their skills from Termux's home (`~/.claude/skills`, `~/.agents/skills`, `~/.grok/skills`, or a project folder inside Termux's home). `TermuxSkills.kt` checks each skill exactly as the desktop does (signed release, digest), then writes it there through Termux's `com.termux.RUN_COMMAND` service in base64 chunks into a temporary folder that is renamed into place. Its records stay in FormSkills' own folder, and it never replaces a folder it did not write, a link, or a changed install without force, as on the desktop.
- The agent dock starts Claude Code, Codex, OpenCode and Grok Build in a Termux session when they are installed there; Ollama is reached by its address; the language model providers work inside the app. Cursor and Antigravity have no Android build and never appear.
- FormSlot is built from `nodemode-dev/formslot` and shipped as `lib/arm64-v8a/libformslot.so`, its own program, reached over MCP on stdio (Help, FormSlot). It is GPL-3.0; see the notices.

## What the person sets up once

1. Install Termux.
2. In Android's settings for FormSkills, Permissions: allow "Run commands in Termux environment" (`com.termux.permission.RUN_COMMAND`).
3. In Termux: `echo allow-external-apps=true >> ~/.termux/termux.properties`, then restart Termux.

Help, Termux Setup says which step is missing.

## Signing

The release key when `FORMAI_ANDROID_KEYSTORE`, `FORMAI_ANDROID_KEYSTORE_PASSWORD`, `FORMAI_ANDROID_KEY_ALIAS` and `FORMAI_ANDROID_KEY_PASSWORD` are set (the `FORMPDF_ANDROID_*` names also work), Android's debug key otherwise.

## Versions

AGP 8.13.2, Kotlin 2.2.21, Gradle 8.14.3, NDK 28.2.13676358, Java 17, `minSdk` 34, `targetSdk` and `compileSdk` 35, ABI `arm64-v8a`. No Python and no Chaquopy: FormSkills' engine is Rust.
