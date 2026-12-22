# Agents, providers and the assistant

Part of the [[User-Manual]].

## The Agents menu

The Agents menu starts Claude Code, Codex, OpenCode, Grok Build, Cursor or Antigravity when they are installed, in the project folder chosen for installs or your home folder. Under **Not found**, each missing program says how to install it. **Find Agents Again** looks again after you install one. Ollama is found on your computer or at the address you set.

## Language model providers

Agents > Language Model Providers... (also in Preferences) chooses a provider for the assistant: OpenCode, OpenCode Go, Anthropic, OpenAI, xAI, Google, OpenRouter, Ollama, LM Studio, or **Add your own provider** (any OpenAI-compatible service) with a Base URL, Key and Model. **List models** shows what the provider offers. Keys are kept in the system keychain, or in an encrypted file only you can read when the computer has no keychain; **Keep key** and **Remove key** manage it. A kept key shows its last four characters.

## The assistant

The assistant is off until you turn it on in Preferences. Then Window > Assistant opens a panel: type what you want and press **Send**. It runs FormSkills' own menu commands for you through the provider you chose, and lists each one it ran.

## Extensions

Extensions add commands and panels. FormPortal installs them; Extensions > Manage in FormPortal opens it. The first time a version runs, FormSkills lists what it asks for and you choose **Allow** or **Not Now**. When an extension changes your copies or your own skills, the status line offers **Undo**; Edit > Undo Extension Step does the same. Released skills are never changed by an extension. See [[Extensions]].

## On Android

Claude Code, Codex, OpenCode and Grok Build start in a Termux session when they are installed there; Agents > Set Up Termux for Agents helps. Ollama is reached by its address. The providers and the assistant work inside the app ([[Manual-Android]]).
