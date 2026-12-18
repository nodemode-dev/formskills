# Troubleshooting

Known problems and their fixes, from the CHANGELOG and the Android notes. `./formskills cli catalog` says whether the signed family catalogue can be used now, and if not, why.

| Symptom | Cause | Fix |
| --- | --- | --- |
| An app shows `kept` instead of `release` | the latest release could not be read (network, catalogue or digest); the reason is shown | Refresh (`Ctrl+R`) when the network is back; `./formskills cli fetch` downloads again |
| An app shows `missing` | no release carries skills yet, or its asset failed; the reason is shown | nothing to do until the app ships skills |
| The catalogue is refused | it is unsigned or signed by an unknown key | use the default catalogue; `FORMSKILLS_ALLOW_UNSIGNED=1` is for development only |
| Working offline | the network is down | `FORMSKILLS_OFFLINE=1` reads only FormPortal's kept copy of the catalogue |
| Install says a folder of the same name exists | FormSkills did not install it, or it is a link | it never replaces such a folder; remove or rename it yourself |
| Install or Remove says the skill was changed | files inside the installed skill differ from what FormSkills wrote | Install anyway, or Remove, losing changes (`--force` on the command line) |
| An agent does not see a new skill | agents read skills when they start | restart the agent |
| Scripts in a downloaded or installed skill would not run | fixed in v0.16.0 | update |
| Dev mode missed checkouts such as `formPDF` | letter case in the folder name, fixed in v0.16.0 | update |
| The Linux AppImage crashed at start on Wayland | its bundled Wayland libraries, fixed in v0.15.0 | update; `FORMSKILLS_BUNDLED_WAYLAND=1` keeps the bundled copies |
| A console window flashed on Windows when opening FormPortal | fixed in v0.15.0 | update |
| Undoing an extension's step threw away later work | fixed in v0.14.0: it undoes only while the result is unchanged | update |
| Android: installs fail | Termux is missing, the permission is not granted, or `allow-external-apps` is not set | Help > Termux Setup says which step is missing ([[Android]]) |
| Android: a downloaded zip cannot be found | downloads go into the app's own cache folder, not through Android's save sheet | a known gap; install the skill into Termux instead, or download on a computer |
| CI fails on the app list check | `core/data/apps.json` or the spec copy drifted | `./formskills apps --family PATH` with the current family spec, then commit both files |
| CI fails on the dash or emoji scan | one slipped into tracked text | rewrite with a comma, colon or the interpunct |

## Related

[[Getting-Started]] · [[Android]] · [[Development-Workflow]]
