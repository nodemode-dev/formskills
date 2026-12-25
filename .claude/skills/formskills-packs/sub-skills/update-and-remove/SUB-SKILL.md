---
name: update-and-remove
description: "Lists installed skills and their state, updates them to a newer release or the latest copy, pins an app to an earlier release and removes installs, with formskills-cli installed, update, pin, pins and uninstall. Use when the person asks what is installed, wants newer skills or wants skills gone."
---

# Update, pin and remove

## What is installed

`formskills-cli installed` lists every skill FormSkills installed: the agent and project (`target`), the folder, where it came from (`origin`: release, copy or own, with the version), its `path`, and its `state`:

- `ok`: as installed.
- `modified`: changed there since; `changed` lists the files.
- `missing`: no longer in the folder.

`update` names a newer release when the catalogue has one for that app. `behind` names the pinned release instead when the app is pinned and the skill came from another release. The update command below then installs the pinned release, which can be older: say so first.

## Update

```
formskills-cli update [skill] --for [agent] [--project DIR]
```

It installs that skill again from its source: the newer release for a release, the latest saved copy for an edited copy. It refuses an install that was changed there; say so and ask before anything else.

## Pin an earlier release

`formskills-cli pin [id] [version]` keeps an app on one of its earlier releases (the catalogue lists the last five with skills); `formskills-cli pin [id] latest` follows the latest again. `formskills-cli pins` lists the pins. Update the installed skills after pinning so the agents read the pinned version.

## Remove

```
formskills-cli uninstall [skill] --from [agent] [--project DIR] [--force]
```

It removes only a skill FormSkills installed there. A changed install is kept unless the person agrees to lose the changes, which is `--force`. Removing deletes the folder from the agent's skills; it does not touch the release FormSkills keeps or the person's own copy.
