# Installing skills into agents

Part of the [[User-Manual]]; the developer's view is on [[Agents-and-MCP]].

## Install

1. Open a skill and press **Install** (Skills > Install This Skill...), or open an app and press **Install all** (Skills > Install All of This App...).
2. Tick the agents: **Claude Code**, **Codex**, **Cursor** or **Grok Build**.
3. Choose **Just me, in every project** (the folders in your home) or **One project folder**, and pick the folder.
4. The page shows where each skill goes before you press anything. Press **Install**.
5. Restart the agent: agents read new skills when they start.

When you are editing a copy, Install puts your copy in, under the skill's own name.

| Agent | Just me | One project |
| --- | --- | --- |
| Claude Code | ~/.claude/skills | `.claude/skills` in the project |
| Codex | ~/.agents/skills | .agents/skills in the project |
| Cursor | ~/.cursor/skills | .cursor/skills in the project |
| Grok Build | ~/.grok/skills | .grok/skills in the project |

Cursor also reads the Claude Code and Codex folders, so a skill installed for those already shows there. Antigravity reads no skills and is not offered.

## Installed

Skills > Installed lists everything FormSkills put in an agent's folder, with its state: up to date, a newer release available, changed by hand, or missing. Update installs the current source again; Remove takes it out. When you keep an app on an earlier release, a skill installed from another one says which release is pinned and where it came from, and the button reads Install pinned.

## What FormSkills will not do

- It writes only folders it made, and never touches a folder of the same name it did not install, or a link.
- If you changed files inside an installed skill, it keeps your changes: Install anyway or Remove, losing changes, is needed to replace or remove it.

## On Android

Agents on Android run inside Termux, so FormSkills installs into Termux's home, with the same checks ([[Manual-Android]]).
