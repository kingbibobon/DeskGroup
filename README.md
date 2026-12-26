# Desk Groups

GNOME/Android-style app groups for the Windows 10/11 desktop, written in Rust.
Each group is a real desktop shortcut that opens a real folder, so Windows handles the files inside.

> Status: this code has not yet been compiled or tested on Windows.

## Features
- Desktop group icons with a translucent 2×2 preview, aligned to the desktop grid
- Single click opens a group; items inside behave as in File Explorer
- Tray icon with a rounded menu
- Optional start with Windows; group icon positions are restored at startup

## Build
Requirements: Windows 10/11, Rust (MSVC toolchain) and, for the installer, Inno Setup 6.

    cargo build --release      # target\release\desk-groups.exe
    build-setup.bat            # dist\DeskGroups-Setup.exe

The installer is per-user and needs no administrator rights.

## Usage
1. Open Desk Groups, type a name and click **New**.
2. Drop files onto the group icon on the desktop. Shortcuts are copied; for other files a shortcut is created. Originals stay in place.
3. Click the group icon to open it. Click outside or press Esc to close it.

**Careful:** dragging into an open popup is a normal Explorer drag, which usually *moves* the file. Hold Ctrl to copy, or Alt to create a shortcut.

The manager window can open a group's folder, put its icon back on the desktop, or delete the group and its folder.

## Data
Everything is stored in `%APPDATA%\DeskGroups`:

| Path | Contents |
|---|---|
| `Group\<name>\` | Items of each group |
| `positions.txt` | Desktop positions of group icons |
| `icons\` | Generated group icons |
| `no_autostart` | Present when start with Windows is off |

## Limitations
- Single click works only while the app is running. After **Exit**, double-click a group once to restart it.
- Turn off **Auto arrange icons**, or positions cannot be restored.
- Do not rename a group icon on the desktop; its preview will stop updating.
- Single click uses a global mouse hook, which some antivirus tools may flag.
- Do not run the app as administrator, as drag and drop may stop working.

## Uninstall
Uninstall from Windows Settings. Data in `%APPDATA%\DeskGroups` is kept, and group icons left on the desktop must be deleted by hand.
