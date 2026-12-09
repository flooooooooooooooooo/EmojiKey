EmojiKey browser extension
==========================
Makes Discord (web), WhatsApp Web and other sites that draw emoji as pictures show the emoji style
you picked in EmojiKey (iPhone or Android). EmojiKey must be running, with "Emoji style" or
"System emoji style" set to iPhone/Android and the matching font file next to EmojiKey.exe.

Two folders, same extension:
  chromium\  -> Chrome, Edge, Brave, Opera, Opera GX, Vivaldi (every Chromium browser)
  firefox\   -> Firefox

Chromium browsers: open the extensions page (chrome://extensions, edge://extensions,
                   opera://extensions ...), turn on "Developer mode", click "Load unpacked" and
                   choose the chromium folder.
Firefox:           open about:debugging#/runtime/this-firefox, click "Load Temporary Add-on" and
                   choose firefox\manifest.json (Firefox forgets it on restart; a permanent install
                   needs the extension to be signed by Mozilla).

After changing the style in EmojiKey, reload the web page. The extension only talks to
127.0.0.1 (your own computer); nothing is sent over the internet.

Speed: the emoji used most often on a site are kept in a small cache that is read instantly when the page
starts, so they appear already coloured. All others come from the site's local store (filled once by EmojiKey
sending every picture in one request) - nothing to install or place anywhere. If you update the extension,
reload it in the extensions page and reload the web page.
