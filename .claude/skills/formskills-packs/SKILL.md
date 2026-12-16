---
name: formskills-packs
description: Install, update and remove the Form apps' skill packs with FormSkills, for Claude Code, Codex, Cursor and Grok Build, on the desktop and on Android through Termux. Use whenever someone wants a Form app's skills in their agent, asks which Form apps ship skills, wants to read or check a released skill before using it, keeps their own edited copy of one, pins an app to an earlier release, updates or removes installed skills, or runs agents on an Android phone or tablet in Termux. Trigger on formskills, FormSkills, skill pack, install skills, update skills, remove skills, uninstall a skill, .claude/skills, .agents/skills, .cursor/skills, .grok/skills, Termux skills, RUN_COMMAND, or a Form app name with the word skills.
license: GPL-3.0-only
---

# FormSkills skill packs

FormSkills is the Form family's one place for skills. It reads each Form app's released skills from the signed family catalogue, checks every download against the catalogue's SHA-256, shows them as text, and installs them into an agent's skills folder. It never runs a skill and never changes an app's own copy.

Use the command line for every step below. On the desktop it is `./formskills cli [command]` from a checkout, or `formskills-cli [command]` where it is installed. Every command prints JSON unless it says otherwise, so read the answer before the next step.

## Routing

| The person wants to | Load |
| --- | --- |
| Find which apps ship skills, read one, check it, or download it | `sub-skills/read-and-check/SUB-SKILL.md` |
| Put an app's skills, one skill, their edited copy or their own skill into an agent | `sub-skills/install/SUB-SKILL.md` |
| See what is installed, update it to a newer release, pin a release, or remove it | `sub-skills/update-and-remove/SUB-SKILL.md` |
| Do any of this on Android, where agents run in Termux | `sub-skills/android-termux/SUB-SKILL.md` |

## Rules that always hold

- Install only what the person asked for, into the agents and the folder they named. Installing writes files an agent will follow, so say what will be written and where before you do it.
- FormSkills only writes folders it recorded in its own `installed.json`. It refuses a folder it did not make, a link, or an install that was changed since, unless the person chooses force. Do not pass `--force` on your own; ask, because force replaces the person's changes.
- Read a skill before handing it to an agent when the person has not seen it. A skill can tell an agent to run its scripts; the card counts them.
- Released skills only. Dev mode (`./formskills dev cli ...`) reads checkouts beside this one and is for the people who build the apps.

## Agents and their folders

| Agent | `--to` | Folder for you | Folder in a project |
| --- | --- | --- | --- |
| Claude Code | `claude` | `~/.claude/skills` | `[project]/.claude/skills` |
| Codex | `codex` | `~/.agents/skills` | `[project]/.agents/skills` |
| Cursor | `cursor` | `~/.cursor/skills` | `[project]/.cursor/skills` |
| Grok Build | `grok` | `~/.grok/skills` | `[project]/.grok/skills` |

Agents read new skills the next time they start.
