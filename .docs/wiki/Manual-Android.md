# Android and touch

FormSkills for Android is new in v0.16.0. It is the same window and engine as on a computer. It has not yet been checked on a device by the FormSkills project: treat it as a test version. Part of the [[User-Manual]]; the developer's page is [[Android]].

## Installing

1. You need Android 14 or later on a 64-bit ARM (arm64) device.
2. Download formskills-X.Y.Z-android-arm64.apk from the release and open it; allow your browser or file manager to install apps when Android asks.

## Set up Termux once

Agents on Android run inside Termux, and Android keeps every app's files private, so FormSkills installs skills through Termux.

1. Install Termux.
2. In Android's settings for FormSkills, Permissions: allow "Run commands in Termux environment".
3. In Termux, run `echo allow-external-apps=true >> ~/.termux/termux.properties`, then restart Termux.

Help > Termux Setup says which step is missing.

## Layouts by screen

A wide window with a mouse or touchpad gets the desktop layout with the menu bar; a tablet gets a touch-sized version; a phone gets one column with an overflow menu.

## What works

Reading, searching, checking, edited copies, your own skills, pinning releases, the providers and the assistant. Installing, updating and removing skills works into Termux's home (~/.claude/skills, ~/.agents/skills, ~/.grok/skills, or a project folder inside Termux's home), with the same checks as on a computer. Claude Code, Codex, OpenCode and Grok Build start in a Termux session when they are installed there. Cursor and Antigravity have no Android build and never appear.

## Downloads: what to expect

Download skill, Download all and Download your copy save their zip inside FormSkills' own storage on Android, not through Android's save sheet, so other apps cannot see the file and Android may clear it. This is a known gap. To use a skill on Android, install it into Termux instead; to keep a zip, download it on a computer.

## Touch

Tap a chip, a card or a skill as you would click it. Keyboard shortcuts work with a keyboard attached.
