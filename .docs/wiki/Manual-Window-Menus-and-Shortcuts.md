# Manual: The window, menus and shortcuts

Every menu of FormPortal and its keys. The menus come from one command list, `frontend/src/commands.ts`; on a Mac, Ctrl in the keys below is Cmd.

## Menus

| Menu | Items |
| --- | --- |
| File | Preferences... (Ctrl+,), Update all apps, Check for a newer FormPortal, Quit FormPortal (Ctrl+Q, not on Android) |
| Edit | Undo (Ctrl+Z), Redo (Ctrl+Shift+Z), Cut (Ctrl+X), Copy (Ctrl+C), Paste (Ctrl+V), Select All (Ctrl+A), Search Form apps (Ctrl+K) |
| View | Zoom In (Ctrl+=), Zoom Out (Ctrl+-), Actual Size (Ctrl+0), Reload the catalogue (F5), Appearance and the Form family themes |
| Go | Home, Apps, Updates, Files, Fonts, Stock & templates, Extensions, Benchmarks, Learn |
| Window | Minimise (Ctrl+M) and Maximise or restore (not on Android), Notifications |
| Help | FormPortal help (opens this wiki), Ask your agent..., About FormPortal |

Undo, Redo, Cut and Paste act on the text field you are typing in.

Known gap on Android: the side bar hides Files, Fonts, Stock & templates, Extensions and Learn, but the Go menu still lists them in v0.85.1 (only the commands marked desktop only are left out of the Android menus). Those pages do not work on Android; stay with Home, Apps and Updates.

## Where the menus are

| System | Menus |
| --- | --- |
| macOS | In the system menu bar at the top of the screen; none is drawn in the window |
| Windows and Linux | In FormPortal's own titlebar: the menus at the left, the title in the middle (hidden under 1100 px wide), the search, the tools and minimise, maximise and close at the right. Drag it by any empty space, double-click to maximise, resize from any edge |
| Linux, with Preferences > Interface > Titlebar > Use the desktop's titlebar | Your desktop's titlebar, with the menus in a row under it |
| Android | The full menu row at the top, scrolling sideways on a narrow phone; keyboard shortcuts are not shown |

## Search, notifications and the assistant

- **Search Form apps** (Ctrl+K): type part of an app's name or what it is for.
- **Notifications** (the bell, or Window > Notifications): what was updated, installed or changed, filed by kind. Preferences > General > Notifications chooses which kinds tell you.
- **Ask your agent...** (Help menu, or the speech bubble in the top bar): ask an agent program on this computer about your apps; see [[Manual-Agents-and-Assistant]].

## Interface size and language

**View > Zoom In**, **Zoom Out** and **Actual Size** change the interface size, which Preferences > Interface > Interface size also sets (with a Custom size). The interface language is Preferences > Interface > Language: English, or a Spanish first draft.

## Links from a web page

A `formai://` link on a web page opens FormPortal at that app or extension. In the desktop app only one FormPortal runs; a second start hands its link to the running window.

## Related

[[User-Manual]] · [[Manual-Preferences]] · [[Languages-and-Launch]]
