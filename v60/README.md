# EmojiKey (Liquid Glass Edition)

A tiny, fast emoji picker for Windows 10 and 11, written in Rust with native Win32, Direct2D, and DirectWrite.

## What's New in v1.1.0
- **Liquid Glass Grabber Popover**: Clicking the top pill opens a floating frosted-glass speech-bubble popover with **Minimize** and **Close** actions.
- **Interactive iOS-Style Category Bar**: Click or drag smoothly across all categories (from **Recent** to **Settings**) with a glowing Liquid Glass lens that tracks your cursor and glides between tabs.
- **High-Contrast Settings Footer**: Enhanced frosted dock and typography in Settings so status toasts and shortcut hints are crisp and easy to read.
- **Refined White Mode & Dark Mode Liquid Glass**: Dual-stroke specular rim, optical caustics, and balanced frosted translucency in both Light and Dark themes.

- **Extras tab** (speech-bubble icon, before Settings): **Text symbols** (★ ♥ ✓ → © ™ ∞ ...), **Kaomoji** (¯\\_(ツ)_/¯, (╯°□°)╯︵ ┻━┻ ...) and **GIFs**.
  - GIF topics (happy, lol, cat ...) open the matching search on Tenor in your browser. Typing in the search box also offers *Search GIFs: <your text>* and matching kaomoji.
  - Your own GIFs: copy `gifs.example.txt` to `gifs.txt` (next to the exe or in `%APPDATA%\EmojiKey`) and list `label | link` lines; clicking inserts the link, which chat apps show as the animated GIF.
  - Extras are not added to Recents / Favorites.
- **System emoji style** (Settings: Off / iPhone / Android, experimental): replaces Windows' own emoji font (`Segoe UI Emoji`) with the iPhone or Android one, so **you** see that style in most apps. Messages stay normal Unicode, so other people still see their own standard emoji.
  - Needs the font file next to the exe or in `%APPDATA%\EmojiKey`: a file with `apple` in its name (iPhone) or `noto` / `android` (Android), in **CBDT**, **COLR** or **SVG** color format (Windows cannot draw Apple's native `sbix` format; Apple builds made for Linux/Android are CBDT). COLRv1 fonts (new Noto) only render on Windows 11 22H2 or newer.
  - Asks for administrator rights (UAC), stores the patched font in `%ProgramData%\EmojiKey` and points the registry entry of "Segoe UI Emoji" at it (`HKLM\...\Fonts`); `C:\Windows\Fonts\seguiemj.ttf` is not touched. Needs a **Windows restart**. Choosing **Off** puts the original registry value back (also after a restart). Same on Windows 10 and 11.
  - The app adds what Windows needs to accept a bitmap (CBDT) emoji font (empty `glyf`/`loca` + a format-4 `cmap`) and writes a log to `%ProgramData%\\EmojiKey\\log.txt`.
  - Android file: the official CBDT font is `https://github.com/googlefonts/noto-emoji/raw/main/fonts/NotoColorEmoji.ttf` (save it next to the exe).
  - Not every app uses the system font (some draw their own emoji), and Windows Update may restore the original.
- **Refresh rate setting**: Settings > **Refresh rate** switches between **60 Hz** (capped) and **Unlimited** (animations follow your monitor, e.g. 144 Hz, synced to the display). Idle CPU stays at 0% either way.
- **Top pill hover**: the pill only lights up when the cursor is on the pill itself.

## Build

```powershell
cargo build --release
# -> target\release\EmojiKey.exe
```

## iPhone and Android emoji styles

Settings > **Emoji style** switches the panel between **Windows**, **iPhone** and **Android**.
The iPhone and Android looks are read directly from emoji font files that you provide
(the fonts are not bundled because of their licences):

- **iPhone:** `AppleColorEmoji.ttf` (Apple Color Emoji, taken from your own Mac or iPhone).
- **Android:** `NotoColorEmoji.ttf`, the *bitmap (CBDT)* build of Noto Color Emoji from
  github.com/googlefonts/noto-emoji (the newer "COLRv1" build is not supported).

The style is chosen by the **file name**: a file with `apple` in its name is used for iPhone, one with `noto` or `android` for Android (so converted builds work too).

Put the file next to `EmojiKey.exe` (or in `%APPDATA%\EmojiKey`) and pick the style.
Nothing is installed into Windows. If the file is missing, a message tells you which one to add
and the panel stays on the Windows style.

## Discord / WhatsApp Web (sites that draw emoji as pictures)

Fonts cannot change those. Load the `browser-extension\\chromium` (Chrome, Edge, Opera GX...) or `firefox` folder (see
`README.txt`); it swaps the pictures for the iPhone/Android ones from your font. EmojiKey must be running.
