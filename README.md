<p align="center">
  <img src="assets/app-icon/formskills-256.png" width="128" height="128" alt="FormSkills icon: a pink and violet slash on a dark rounded square">
</p>

<h1 align="center">FormSkills</h1>

<p align="center">
  <b>Agent skills; every Form app's released skills in one place.</b><br>
  Read them, download them and keep your own edited copies,<br>
  then install them into Claude Code, Codex, Cursor or Grok Build. Runs on your own computer.
</p>

<p align="center">
  <img alt="version 0.17.2" src="https://img.shields.io/badge/version-0.17.2-eef0f4?style=flat-square">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-stable-B7410E?style=flat-square&logo=rust&logoColor=white">
  <img alt="Tauri 2" src="https://img.shields.io/badge/Tauri-2-24C8DB?style=flat-square">
  <img alt="macOS, Windows, Linux" src="https://img.shields.io/badge/macOS%20%C2%B7%20Windows%20%C2%B7%20Linux-native-2f7bf5?style=flat-square">
  <img alt="License: GPL-3.0-only" src="https://img.shields.io/badge/license-GPL--3.0--only-3a3a3a?style=flat-square">
  <img alt="Status: Live - v0.17.2" src="https://img.shields.io/badge/status-Live%20--%20v0.17.2-2ea043?style=flat-square">
</p>

<p align="center">
  <a href="https://formskills.formai.tools/"><b>Download FormSkills on formai.tools</b></a> ·
  <a href="#run-it-from-source">Run it from source</a>
</p>

<br>

<p align="center">
  <img src="docs/images/formskills-hero.png" alt="FormSkills reading the layers-and-masks sub-skill of formvis-driving, with the skill's files listed beside the formatted text" width="100%">
  <br>
  <sub>A real skill open in the reader: its sub-skills and references on the left, the formatted SKILL text on the right.</sub>
</p>

<p align="center">
  <a href="#features">Features</a> ·
  <a href="#everything-in-the-box">In the box</a> ·
  <a href="#built-for-agents">Agents</a> ·
  <a href="#under-the-hood">Under the hood</a> ·
  <a href="#download">Download</a> ·
  <a href="#run-it-from-source">Run from source</a>
</p>

<br>

<table>
  <tr>
    <td width="25%" valign="top"><h3>Released only</h3>Shows what each app's latest signed release carries, with its digest checked. No unreleased work.</td>
    <td width="25%" valign="top"><h3>Your edits stay yours</h3>Edit a copy beside the read-only original. It is flagged when a new release changes the original.</td>
    <td width="25%" valign="top"><h3>Read, never run</h3>Skills are shown as text and never executed. Cards say when a skill holds scripts.</td>
    <td width="25%" valign="top"><h3>Agent-ready</h3>The same engine runs from the window and from a JSON command line, and installs skills into four agents.</td>
  </tr>
</table>

<br>

## Features

<table>
  <tr>
    <td width="50%" valign="top"><img src="docs/images/formskills-library.png" alt="The FormVis app card selected, listing its four released skills with their descriptions" width="100%"><br><sub>One card per app, and every skill it shipped.</sub>
      <h3>A library of skills</h3>Chips for All, each topic and each app. Pin an app to one of its last five releases, or update one app alone.</td>
    <td width="50%" valign="top"><img src="docs/images/formskills-search.png" alt="Search results for the word mask across every app's skills, best match first" width="100%"><br><sub>Search across every app's skills by name, description or text.</sub>
      <h3>Find the right skill</h3>Results are ranked and show where the words matched. Narrow by topic or app.</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="docs/images/formskills-check.png" alt="A format check reporting that formvis-driving passes, with name and description lengths" width="100%"><br><sub>The SKILL.md format check on a released skill.</sub>
      <h3>Checked against the format</h3>Every skill shows its licence and whether it passes the open Agent Skills format plus Claude's own rules.</td>
    <td width="50%" valign="top"><img src="docs/images/formskills-editor.webp" alt="An edited copy of a released skill with the Markdown source on the left and a live preview on the right" width="100%"><br><sub>Your copy, with a live preview and the original one click away.</sub>
      <h3>Edit a copy</h3>Saved as you type in FormSkills' own folder. Download your copy as a zip whenever you like.</td>
  </tr>
</table>

## Everything in the box

<table>
  <tr>
    <td width="33%" valign="top"><h4>Every public Form app</h4>Each one that ships skills, listed from the family spec that formadaptor builds from formcompiler's registry</td>
    <td width="33%" valign="top"><h4>Actions</h4>Read · Search · Check · Download one or a whole set · Pin a release · Edit a copy · Write your own · Install · Update · Remove</td>
    <td width="33%" valign="top"><h4>Agents</h4>Claude Code (<code>~/.claude/skills</code>) · Codex (<code>~/.agents/skills</code>) · Cursor (<code>~/.cursor/skills</code>) · Grok Build (<code>~/.grok/skills</code>), for you or for one project. Antigravity reads no skills; it gets an app's MCP server only</td>
  </tr>
</table>

## Built for agents

Every action in the window is also a `formskills-cli` command that prints JSON, run through the `./formskills cli` launcher.

```sh
./formskills cli search mask                          # every skill holding the word, best first
./formskills cli check formpdf                        # an app's skills against the SKILL.md format (exit 1 on an error)
./formskills cli read formvis formvis-harness/SKILL.md  # one file of a skill, as text
./formskills cli install formvis --to claude,codex    # every formvis skill into Claude Code and Codex
```

`./formskills cli help` lists them all. See [`AGENTS.md`](AGENTS.md).

## Extensions

formskills loads extensions under the Form Extension Contract, API 1: FormPortal installs them, form.ext runs one from a folder while you make it. The Extensions menu lists their commands, Extensions Panel shows each one with its version, source, permissions and state, and their panels open beside your skills. Each runs in a sandbox, asks before it first runs, and can only do what the window can: read the library and the open skill, and write your own copies and skills, one undoable step at a time. `./formskills cli extensions list` and `extensions command` reach them from an agent. The API is in [`docs/EXTENSIONS.md`](docs/EXTENSIONS.md).

## Menus, the titlebar and the agents

- **Start page and side panel:** FormSkills opens on a start page with your recent skills, what is installed and the demos. The side panel leads to every page, resizes from its edge and hides with its arrow.
- **One command list** feeds every menu, every shortcut and the assistant. On Linux and Windows FormSkills draws its own titlebar: its icon, the menu bar (File, Edit, View, Skills, Agents, Extensions, Window, Help), the title in the middle and minimise, maximise and close at the right; drag the empty bar to move the window, double-click it to maximise, drag any edge to resize. Alt or F10 reaches the menus from the keyboard. On Linux, Preferences has "Use the desktop's titlebar"; the menu bar then sits in its own row under the desktop's titlebar. On macOS the menus are in the macOS menu bar only and no menu bar is drawn in the window.
- **Agents menu:** starts Claude Code, Codex, OpenCode, Grok Build or Cursor, or opens Antigravity, when they are installed, in a terminal in the project folder chosen for installs or your home folder. Missing ones are listed under Not found with how to install them. Ollama is found on your PATH or by a server answering at the Ollama provider's address.
- **Language model providers:** Preferences keeps one active provider: OpenCode, OpenCode Go, Anthropic, OpenAI, xAI, Google, OpenRouter, Ollama, LM Studio, or your own OpenAI-compatible one (name, base URL, key, model typed or picked from its model list). Keys go to the system keychain, or, on a computer without one, into an encrypted file whose own key is kept in another folder. FormSkills picks the endpoint per model (OpenCode's `gpt-` models use Responses, its Anthropic-compatible ones Messages).
- **Assistant:** off by default. Turn it on in Preferences and Window, Assistant opens a panel that runs FormSkills' own menu commands through the chosen provider's tool calls, listing each command it ran.

## Android

FormSkills has an Android build (Android 14 or newer, arm64): `setup/build_android` makes `release-dist/formskills-VERSION-android-arm64.apk`. It is the same window and the same engine. Android keeps each app's files private, so an app cannot write into another agent's skills folder by itself; coding agents on Android run in Termux, so FormSkills installs, updates and removes skills in Termux's home (`~/.claude/skills`, `~/.agents/skills`, `~/.grok/skills`, or a project inside Termux's home) through Termux's `RUN_COMMAND` service, with the desktop's checks and refusals. Set up once: install Termux, allow FormSkills "Run commands in Termux environment" in Android's settings, and add `allow-external-apps=true` to `~/.termux/termux.properties`. The Agents menu starts agents installed in Termux in a Termux session; Cursor and Antigravity have no Android build. On a wide window with a mouse the desktop layout and menu bar show; tablets get a touch-sized layout and phones one column with a Menu button. The APK also carries FormSlot as its own program, reached over MCP (GPL-3.0, see the notices). Details: [`android/README.md`](android/README.md).

## Under the hood

- **Engine:** `formskills-core` fetches the signed family catalogue, checks each skills asset's SHA-256, unpacks it safely and keeps it until a newer release.
- **Trust:** the catalogue is verified with the same key model as FormPortal and formMCP, and reads never leave the skills folder.
- **Shell and window:** a Tauri 2 shell around a vanilla TypeScript and Vite window with zero runtime dependencies, with the family's 26 themes (FORM-DARK by default), an accent colour and an interface size from 50 to 200% in Settings.
- **Generated list:** the public apps that ship skills come from the family spec that formadaptor builds from formcompiler's registry (`./formskills apps --family PATH`).
- **Tested:** 38 Rust tests (catalogue trust, digests, safe unpacking, the format checks, link resolution).

## Demo

Open [`demo/index.html`](demo/index.html) in a browser, from `file://` or any static server, to try the real window on the family's real released skills, with each app's icon and screenshot: read, search, check, edit a copy, install into a virtual agent folder and download zips, or open your own skill folder or zip. It needs no backend or network. See [`demo/README.md`](demo/README.md). Two more demos, each on a different part of the app:

- [`demos/author/index.html`](demos/author/index.html): write a skill, fix what Check reports as you type, edit a copy of a released skill beside its original, package it as a zip.
- [`demos/install/index.html`](demos/install/index.html): install into Claude Code, Codex and Cursor, read what an update changes file by file, pin a release, read what Trust promises.

<!-- formbench:start -->
## FormBench

<p>
  <a href="https://formai.tools/benchmarks/formskills/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://formai.tools/benchmarks/formskills/score-dark.svg">
      <img src="https://formai.tools/benchmarks/formskills/score.svg" alt="FormSkills's current FormBench scores: Parity and Beyond" width="720">
    </picture>
  </a>
</p>

How FormSkills compares with what it replaces and with its open rivals, check by check: [formai.tools/benchmarks/formskills](https://formai.tools/benchmarks/formskills/). The picture always shows the newest scores.
<!-- formbench:end -->

## Download

| Platform | Download | Release |
|---|---|---|
| macOS | [Download FormSkills for macOS](https://formai.tools/get/formskills/macos) | [FormSkills releases on FormCompiler](https://github.com/nodemode-dev/formcompiler/releases?q=formskills-v&expanded=true) |
| Windows | [Download FormSkills for Windows](https://formai.tools/get/formskills/windows) | [FormSkills releases on FormCompiler](https://github.com/nodemode-dev/formcompiler/releases?q=formskills-v&expanded=true) |
| Linux | [Download FormSkills for Linux](https://formai.tools/get/formskills/linux) | [FormSkills releases on FormCompiler](https://github.com/nodemode-dev/formcompiler/releases?q=formskills-v&expanded=true) |

All FormSkills builds are compiled and released from [FormCompiler](https://github.com/nodemode-dev/formcompiler); this repo holds the source.

**Updates come through FormPortal.** FormSkills updates the skills it installs, but not the app itself: install [FormPortal](https://formai.tools/formportal/) and it keeps FormSkills up to date, or download the new version from the links above.

## Run it from source

Want to contribute or try the latest code? Run it straight from this repo.

**Requires:** Rust (stable), Node 20.19+, and on Linux WebKitGTK 4.1 for the window (the installer prints the packages).

```sh
git clone git@github.com:nodemode-dev/formskills.git
cd formskills
./formskills_oc_install   # checks tools, installs the window packages, fetches the Rust crates
./formskills              # starts the interface on localhost:5630 and opens the desktop window
```

The window needs its Tauri shell to read skills; the interface alone in a browser only says so. `./formskills dev` reads Form app checkouts beside this one instead of releases.

On Windows run `formskills_oc_install.bat`, then `formskills.bat`. Ports: 5630 (Vite dev server) and 5631 (preview), localhost only.

> [!IMPORTANT]
> **Status:** live, built and released. FormSkills is built and bundled for macOS, Windows and Linux and has been tested on all three. Agents loading installed skills is taken from each agent's docs, not tried here.

**Contributing:** branch from `main`, keep changes to source here, and leave packaging and releases to formcompiler. See [`.docs/BRANCHING.md`](.docs/BRANCHING.md) and [`AGENTS.md`](AGENTS.md).

## Repository

| Path | What it is |
|---|---|
| `core/` | The engine: apps list, signed catalogue, fetching, search, format check, downloads, edits, installs |
| `cli/` | `formskills-cli`, the JSON command line |
| `src-tauri/` | The Tauri shell that opens the window |
| `frontend/` | The window: chips, cards, detail pane and reader |
| `setup/apps.py` | Generates `core/data/apps.json` from the family spec |
| `android/`, `setup/build_android` | The Android app: the window in a WebView, the engine, Termux installs and FormSlot |
| `.claude/skills/formskills-packs` | FormSkills' own skill: installing, updating and removing skill packs, Android included |

Docs: [`.docs/wiki`](.docs/wiki) · Agents: [`CLAUDE.md`](CLAUDE.md), [`AGENTS.md`](AGENTS.md) · Contributing: [`.docs/BRANCHING.md`](.docs/BRANCHING.md)

<br>

---

## Maintainers

| Maintainer | Role |
|---|---|
| [@nodemode-ai](https://github.com/nodemode-ai) | Owner |
| [@gbarnai](https://github.com/gbarnai) | Co-owner |

Code owners are set in [`.github/CODEOWNERS`](.github/CODEOWNERS).

## License

FormSkills is licensed under the GNU General Public License v3.0 ([`LICENSE`](LICENSE), SPDX `GPL-3.0-only`). Copyright 2026 NodeAgentc, Inc. Third-party notices: [`NOTICE.md`](NOTICE.md), with the full licence texts in [`THIRD-PARTY-NOTICES.txt`](THIRD-PARTY-NOTICES.txt).

<sub>Screenshot content: the released skills of the Form apps, read from local checkouts of their repositories.</sub>

Claude Code, Codex, Cursor, Antigravity and Grok Build are named only as the agent tools the skills are written for. FormSkills is an independent project and is not affiliated with or endorsed by Anthropic, OpenAI, Anysphere, Google or xAI.
