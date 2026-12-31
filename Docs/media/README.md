# README media

The [README](../../README.md) opens with **Step aside. Take a moment.** Scout visits a developer in VS Code for water and a break. The launch shortcut, clock, captions and pointer are editorial. The settings and visits use real app footage recorded with shorter intervals for the visits.

The tea walkthrough shows how to create a personal reminder. Its idle figures come from a [separate Windows measurement](idle-measurement.md) with [raw samples](idle-samples.json).

## Assets

| File | Purpose | Notes |
| --- | --- | --- |
| `logo.png` | Aside logo mark for the top of the README | Added (`512x512` Cobalt Rim Scout render). App icons live in `src-tauri/icons/`. |
| `tray-icon.svg` | Vector master for the monochrome Corner Peek (`4A`) tray icon | Added. Rasterized into `src-tauri/icons/tray-{template,dark,light}.png` for `src-tauri/src/tray.rs`. |
| `social-preview.png` | GitHub Open Graph / release banner (`1280x640`) | Added (Option D Scout hero banner). Upload under GitHub repo **Settings → Social preview**. |
| [aside-step-aside.gif](aside-step-aside.gif) | README hero with water and break visits | 30 seconds, 820 x 462, 15 fps, infinite loop, under 5 MB. |
| [aside-step-aside.mp4](aside-step-aside.mp4) | Full-resolution version of the hero | 30 seconds, silent, 1080p at 30 fps. |
| [aside-tea.mp4](aside-tea.mp4) | Settings, reminder creation, the visit and idle usage. | 35 seconds, silent, 1080p. |
| `settings-general.png` | Settings, General tab showing the frameless titlebar, theme switcher, and live miniature Stage preview | Dark mode preferred, or light and dark side by side. |
| `onboarding.png` | First-run onboarding Welcome step with Scout preview and step bar | Clean fresh-window framing (`640×540`+). |
| `settings-characters.png` (optional) | Settings, Characters tab showing Scout and an imported Character card | Shows 3D previews and Package import UI. |
| `cli-terminal.png` (optional) | Running `aside --help` or `aside appearance --json` in a terminal | Shows local `aside` control for coding agents. |
