# Aside alpha 0.1.0

Unsigned build for an invited person. There is no updater and no store listing.

## First launch

Windows may show SmartScreen: "Windows protected your PC." The installer and `aside.exe` are unsigned. Choose **More info**, then **Run anyway**.

macOS may say the app is from an unidentified developer, or that it is damaged. The `.app` is unsigned and not notarized. Control-click the app, choose **Open**, then **Open** again. If macOS still blocks it, open **System Settings → Privacy & Security** and choose **Open Anyway**.

Aside opens a short first-run onboarding window once so you can meet Scout, confirm basic focus and startup settings, and optionally set up the `aside` command and harness skill. Every step can be skipped, and you can reopen it later from **Settings → General → Advanced & diagnostics**.

After onboarding finishes or is skipped, Aside sits in the menu bar or system tray. On Windows 11, the tray icon can sit behind **Show hidden icons**. The window stays hidden until a visit, and automatic visits wait until onboarding is finished or skipped.

## Privacy

Aside stores settings, the timer, the random schedule, Reminder state, Personal reminders in `reminders.json`, Recent visits, imported Characters, and a diagnostic log on this computer. It reads the time since the last keyboard or mouse input and does not store it. Recent visits keeps seven days on this computer. It does not ask for an account, and it does not upload that data. Import copies a folder you choose into Aside's own data. The folder you picked stays where it was.

## Licenses

Aside is BSD-3-Clause. Copyright (c) 2026, Saketh Chandra. The full text is the `LICENSE` file shipped with the app.

Scout is the built-in Character. The mesh, rig, and clips were made for Aside. Scout's `LICENSE.md` ships with that Character.

Fox and Spider-Man are development fixtures. This unsigned app does not offer them. Fox's model is CC0 and its rig and glTF conversion are CC BY 4.0. The Spider-Man model files are CC BY 4.0. Their license files stay next to those fixtures in development builds.

## Diagnostic log

Open **Settings** from the tray and choose **Export diagnostic log**. Aside writes `diagnostic-log.txt` in its data folder and shows that file in the file manager. The log is local. It records startup, the first frame of a visit, a failed Character change, a failed visit, and the export itself.

**Alpha notes** in Settings opens this page.

## Checklist

1. Launch Aside. From the tray, choose **Make an appearance**. Scout visits with no setup. **Send them on their way**. The visit leaves, and Aside stays quiet.
2. In Settings, import a folder that is not a Character. Aside explains the problem. The tray is still there.
3. Import a valid Character folder. `src-tauri/tests/fixtures/pebble` in the Aside repo is one. That Character becomes selected.
4. Set Work to 1 minute, save, and start work. When the minute finishes, a visit plays for that finished interval.
5. Leave random appearances on. Outside of Work, a random visit can arrive. Send them on their way during a visit. Afterward, Aside stays quiet.
6. Export the diagnostic log and confirm the file includes a line that says Aside started.
