# formskills

formskills is where the Form family's skills are found: every Form app's released skills, listed by app, to read, download and keep your own edited copies of.

**Current version:** v0.16.0 · **Stack:** Rust (`formskills-core`, `formskills-cli`) · Tauri 2 shell · vanilla TypeScript and Vite window · Kotlin Android shell running the CLI · **Platforms:** macOS, Windows, Linux, Android (experimental) · **Team:** one owner (nodemode-ai)

## Status at a glance

| Area | State |
| --- | --- |
| The list, signed releases, reading, search, the format check, copies, your own skills, pins | Stable; covered by `cargo test` in CI |
| Installing into Claude Code, Codex, Cursor and Grok Build | Stable; covered by `cargo test` in CI |
| Menu bar, own title bar on Windows and Linux, providers and the assistant (v0.16.0) | Working, **in testing** |
| Extensions | Working since v0.9.0 |
| Desktop app | Built by formcompiler; no run on macOS or Windows recorded in this wiki |
| Android app (v0.16.0) | **Experimental**: no device check recorded; installs go into Termux; downloads do not go through Android's save sheet yet |
| iPad | **Not built** |
| MCP server | **Not built here**: the Form apps' MCP tools are formMCP's job |

## Where to go

**User Manual**, for the person using FormSkills: [[User-Manual]] (the overview), then [[Manual-Getting-Around]], [[Manual-Menus]], [[Manual-Skills]], [[Manual-Installing]], [[Manual-Agents-and-Assistant]], [[Manual-Android]] and [[Manual-Tasks]].

**Developer pages:**

| Page | What it covers |
| --- | --- |
| [[Getting-Started]] | download, install from source, run the window and the command line, refresh the list, build |
| [[Architecture]] | the engine, the list and where it comes from, the shells, the window, the menu bar and the assistant |
| [[Agents-and-MCP]] | where skills are installed for each agent, the Agents menu, the assistant, FormSlot; why there is no MCP server here |
| [[Extensions]] | extensions from FormPortal and form.ext: the menu, the panel, permissions, undo, agents |
| [[Android]] | the APK, Termux installs, what works, the download gap |
| [[Development-Workflow]] | conventions and what CI runs |
| [[Releasing]] | formcompiler, the version sites, the Android extra |
| [[Troubleshooting]] | known problems and their fixes |

The branch model is in `.docs/BRANCHING.md`.

## What it does

- The list of Form apps that ship skills, generated from the family spec, with where each app keeps them (v0.1.0).
- A window with All and one chip per app, a card per app and a detail pane (v0.1.0).
- Each app's latest released skills, read from the signed family catalogue, digest checked and kept on this computer, with the kept copy shown when the network fails; a dev mode for local checkouts; each app's skill count and source in the window (v0.2.0).
- Skill cards and a reader: SKILL.md as formatted text, its sub-skills, references and other files beside it, links between them followed; download of one skill or an app's set as a zip shaped like the release asset (v0.3.0).
- Your own edited copies: an editor with live preview and the read-only original beside it, saved as you type, flagged when the original changes in a newer release, downloadable; the original is never changed (v0.4.0).
- Installing skills into Claude Code, Codex and Cursor, for you or one project, with an Installed page to update or remove them (v0.7.0); Grok Build too (v0.15.0).

## What it does not do

It does not push edits back to an app, show unreleased work, or touch an agent folder it did not write. The Form apps' MCP tools are formMCP's job; skills are only here.

- Extensions from FormPortal and form.ext (v0.9.0); Grok Build as an install target, Settings with 26 themes and the interface size (v0.15.0); Android, the menu bar and own title bar, the Agents menu, language model providers and the assistant (v0.16.0).

## What comes next

Search, the format check and the Skill format page (v0.5.0), your own skills, pins and the Trust page (v0.6.0) and installing into agents (v0.7.0) are done, and the parity plan's formskills steps are complete; what follows comes from the family plan. Downloads on Android should go through ACTION_CREATE_DOCUMENT ([[Android]]).

## Editing this wiki

The source of truth is `.docs/wiki/` in this repository. Edit pages there on a `docs/*` branch and merge through a pull request. The `wiki` workflow (`.github/workflows/wiki.yml`) publishes the folder to the GitHub wiki on every push to main that touches it; direct edits in the GitHub wiki UI are overwritten by the next publish. The GitHub wiki must have one page created by hand once before the first publish.

No emoji and no em dash on any page; use the interpunct `·`, a comma, a colon or parentheses. Versions are written `vX.Y.Z` with dots; times are US Eastern.
