# Skills: reading, copies and your own

Part of the [[User-Manual]]; the developer's view is on [[Architecture]].

## Where skills come from

Every Form app that ships skills has a card. Its skills come from the app's latest release, read from the signed family catalogue and digest checked, and kept on this computer. When the network fails, the kept copy is shown with the reason. File > Refresh Every App (`Ctrl+R`) reads every app again; Update this app re-reads one.

## Reading a skill

1. Choose an app's chip or card, then a skill.
2. The detail pane shows SKILL.md as formatted text, with its sub-skills, references and other files beside it. Links between them are followed.
3. Skills > Check This Skill checks it against the SKILL.md format; The Skill Format explains every rule and what Check reports.

## Searching

Edit > Search Skills (`Ctrl+F`) finds skills holding every word you type at the start of a word, best first, with the first line that matched. A word in the name counts most, then the description, then the text.

## Downloading

- **Download skill** (`Ctrl+D`) saves the open skill as a zip.
- **Download all** saves the open app's skills as one zip.
- A download never replaces a file: the next free name gets " (2)". The status line says where it was saved: your Downloads folder, or home when there is none. On Android, see [[Manual-Android]].

## Your edited copies

1. Open a skill and press **Edit a copy** (Skills > Edit a Copy).
2. Type. Your copy is saved as you type, or at once with `Ctrl+S`. **Preview** shows it formatted; **Original** shows the released file beside it, read-only.
3. When a newer release changes the original, the card and the button say "original updated" and the edit bar names the changed files. **Mark as seen** records the new original without touching your text.
4. **Download your copy** saves it as a zip; **Discard copy** deletes it after a second click.

The original is never changed. Only files the skill already has can be edited.

## Your own skills

File > New Skill of Your Own (`Ctrl+N`) makes a skill from the template under Your skills. Name it; names are refused unless they meet the format. Edit, check, download and discard it like a copy.

## Keeping an earlier release

An app's detail pane has a **Release** list with every release that carries skills (the current one and up to four earlier). Choose an earlier release to keep it: the status line says "Keeping X.Y.Z of this app's skills", and the card says it is pinned and which release is out. Choose the latest again to follow releases ("Following this app's latest release again"). From the command line: `./formskills cli pin formvis 1.97.1`, and `pin formvis latest` to follow again.

## Trust

Skills > Trust explains where skills come from (signed releases only, unless you turn on dev mode), what FormSkills checks, what a skill can do once an agent reads it, and how far to rely on it.
