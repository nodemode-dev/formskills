---
name: android-termux
description: "Installs, updates and removes Form skill packs on Android, where agents run in Termux: the one-time Termux permission and allow-external-apps steps, the folders in Termux's home, and starting an agent in a Termux session. Use whenever the person works on an Android phone or tablet."
---

# Android: skills for agents in Termux

## Why Termux

Android keeps each app's files private, so the FormSkills app cannot write into another app's folders. Coding agents on Android (Claude Code, Codex, OpenCode, Grok Build) run inside Termux and read their skills from Termux's home. FormSkills for Android therefore checks each skill exactly as on the desktop, then writes it into Termux's home through Termux's `RUN_COMMAND` service. Cursor and Antigravity have no Android build.

## Set up once

1. Install Termux.
2. In Android's settings for FormSkills, Permissions: allow "Run commands in Termux environment".
3. In Termux: `echo allow-external-apps=true >> ~/.termux/termux.properties`, then restart Termux.

In the app, Help, Termux Setup says which step is still missing.

## Install, update and remove

Use the FormSkills app: open a skill or an app, choose Install, tick the agents (Claude Code, Codex, Grok Build) and either "Just me" or a project folder inside Termux's home, such as `~/my-project`. A folder outside Termux's home is refused.

| Agent | Folder in Termux |
| --- | --- |
| Claude Code | `~/.claude/skills` |
| Codex | `~/.agents/skills` |
| Grok Build | `~/.grok/skills` |

Installed lists what FormSkills wrote there and whether it was changed; Update and Remove work as on the desktop, with the same refusals. An agent running in Termux reads new skills the next time it starts.

## Starting an agent

The Agents menu starts an agent installed in Termux in a new Termux session, in the project folder chosen in the install pane or in Termux's home. If the menu lists it under Not found, install it inside Termux first, then choose Find Agents Again.

## Without the app

Inside Termux, a `formskills-cli` built there from a checkout (`pkg install rust git`, then `cargo build --release -p formskills-cli`) is the desktop command line, so `formskills-cli install [id] --to claude` writes into Termux's own home directly. The FormSkills app does not ship this for Termux; it is for people who build from source.
