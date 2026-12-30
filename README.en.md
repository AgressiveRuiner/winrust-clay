[Русский](README.md) · [Română](README.ro.md)

# Clay: a dark theme for WinRust

A near-black background, grey panels and a terracotta accent. The colours come from the dark look of the Claude app. This is a fan-made theme, not affiliated with Anthropic or the WinRust authors.

![Theme colours](palette.svg)

## Installer

**[Download WinRust-Clay-Setup.exe](https://github.com/AgressiveRuiner/winrust-clay/releases/latest)** for Windows 11 and WinRust 0.9.0.

<img src="loader/docs/en.png" width="480" alt="The installer window: parts with ticks and the buttons Undo and Install">

Run the file, keep the ticks you want and press "Install". It downloads the rest from the release and checks the hashes. If WinRust is not installed yet, it downloads version 0.9.0 from its authors' page and opens their installer.

| Part | What changes |
|---|---|
| Improved programs | A full-width bar under a maximized window, the clipboard and [PS5 Upload](https://github.com/phantomptr/ps5upload) in the dynamic island, a smooth volume slider, Device Manager with a search, new search fields |
| Clay look for the bar | Floating dock, icon tiles, dynamic island |
| All folders in WinRust's explorer | Folders open there even when a program calls Windows Explorer. The desktop stays as it is |
| Windows | Colours, folder, drive and file icons, desktop shortcuts, wallpaper, Terminal, Git Bash and mpv |
| Programs | [ClipCopilot](https://github.com/AgressiveRuiner/clipcopilot), [TextCopilot](https://github.com/AgressiveRuiner/textcopilot), [ClayPanel](https://github.com/AgressiveRuiner/clay-panel), [Leveler](https://github.com/AgressiveRuiner/leveler), [SharkPult](https://github.com/AgressiveRuiner/sharkpult) |

**Going back.** Tick the parts and press "Undo". The old files and settings are saved before the first change. Whatever you or a WinRust update changed later is left alone.

**Good to know**

- The files are not signed, so SmartScreen will warn: "More info", then "Run anyway".
- WinRust's programs and the system icons need administrator rights. Windows asks once.
- The changes fit WinRust 0.9.0 only; on another version the installer refuses to put them in. Afterwards WinRust asks before it updates: a new version replaces the improved programs with its own.
- Undo everything before you remove WinRust.

The installer's code is in [loader](loader), the improved programs' code is in the [plus-v090 branch](https://github.com/AgressiveRuiner/WinRust/tree/plus-v090). GitHub builds the release and, before publishing, installs everything on a clean Windows with the real WinRust 0.9.0 and takes it back.

The rest of this page tells how to install each part of the theme by hand.

## The theme alone

1. Copy the whole code:

   ```text
   WINRUST-LOOK-1:0JPQu9C40L3QsAlub3JtYWwJMTAwCWJnPTE5MTkxOTtsaW5lPTMwMzAzMDtob3Zlcj0yQTJBMkE7YWN0aXZlPTQwNDA0MDthY2NlbnQ9RDk3NzU3O3RleHQ9RUZFRkVGO2RpbT05QzlDOUM7
   ```

2. Open the WinRust bar settings and go to "Saved looks".
3. Choose "Import a look from code", paste the code and press Enter.
4. Pick "Глина" (Clay) in the list.
5. In WinRust Settings open Personalization and turn off "Aurora background", otherwise the Settings window keeps its coloured glow instead of flat grey.

To be able to go back, press "Save what is on screen now" before you pick it.

The theme recolours the bar, Start, Settings and the other WinRust programs. Programs you gave a style of their own stay as they were. Windows itself has its own script, see below. The coloured section icons in Settings and the app icons keep their own colours.

## Floating dock

The code above sets the normal bar. If you use the floating dock, take this one:

```text
WINRUST-LOOK-1:0JPQu9C40L3QsCwg0L_Qu9Cw0LLQsNGO0YnQuNC5INC00L7Quglkb2NrCTEwMAliZz0xOTE5MTk7bGluZT0zMDMwMzA7aG92ZXI9MkEyQTJBO2FjdGl2ZT00MDQwNDA7YWNjZW50PUQ5Nzc1Nzt0ZXh0PUVGRUZFRjtkaW09OUM5QzlDOw
```

If the dock covers the bottom of maximized windows, open the bar settings, turn auto-hide off and turn on "Windows stop above the floating dock".

## Green accent

```text
WINRUST-LOOK-1:0JPQu9C40L3QsCwg0LfQtdC70ZHQvdGL0Lkg0LDQutGG0LXQvdGCCW5vcm1hbAkxMDAJYmc9MTkxOTE5O2xpbmU9MzAzMDMwO2hvdmVyPTJBMkEyQTthY3RpdmU9NDA0MDQwO2FjY2VudD0zM0I5M0I7dGV4dD1FRkVGRUY7ZGltPTlDOUM5Qzs
```

All three looks are also in [clay.txt](clay.txt), for "Import looks from a file…".

## Windows itself

The [windows.ps1](windows.ps1) script gives ordinary Windows windows the same colours: dark mode, dark grey title bars, terracotta selection and links. Download it and run it from its folder:

```powershell
powershell -ExecutionPolicy Bypass -File windows.ps1
```

It needs no administrator rights and changes only your own account's settings. It remembers the previous colours; this brings them back:

```powershell
powershell -ExecutionPolicy Bypass -File windows.ps1 -Restore
```

## Terminal, Git Bash and mpv

The script [apps/apps.ps1](apps/apps.ps1) sets the same colours in programs whose own settings allow it: Windows Terminal, Git Bash and the mpv player (0.38 or newer). Programs you do not have are skipped:

```powershell
powershell -ExecutionPolicy Bypass -File apps.ps1
```

No administrator rights needed. This command brings the old settings back, but edits made to those files after installing are lost too:

```powershell
powershell -ExecutionPolicy Bypass -File apps.ps1 -Restore
```

## Desktop icons

The program in [icons](icons) redraws the desktop's shortcut icons in one look: equal dark tiles with a light sign, every program in a calm tone of its own colour. Only the shortcut's icon changes, the programs stay as they are. It needs [Rust](https://rustup.rs):

```powershell
git clone https://github.com/AgressiveRuiner/winrust-clay
cd winrust-clay\icons
cargo run --release -- apply
```

`cargo run --release -- apply --public` in an administrator console does the desktop shared by all users. The old shortcuts are kept, and `restore` instead of `apply` brings them back.

`cargo run --release -- arrow` in an administrator console recolours the arrow on shortcuts, for all users. `arrow --restore` brings the old one back. Explorer may show the new arrow only after the next sign-in.

`cargo run --release -- system` in the same console changes folders, drives, the Recycle Bin, This PC and Network. The files of Windows stay as they are: only the settings that point to an icon change. The old settings are kept, and `system --restore` brings them back. `cargo run --release -- files` changes the icons of file types (.txt, .pdf, .html, archives and so on), only for you and without administrator rights; `files --restore` undoes it.

Windows draws a large folder that has something in it with its own picture of the contents. `cargo run --release -- folders` fixes that for the folders on your desktop and needs no administrator. To undo it: `folders --restore`.

## Wallpapers

![The Layers and Wheel wallpapers](wallpaper/preview.jpg)

Two of them in 4K (3840×2160): [Layers](wallpaper/plasty-4k.png), cut sheets of clay, and [Wheel](wallpaper/krug-4k.png), finger marks on a potter's wheel. Download the picture, right-click it and choose "Set as desktop background".

[render.py](wallpaper/render.py) draws them for another screen size. It needs Python with numpy, scipy, numba and pillow:

```powershell
python render.py plasty plasty.png 2560 1440
```

License: [MIT](LICENSE).
