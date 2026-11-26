# Windows 11 VM idle memory — unsigned Aside 0.1.0

**Date:** 2026-11-15  
**Machine:** clean Windows 11 VM, `saketh@192.168.119.131`  
**Question:** On an unsigned install, is the hidden Appearance surface small enough that keeping it for the life of the tray is acceptable?

**Answer:** No. Before any visit, the WebView processes for this app held **335.1 MB** working set (**121.4 MB** private). `aside.exe` held **26 MB** working set (**4.6 MB** private). CPU over the next second was **0.016s**. [ADR 0019](../adr/0019-release-appearance-surface-at-idle.md) stays accepted and unbuilt.

## What was measured

One moment: the app had been launched, the overlay was still hidden, and no Appearance had been played.

Not measured:

- Memory during a visit.
- Memory hidden after a visit.
- Show-to-first-frame time.
- A second launch (single-instance was only checked as “one process was running”).
- The alpha checklist (Scout, a bad Import, a valid Import, a 1-minute Work, a random visit, send away, the diagnostic log).

The tray icon was on the console desktop. An automation click found an element named `aside` and did not find a menu item named **Make an appearance**, so no visit was started.

## Machine and build

| Item | Value |
|---|---|
| OS | Microsoft Windows 10.0.26300.9711 (the VM’s Windows 11 image) |
| Desktop | `explorer.exe` in console session 1 |
| WebView2 Runtime | 155.0.4283.62, already installed |
| Installer | `aside_0.1.0_x64-setup.exe`, 2,827,778 bytes, built 2026-10-21 22:13 on the dev machine |
| Install | Silent NSIS install. Binary: `C:\Users\Saketh\AppData\Local\aside\aside.exe` |
| How it was started | One-shot scheduled task with `/IT`, so the process joined console session 1 |
| Prior Aside install | None. This VM had not had a dev build. |

This installer includes the single-instance lock and the readable Settings errors. It does not include the prepare-and-destroy lifecycle in ADR 0019. That lifecycle is not built.

## Method

Same cut as the 2026-10-21 dev sample:

- `aside.exe` working set and private bytes.
- The `msedgewebview2.exe` processes whose command line belongs to this app (`saketh-chandra.aside` or an `\aside\` path). Other WebView2 processes on the machine were left out.
- CPU is the change in total process CPU time, `aside.exe` plus those WebView processes, across the following second.
- The sample was taken after the process had been running long enough for the one-second window to show about no CPU. Lifetime CPU at the first reading was 0.375s for `aside.exe` and 6.766s for the WebView processes. That lifetime figure is startup, not the idle rate.

Working set is what Task Manager shows as memory. Private bytes are the pages that are not shared. Working set is the larger number and is the one to compare with the October sample.

## Result

One `aside.exe`, session 1.

| | Working set | Private |
|---|---:|---:|
| `aside.exe` | 26.0 MB | 4.6 MB |
| WebView, 6 processes | 335.1 MB | 121.4 MB |
| Together | 361.1 MB | 126.0 MB |

CPU over the next second: **0.016s**.

The six WebView processes, all in session 1:

| PID | Working set | Parent PID |
|---:|---:|---:|
| 4692 | 107.3 MB | 2676 |
| 5968 | 83.2 MB | 4692 |
| 3792 | 70.1 MB | 4692 |
| 1756 | 36.9 MB | 4692 |
| 6332 | 19.0 MB | 4692 |
| 4236 | 18.6 MB | 4692 |

PID 4692 is the process the other five were started from. Its parent, 2676, was not a WebView2 process. Roles (browser, renderer, GPU, and the utility processes) were not read from the command lines, so this table does not name them.

## Comparison

| Sample | Build | Moment | aside working set | WebView working set | WebView private | CPU over 1s |
|---|---|---|---:|---:|---:|---:|
| 2026-09-05 | early Windows build | Hidden after a visit | 0.1 MB | 2.2 MB | not recorded | Task Manager 0% |
| 2026-10-21 | `tauri dev` on the dev machine | Hidden before the first visit | 31.2 MB | 327.9 MB | 156.9 MB | 0.031s |
| 2026-10-21 | `tauri dev` | Hidden after the second visit | 31.4 MB | 375.3 MB | 205.5 MB | 0s |
| **2026-11-15** | **unsigned installer, clean VM** | **Hidden before any visit** | **26.0 MB** | **335.1 MB** | **121.4 MB** | **0.016s** |
| 2026-11-16 | unsigned installer, clean VM | Idle before any visit, surface released | 12.5 MB | 0 MB | 0 MB | 0s |
| 2026-11-22 | unsigned installer, clean VM, 21 November build | Idle before a visit | 21.2 MB | 0 MB | 0 MB | 0.031s |

The September 2.2 MB figure is a Task Manager reading of one WebView2 row. The October and 15 November figures sum the six processes that belong to Aside. They are the pair that can be compared.

The unsigned app, idle, before any Character was loaded, matches the dev app’s hidden-before-first-visit WebView working set (335 MB against 328 MB). Private bytes are lower (121 MB against 157 MB). `aside.exe` is a little smaller (26 MB against 31 MB). Idle CPU is about zero in both.

The dev page included Vite. This VM was the production bundle. The large hidden WebView is not a dev-server cost.

## What this decides

ADR 0019 said to reopen the keep-hidden choice if an unsigned build showed a small hidden surface. This sample does not. The surface held while Idle, before a visit, is about a third of a gigabyte of working set.

## Follow-up, 2026-11-16, after ADR 0019 was built

Same VM, same method, the installer written 2026-11-16 2:35 AM (2,836,857 bytes). Sampled about 16 seconds after launch, before any visit. One `aside.exe` in console session 1. No `msedgewebview2.exe` process belonged to Aside. Six other WebView processes on the machine belonged to the Windows shell, not this app.

| | 2026-11-15, hidden window kept | 2026-11-16, surface released at Idle |
|---|---:|---:|
| aside.exe working set | 26.0 MB | 12.5 MB |
| aside.exe private | 4.6 MB | 2.1 MB |
| WebView processes for Aside | 6 | 0 |
| WebView working set | 335.1 MB | 0 MB |
| WebView private | 121.4 MB | 0 MB |
| CPU over the next second | 0.016s | 0s |

Idle memory dropped because the Appearance WebView is not created at launch. The tray menu did not open from automation, so a visit, hidden-after-visit memory, and time to the first frame are still unmeasured.

## Follow-up, 2026-11-22, idle before a visit

Same VM, same method, the 21 November installer. Sampled idle, before a visit. This note records that sample. It was not measured again.

One `aside.exe` in console session 1. No WebView process belonged to Aside.

| | Working set | Private |
|---|---:|---:|
| `aside.exe` | 21.2 MB | 2.1 MB |
| WebView processes for Aside | 0 | 0 MB |

CPU over the next second: **0.031s**.

The diagnostic log from that run already showed:

- `2026-11-21T22:47:01Z Aside started.`
- a Missed Appearance line for `random.appearance` at `2026-11-21T22:47:02Z`
- a Missed Appearance line for `random.appearance` at `2026-11-21T22:51:06Z`

A visit, hidden-after-visit memory, and time to the first frame are still unmeasured.
