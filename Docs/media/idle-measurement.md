# Idle usage after a personal reminder

Aside averaged **31.2 MB of working set** and **less than 0.1% of total CPU capacity** in one Windows test on December 31, 2026. The [tea walkthrough](aside-tea.mp4) shows this result from a separate measurement run. Active visits and open Settings windows use additional resources. Results vary by machine and build.

## Test setup

- Windows 11 Home Single Language (build 26300), Intel Core i9-14900HX, 32 logical processors.
- Aside 1.0.0-beta.1, source revision a15471d, release optimizations and bundled frontend. Recording and measurement used the same executable. A disposable build isolated the application ID, CLI data directory, mutex, named pipe and startup entry.
- Built-in Scout, one scheduled personal reminder, Settings closed, timer stopped and unrelated automatic visits disabled. The benchmark ran separately without recording tools or WebView debugging.

## Measurement

1. Start Aside suspended, assign it to a dedicated Windows Job Object and resume it. Schedule a one-time reminder and let both bubbles and the exit finish.
2. Observe the overlay window being destroyed and the WebView subprocesses exiting. Wait five more seconds before sampling.
3. Once per second for 60 seconds, sum the resident working sets of Aside and its descendants using psutil on Windows. Check each sampled process for job membership. Shared pages can count more than once across processes. All 60 samples here contained just Aside. The mean was 31,183,326 bytes, rounded using decimal MB.
4. Read cumulative job user and kernel CPU time at the start and end, including exited job members. The difference was 312,500 units of 100 ns (31.25 ms of CPU time). The accounting unit does not imply that level of timer precision. Divide by monotonic elapsed time (60.00053 seconds) and 32 logical processors, then multiply by 100. The result was about 0.0016% of total capacity, shown as less than 0.1% in the tea walkthrough.

[Raw samples, timing and executable SHA-256](idle-samples.json) · [Back to Aside](../../README.md)

Each sample is a pair giving the summed working set in bytes and the process count.
