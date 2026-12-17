# Getting Started

This page is for running FormSkills from its source folder and getting the app. The person's side is in the [[User-Manual]].

## Download

- **Desktop app.** Released builds come from formcompiler and are linked from https://formskills.formai.tools/ and https://formai.tools/download/: macOS, Windows and Linux (AppImage, deb, rpm).
- **Android.** The release carries formskills-X.Y.Z-android-arm64.apk from formcompiler's experimental Android extra, for Android 14 or later on arm64. It is new in v0.16.0 and has no recorded device check in this repository; see [[Android]].

## Requirements

- Rust (stable) for the engine, the command line and the shell.
- Node 20.19 or newer for the window.
- On Linux, WebKitGTK 4.1 and its build packages for the window (the installer names them). The command line does not need them.

## From source

```bash
./formskills_oc_install       # checks the tools, installs the window's packages, fetches the crates
./formskills                  # the window: Vite on localhost:5630 and the Tauri shell
./formskills cli apps         # the apps that ship skills, as JSON
./formskills cli app formvis  # one app
```

On Windows: `formskills_oc_install.bat`, then `formskills.bat`, `formskills.bat cli apps`.

## Released skills

```bash
./formskills cli catalog          # can the signed family catalogue be used now, and if not, why
./formskills cli skills           # every app's skills and where they came from
./formskills cli skills formvis   # one app
./formskills cli fetch            # download every app's latest release again
./formskills cli where            # the folder released skills are kept in
./formskills cli search colour grading                      # skills holding every word, best first
./formskills cli check formpdf                              # its skills against the SKILL.md format
./formskills cli check formvis formvis-harness --edit       # your copy of one skill
./formskills cli pin formvis 1.97.1                         # keep an earlier release; pin formvis latest follows again
./formskills cli pins                                       # what you pinned
./formskills cli new tidy-notes Tidies meeting notes        # your own skill from the template
./formskills cli own                                        # your own skills
./formskills cli edit write yours tidy-notes SKILL.md my.md # edit it (read, download and discard work the same)
./formskills cli check yours tidy-notes                     # check it
./formskills cli read formvis formvis-harness/SKILL.md      # one file, as text
./formskills cli download formvis                           # the app's set as a zip in Downloads
./formskills cli download formvis formvis-harness --to .    # one skill, into this folder
```

A download is shaped like the release asset (`<skill folder>/<files>`, fixed dates) and never replaces a file: the next free name gets ` (2)`. In the window, open an app for Download all, or a skill for Download skill; the status line says where it was saved.

Each app's source is `release` (its latest released skills asset, digest checked), `kept` (an earlier release kept on this computer, with why the latest could not be read), `dev` (a checkout, dev mode only) or `missing` (with the reason). The window shows the same on each card and in the detail pane; Refresh downloads again.

## Your own copies

In the window, open a skill and press Edit a copy. Your copy is saved as you type (or at once with Ctrl or Cmd+S); Preview shows it formatted, Original shows the released file beside it. When a newer release changes the original, the skill card and the button say "original updated", the edit bar names the changed files, and Mark as seen records the new original without touching your text. Download your copy saves `<skill>-edited.zip`; Discard copy deletes it after a second click.

```bash
./formskills cli edits                                       # your copies and their state
./formskills cli edit start formvis formvis-harness          # make a copy
./formskills cli edit read formvis formvis-harness SKILL.md  # one file of your copy
./formskills cli edit write formvis formvis-harness SKILL.md my.md   # replace it with my.md (- for stdin)
./formskills cli edit seen formvis formvis-harness           # follow the original's current version
./formskills cli edit download formvis formvis-harness --to .
./formskills cli edit discard formvis formvis-harness
```

Copies live in the edits folder of formskills' data folder (beside the released folder), one folder per skill with a small record next to it. Only files the skill already has can be edited.

## Installing into an agent

In the window, open a skill and press Install, or press Install all on an app. Tick Claude Code, Codex, Cursor or Grok Build, choose Just me (the folders in your home) or One project folder, and press Install; the page shows where each skill goes before you press it. When you are editing a copy, Install puts your copy in, under the skill's own name. Installed, in the header, lists everything formskills put in an agent's folder, and updates or removes it. Agents read new skills the next time they start.

```bash
./formskills cli install formvis --to claude,codex                      # every formvis skill, for you
./formskills cli install formvis formvis-harness --to claude --project ~/work/site
./formskills cli install formvis formvis-harness --to claude --copy     # your edited copy
./formskills cli install yours tidy-meeting-notes --to cursor           # your own skill
./formskills cli installed                                              # what was installed, and its state
./formskills cli update formvis-harness --for claude
./formskills cli uninstall formvis-harness --from claude                # add --force to lose changes made there
```

formskills writes only folders it made. It refuses a folder of the same name that it did not install, and keeps any change made inside an installed skill: installing again or removing it then needs `--force` (Install anyway, or Remove, losing changes, in the window). Cursor also reads the `.claude/skills` and .agents/skills folders, so a skill installed for Claude Code or Codex already shows there. On Android, installs go into Termux's home instead ([[Android]]).

## Dev mode

```bash
./formskills dev                  # the window, reading checkouts in the folder that holds this one
./formskills dev cli skills       # the same on the command line
```

A checkout counts when `<folder>/<app repository name>/<skills folder>` exists (for example `../formvis/.claude/skills`); apps without one still come from their release. Dev mode shows unreleased work, so it is off unless asked for.

## Settings

| Variable | What it does |
| --- | --- |
| `FORMSKILLS_HOME` | formskills' data folder (default: Application Support `ai.nodemode.formskills` on macOS, `%LOCALAPPDATA%\formskills` on Windows, `~/.local/share/formskills` elsewhere) |
| `FORMSKILLS_CATALOG` | the catalogue's address: https, loopback http or a file (default: `https://dl.formai.studio/catalog/apps.json`, formcompiler's public download store) |
| `FORMAI_CATALOG_PUBKEY` | extra trusted catalogue keys, comma separated (shared with FormPortal and formMCP) |
| `FORMSKILLS_OFFLINE` | `1`: read only FormPortal's kept copy of the catalogue |
| `FORMPORTAL_ROOT` | where FormPortal keeps its data, for that copy |
| `FORMSKILLS_ALLOW_UNSIGNED` | `1`: accept an unsigned catalogue (development only) |
| `FORMSKILLS_DEV`, `FORMSKILLS_DEV_ROOTS` | dev mode, and the folders holding checkouts (`./formskills dev` sets both) |
| `FORMSKILLS_DOWNLOADS` | where downloads are saved (default: the Downloads folder, else home) |

## Refreshing the list

The list is generated from the family spec, family.json on formadaptor's `spec` branch (public apps only; an app is listed when its `agents.skills` names a folder, and apps without one are left out):

```bash
./formskills apps --family PATH          # writes core/data/apps.json, and setup/family.spec.json when the list changed
./formskills apps --family PATH --check  # writes nothing; exits 1 naming the file while it drifts
```

`setup/family.spec.json` is the copy of the spec the committed list was built from. The generator writes it itself, and only when the spec it was given changes the list: the same spec again, or one that differs only in fields the list does not use (such as `generated`), leaves both files as they are. CI runs `--check` against the copy, so a list edited by hand, or a generator change that moves the output, fails the build.

The list names the registry's repository and no version: the registry version moves with every release of the compiler repository, so a list that carried it would drift on releases that change nothing listed. The registry version the list was built from is in `setup/family.spec.json` (`source.registry_version`); the window's footer shows the repository only.

## Building the app

`./build_app` builds the desktop app and its installers on macOS and Linux (`--no-install`, `--install`, `--open`, `--clean`, `--bundles deb,rpm,appimage`; the log is `build_app.log`); `build_app.bat` on Windows. formcompiler runs the same scripts for releases.

`setup/build_android [VERSION]` builds the Android APK on a Linux or macOS host, as release-dist/formskills-VERSION-android-arm64.apk; it needs Java 17, the Android SDK and Rust with the `aarch64-linux-android` target ([[Android]]). These are heavy builds; run one at a time on a shared machine.

## Ports

| Port | Service |
| --- | --- |
| 5630 | Vite dev server (localhost only) |
| 5631 | Vite preview (localhost only) |
