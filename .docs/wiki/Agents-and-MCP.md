# Agents and MCP

FormSkills puts the Form family's skills into agent programs; it is not itself an MCP server. The Form apps' MCP tools are formMCP's job, and each app's own MCP server is described in that app's wiki. This page covers how FormSkills reaches agents: installing skills, the Agents menu, extensions for agents, the assistant, and FormSlot.

## Where skills go

`core/src/install.rs` knows four agents and their skill folders, from each agent's docs:

| Agent | For you (home folder) | For one project |
| --- | --- | --- |
| Claude Code | ~/.claude/skills | `.claude/skills` in the project |
| Codex | ~/.agents/skills | .agents/skills in the project |
| Cursor | ~/.cursor/skills | .cursor/skills in the project (Cursor also reads the Claude Code and Codex folders) |
| Grok Build | ~/.grok/skills | .grok/skills in the project |

OpenCode is not an install target; Antigravity reads no skills and is not offered. On Android the same folders are inside Termux's home ([[Android]]).

```sh
./formskills cli install formvis --to claude,codex,grok
./formskills cli installed
./formskills cli update formvis-harness --for claude
./formskills cli uninstall formvis-harness --from claude
```

FormSkills writes only folders it made, records each one with a SHA-256 of every file, refuses a folder of the same name it did not install, and keeps changes made inside an installed skill unless you force it.

## The Agents menu

`frontend/src/agents.ts` fills the Agents menu from `core/src/agents.rs`: it starts Claude Code, Codex, OpenCode, Grok Build, Cursor or Antigravity when they are installed, in the project folder chosen for installs or your home folder, and says how to install the ones it did not find. Ollama is found on your computer or at the address you set. Find Agents Again looks again; Language Model Providers... opens the providers; Set Up Termux for Agents appears on Android.

## Extensions for agents

```sh
./formskills cli extensions list
./formskills cli extensions command <id> <command> ['{"key":"value"}']
```

The command runs in the open window with the same consent as the menu ([[Extensions]]).

## The assistant

Off until turned on in Settings. Window > Assistant opens a panel that runs FormSkills' own menu commands through the chosen language model provider (OpenCode, OpenCode Go, Anthropic, OpenAI, xAI, Google, OpenRouter, Ollama, LM Studio, or your own OpenAI-compatible provider) and lists each one it ran. Keys are kept in the system keychain (`core/src/providers.rs`); on Android they are protected by the Android Keystore. From the command line: `./formskills cli providers` and `./formskills cli assistant send`.

## FormSkills' own skill

`formskills-packs` teaches an agent to install, update and remove skill packs with FormSkills, Android included.

## FormSlot

On Android, Help > FormSlot reaches FormSlot (built from nodemode-dev/formslot, GPL-3.0) over MCP on stdio; it is FormSkills' only MCP link and it runs only on Android.

## Related

[[Architecture]] · [[Extensions]] · [[Android]]
