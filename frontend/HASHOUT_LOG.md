# HASHOUT_LOG · frontend · formskills

Living log for formskills' window. Source files stay comment-free; what they would have said lives here.

Current build version: v0.17.2
Last updated: 2026-12-25 · v0.17.2 a save finishes before the window closes; an Undo that cannot finish; a letter for each menu; Install pinned; 2026-12-23 · v0.17.1 right-click no longer opens the browser's menu; 2026-12-21 · v0.17.0 a start page and a side panel; Preferences in two panels, menus from the keyboard, themed lists; 2026-12-17 · after v0.16.0 Vite 8.3.8 for GHSA-p4f5-76q4-ffq7, no version change; 2026-12-15 · v0.16.0 one command list, the titlebar and the macOS menu; the Agents menu; providers and the assistant; the Android bridge and layouts; 2026-12-11 · v0.15.1 version bump only (the demos' changes are in their own logs); v0.15.0 Grok Build on the Install page; the interface size, Settings and the View menu; 26 themes, FORM-DARK and the accent; the applications menu notice and switch; About names the version; 2026-11-30 · v0.14.0 the Extensions and Help menus take a cap and the more-below hint; 2026-11-20 · v0.13.0 version bump only; Antigravity named where the window lists the agent programs; FormVis's token names and values, own names as aliases; 2026-11-19 · the footer names the list's repository with no commit and no version (the entries are in the core log); 2026-11-11 · v0.10.4 version bump only; 2026-11-10 · skill lists notice a changed name or description; the extension check command for your own skills; FORM_FAMILY_DIR without a trailing slash; the reader's front matter quotes and comments; the dev engine bridge refuses foreign pages; v0.10.2 version bump only; 2026-10-25 · the Install and Installed pages; Your skills, the Release row, Trust; search, topics, the format page and Check; editing your own copy; the reader and downloads; where each app's skills come from; chips, cards and the detail pane

## v0.17.2 · saving, undo and the menu letters {#v0-17-2}

### main.ts · a save finishes before the window closes
- refers-to: frontend/src/main.ts :: closeWindow, saveNow · src-tauri/src/chrome.rs :: hold_close, close_held, close_ready
- kind: decision
- logged: v0.17.2 · 2026-12-25

`beforeunload` cannot wait, so words typed just before closing were lost. The shell now holds the close and sends `formskills:closing`. The page answers `close_held` at once, which ends the shell's three-second limit, saves, and sends `close_ready`. If the save failed, the window stays open and the status line says so; closing again quits without those words, and typing again brings the warning back. Closing a second time while a save still runs also quits. `beforeunload` stays for a reload in a browser tab.

`saveNow` waits in a loop, because another save can start while it waits for the first. Autosave runs 200 ms after the last key, and when the editor loses focus.

### main.ts · an Undo that cannot finish
- refers-to: frontend/src/main.ts :: undoButton
- kind: decision
- logged: v0.17.2 · 2026-12-25

Each part of an extension's step undoes itself and may refuse, by design, when the person changed the file or copy since. One refusal used to end the whole Undo and take the button away. Every part is tried now, newest first; the ones that refused stay in the step, the button stays, and the status line gives each reason. `document.changed` is sent when anything was put back.

### menubar.ts, prefs.css · a letter for each menu
- refers-to: frontend/src/menubar.ts :: MNEMONICS, buildMenus · frontend/src/styles/prefs.css :: .menubar-key
- kind: decision
- logged: v0.17.2 · 2026-12-25

The letter came from the label, so Edit and Extensions both had E and Extensions could not be reached. The letters are a table now: the first letter of each menu, X for Extensions. The label sits in one span with the letter in its own, so the button's name stays one word for a screen reader and only that letter is underlined while Alt is held. A new menu needs a letter there; the type of the table asks for it.

### main.ts · Install pinned
- refers-to: frontend/src/main.ts :: installedState, showInstalled, tellInstalled
- kind: fix
- logged: v0.17.2 · 2026-12-25

The engine's `behind` (see the core log) shows as "Pinned release X; installed from Y" and the button reads Install pinned, because it can put an older release in place of a newer one.

## v0.17.1 · right-click {#v0-17-1}

### browser-menu.ts, demos.ts, splash.html · no browser menu on right-click
- refers-to: frontend/src/browser-menu.ts :: hideBrowserMenu, keepsBrowserMenu · frontend/src/demos.ts · frontend/public/splash.html
- kind: fix
- logged: v0.17.1 · 2026-12-23

The window is a web page, so a right-click opened the browser's own menu (Back, Refresh, Save as, Print). The family's `browser-menu.ts`, copied as it is, hides it from one listener on `document`.

- The menu stays only where text is typed, for Cut, Copy and Paste. The input types are listed because `closest("input")` alone would also keep it on sliders, checkboxes and colour swatches.
- The module also keeps it on a terminal (FormSkills has none): xterm moves its text box under the pointer, so the menu there is Cut, Copy, Paste.
- Android is skipped: a long press selects text there and no browser menu exists.
- The call is in `demos.ts`, not `main.ts`, because the browser demos are built from `main.ts` too and right-click on a web page belongs to its visitor. `demos.ts` is loaded only by the app's own page.
- The demo frame and the extension frames have no `allow-same-origin`, so this page cannot reach into them. The shell covers them (`src-tauri/src/browser_menu.rs`). The sandbox stays as it is.
- The splash loads no module, so it has a one-line listener of its own.

## v0.17.0 · Preferences and the family's menus {#v0-17-0}

### home.ts, styles/home.css · a start page, and a side panel beside every page
- refers-to: frontend/src/home.ts · frontend/src/styles/home.css · frontend/index.html :: #home · frontend/src/main.ts :: goHome, toBrowse, markHome, setOverlay, openRecent, tellInstalled
- kind: decision
- logged: v0.17.0 · 2026-12-21

The owner wants every Form app but four to open on a home page arranged like FormDeck's, so FormSkills has one. The side panel stands beside both pages and is not part of Start, because its rows (Your skills, Installed, the groups, Trust, Skill format) are pages of the library. All skills is the window as it was: the search, the chips and the two columns are the same nodes with the same ids.

- Nothing was rebuilt around `main.ts`: `home` is null when the page has no `#home`, which is the case in the three demos' own pages, and every call to it is optional.
- Opening Trust, Skill format, About, Installed or the Assistant from Start goes back to Start when it is closed (`fromStart`). Any other step (a card, a chip, a search) stays in the library.
- The status line, Undo and the list's source moved from two rows of the library to one foot under both pages, so a message is seen on Start too. Refresh moved into the header row.
- The panel has no agent row: FormSkills has an Agents menu, not an agents page.
- The panel needs 946 px of window, not the family's 720. The library's columns stack under 760 px of window, so the panel only shows where the library keeps that much; its grid column gives way down to 180 px first. Under that it is a scrolling row of the same buttons at the top.
- Width, hidden and the last 12 opened skills are in local storage (`formskills.homeNav`, `formskills.homeNavHidden`, `formskills.recentSkills`), beside the theme and the Preferences rail, and are read before the first paint. A recent skill keeps its name and 200 characters of its description, so its card is whole in the first frame. Recently opened is not shown while it is empty; that too is known before the first paint.
- Installed arrives late, so its row has a fixed height and an empty card until then. A skill in several agents is one card.
- The three demo cards on Start are copies of the ones in the library's empty pane, made once at start.

### prefs-window.ts, styles/prefs.css · two panels and a wire
- refers-to: frontend/src/prefs-window.ts · frontend/src/styles/prefs.css · frontend/index.html :: #prefs-open · frontend/src/settings.ts
- kind: decision
- logged: v0.17.0 · 2026-12-21

Settings became the family's Preferences window: a floating rail of section tabs, a panel with every section on one page, and a wire from the chosen tab to the panel. It opens from the gear at the right end of the header (FormDeck's gear), View > Preferences or `Ctrl+,`, which also closes it. The sections are the ones that were there, moved, so their ids and handlers are unchanged. The Window section shows only on Linux, the one system with something in it. The rail folds with its arrow and is always icons on a narrow window.

### menubar.ts, popmenu.ts, select-menu.ts · keyboard and themed lists
- refers-to: frontend/src/menubar.ts :: buildMenus · frontend/src/popmenu.ts · frontend/src/select-menu.ts
- kind: decision
- logged: v0.17.0 · 2026-12-21

Alt or F10 reaches the menu bar, Alt and a first letter opens a menu, Home, End and first letters move in it, Tab closes it. A menu that would leave the window on the right moves left. Drop-down lists draw the same menu, with a search box from 16 choices up, because the system's popup ignores the theme on Linux and Windows; the `select` stays the control and still sends `input` and `change`. Android keeps the system's list.

## after v0.16.0 · Vite 8.3.8, no version change {#after-v0-16-0}

### package.json · vite 8.3.8 for GHSA-p4f5-76q4-ffq7
- refers-to: frontend/package.json :: devDependencies.vite · frontend/package-lock.json · THIRD-PARTY-NOTICES.txt
- kind: fix
- logged: after v0.16.0 · 2026-12-17

GHSA-p4f5-76q4-ffq7 (critical): Vite 8.3.0 to 8.3.6 lets a dev server exposed to the network run code sent to it, and `npm audit` failed CI on 8.3.5. Vite moves to 8.3.8, still an exact pin (`npm install --save-exact vite@8.3.8`); 8.3.8 is the newest 8.3 release, so the window stays on the minor it was built and checked with. The dev server was never exposed (`server.host` is false) and Vite does not ship in the app. The lockfile is npm's output; it also moves rolldown 1.2.15 to 1.2.19 and @rolldown/pluginutils 1.0.1 to 1.1.2. THIRD-PARTY-NOTICES.txt was regenerated with `python3 setup/notices.py`; only the Vite version and source lines change. Checked: `npm ci`, `npm audit --audit-level=low` (0 vulnerabilities), `npm run typecheck`, `npm run build`, `python3 -I setup/notices.py --check` and the notices generator tests.

## v0.16.0 · the Android suite update {#v0-16-0}

### commands.ts, menubar.ts · one command list, the titlebar and the macOS menu (contract C4)
- refers-to: frontend/src/commands.ts · frontend/src/menubar.ts · frontend/src/main.ts · frontend/src/settings.ts · frontend/src/demos.ts · frontend/src/extensions.ts · frontend/index.html
- kind: feature
- logged: v0.16.0 · 2026-12-15

The header's Extensions, View and Help dropdowns were three hand-built menus. They became commands (id, label, menu, group, shortcut, enabled, run) in one list, and every menu is drawn from it: File, Edit, View, Skills, Agents, Extensions, Window, Help. Menu items that act on the window call the existing buttons, so a command is enabled exactly when its button can be pressed and no logic moved. On Linux and Windows the menu bar sits in FormSkills' own titlebar row (icon, menus, centred title, minimise, maximise or restore, close; `data-tauri-drag-region` gives dragging and double-click maximise; eight thin edges call `startResizeDragging`). With "Use the desktop's titlebar" on, or in a browser, the same menus are a plain row. On macOS nothing is drawn: the list is sent to the shell, which builds the global menu bar, and its clicks come back as `formskills:menu-command`. Shortcuts are handled by the page on Linux and Windows only, so a macOS accelerator never fires twice; the zoom and clipboard keys keep their existing handlers (`page: true`). The menus reuse the existing `.ext-pop` look and `popmenu.ts` caps; a menu's rows are rebuilt only when its list changes (the dynamic extension commands and agents), and enabled states are set on open. The three browser demos lose the stale View dropdown they carried.

### agents.ts · the Agents menu is the dock (contract C3)
- refers-to: frontend/src/agents.ts
- kind: feature
- logged: v0.16.0 · 2026-12-15

formskills had no agent dock and no terminal or workspace items to keep, so the dock is the Agents menu: found agents start (in the install pane's project folder when "One project folder" is chosen), missing ones sit under a Not found heading and say how to install, Ollama makes the Ollama provider active and opens the assistant, and Language Model Providers opens Settings. On Android only the Termux agents and Ollama are listed.

### assistant.ts · providers in Settings and the assistant panel (contract C2)
- refers-to: frontend/src/assistant.ts · frontend/index.html :: providers-row, assistant · frontend/src/styles/app.css
- kind: feature
- logged: v0.16.0 · 2026-12-15

Settings gains the provider row (pick, name and base URL for your own, model with List models, key kept or removed, add or remove your own) and the assistant switch, off by default. The key field is never filled back; only whether one is kept is shown. The panel appends one line per message and per command run; tools are the enabled commands not marked `assistant: false` (window controls, clipboard and the dynamic extension and agent entries are left out), at most eight rounds per question.

### engine-bridge.ts · the Android bridge
- refers-to: frontend/src/engine-bridge.ts
- kind: feature
- logged: v0.16.0 · 2026-12-15

On Android the window has no Tauri; `FormSkillsAndroid.invoke(cmd, args, call)` answers through `window.__formskillsAnswer`. The dev bridge (`vite.engine.ts`) gained the provider, assistant and agent commands so the browser dev mode and Android map the same names. `html[data-form]` gives tablets touch-sized controls and phones one column.

## v0.15.0 · the FormAI suite update {#v0-15-0}

### index.html, main.ts · Grok Build on the Install page and in the format page
- refers-to: frontend/index.html :: #install fieldset input[value="grok"], #install-hint, #guide · frontend/src/main.ts :: AGENT_DIRS
- kind: feature
- logged: v0.15.0 · 2026-12-11

The Install page gets a fourth box, Grok Build, and the line that says where each skill goes names `~/.grok/skills` (or the project's) for it, from `AGENT_DIRS`. The hint says Grok Build reads its own folder and also finds Claude Code's skills (its docs say so), and keeps the Antigravity sentence. The format page names Grok Build among the programs that read the format.

### ui-scale.ts, main.ts · the interface size, applied before the first paint
- refers-to: frontend/src/ui-scale.ts :: bootScale, setScale, syncScale, scaleChord, zoomIn, zoomOut, zoomReset · frontend/src/main.ts :: bootScale call
- kind: feature
- logged: v0.15.0 · 2026-12-11

The family's `ui-scale.ts`, copied as it is. `bootScale()` is the first thing `main.ts` runs: in the app it does nothing (the shell has already set the page zoom from the saved value), and in a browser preview it sets CSS `zoom` on the root from localStorage, while the body is still hidden by `booting`. The settings and keys that change it come in the next entry.

### settings.ts, index.html, main.ts, app.css · the View menu, Settings and Interface size
- refers-to: frontend/src/settings.ts :: mountSettings, mountView, mountScale · frontend/index.html :: #view-menu, #view-pop, #settings, #scale-pick, #scale-custom · frontend/src/main.ts :: Overlay "settings", settingsPane, mountSettings · frontend/src/styles/app.css :: .bar (max-width 760px), .title h1, .settings-pick, .settings-custom, .settings-number, .ext-pop-item.view-item, .view-key
- kind: feature
- logged: v0.15.0 · 2026-12-11

formskills had no settings and no View menu. The header gets a View menu, built like Help (the same `ext-pop` list, `openPop` and `watchPop`, Escape, arrow keys and an outside click closing it), with Zoom In, Zoom Out and Actual Size, each showing its key (Ctrl, or Cmd on macOS, set once before the window shows), then Settings. Settings is a pane like About and Trust (`setOverlay("settings")`), with Interface size: the family presets 75, 90, 100, 110, 125 and 150%, Custom, and a number field for any size from 50 to 200%. Ctrl or Cmd with + (or =), - and 0 change the size anywhere in the window through `scaleChord`; the window has no canvas zoom and no other use of those keys (the editor takes only Ctrl or Cmd S). The picker follows a change made by the keys or the menu through the family's scale event and writes only its own value. The header has one more button, so below 760 px wide its gaps and the quiet buttons' side padding are smaller, and the app name now ends in an ellipsis instead of running under the buttons when the title column is narrow. Checked in a browser at 75%, 100% and 150% at 1040 by 720 and at the smallest window, 640 by 480: nothing overlaps at 75% and 100%, and at 150% the 1040 by 720 window keeps every header button whole; at 150% in the smallest window the header is wider than the window, the family's known limit that the minimum window size does not grow with the scale.

### family-themes.ts, settings.ts, main.ts, index.html, tokens.css, app.css, extensions.css, demos.css, extensions.ts · 26 themes, FORM-DARK and formskills' accent
- refers-to: frontend/src/family-themes.ts :: THEMES, DEFAULT_THEME, DEFAULT_ACCENT, accentInk, applyTheme, setTheme, setAccent · frontend/src/settings.ts :: mountTheme · frontend/src/main.ts :: applyTheme call · frontend/index.html :: #theme-pick, #accent-pick, #accent-reset · frontend/src/styles/tokens.css :: --accent-color, --accent-ink, --accent-text, --accent-2, --accent-soft, --select, --glass-solid, --text-on-accent, :root[data-oled], body.theme-light · frontend/src/styles/extensions.css :: .btn-accent, .ext-state.is-note · frontend/src/extensions.ts :: theme, nm:ui-settings-changed · src-tauri/tauri.conf.json :: main backgroundColor
- kind: feature
- logged: v0.15.0 · 2026-12-11

The window had one dark look and followed the system's light setting. It now offers the family's 26 themes (`family-themes.ts`, the family file with two app lines changed: `DEFAULT_ACCENT` is formskills' hue `#ffc069` from the family's app-hues list, and the theme kept under the id `github-dark` is labelled Harbor Dark, because CONTRIBUTING.md keeps other products' names out of theme names). formskills had no themes of its own, so all 26 come from the family set: six light, FORM-DARK and AMOLED Black among them; FORM-DARK is the default. The family variables are formskills' own (`--bg-*`, `--border-*`, `--text-*`), so they apply as they are; the light-only values that are not theme colours moved from the `prefers-color-scheme` block to `body.theme-light`, which `applyTheme` sets, and gain the dark hover and soft border the old block forgot. The AMOLED themes (`data-oled`) also make menus and dialogs (`--float`, `--glass-solid`) `#000000`; the other themes' menus are their own background at 94%. The hue `#ffc069` was the window's second accent; the old orange `#f97316` takes that place, so a file changed in your copy and one changed upstream keep two colours. `--accent-soft` and `--select` are mixed from the chosen accent. `--accent-ink` (black or white by contrast, from `accentInk`) is the text on the one control filled with the accent, `.btn-accent`, whose hover is the family's lighter accent; `--text-on-accent` points at it. Text drawn in the accent colour uses `--accent-text`: the accent itself on dark themes and the accent mixed half with black on light ones, so a pale accent stays readable on a light page. The extension bridge reads its tokens from the body (where the light values live), reports light or dark from the theme, and sends them again when the theme or accent changes (`nm:ui-settings-changed`) instead of when the system setting changes. The choice is kept in localStorage under the family key with the family's appearance version; formskills saved no look before, so nobody has a choice to keep, and everyone starts in FORM-DARK, including people whose system is set to light (they pick Light, Paper or another light theme once). `applyTheme` runs right after `bootScale` while the body is still hidden by `booting`, so the first frame is already themed, and the main window's background before the page loads is FORM-DARK's black.

### desktop-entry.ts, index.html, main.ts, app.css · the applications menu notice and its switch
- refers-to: frontend/src/desktop-entry.ts :: mountDesktopEntry · frontend/index.html :: #menu-notice, #menu-notice-remove, #menu-notice-close, #menu-row, #menu-switch · frontend/src/main.ts :: mountDesktopEntry call · frontend/src/styles/app.css :: .menu-notice, .menu-notice-text
- kind: feature
- logged: v0.15.0 · 2026-12-11

When the shell reports that this start added FormSkills to the applications menu, one notice says "FormSkills was added to your applications menu. You can remove it now or turn this off at any time in Settings." with Remove (turns it off through `desktop_entry_set(false)`) and Close. The window had no notice of its own: the status line is rewritten by every load and would lose it. The notice is a fixed card at the bottom on the toast layer (`--z-toast`), so it moves nothing when it appears or goes. Settings gets a Linux row with the checkbox "Add to the applications menu (AppImage)", the same control as the Install page's boxes, shown only when the shell says it runs from an AppImage; it turns the entry off or writes it again at once and says so in the status line. Only the app asks (`tauriInvoke`); the browser preview and the dev bridge have no such command, so nothing shows there.

### index.html, main.ts · About names the version
- refers-to: frontend/index.html :: #about .about-version, #about-version · frontend/src/main.ts :: about-version
- kind: feature
- logged: v0.15.0 · 2026-12-11

About and licences now opens with "FormSkills version X by nodemode.ai", the version being the build's `__APP_VERSION__` (from `package.json`, the same value the header's `v0.x.y` shows), written once at start while the body is hidden. formskills has no home or start screen: it opens on its library, whose header already shows the app's mark and name and whose footer says by nodemode.ai, so the family's home side panel header does not apply.

## v0.14.0 · the header menus keep to the window {#v0-14-0}

### popmenu.ts, index.html, extensions.css, extensions.ts, demos.ts · Extensions and Help: floor, cap and the more-below hint
- refers-to: frontend/src/popmenu.ts :: openPop, syncPop, watchPop · frontend/index.html :: #ext-pop, #help-pop · frontend/src/styles/extensions.css :: .ext-pop, .ext-pop-list, .ext-pop-more · frontend/src/extensions.ts :: renderMenu, openMenu, watchPop call · frontend/src/demos.ts :: setHelp, watchPop call
- kind: fix
- logged: v0.14.0 · 2026-11-30

FORM-MENU-OVERLAP-FIX guide 1.2.0, section 3b (formskills is in group D: no in-window menu bar). The only menus are the two header popovers, hung from their buttons by CSS (`top: calc(100% + var(--sp-1))`), and neither had a height cap, so the Extensions menu, one row per contributed command, could run past the window's bottom. Floor: the popover's own top, the anchor edge plus the gap, which CSS already holds and nothing moves. Cap: `min(75% of innerHeight, innerHeight - top - 4)` as an inline `max-height`, set by `openPop` while the card is `visibility: hidden`, before the first paint; `watchPop` recomputes it on `resize` while open. Hint: the rows move into `.ext-pop-list`, the scroller that carries the mask, inside the card, which stays the glass and no longer scrolls; `.ext-pop-more` is the pill, with the card's own `--glass-solid` and `--edge-strong` (the app has no `--glass-bg` or `--glass-border`). `openPop` sets `has-more` with `no-fade`, so it is in place on the first frame; the list's `scroll` and `syncPop` after `renderMenu` (rows that change while open) update it. `scroll-padding-block-end` keeps an arrowed-to row out of the fade. The card's `display: grid` became a flex column and the list is the grid, so the rows lay out as before. Removed from `setHelp` and `openMenu`:

```ts
  helpPop.hidden = !open;
```

```ts
    pop.hidden = false;
```

Removed from `.ext-pop` in extensions.css:

```css
  display: grid;
```

## Unreleased · about and licences {#unreleased-about-and-licences}

### index.html, about.ts, main.ts, demos.ts · Help > About and Licences shows the third-party notices
- refers-to: frontend/index.html :: #about-open, #about · frontend/src/about.ts :: initNotices · frontend/src/main.ts :: Overlay, setOverlay · frontend/src/demos.ts :: the help menu click listener · frontend/vite.engine.ts :: notices · frontend/src/styles/app.css :: .about-notices
- kind: feature
- logged: unreleased · 2026-11-29

The Help menu gains About and Licences under a separator. It opens a fixed pane in the detail area like Trust: the app's own licence, a line on the skills' licences, and a closed Third-party notices section. Opening that section the first time asks the shell's `notices` command for `THIRD-PARTY-NOTICES.txt` and puts it in a `pre` as text (never HTML); a failure says so, names the file beside the app, and asks again next time. The pane is in the first-frame layout, so nothing is built later. The demos' own pages have no About pane, so main.ts looks the nodes up optionally and the demo bundles are unchanged. The dev engine bridge answers `notices` from the repository's file.

## Unreleased · saving and undo {#unreleased-saving-and-undo}

### main.ts · autosave writes to the file that was typed in
- refers-to: frontend/src/main.ts :: saveTarget, saveNow, openSkill, the editor input listener
- kind: fix
- logged: unreleased · 2026-11-29

`saveNow` read the open skill and file when the 800 ms timer fired, not when the person typed. An extension's `open-skill` (or `formskills-cli extensions command`) that opened another skill of the same app inside that window sent the typed text to the other skill's copy, or lost it when that skill had none. The input listener now records the app, skill, file and typed text in `saveTarget`, `saveNow` writes that text there (so a save that waits for an earlier one, or a skill of your own opened meanwhile, which clears the editor, cannot change what is written), and `openSkill` saves first when leaving an edit, as `closeReader` already did.

### main.ts · an extension's Undo keeps work done since
- refers-to: frontend/src/main.ts :: copyTexts, sameTexts, discardIfUntouched, runAppCommand (edit-start, edit-write, own-new)
- kind: fix
- logged: unreleased · 2026-11-29

The Undo button stays until it is clicked, and the steps behind it acted blindly: undoing `edit-start` or `own-new` discarded the whole copy or skill, including anything written by hand afterwards, and undoing `edit-write` wrote the old text over later changes. `edit-start` also took a copy made from the command line after the window loaded as new, and its Undo discarded it. Now `edit-start` asks the engine for the current copies before making one, and registers no Undo when the copy already exists. `edit-start` and `own-new` keep the text of every file as the step left it; Undo saves any open edit, compares, and discards only when nothing changed, otherwise it keeps the copy and says so. `edit-write`'s Undo restores the old text only while the file still holds what the extension wrote. A file that is not text is compared by its size.

## v0.12.0 · the four agent programs {#v0-12-0}

### index.html · the window names Antigravity where it lists the agent programs
- refers-to: index.html :: #install-hint, #guide
- kind: decision
- logged: v0.12.0 · 2026-11-20

The family names four agent programs: Claude Code, Codex, Cursor and Antigravity. Antigravity reads no skills (an app gives it its MCP server only), so it is not an install target and gets no checkbox. The install pane's hint now says so in one sentence, and the format page's sentence on which programs read the format adds that Antigravity reads none, so no list in the window leaves it out without a word. `demo/index.html` carries the same two sentences. The `AGENT_DIRS` table in `main.ts` and the stand-in's table are install targets and stay at three.

### styles/tokens.css · FormVis's token names, own names as aliases
- refers-to: src/styles/tokens.css :: :root
- kind: decision
- logged: v0.12.0 · 2026-11-20

The family's token names are FormVis's (DESIGN_W7.md). The file now declares FormVis's names with Studio Dark values (accent, surfaces, borders, text, shadows, spacing, radii, type, control heights, the derived surfaces and the semantic colours), and every name of our own is an alias of the FormVis name it corresponds to, so no stylesheet changed. Resolved changes, dark: `--edge` #222124 to `--border-color` #2a2a2a, `--control-hover` #222124 to `--bg-tertiary` #222127, `--radius-m` 14px and `--radius-l` 22px to `--radius-xl` 12px, `--shadow` to `--shadow-lg`; everything else resolves to the value it had. `--radius-xl` was ours at 28px and FormVis's at 12px; FormVis's value is taken and nothing used ours. `--ground` (#050505) is `--group-head`, FormVis's darkest derived surface, which resolves to the same value; the light block points it at `--bg-tertiary`, because `--group-head` is a mix with black there. The light block sets FormVis's first light profile ("Light" in its themes.ts) on the FormVis names, so the light surfaces, borders and text follow it (`--float` and `--control` #f9f8f4 to #f4f3ed, `--control-press` and `--edge-strong` one step darker, `--edge` #d6d2c6 to #d1cdc1). Kept ours on purpose: the accent and its tints (`--accent-soft` keeps our value although FormVis has the name, because the accent stays the app's), `--accent-2`, `--fault`, `--live`, `--select`, `--sheen`, the glass fills, `--font` and the base size 13px, `--fs-l`, `--fs-xl`, `--sp-7` (48px, no FormVis step), the icon sizes and the motion. The z-index scale in layers.css is unchanged (FormVis has `--z-raised`, `--z-overlay` and `--z-toast` at 8, 50000 and 3000; ours stay 10, 30 and 40). The window frame stays native. Checked with the demo build (the real window) at 1040x720, dark and light, five views each, before and after: the token dump diff and the pixel counts are in the wave 8 report.

## v0.10.3 · review fixes {#v0-10-3}

### vite.engine.ts · the dev engine bridge answers only its own page
- refers-to: frontend/vite.engine.ts :: engineBridge
- kind: fix
- logged: v0.10.3 · 2026-11-10

With `FORMSKILLS_ENGINE=1` the dev server ran `formskills-cli` for any POST to `/api/engine/<command>`, and `body()` parsed any content type as JSON. Any web page open in the same browser could send a `text/plain` POST (no preflight) and discard copies and own skills, write copy files or create skills; the answer was unreadable cross-origin but the side effects happened, and `server.host: false` does not help because the browser itself is on localhost. The POST branch now replies 403 unless the Content-Type starts with `application/json` (which makes a cross-site request preflight first, and Vite does not grant it) and the Origin header is absent or is `http://localhost:<server port>`. The window's own `engine-bridge.ts` already sends JSON from that origin. Checked with the dev server up and curl: a foreign Origin with text/plain or JSON and a text/plain POST with no Origin got 403; the own Origin with JSON got the result.

### markdown.ts · the reader's front matter table reads values as the engine does
- refers-to: frontend/src/markdown.ts :: scalar, splitFrontMatter
- kind: fix
- logged: v0.10.3 · 2026-11-10

`splitFrontMatter` stripped one quote from each end of the first line only, so a quoted two-line description showed `first second"`; it also glued any later non-key line (a `# comment` included) onto the value above and kept a trailing `# comment`. It now keeps each value raw while joining, joins a line to a plain value only when the line is indented and not a comment (a `>` or `|` block joins every non-blank line, as before), and reads the joined plain value with `scalar`, the same rule as `skills::scalar` in core: one matching double-quoted pair with `\"` and `\\` unescaped, one matching single-quoted pair with `''` as `'`, and a plain value cut at its first ` #`. One difference is kept on purpose: a key followed by an indented map or list (`metadata:` then `  author: me`) still shows that text in the table, because the table is there to show the file, while the engine leaves such a key empty since it never uses it. Checked by running the function under node on the reviewers' cases (quoted two-line value, comment line, trailing comment, the quote cases, folded block) and `tsc --noEmit`.

### vite.family-skills.ts · FORM_FAMILY_DIR without a trailing slash
- refers-to: frontend/vite.family-skills.ts :: familySkills
- kind: fix
- logged: v0.10.3 · 2026-11-10

Each sibling repository's path was `${family}${name}`, and only the default root ends in a slash, so `FORM_FAMILY_DIR=/home/me/repos` (as the demo READMEs write it) looked in `/home/me/reposformcut` and so on, and the demos were built with no skills and no error. The path is now `join(family, name)` and the check `join(repo, ".git")`, from `node:path`. Checked by calling the plugin's `load` under node with `FORM_FAMILY_DIR` set to the repositories' parent with and without the slash: both found the same eight apps. No demo bundle was rebuilt.

### main.ts · the extension command check works for your own skills
- refers-to: frontend/src/main.ts :: runAppCommand (check), EXT_COMMANDS
- kind: fix
- logged: v0.10.3 · 2026-11-10

`EXT_COMMANDS` advertises `check` with `app` as "an app id, or yours", but `runAppCommand` sent `check_skill` unless `copy` was true, and `check_skill` looks the app up in the library, so `{ app: "yours", skill: "tidy-notes" }` failed with "yours is not in the library". Your own skills are edit records, so `app: "yours"` now goes to `edit_check`, as the window's own Check does for them. Checked with `tsc --noEmit` and, for the engine side, `formskills-cli check yours <skill>` (the browser build's `edit_check` path), which reports; not run from a live extension.

### main.ts · the skill lists notice a changed name or description
- refers-to: frontend/src/main.ts :: showSkills (marks), showOwn (key)
- kind: fix
- logged: v0.10.3 · 2026-11-10

`showSkills` and `showOwn` rebuild their list only when a key built from each skill changes, and the key held the description's length but neither the description nor the name. Changing one word of your own skill's description for another of the same length, or changing its name, left Your skills (and the app list) showing the old text after `loadOwn` had fetched the new one. Both keys now hold `s.name` and `s.description`. The lists are still rebuilt only when the key changes, so nothing else repaints. Checked with `tsc --noEmit`; not run in the window.

## v0.10.1 · the reader keeps its content inside the pane {#v0-10-1}

### styles/app.css · the reader's one column, the head's buttons wrap, long titles give way
- refers-to: src/styles/app.css :: .reader, .reader-actions, .flag-text, .pane-title
- kind: fix
- logged: v0.10.1 · 2026-11-09

Found in the family sweep after FormMCP's app cards spilled their Tools button and Live pill (FormMCP v0.10.1). `.reader` is a grid with rows but no column template, so its one implicit column grew to the widest line that cannot wrap: the edit bar (save state, the "original changed" flag, Mark as seen, Download your copy, Discard copy) and the reader head's buttons. Every row of the reader then ran past the pane's right edge, where `.detail.is-reading` clips it, so Discard copy, Show original and the Preview and Original tabs were cut off. Measured in Chromium on the demo build with the real window (`vite.demo.config.ts`), in edit mode with the flag showing: with a real flag line ("The original changed in 2.16.1: SKILL.md, references/install.md, references/rollback.md") 24 px at a 900 px window; with a long skill folder name and a long saved-to path 744 px at 900, 544 at 1100 and 464 at 1440 and 1920, in both themes; out of edit mode 7 px at 900. The column is now `minmax(0, 1fr)`, so the head's title and the flag shrink to their ellipsis instead. Inside the flag, the text and Mark as seen shrank together, so the button's label ran 9 to 12 px past its own border at 900 px; the text now takes `flex: 1` (a zero basis), so it alone gives way and the button keeps its width. Out of edit mode the head holds All skills and four buttons (Check, Install, Edit a copy, Download skill), which do not fit on one line in a two-pane window between 761 and 999 px: Download skill ran past the head by 75 px at 761, 51 at 800 and 21 at 850, and the All skills label ran 14 to 37 px past its own border from 761 to 950. The buttons now wrap to a second line, right-aligned, and nothing is cut. The same shrink-together happened in the pane heads: with a long search ("Search: " and the query) the Clear search label ran past its border, so `.pane-title` takes `flex: 1` like the flag's text. Not changed here: in that same range the skill's name and source line get no width at all (the title column is `minmax(0, 1fr)` beside two auto columns), before and after this fix; giving the title a share is a layout decision for the owner. Re-measured at 600, 760, 900, 1100, 1440 and 1920 px in dark and light over the cards, the detail pane, the reader, Check, edit mode with the flag, Install, Installed, search and Your skills: nothing outside any pane, card or bar. Left as is: a long inline code token in a skill's Markdown can be wider than its list item; it stays inside `.doc`, which scrolls.

## v0.10.0 · the demos in the app {#v0-10-0}

### index.html, demos.ts, demos.css, vite.demos.ts · Demos and Help
- refers-to: index.html :: #help-menu, #help-open, #help-pop, .demos, .demo-card, #demo-stage, #demo-frame, #demo-exit · src/demos.ts :: DEMOS, openDemo, closeDemo · src/styles/demos.css · vite.demos.ts :: inAppDemos, DEMOS, SHIPPED · ../src-tauri/tauri.conf.json :: csp frame-src
- kind: decision
- logged: v0.10.0 · 2026-11-09

The owner's rule is that every Form app opens all of its demos from inside the app. formskills' demos are not documents: each is the real window running against the TypeScript stand-in engine on the apps' released skills (and seeded copies or installs). Rebuilding that state in the real window would mean writing into the person's copies, own skills and installs, which CLAUDE.md and the brief forbid, so the app shows the demo's own page instead: a full-window stage on `--z-overlay` with a Demo badge, the demo's name, a line saying nothing reaches your skills, copies, installs or settings, and Exit Demo (also Escape when focus is in the window). The window underneath is left exactly as it was, so there is nothing unsaved to ask about. The frame is `sandbox="allow-scripts allow-downloads allow-forms"` without `allow-same-origin`: an opaque origin cannot use the app's storage or its engine, and the shim refuses to run unless its stand-in is the `__TAURI__` the page sees. Downloads stay allowed so Download skill still saves a zip.

The pages are the committed browser demo builds, not a copy: `vite.demos.ts` serves them in `npm run dev` and copies only `index.html`, `formskills.png`, `assets/demo.*` and `media/` of `demo/`, `demos/author/` and `demos/install/` into `dist/` at the same paths, so the links between demos still work and the app needs no network. The CSP's `frame-src` gains `'self'`. formskills has no menu bar, so Help is a header button with the Extensions menu's popover (Demos, then Explore Demo, Author Demo, Install Demo); the opening pane gets a Demos section of three cards with inline currentColor SVG previews. `.detail-empty` went from `height` to `min-height: 100%` so the taller pane scrolls instead of centring off the top. Items are found by `data-demo`, never by text. The command catalogue gains `demo-open { demo }`, which `main.ts` passes to `demos.ts` as a `formskills:demo-open` event, since the demo bundles import `main.ts` without the stage.

## v0.9.0 · extensions {#v0-9-0}

### formext/host-bridge.ts, extensions.ts · the host
- refers-to: src/formext/host-bridge.ts · src/extensions.ts :: initExtensions, HostContext, emit, emitSoon, theme, TOKENS, consent, confirmSave, openFiles, saveFile, rowFor, refreshRow, renderMenu, apply, reload, tick, answer, openPanel, runCommand, closeDocked
- kind: decision
- logged: v0.9.0 · 2026-11-07

`formext/host-bridge.ts` is the Form Extension Contract kit's file, copied unchanged (Apache-2.0, NOTICE). `extensions.ts` wraps it: handlers for read, apply, commands and run come from `main.ts`; notify writes the status line, which is where formskills tells the person what happened (it has no toasts); consent and the save question are `<dialog>`s in formskills' style, one at a time; `files.open` is a file input (the system picker in the app, the browser's in a browser), `files.save` goes to Downloads in the app and is a browser download in a browser; `net.fetch` is left out (-32003) because the window never reaches the network. The theme maps Studio Dark onto the contract's names (`--bg` ground, `--panel` pane, `--text` ink, `--muted` soft ink, `--accent`, `--border` edge, `--radius` small radius, plus float, control, fault, live) and is sent again when the system scheme changes. The window does nothing when the page has no `#ext-open` (the demos import `main.ts` with their own HTML).

### index.html, extensions.css, app.css · menu, panel, dialogs, zero flash
- refers-to: index.html :: #ext-menu, #ext-open, #ext-pop, #ext-pop-commands, #ext-pop-sep, #ext-pop-panel, #ext-pop-reload, #ext-pop-manage, #ext-undo, #extensions, #ext-rows, #ext-empty, #ext-root, #ext-panels, #ext-hidden, #ext-consent, #ext-save, #ext-dialog · src/styles/extensions.css · src/styles/app.css :: .bar, .status-row
- kind: decision
- logged: v0.9.0 · 2026-11-07

formskills has no menu bar; the header holds its app-wide commands, so the Extensions menu is a header button with a popover (`--z-overlay`): each contributed command as `Name: Title`, a separator when there is one, then Extensions Panel, Reload Extensions and Manage in FormPortal. The panel is one more detail-pane article like Installed; dock panels are articles in `#ext-panels` titled `Name: Panel`, kept alive (hidden) while another pane shows, closed with Close; dialog panels use the one `#ext-dialog`. Unlike the other overlays, the Extensions panel and dock panels do not close the reader: they hide it (and its reading and editing classes) and Close shows it again, so an extension sees the skill and file the person had open. Everything is in the HTML before the first paint and absolute or in hidden panes, so nothing moves when extensions arrive. `.bar` and `.status-row` became `grid-auto-flow: column` with only the first columns fixed, which lays out the old children exactly as before and gives the Extensions button and Undo a column only while they are shown. Rows are keyed by id with a signature; a reload replaces only rows whose record or state changed and moves none that did not; the menu is rebuilt only when its text changes.

### main.ts · document, commands, one undo step, events, the browser build
- refers-to: src/main.ts :: tauriInvoke, invoke, EXT_COMMANDS, selection, paneShown, viewSnapshot, librarySnapshot, engine, readDocument, syncEditor, runAppCommand, finishStep, applyOps, runOne, undoButton, lastLibrary, Overlay, setOverlay · src/engine-bridge.ts :: engineInvoke · vite.engine.ts :: engineBridge, HANDLERS · vite.config.ts :: ENGINE, __ENGINE_BRIDGE__
- kind: decision
- logged: v0.9.0 · 2026-11-07

The document is what the window already holds: the view, the library, the open skill and file, your copies, your own skills (`docs/EXTENSIONS.md`). The command catalogue is the window's own actions and engine calls; installing, pinning, discarding and marking seen are left to the person. formskills had no undo: each `document.apply` (and each `app.run` of a writing command) collects what it wrote, and the status line's Undo writes the old text back and discards a copy or skill it made, in reverse, one step kept. An extension writing the file open in the editor first saves the person's typing, then the editor takes the new text in place. `document.changed` follows a library read, a save, your skills changing and an Undo; `selection.changed` follows choose, open skill, open file and closing the reader, coalesced to one per turn. The browser build: `FORMSKILLS_ENGINE=1 npm run dev` adds a Vite middleware that answers the window's invoke calls with `formskills-cli` (its JSON commands) and serves `/api/extensions` and `/api/extensions/files/...` through the same Rust resolver, so the window in a plain browser reads real skills and runs real extensions; without the variable the bridge code is compiled out.

### extensions.ts, main.ts, vite.engine.ts · consent before the frame, the menu before the first paint
- refers-to: src/extensions.ts :: initExtensions, openPanel · src/main.ts :: EXTENSIONS_WAIT_MS, reveal · vite.engine.ts :: HANDLERS.app_ready
- kind: fix
- logged: v0.9.0 · 2026-11-07

Panels open through the kit's `open()`, which asks for consent and only then creates the frame; a dock article made for a declined panel is removed again. `initExtensions` returns the first listing's promise (or `null` when the page has no `#ext-open`, so the demos still reveal at once), and `main.ts` keeps the `booting` class until that listing has filled the menu and rows, at most 2 s, so the Extensions menu opened right after start already holds the contributed commands. The browser build answers `app_ready` with `null` (it has no splash to reveal) instead of 400, and answers HEAD under `/api/extensions/files/` with the same status and headers as GET and no body, instead of falling through to Vite's index page.

## v0.7.0 · the Install and Installed pages {#v0-7-0}

### index.html, main.ts, app.css · Install
- refers-to: index.html :: #install, #install-app, #install-skill, .install-group, #install-path, #install-where, #install-go, #install-hint, #install-result · src/main.ts :: Overlay, setOverlay, openInstall, showInstallWhere, runInstall, chosenAgents, projectScope, AGENT_DIRS, returnTo, install-back handler, installAppButton · src/styles/app.css :: .install-group, .install-option, .install-path, #install-where, .install-actions, .install-result, .install-row
- kind: decision
- logged: v0.7.0 · 2026-10-25

Install is a fourth overlay, static HTML like Trust, so opening it moves nothing else; the "where it goes" line keeps two lines of room and the result list grows only inside the pane, which scrolls. Install on a skill saves an open edit first and installs the copy when editing (the released skill otherwise); Back reopens what was open (the skill, editing again if it was, your own skill, or the app). Install all follows Download all's enabled state. A refusal that names force adds one button, Install anyway, replacing your changes there, which runs the same install with force. The agent folders in the page mirror `install.rs`; change both together. The groups first had a top rule, but WebKitGTK draws a fieldset's rule beside the legend rather than above it (seen in the real window), so they are plain.

### main.ts, app.css · Installed
- refers-to: index.html :: #installed, #installed-open, #installed-list · src/main.ts :: showInstalled, originText, Installed · src/styles/app.css :: .installed-row, .installed-head, .installed-where, .installed-info, .bar
- kind: decision
- logged: v0.7.0 · 2026-10-25

Each row: the skill folder over where and from what (both clipped, full path as a tooltip), then the state (as installed, changed there with the files, missing, or a newer release), Update and Remove. The state was first last on one clipped line and fell off at 1040 wide; it now has its own column, and below 760 px its own row. Update is off for a changed install (it would need force; the tooltip says how) and for a release that is already newest; Remove takes a second click within four seconds, and reads Remove, losing changes when the folder was changed there. The header gained Installed, so the bar has six columns. Checked at 4x CPU and network throttling, dark 1040 by 720 and light 640 by 520: CLS 0, no errors, no sideways scroll.

## v0.6.0 · Your skills, the Release row, Trust {#v0-6-0}

### index.html, main.ts · Your skills
- refers-to: index.html :: .card-own, #own-card, #detail-own, #own-form, #own-name, #own-description, #own-create, #own-note, #own-list · src/main.ts :: OWN, loadOwn, showOwn, stageOwn, openOwn, nameProblem, choose, updateControls, renderReport, discard handler
- kind: decision
- logged: v0.6.0 · 2026-10-25

The Your skills card is static HTML at the top of the list, so it is in the first frame and the generated cards append after it; it is not one of `cards`, so topic and app filters leave it shown (and leave it chosen: `apply` no longer treats `yours` as an app that left the list, found in the real window). Your own skills open straight in the editor: there is no released original, so Show original is hidden, the Original tab says so, Download reads Download skill and the check panel says "Your skill". The library map gets a `yours` entry (re-added after every library load) so the reader's code finds the skill.

The first throttled run measured CLS 0.26: after New skill, the own pane switched to the full-width editor only after three engine calls, well past the half second that counts as following the click. `stageOwn` now lays out the editor on the click itself (reader shown, editing classes set, editor empty and disabled, "Opening") and the calls fill it in; a failure puts the pane back. CLS 0 after.

### index.html, main.ts, app.css · Release row and Trust
- refers-to: index.html :: .release-row, #release-pick, #update-app, #release-note, #trust, #trust-open, #trust-close · src/main.ts :: showRelease, setOverlay, shortText, longText · src/styles/app.css :: .release-row, .facts dd[data-f="here"], .bar
- kind: fix
- logged: v0.6.0 · 2026-10-25

The Release row is a fixed row of the app detail: a select (Latest, then Keep for each earlier release with skills) and Update this app, with a one-line note that never wraps. Pinning measured CLS 0.002 at first: the Skills here line grew by a sentence and pushed the skill list down; the pin wording moved to the note and that line keeps room for three lines. The Trust page is static HTML like the format page, opened as a third overlay. Adding its button gave the header five items for four grid columns, which pushed the version onto its own line; the bar now has five columns.

## v0.5.0 · search, topics, the format page and Check {#v0-5-0}

### index.html, main.ts · results and the format page live in the detail pane
- refers-to: index.html :: #search, #results, #results-title, #results-note, #hits, #results-clear, #guide, #guide-open, #guide-close · src/main.ts :: setOverlay, renderHits, runSearch, clearSearch, inFilter, apply, overlay, hits
- kind: decision
- logged: v0.5.0 · 2026-10-25

The app list is the one thing the first frame builds complete, so search never replaces it: results and the format page are two more articles in the detail pane, shown in place of the empty state, the app detail or the reader (`setOverlay`). Typing searches after 180 ms (Enter at once, Escape clears); two characters at least. The chips filter results in place (`inFilter`: All, a topic, or one app) and say how many more are under All. Opening a result chooses its app, scrolls its card into view in the list, and opens the reader at the file that matched; All skills goes back to the results while the query stands. The topic chips are built from the list's `topics` in the first frame, before a thin separator and the app chips, so the row's height never changes. The format page is static HTML in `index.html`, there from the first frame and hidden.

### main.ts, app.css · Check and live findings
- refers-to: index.html :: #check-skill, #findings, #findings-sum, #findings-fields, #findings-list · src/main.ts :: renderReport, runCheck, checkText, licenceText, updateControls, saveNow, enterEdit · src/styles/app.css :: .findings, .finding, .skill-meta
- kind: fix
- logged: v0.5.0 · 2026-10-25

The findings panel is a fourth row of the reader, between its head and the edit bar. In edit mode it is always shown and runs `edit_check` after every save; reading, Check toggles it. The first throttled run measured CLS 0.012: the panel grew when the report arrived (400 ms after the edit started) and pushed the edit bar and editor down. The panel now has a fixed height (84 px, 52 px in windows under 600 px tall) and scrolls inside, so a report of any length moves nothing: CLS 0 after. The pass line is in ink, not the green `--live`, which the light theme does not redefine and would be faint on white. Skill cards gained a meta line (licence, then the check summary, in the fault colour when there is an error); the memo key that decides whether to rebuild the list now includes each skill's check and licence.

## v0.4.0 · editing your own copy {#v0-4-0}

### index.html, main.ts · edit mode inside the reader
- refers-to: index.html :: #edit-toggle, #edit-bar, #save-state, #flag, #seen, #download-copy, #discard, #editor-wrap, #editor, #side, #tab-preview, #tab-original, #preview, #original · src/main.ts :: editMark, updateControls, markEdited, saveNow, renderPreview, loadOriginal, openEditFile, enterEdit, leaveEdit, loadEdits, selectTab, renderInto
- kind: decision
- logged: v0.4.0 · 2026-10-24

The reader's head has one edit button whose label says the state: "Edit a copy" (none yet: makes one), "Edit your copy", "Your copy (original updated)", or "Show original" while editing. Edit mode adds a 40 px bar (save state; the flag naming the changed original files with Mark as seen; Download your copy; Discard copy) and turns the body into the copy's files (a violet dot on files you changed, an orange one on files the original changed), a plain-text editor, and a side column with Preview and Original tabs; the original is read-only there and comes from the same release or checkout as the reader. Typing re-renders the preview after 150 ms and saves 800 ms after the last key (Ctrl or Cmd+S at once); changing file, showing the original, leaving the skill, downloading and closing the window save first. A failed save keeps the text and says why. Discard needs a second click within 4 s and says so on the button; there is no browser dialog. Skill cards show "Your copy" or "Your copy · original updated". While editing, the editor takes the whole width (the app list steps aside) and the original's Download skill is hidden; below 760 px the editor and side stack and the bar wraps. `renderInto` is the one renderer for the reader, the preview and the original.

Measured in Chromium at 4x CPU with a bridge that runs the real `formskills-cli` against a scratch checkout of formcut (each call delayed 400 ms, the library 900 ms), dark, light and 640 by 480: open formcut-mcp, Edit a copy, type a section (saved; preview shows it; the Original tab and the file on disk do not), change the original on disk, reload (the copy keeps the text; the flag names SKILL.md), Mark as seen (flag gone), Download your copy (zip saved), Discard twice (copy gone on disk, back to the original): CLS 0, no page error. The v0.2.0 and v0.3.0 runs again: CLS 0.

## v0.3.0 · the reader and downloads {#v0-3-0}

### index.html, main.ts · skill cards, a reader, and the app list never moves
- refers-to: index.html :: .app-actions, #download-app, #reader, #files, #doc · src/main.ts :: showSkills, openSkill, openFile, showFiles, wireLinks, resolve, closeReader, save
- kind: decision
- logged: v0.3.0 · 2026-10-24

The left column stays one card per app, built in the first frame, so skills arriving late never move it. The detail pane shows the chosen app's skills as cards; a card opens the reader in the same pane: a head row (All skills, the skill's name and source, Download skill) and below it the skill's files grouped as Skill, Sub-skills (named by their folder), References (last two path parts) and Other files, beside the open file. SKILL.md opens first. Markdown files show their front matter as a small table and the body rendered; other text in a monospaced block; anything else a note. Requests are numbered so a slow answer for a file no longer chosen is dropped. A Markdown link whose target, resolved against the open file, is a file of this skill becomes a link (click or Enter) to it; links that leave the skill, web addresses and anchors stay inert text with the address as their title. Download all and Download skill write the zip and say where in the status line. Below 760 px wide the app list steps aside while a skill is open. Refresh while reading keeps the open file when it still exists.

### markdown.ts · the family's renderer, adapted
- refers-to: src/markdown.ts :: renderMarkdown, splitFrontMatter, inline
- kind: rationale
- logged: v0.3.0 · 2026-10-24

From formsculpt and formlit (identical copies, GPL-3.0-only, same owner), per the family plan's preference: block Markdown to DOM nodes, never parsing HTML, so a skill cannot inject markup or script (`<b>` in a skill shows as text). Kept: paragraphs, headings, lists, tables, fenced code, rules and inline code, bold, italics and links. Changed: the `fs-md` class names, links carry `data-href`, block quotes added, front matter split out, the streaming class dropped, and a guard so a line no rule takes is still consumed.

### app.css · the chip row leaves room for its own scrollbar
- refers-to: src/styles/app.css :: .chips, .tools, .count, .reader, .files, .doc, .fs-md
- kind: fix
- logged: v0.3.0 · 2026-10-24

The real window under Xvfb showed WebKitGTK's overlay scrollbar drawn over the lower half of the chips on hover, so a click on a chip hit the scrollbar (Chromium did not show it). The chip row is now 48 px with the chips at the top and 16 px below them for the scrollbar, and the mouse wheel scrolls it sideways. Measured after the change in Chromium at 4x CPU and a slow network with a stub bridge that returns real files from the checkouts after 800 ms, dark, light and 640 by 480: open an app, Download all, open formvis-harness (21 files, 4 groups, 7 headings, 3 tables), a sub-skill, Download skill, switch app, back: CLS 0, no page error, no sideways scroll; the v0.2.0 arrival and browser-preview runs: CLS 0. Links checked with a scratch skill: two links to its own guide followed (one with `./` and an anchor), one climbing out of the skill and one web address inert, Enter follows a focused link.

## v0.2.0 · where each app's skills come from {#v0-2-0}

### index.html, main.ts · live values in slots that already have their size
- refers-to: index.html :: .status-row, #status, #refresh, #skill-list · src/main.ts :: shortText, longText, showLibrary, showSkills, load · src/styles/app.css :: .status-row, .btn, .card-where, .skill-list
- kind: decision
- logged: v0.2.0 · 2026-10-24

A status row (40 px, one line with ellipsis and the full text as its title) says whether only released skills are shown or the dev mode is on, how many skills from how many apps, and where the catalogue came from; Refresh beside it (at least 96 px, disabled while it runs) downloads every app's latest release again. Each card's foot line, one line from the first frame ("Checking the latest release"), becomes "4 skills · release 1.97.2", "kept 2.10.1", "checkout" or "No released skills yet" in a fainter colour. The detail pane's "Skills here" says the source in full (digest checked, kept and why, the checkout's path, or why there are none), and below it each skill is a card with its name, file, sub-skill and reference counts, and description; the list is rebuilt only when the chosen app or its skill count changes, inside the pane's own scroll. The count line was left as it is so its column never changes width. Measured in Chromium at 4x CPU and a slow network with a stub bridge returning real dev-mode data (library after 900 ms, refresh after 1500 ms), dark, light and 640 by 480, choosing FormVis before the data arrived, then Refresh and the FormWeb chip: no partial first frame, CLS 0, no page error. In a browser without the bridge the status and cards say to open the app: CLS 0.

## v0.1.0 · chips, cards and the detail pane {#v0-1-0}

### main.ts · built once, before the first frame
- refers-to: index.html :: html.booting, #chips, #cards, #detail · src/main.ts :: chip, card, choose, apply · src/styles/app.css :: html.booting body
- kind: decision
- logged: v0.1.0 · 2026-10-24

The list is imported from `core/data/apps.json` at build time. `main.ts` creates the All chip and one chip per app, one card per app, the version and the source line, applies the All filter, and only then removes `booting` (which kept the body hidden), so the first visible frame is the whole window. The layout follows format's Customize view (family plan): chips led by All, a card list, a detail pane.

### main.ts · changes touch only what changed
- refers-to: src/main.ts :: apply, choose, setText
- kind: rationale
- logged: v0.1.0 · 2026-10-24

A chip toggles `hidden` on existing cards (only when it changes) and rewrites the count line; choosing a per-app chip also shows that app in the detail pane. A card is a button with `aria-pressed`; choosing it writes the detail pane's fixed fields with `setText` (only when the text differs) and swaps the empty state for the app view. The detail pane is a grid cell whose size the layout sets, so nothing outside it moves. In v0.1.0 the pane says where the skills live (folder, repository, release state) and that they have not been read yet; v0.3.0 fills it with the skills themselves.

### app.css · fixed sizes for everything that changes
- refers-to: src/styles/app.css :: .chips, .count, .split, .card-hit, .detail
- kind: decision
- logged: v0.1.0 · 2026-10-24

The chip row is 36 px high and scrolls sideways instead of wrapping, so 18 chips (more as apps are added) never change its height. The count has a minimum width and aligns right. The split is two grid columns (2 to 3), one column of two rows below 760 px; both the list and the pane scroll inside themselves. Tokens and the layer scale are formMCP's (FormTray's family tokens, orange and violet accents to match the icon).

Measured in Chromium at 4x CPU and a slow network (150 ms latency, 200 kB/s), dark and light, and at 640 by 480: the first visible frame already has 17 cards and 18 chips, no visible frame was partial; choosing FormVis, the FormCut chip and All: CLS 0, no page error, no sideways scroll.

### package.json · vite 8.3.5 clears the dev server's launch-editor advisories
- refers-to: frontend/package.json :: devDependencies.vite · frontend/package-lock.json
- kind: fix
- logged: v0.7.1 · 2026-10-25

Family rule from `FAMILY_DEV_PLAN.md` v0.4.x Phase 2b (formai_dev sidecar): every frontend installs with zero `npm audit` findings. Vite 8.3.2 carries a `launch-editor` with two command-injection advisories in the dev server (ledger FB-004); 8.3.5 clears them. Dev dependency only, nothing in the shipped bundle changed. Verified after `npm install`: `npm audit` reports 0 vulnerabilities, `npm run typecheck` passes, `vite build` succeeds (outDir outside the repo), and the dev server answers 200 on `http://localhost:5630/` with no Network address printed.

### public/splash.html, src/main.ts · the splash page and the ready call
- refers-to: frontend/public/splash.html · frontend/src/main.ts :: app_ready call after `booting` is removed
- kind: decision
- logged: v0.8.2 · 2026-11-07

`splash.html` is formvis's card with the app name, `formskills.png` and `formskillsSplashDone`; it lives in `public/` so it reaches `frontend/dist` untouched. `main.ts` invokes `app_ready` two animation frames after the `booting` class is removed, i.e. once the final layout is painted; without the shell (a browser, the demo) there is no `invoke` or the demo's stand-in rejects the command, and the rejection is swallowed.

### styles/tokens.css · the Form family colours
- refers-to: frontend/src/styles/tokens.css :: :root, prefers-color-scheme light
- kind: decision
- logged: v0.8.1 · 2026-11-07

The owner found the cool blue-grey surfaces off the family look, so both themes take the Form family values (`form-redesign-kit/data/family-kit.md`): Studio Dark `#050505` ground, `#111111` panes, `#191919` raised controls, hairlines `#222124` and `#34333a`, ink `#f7f7f7`, `#a4a4a4`, `#717072`, errors `#f87171`; warm paper `#e2e0d8`, `#ecebe6`, `#f9f8f4`, `#d6d2c6`, `#c4bfb1`, ink `#26241d`, `#4c4a40`, `#8b887a`, errors `#c2362f`. Orange `#f97316` stays the highlight (active chip, selected card, focus). The violet second accent is gone: `--accent-2` is formskills' own hue `#ffc069`, used only for its own marks (edited-file dot, found-text mark, quote rule). Controls are solid raised surfaces now, not translucent white or black, so hover and press step through the two hairline tones. No selector or layout changed. Faint ink on the paper `#ecebe6` is the family's `#8b887a` (about 3:1), used only for hints and meta lines.
