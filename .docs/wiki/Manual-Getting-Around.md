# Getting around

Installing FormSkills and finding your way around its window. Part of the [[User-Manual]].

## Install

| System | How |
| --- | --- |
| macOS, Windows, Linux | Download from https://formskills.formai.tools/ and run the installer. On Linux the AppImage adds FormSkills to your applications menu the first time it starts; a notice offers Remove |
| Android 14 or later, arm64 | Install the APK and set up Termux ([[Manual-Android]]) |
| From the source folder | `./formskills_oc_install`, then `./formskills` |

## The window

| Part | What is there |
| --- | --- |
| Menu bar | File, Edit, View, Skills, Agents, Extensions, Window and Help. On Windows and Linux it sits in FormSkills' own title bar with minimise, maximise and close (double-click the bar to maximise, drag any edge to resize); on macOS the menus are in the menu bar at the top of the screen |
| Side panel | Start, All skills (with how many there are), Your skills, Installed, the groups (Media, Design, Documents, Family), Trust, Skill format, Local only (where your files stay) and Preferences. Drag its edge to make it 180 to 420 pixels wide, or use the arrow keys on the edge; double-click it for the usual width. The arrow on the edge hides the panel and brings it back; FormSkills remembers both. In a narrow window the panel is a row of buttons at the top |
| Start | the first page: Browse the skills, Write your own and Search skills; the skills you opened last; what is installed, with See all; and the three demos. Refresh and Preferences are at the top right |
| All skills | the library: the search field, chips, cards and detail pane below |
| Search | the search field finds skills holding every word you type, best first; Clear search empties it |
| Chips | All skills and one chip per app; a chip shows only that app's card |
| Cards | one card per app that ships skills, with its skill count and where its skills came from: a release (signed and checked), a kept copy (with the reason the latest could not be read), dev mode, or missing |
| Detail pane | the app or skill you chose: its skills, Download all, Install all, Update this app, and for a skill its files, the formatted SKILL.md, Edit a copy, Download skill, Install |
| Status line | at the foot of every page: what just happened, such as where a download was saved |

## Preferences

The gear at the top right, the last row of the side panel, or View > Preferences (`Ctrl+,`). The tabs at the left jump to each group; the arrow under them folds them to icons.

| Group | What it sets |
| --- | --- |
| Theme | the 26 family themes (six light), the accent colour, Default accent |
| Interface size | presets of 75, 90, 100, 110, 125 and 150 percent, or Custom from 50 to 200. View > Zoom In (`Ctrl+=`), Zoom Out (`Ctrl+-`) and Actual Size (`Ctrl+0`) do the same anywhere |
| Linux | Titlebar (Use the desktop's titlebar) and Add to the applications menu (AppImage) |
| Language model providers | the provider, Base URL, Key, Model, List models, Add your own provider, Remove key, and turning the assistant on ([[Manual-Agents-and-Assistant]]) |

## Pages

Besides the library, Skills has three pages: **Installed** (everything FormSkills put in an agent's folder), **The Skill Format** (what a skill is, the rules, what Check reports) and **Trust** (where skills come from and how far to rely on them).
