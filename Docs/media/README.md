# README media shot list

Drop real assets into this folder, then uncomment the matching placeholder blocks in [../../README.md](../../README.md).

## Target files

| File | What to provide | Notes |
| --- | --- | --- |
| `logo.png` | Aside logo mark for the top of the README | Added (`512x512` Cobalt Rim Scout render). App icons live in `src-tauri/icons/`. |
| `tray-icon.svg` | Vector master for the monochrome Corner Peek (`4A`) tray icon | Added. Rasterized into `src-tauri/icons/tray-{template,dark,light}.png` for `src-tauri/src/tray.rs`. |
| `social-preview.png` | GitHub Open Graph / release banner (`1280x640`) | Added (Option D Scout hero banner). Upload under GitHub repo **Settings → Social preview**. |
| `appearance-hero.gif` | Short looping demo of Scout stepping into the Stage over a real editor/desktop, showing the dialogue bubble and exit | Keep under ~5 MB for fast GitHub loading. Show clear contrast against wallpaper. |
| `settings-general.png` | Settings, General tab showing the frameless titlebar, theme switcher, and live miniature Stage preview | Dark mode preferred, or light and dark side by side. |
| `onboarding.png` | First-run onboarding Welcome step with Scout preview and step bar | Clean fresh-window framing (`640×540`+). |
| `settings-characters.png` (optional) | Settings, Characters tab showing Scout and an imported Character card | Shows 3D previews and Package import UI. |
| `cli-terminal.png` (optional) | Running `aside --help` or `aside appearance --json` in a terminal | Shows local `aside` control for coding agents. |
