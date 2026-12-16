---
name: read-and-check
description: "Lists the Form apps that ship skills and reads, searches, checks and downloads their released skills with formskills-cli apps, app, skills, fetch, read, check, search and download. Use before installing, when the person asks which apps ship skills or wants to read or check a skill."
---

# Read and check before installing

## Which apps ship skills

`formskills-cli apps` lists every Form app that ships skills: id, name, kind, summary, the folder each app keeps them in, and its state. `formskills-cli app [id]` shows one app, with FormPortal's apps folder for it and where FormPortal installed it.

## An app's skills

`formskills-cli skills [id]` gives the app's latest released skills: each skill's folder, name, description, files, how many scripts it carries, and the format check's error and warning counts. `source.kind` says where they came from:

- `release`: the latest release in the signed catalogue, digest checked.
- `kept`: the last release FormSkills checked, used because the catalogue cannot be read now; `reason` says why.
- `missing`: no release carries skills yet, or nothing could be read.

`formskills-cli fetch [id]` downloads and checks again.

## Reading and checking

- `formskills-cli read [id] [skill]/[path]` prints one file as text.
- `formskills-cli check [id] [skill]` checks a skill against the SKILL.md format (name, description, links inside the skill) and exits 1 on an error.
- `formskills-cli search [words]` finds skills across every app by name, description or text.
- `formskills-cli download [id] [skill] --to [folder]` saves the app's skills, or one skill, as a zip.

Show the person the description and the scripts count before an install when they have not read the skill.
