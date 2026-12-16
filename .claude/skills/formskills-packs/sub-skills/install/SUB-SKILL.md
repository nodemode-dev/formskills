---
name: install
description: "Installs an app's skills, one skill, an edited copy or one of the person's own skills into Claude Code, Codex, Cursor or Grok Build with formskills-cli install, for the person or one project, and explains each refusal. Use when the person wants a Form app's skills in their agent."
---

# Install a skill pack

## The command

```
formskills-cli install [id] [skill] --to claude[,codex,cursor,grok] [--project DIR] [--copy] [--force]
```

- Leave out `[skill]` to install every skill of the app's release, each in its own folder.
- `--to` takes one agent or several, separated by commas.
- Without `--project` the skills go into the agent's folder in the home folder, for every project. With `--project DIR` they go into that project only.
- `--copy` installs the person's edited copy of that skill instead of the release (see below).
- The app id `yours` installs one of the person's own skills: `formskills-cli install yours [skill] --to claude`.

The answer lists one outcome per skill and agent: `path` when it was written, `error` when it was left alone. A run can install some skills and refuse others; report both.

## Why an install is refused, and what to do

| The error says | Meaning | Next step |
| --- | --- | --- |
| already there and formskills did not install it | Someone else's folder has that name | Leave it. Ask the person to move it themselves if they want FormSkills' copy there |
| is a link formskills did not make | A symbolic link stands there | Leave it |
| was changed since formskills installed it | The person edited the installed files | Ask whether to keep the changes; only with their yes, install again with `--force` |
| holds ... installed from another app | Two apps ship a skill folder with the same name | Ask which one they want there; `--force` replaces it |

FormSkills copies into a temporary folder beside the target and renames it into place, so a failed install leaves the old folder as it was.

## Edited copies and your own skills

- `formskills-cli edit start [id] [skill]` makes the person's own copy; `edit write [id] [skill] [path] -` replaces one file from stdin. Change a copy only when the person asks.
- `formskills-cli new [name] [description]` starts a skill of their own from the template, under the app id `yours`.
- `formskills-cli check yours [name]` and `check [id] [skill] --edit` check them before installing.
