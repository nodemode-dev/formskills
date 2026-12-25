# Changelog

## v0.17.2 · 2026-12-25

### Fixed

- FormDeck's card shows its skills again. The list still looked for them under the app's old name in the catalogue. Your edited copies and the skills you installed from FormDeck carry over. If you kept FormDeck on an earlier release, choose it again.
- FormAnything, FormDAM, FormLingo, FormMark, FormMorpheus, FormSkills and FormTray are back in the list with their skills, so it holds 47 apps instead of 40.
- On Android, a skill that holds a file over about 44 KB installs and updates. It stopped before with "Termux could not write".
- Closing the window right after typing keeps your last words. FormSkills finishes saving first, saves sooner while you type, and also saves when you leave the editor. If saving fails, the window stays open and says so; close it again to quit without those words.
- When you keep an app on an earlier release, Installed no longer calls that release a newer one. It says which release is pinned and which one the skill came from, and the button reads Install pinned.
- Undoing an extension's step puts back every file it can. If you changed one of them since, Undo leaves that file alone, says why, and stays there so you can try again. It used to stop at that file and disappear.
- `formskills-cli uninstall` removes a skill at once. It downloaded every app's skills first. `install` and `update` read only the app they need.
- Alt+X opens the Extensions menu on Windows and Linux. Alt+E was underlined for it but opened Edit.
- On Windows, `formskills.bat` waits until the interface is ready instead of three seconds, and stops it when you close the app.
- The manual gives the right number of earlier releases you can keep: four besides the current one.

### Changed

- The template for a skill of your own no longer asks for a `references/` file, which FormSkills cannot add. It says how to add reference files yourself.

## v0.17.1 · 2026-12-23

### Fixed

- Right-clicking the window no longer opens the browser's menu (Back, Refresh, Save as, Print). Text fields keep Cut, Copy and Paste. The same goes for a demo or an extension's panel inside the window.

## v0.17.0 · 2026-12-21

### Added

- FormSkills opens on a start page: browse the skills, write your own or search, with the skills you opened last, what is installed and the three demos. A side panel beside every page leads to all skills, your skills, what is installed, each group of apps, Trust and the skill format, with how many skills each holds. Drag its edge to resize it or hide it with the arrow; FormSkills remembers both.
- Preferences is now a window with a rail of tabs beside its sections, joined by a wire, like the other Form apps. Open it from the gear in the header, from View, or with `Ctrl+,`.
- Provider keys can be kept on a computer that has no system keychain: FormSkills puts them in an encrypted file only you can read.
- Menus work from the keyboard on Windows and Linux: Alt or F10 reaches them, Alt with a first letter opens one, and Home, End and first letters move in it.

### Changed

- Opening Preferences no longer reads your keys from the system keychain, except once after this update, so it stops asking for them. It shows a key's last four characters.
- Drop-down lists follow the theme, and long ones can be searched.
- The status line is at the foot of the window, on every page.

### Fixed

- A menu near the right edge no longer runs out of the window.

## v0.16.0 · 2026-12-15

### Added

- FormSkills for Android (Android 14 or newer, arm64). It is the same window and engine. Android keeps every app's files private and agents on Android run in Termux, so FormSkills installs, updates and removes skills in Termux's home (`~/.claude/skills`, `~/.agents/skills`, `~/.grok/skills`, or a project inside Termux's home) through Termux's command service, with the same checks and refusals as on the desktop. Set up once: install Termux, allow FormSkills to run commands in Termux, and add `allow-external-apps=true` to `~/.termux/termux.properties`; Help, Termux Setup says what is missing. Wide windows with a mouse get the desktop layout, tablets a touch-sized one, phones one column. The Android app carries FormSlot as its own program, under GPL-3.0.
- Thirteen more apps in the list: FormAnything, FormAvatar, FormBlocks, FormChem, FormDAM, FormDepth, FormLingo, FormMark, FormMorpheus, FormShot, FormSkills, FormSocial and FormTray. Apps whose release carries no skills yet say so.
- A menu bar: File, Edit, View, Skills, Agents, Extensions, Window and Help, from one list of commands with their shortcuts. On Linux and Windows it sits in FormSkills' own titlebar, with minimise, maximise and close, dragging, double-click to maximise and resizing from every edge. On Linux, Settings has "Use the desktop's titlebar". On macOS the menus are in the macOS menu bar.
- The Agents menu starts Claude Code, Codex, OpenCode, Grok Build, Cursor or Antigravity when they are installed, in the project folder chosen for installs or your home folder, and says how to install the ones it did not find. Ollama is found on your computer or at the address you set.
- Language model providers in Settings: OpenCode, OpenCode Go, Anthropic, OpenAI, xAI, Google, OpenRouter, Ollama, LM Studio, or your own OpenAI-compatible provider. Keys are kept in the system keychain.
- An assistant, off until you turn it on in Settings: Window, Assistant opens a panel that runs FormSkills' own menu commands for you through the provider you chose, and lists each one it ran.
- `formskills-cli app` shows where FormPortal installed an app, honouring FormPortal's chosen apps folder. New commands: `providers`, `assistant send`, `agents` and `window titlebar`.
- FormSkills' own skill, `formskills-packs`: installing, updating and removing skill packs with FormSkills, Android included.

### Fixed

- Scripts in a skill stay runnable after FormSkills downloads and installs it.
- Dev mode finds app checkouts whose folder name differs in letter case from the app, such as `formPDF`, `formREC` and `formVFX`.

### Changed

- The Extensions, View and Help buttons in the header became menus in the menu bar.

## v0.15.1 · 2026-12-11

### Fixed

- The three browser demos (Explore, Author and Install) show the window of 0.15.0: Grok Build is an install target there too, and the View menu, Settings and the 26 themes are in each page. Their bundles are rebuilt from every Form app's latest releases, so all 34 apps show their skills.

## v0.15.0 · 2026-12-11

### Added

- Grok Build is a fourth place to install skills, beside Claude Code, Codex and Cursor: tick Grok Build on the Install page, or use `--to grok` on the command line. Skills go to `~/.grok/skills`, or `.grok/skills` in a project folder, the folders Grok Build's own docs name. Antigravity still reads no skills and is not offered.
- Settings, opened from the new View menu in the header, with the family's 26 themes (six of them light, FORM-DARK and AMOLED Black among them), an accent colour with a way back to the default, and the interface size.
- New windows start in the FORM-DARK theme with FormSkills' own accent, `#ffc069`. FormSkills saved no theme before (it followed the system's light or dark setting), so everyone starts in FORM-DARK; anyone who prefers a light look picks Light, Paper or another light theme once, and that choice is kept. Text on the accent colour turns black or white for contrast, accent-coloured text is darker on light themes, and AMOLED Black is true black for every surface, menus and dialogs included.
- Interface size: presets of 75, 90, 100, 110, 125 and 150%, or any size from 50 to 200%. Ctrl or Cmd with + and - change it anywhere in the window and Ctrl or Cmd 0 goes back to 100%; the View menu has Zoom In, Zoom Out and Actual Size. The size is kept and applied before the window first shows, using the window's own zoom, so text stays sharp.
- On Linux, the AppImage adds FormSkills to your applications menu, with its icon, the first time it starts, and keeps the entry pointing at the AppImage if you move it. A notice says so with a Remove button, and Settings has "Add to the applications menu (AppImage)" to turn it off or on at any time. The deb and rpm keep their own menu entry.
- About and licences names FormSkills' version.

### Fixed

- Linux AppImage no longer crashes at start on Wayland desktops; it uses the system's Wayland libraries when present; FORMSKILLS_BUNDLED_WAYLAND=1 keeps the AppImage's own copies; deb, rpm and Flatpak are not affected.
- On Windows, Manage in FormPortal opens FormPortal without going through cmd.exe, so the link is passed as it is and no console window flashes.
- On macOS and Linux, opening FormPortal no longer leaves a finished process behind each time until FormSkills quits.
- In a narrow window the app's name ends in an ellipsis instead of running under the header buttons.

### Changed

- The README's status badge reads Live with the version, and the README, wiki and trademark note name Grok Build.
- The three browser demos are not rebuilt in this release: their build reads every family app's release tags from checkouts beside this one. They still show the 0.14 window.

## v0.14.0 · 2026-11-30

- The Extensions and Help menus in the window's header now stay inside the window. Each is at most three quarters of the window tall and never runs past its bottom edge; what does not fit scrolls. Before, a long Extensions menu (one row per extension command) could run off the bottom of a short window.
- A menu cut off this way shows a soft fade and a small down arrow at its bottom while more rows are below. Both go when you reach the last row and come back when you scroll up. A menu that fits shows neither.
- Help > About and Licences shows the app's licence and the full licence texts of the third-party code built into it.
- Typing in a copy and then opening another skill quickly no longer sends the typed text to the other skill; it is saved to the file it was typed in.
- Undoing an extension's step no longer throws away work you did by hand afterwards: it undoes only while the result is unchanged, and otherwise keeps it and says so.
- Installing a skill into a folder that another app's skill was installed in now asks first. Two installs at once both keep their records.
- The list of Form apps follows the family's current releases: FormSlot and FormSubstrate join it and FormNET is public.

## v0.13.0 · 2026-11-20

- The install and author demos now say where Antigravity stands, as the window does: it reads no skills and gets an app's MCP server only, so it is not offered as a place to install a skill. Both demos were rebuilt and carry the window's current colours and this version.
- The README now says FormSkills is released, built and bundled for macOS, Windows and Linux and tested on all three.
- The browser demo was rebuilt so it shows this version.

## v0.12.0 · 2026-11-20

- The Install page and the skill format page now say where Antigravity stands: it reads no skills and gets an app's MCP server only, so it is not offered as a place to install a skill. Claude Code, Codex and Cursor are offered as before.
- The window takes the Form family's shared colours, borders, corner radii and shadows, the same as FormVis's Studio Dark look and its light look. Borders are a shade lighter, the larger corners are a little tighter, and in the light look panels and buttons are a touch warmer. The orange accent, the text size and the window frame stay as they were.
- The browser demo was rebuilt with these changes and with the skills of each app's current release.

## v0.11.0 · 2026-11-19

- The list of Form apps is now built from the family's published spec, so it can no longer drift from the apps themselves. form.ext, FormCel, FormTxt and FormTools now appear because they ship skills, and FormDeck is shown under its current name (it was FormSlide).
- The list names public apps only. FormPromo, FormSculpt and FormSurface are no longer shown; an app that becomes public and ships skills appears with the formskills release that follows.
- The window's footer and `formskills cli apps` say where the list came from (`nodemode-dev/formcompiler`) with no commit and no version number. The list now changes only when something about a listed app changes.
- For people who rebuild the list: `./formskills apps --family PATH` replaces `--compiler PATH`, and `--check` compares without writing anything. An app of a kind the list does not know no longer stops the list from being built; it is grouped under Family.
- The repository keeps the copy of the spec the list was last built from (`setup/family.spec.json`). Building the list replaces that copy only when the list itself changes, and the automatic checks compare the two on every change.
- The README's site and download links use the app's current id, `formskills`. The security policy names the current release line, and counts stated in the documents were made true or removed.

## v0.10.4 · 2026-11-11

- `edit read yours <skill> <file>`, `edit read <app> <skill> <file>` and `read <app> <path>` on the command line now exit with an error when the file is not text or too large to show, instead of printing the reason and exiting as if it had worked.
- The shell builds without the warning about an unused background colour (no change to the window).
- Python's `__pycache__` folders are ignored by git, so running the checks leaves nothing untracked.

## v0.10.3 · 2026-11-10

- Removing or reinstalling a skill no longer deletes your work without asking. An installed skill folder whose SKILL.md you deleted or moved, or in which you added files, a `.git` repository, `node_modules` or a link, now counts as changed, so Remove and Install again ask for force (Remove, losing changes) instead of deleting it. Python caches and Finder files are still ignored.
- A comment line in a skill's front matter (for example `# about the description` under `name:`) is no longer added to the value above it, and `metadata:` or `allowed-tools:` with an indented map or list no longer turns into one long string. Check no longer reports name errors on such valid cards.
- Quoted front matter values are read the way YAML reads them: only a matching pair of quotes comes off, `\"` and `''` become plain quotes, a value such as `Explains the "why"` keeps its closing quote, and a trailing `# comment` after a value is left out.
- The browser build's dev server (`FORMSKILLS_ENGINE=1`) now refuses requests from other web pages, which could otherwise discard, write or create your own skills and copies while it ran.
- On macOS, when the catalogue address cannot be reached, formskills now finds the copy FormPortal keeps in its current folder (`studio.formai.portal`), so releases can still be shown offline.
- A new skill whose description holds backslashes (such as `C:\docs`) is written as valid YAML, so Claude Code, Codex and Cursor accept it.
- The reader's front matter table shows a quoted two-line description without a stray closing quote and leaves comments out, and the in-app demos' source reads front matter the same way as the app (the demos keep their current build until they are rebuilt).
- `formskills.bat cli ...` and `formskills.bat apps ...` on Windows pass every argument along; a description or search longer than nine words was cut short.
- A skill installed into a project folder that was later deleted or moved can now be removed from the Installed list and with `uninstall --project`.
- In the browser build, opening a file that is not text in your copy now says so instead of showing an empty editor where typing could overwrite the file, and `edit read` on the command line prints the reason instead of nothing.
- Building the demos with `FORM_FAMILY_DIR` set without a trailing slash now finds the family's skills.
- An extension's `check` command now works for your own skills (`app: "yours"`).
- Your skills now shows a renamed skill or a description change of the same length right away.

## v0.10.2 · 2026-11-10

- A skill whose front matter value runs over several plain lines (for example a description continued on indented lines without a `>` or `|`) is now read whole: the card, the search and the format check used to see only the first line, so a long description past 1024 characters or a tag on a later line went unflagged. `formskills.bat cli ...` and `formskills.bat apps ...` on Windows now pass their arguments to the command line and return its exit code; before, the first word (`cli` or `apps`) was passed along and the exit code was stale. A quoted value that runs over several lines also loses its quotes once joined, instead of keeping a stray closing quote.

## v0.10.1 · 2026-11-09

- The skill reader keeps its content inside its pane. With a long skill name, a long saved-to line or the "original changed" flag showing while you edit a copy, the reader's buttons (Install, Show original, Discard copy) and the Preview and Original tabs no longer run past the pane's right edge and get cut off; the title, the save line and the flag end in an ellipsis instead, and Mark as seen keeps its whole label. In a window between about 760 and 1000 px wide the reader's buttons wrap to a second line instead of running off the edge, and a long search no longer squeezes the Clear search button. The in-app demos keep the 0.10.0 build until they are rebuilt.

## v0.10.0 · 2026-11-09

- The three demos open inside the app: the opening pane has a Demos section (Explore, Author, Install) and the header a Help menu with the same three. A demo opens over the window, labelled Demo with Exit Demo, and runs the browser demo's own page on sample skills in a sandbox: your skills, copies, installs and settings are not touched, and the window is as you left it when you exit. The demo pages and their credited media ship inside the app, so no network is needed. Extensions and agents open one with the new `demo-open` command. The browser demos refuse to run unless their stand-in engine is in place, keep their state in memory where the page has no storage, and are rebuilt for this version with the skills of the newest release tags.

## v0.9.1 · 2026-11-07

- Merges Greg's pull request, docs(readme): updates come through FormPortal. The README's Download section now says FormPortal keeps formskills up to date, with a link, and that a new version can also be downloaded from the links above. Released together with the extension host from v0.9.0 below; the app is otherwise unchanged. The three demos are rebuilt for the version they show, and so also carry the skills of the newest release tags in the sibling repositories (FormCut 2.12.5, FormPortal 0.61.0, FormDeck 0.30.8, FormWav 2.22.4).

## v0.9.0 · 2026-11-07

- Extensions, under the Form Extension Contract API 1: formskills loads the extensions FormPortal installs (`enabled.json`) and the ones form.ext runs from a folder (`dev.json`), checks each manifest and shows refusals with their reason, and serves each extension's files from `formext://` with the contract's headers, refusing traversal, symlinks and other file types. An Extensions menu in the header (each contributed command, Extensions Panel, Reload Extensions, Manage in FormPortal), the Extensions panel, dock panels in the detail pane and dialog panels, consent once per version before the extension's frame exists, and one Undo step for each change an extension makes to your copies. Extensions read the view, the library, the open skill and file, your copies and your own skills (`docs/EXTENSIONS.md`). Agents run contributed commands with `formskills-cli extensions list` and `extensions command`, which the open window answers. No extension ships with the app; the first one, Trigger Tester, installs from FormPortal.

## v0.8.3 · 2026-11-07

- Two more browser demos, each on a different part of the app: `demos/author/` (write a skill, fix what Check reports as you type, edit a copy of a released skill beside its original, package it as a zip) and `demos/install/` (installs per agent, what an update changes file by file with SHA-256 digests, pinning a release, the Trust page). Each runs the real window against demo 1's engine stand-in with its own saved state, and all three demos link to one another. The app, the engine and the installers are unchanged.

## v0.8.2 · 2026-11-07

- The app opens with the Form family's splash (a rounded 360 by 200 card with the icon and a progress bar), keeps the window unseen until the list has painted and shows it whole after at least 2.6 s, with no white frame. The browser demo opens in the family's Studio Dark and warm paper colours.

## v0.8.1 · 2026-11-07

- The browser demo opens on the Form apps' real released skills (21 skills from 11 apps, read from their release tags at build time) with each app's real icon and window screenshot, instead of generated samples; the install pane no longer claims a signature and digest check the demo does not do. The window's tokens move to the Form family colours (Studio Dark and warm paper, orange only as the highlight, the violet second accent dropped); layouts are unchanged. The engine and the installers are unchanged.

## v0.8.0 · 2026-11-07

- A browser demo in `demo/`: the real window runs from `file://` or any static server on generated sample skills, with a TypeScript stand-in for the engine. Read, search, check, edit a copy, install into a virtual agent folder and download zips, or open your own skill folder, SKILL.md or zip. `npm run build:demo` in `frontend/` rebuilds it. The app, the engine and the installers are unchanged.

## v0.7.7 · 2026-11-04

- README in the Form family template (Mackin's #6), merged with main. The README's version is in its shields badge now, so the F4 version check in `core/tests/family_contract.rs` reads `<img alt="version X"`.

## v0.7.6 · 2026-11-04

- The README follows the Form family layout and has screenshots of the reader, library, search and format check. Nothing in the app changes.

## v0.7.5 · 2026-11-03

- The app icon is the unified family icon on the desktop and in the window, and the app is named FormSkills in its window title and installer.
- The repository names its owners in `.github/CODEOWNERS`.
- The installers and the app metadata name NodeAgentc, Inc. as the publisher, with the licence (GPL-3.0-only): the bundle sets `publisher`, `copyright`, `license` and `licenseFile`, so the macOS About panel, the Windows file properties and installer, and the Linux packages say the same. No change to the app itself.

## v0.7.4 · 2026-11-02

- The family catalogue is read from the public download store, `https://dl.formai.studio/catalog/apps.json` with its signature beside it, instead of formcompiler's private release page. `FORMSKILLS_CATALOG` still overrides it.
- This build trusts the family's production catalogue key (`P3Cgp37EmB2jOBtTWRNFtO8xMq8hsb+Ii3U5+UrYNtY=`), so a catalogue formcompiler signs is used instead of being refused as untrusted.
- Links to the Form repositories point at the `nodemode-dev` organisation, and the list of apps that ship skills is regenerated from formcompiler 0.6.1: FormPromo is added under Media, and the licences follow the registry.

## v0.7.3 · 2026-10-26

- A test suite checks that only skills the signed catalogue releases are shown, that a downloaded set matches its release's SHA-256 and unpacks only inside its folder, the SKILL.md format checks at their limits, that sub-skill and reference links resolve, and that reading a file stays inside the skills folder; it runs on every change. Nothing in the app changes.

## v0.7.2 · 2026-10-26

- Release builds keep their symbols (`strip = false`), because macOS builds fail when the release profile strips the binary. Nothing in the app changes.

## v0.7.1 · 2026-10-25

- The window's build tooling moves to Vite 8.3.5, which clears two command-injection advisories in the development server's editor launcher. It is a development dependency only; nothing in the installed app changes.

## v0.7.0 · 2026-10-25

- Install skills into an agent: Install on a skill, or Install all on an app, puts the skills into Claude Code (`.claude/skills`), Codex (`.agents/skills`) or Cursor (`.cursor/skills`), for you in every project or in one project folder. Your edited copy installs under the skill's own name, and your own skills install too.
- formskills only ever writes folders it made: it refuses a folder of the same name it did not install, or a link, and keeps changes you made in an installed skill unless you choose Install anyway or Remove, losing changes.
- The Installed page lists every install with where it is, which release or copy it came from, whether it was changed there, and any newer release, with Update and a two-click Remove.
- The command line gains `install <id> [skill] --to claude,codex,cursor [--project DIR] [--copy] [--force]`, `installed`, `update <skill> --for AGENT` and `uninstall <skill> --from AGENT`.

## v0.6.0 · 2026-10-25

- Write your own skills: Your skills, at the top of the list, starts one from the format's template, checks the name as you type, and opens it in the editor with the format check running. Download it as `<name>.zip`, or delete it.
- Keep an app on an earlier release: the Release row lists the latest and the earlier releases in the family catalogue; pick one to keep it, or Latest to follow new releases again.
- Update this app checks and downloads one app's skills again, without the rest.
- A Trust page says what a skill can make an agent do, what formskills checks and what it does not, and how far to rely on skills. Cards say when a skill holds scripts an agent may run.
- The command line gains `pin`, `pins`, `new` and `own`; `edit` and `check` take `yours` for your own skills.

## v0.5.0 · 2026-10-25

- Search every app's skills: type in the box above the chips, and the matching skills appear best first, each with the line that matched; open one at that file. The chips narrow the results.
- Topic chips (Media, Design, Documents, Family) show the apps for one kind of work.
- Each skill shows its licence (its own, or its app's) and whether it passes the SKILL.md format check.
- Check, in the reader, lists every format error and note with the fields' lengths; while you edit your copy it runs after every save, so you see the moment a fix lands.
- The Skill format page explains the folder, the front matter fields and what Check reports.
- The command line gains `search` and `check` (`check` exits 1 on an error, for scripts).

## v0.4.1 · 2026-10-24

- formskills is a registered Form app: formcompiler builds and releases it, and FormPortal, FormTray and FormRanker know it as `formskills`, `ai.nodemode.formskills`.
- `./build_app` (macOS and Linux) and `build_app.bat` (Windows) build the desktop app and its installers.
- formMCP's skill is in the list of apps that ship skills.

## v0.4.0 · 2026-10-24

- Make your own copy of any skill and edit it: a text editor with a live preview, and the original read-only beside it. Your copy is saved as you type and kept after you close formskills; the original is never changed.
- When a newer release changes the original, the skill and your copy say so and list the changed files; Mark as seen records the new original without touching your text.
- Download your copy as a zip, or discard it (after a second click).
- `./formskills cli edits` and `./formskills cli edit ...` do the same on the command line.

## v0.3.1 · 2026-10-24

- A download that fails part way (a full disk, for example) no longer leaves a broken zip in your Downloads folder.

## v0.3.0 · 2026-10-24

- Open a skill to read it: its SKILL.md as formatted text, with its sub-skills, references and other files listed beside it, and links between them followed.
- Download one skill, or all of an app's skills, as a zip shaped like the release asset; it is saved to your Downloads folder and never replaces a file.
- `./formskills cli read` and `./formskills cli download` do the same on the command line.
- The chip row keeps its scrollbar below the chips, and the mouse wheel scrolls it sideways; on a narrow window the reader takes the whole area.

## v0.2.0 · 2026-10-24

- formskills reads the signed family catalogue (checked against the same keys FormPortal and formMCP trust) and downloads each app's latest released skills, checks each file against the catalogue's digest, and keeps them on this computer until a new release changes them.
- When the catalogue or a download cannot be read, the skills kept from an earlier check are shown with the reason.
- `./formskills dev` reads Form app checkouts beside this one instead, for working on the apps.
- The window shows each app's skill count and where it came from, the chosen app's skills with their descriptions, and a Refresh button; the command line has `skills`, `fetch`, `catalog` and `where`.

## v0.1.0 · 2026-10-24

- First version: the list of the Form apps that ship skills, generated from formcompiler's registry; the command line (`./formskills cli apps`, `app`, `version`); the window with All and one chip per app, a card per app and a detail pane showing where each app's skills come from.
