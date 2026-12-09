# EmojiKey
EmojiKey is a tiny, dependency-free emoji keyboard for Windows with a Liquid Glass UI.  Press a global hotkey, pick an emoji, and it is inserted straight into the app you are typing in. It is written in Rust and uses only Win32, Direct2D and DirectWrite, with no external dependencies.

Features:
- Liquid Glass panel with light, dark or system theme, and a category bar with an animated lens indicator.
- Search, recents, favorites and skin-tone variants.
- Global hotkey, tray icon and optional start with Windows.
- Very light on resources: it only uses CPU while an animation is running, and memory is released when the panel is hidden.
- System emoji style: optionally replace the Windows emoji font with the iPhone or Android style, so apps show your chosen look. The Windows style stays available in the panel.
- Browser extension (Chrome, Edge, Opera GX, Brave, Firefox): applies the same style on sites that draw emoji as images, such as WhatsApp Web and Discord Web.
- Insert as picture: paste an emoji as an image in the iPhone or Android style.
