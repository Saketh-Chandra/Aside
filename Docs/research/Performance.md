# Production Performance Report
## Tauri v2 + WebView2 + Vite/React + Three.js + GLB Animation

**Purpose:** Establish a performance budget, benchmark methodology, instrumentation requirements, and recommended architecture for repeatedly creating and destroying animated 3D windows in a Windows desktop application.

**Status:** Engineering estimate and proposed benchmark specification. All performance numbers are provisional until measured on the target hardware.

---

## 1. Executive Summary

### Application requirements

- Desktop framework: Tauri v2
- Web engine: Microsoft Edge WebView2
- Frontend: Vite + React
- 3D engine: Three.js
- 3D asset: GLB, approximately 30–150 MB
- Workload: approximately 100 window sessions per day
- Each session: create window → initialize React → load GLB → play 3–4 animations → destroy window
- Animation duration: less than 2 seconds per clip
- Deployment: production/release build
- Platform: Windows

### Main conclusions

1. A workload of 100 sessions per day is reasonable to design for, but actual performance depends on the asset, target hardware, GPU, WebView2 initialization, and rendering pipeline.
2. The largest initial uncertainty is loading and preparing a 30–150 MB GLB, not the daily number of sessions.
3. Measure time to first usable animation separately from total session duration.
4. Record p50, p95, and p99 using actual repeated measurements. They cannot be derived from low/medium/high estimates.
5. Reuse the loaded model across the 3–4 animations within a session. Avoid reloading it between clips.
6. Since each window must be destroyed after the animations, clean up Three.js resources before destroying the window.
7. Benchmark both cold application startup and subsequent warm sessions.
8. Compare window recreation against keeping a hidden WebView2 alive if the first-animation latency is unacceptable.

Official references:

- Tauri v2 `WebviewWindow`: https://v2.tauri.app/reference/javascript/api/namespacewebviewwindow/
- Microsoft WebView2 performance guidance: https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/performance
- Three.js `GLTFLoader`: https://threejs.org/docs/pages/GLTFLoader.html
- Three.js `WebGLRenderer`: https://threejs.org/docs/pages/WebGLRenderer.html

---

## 2. Workload Model

For 100 sessions per day:

| Metric | Daily workload |
|---|---:|
| Window creations | 100 |
| React initialization cycles | Up to 100 |
| GLB load cycles | Up to 100 |
| Animation clips played | 300–400 |
| Window destruction cycles | 100 |

Assume clips play sequentially and each lasts approximately 2 seconds.

- Three clips: up to 6 seconds of playback.
- Four clips: up to 8 seconds of playback.

These durations represent playback time, not startup time.

If clips overlap, are shorter, or share transitions, actual playback duration will differ.

### Definitions

**Window ready:** The native window and its WebView2 content can display the application.

**React ready:** The initial application state and required controls are ready.

**GLB parsed:** The loader has completed decoding and constructing the scene objects.

**First usable frame:** The first frame containing the intended 3D model has actually rendered and can be presented.

**First animation started:** The first animation begins playing. This is not necessarily the same as the first usable frame.

**Session completed:** All requested animations have finished and cleanup/destruction has completed.

Do not treat `tauri://created`, React mounting, GLB parsing, and the first visible frame as interchangeable events.

---

## 3. Provisional Performance Estimates

The following numbers are planning assumptions, not measured results or vendor guarantees.

| Stage | Low | Medium | High |
|---|---:|---:|---:|
| Window + WebView2 + React ready | 250 ms | 650 ms | 1,800 ms |
| GLB load, parsing and GPU preparation | 400 ms | 1,500 ms | 5,000 ms |
| Additional first-frame/animation-start overhead | 100 ms | 300 ms | 800 ms |
| Cleanup and window destruction | 30 ms | 80 ms | 200 ms |

### Estimated time to first animation

Using the sum of the first three stages:

- Low: 250 + 400 + 100 = **750 ms**
- Medium: 650 + 1,500 + 300 = **2,450 ms**
- High: 1,800 + 5,000 + 800 = **7,600 ms**

### Estimated session duration

Assuming four clips of 2 seconds each, played sequentially:

| Metric | Low | Medium | High |
|---|---:|---:|---:|
| Time to first animation | 0.75 s | 2.45 s | 7.60 s |
| Four clips | 8.00 s | 8.00 s | 8.00 s |
| Cleanup/destruction | 0.03 s | 0.08 s | 0.20 s |
| **Total session** | **8.78 s** | **10.53 s** | **15.80 s** |

These are scenario calculations, not measured averages. The high scenario is not an upper bound.

If animations last less than 2 seconds, replace the 8-second playback assumption with the actual sum of the clip durations.

### Daily cumulative time

| Metric | Low | Medium | High |
|---|---:|---:|---:|
| Startup to first animation × 100 | 75 s | 245 s | 760 s |
| Complete session × 100 | 878 s | 1,053 s | 1,580 s |
| Complete session in minutes | 14.6 min | 17.6 min | 26.3 min |

These numbers include time spent playing animations in the complete-session calculation. They do not mean that startup alone consumes 14–26 minutes per day.

The medium scenario estimates 245 seconds, or approximately 4.1 minutes per day, from session start until the first animation begins.

---

## 4. p50, p95, and p99: Definitions and Requirements

Percentiles must be calculated from measured runs. They must not be invented from the scenario table above.

| Statistic | Meaning | Interpretation |
|---|---|---|
| p50 | Median | 50% of measured runs finish at or below this value |
| p95 | 95th percentile | 95% of measured runs finish at or below this value |
| p99 | 99th percentile | 99% of measured runs finish at or below this value |
| Maximum | Largest observed value | Worst run in the sample; not a guaranteed maximum |

For example, if measured time-to-first-animation p95 is 2.8 seconds, approximately 95% of the observed sessions reached that milestone within 2.8 seconds.

This does not mean every future session will finish within that time.

### Why p95 and p99 matter

- p50 describes typical user experience.
- p95 captures less frequent slow sessions.
- p99 captures rare slow sessions that can otherwise disappear in averages.
- Maximum helps identify exceptional stalls, but is sensitive to the sample size.

With only 30 runs, p99 is not a reliable estimate of a production tail. For meaningful p99 reporting, collect thousands of representative sessions when feasible and document the percentile calculation method.

For a sample of 100 sessions, the p99 is essentially determined by the extreme upper end of the sample. It should be reported as an observed percentile with the sample count, not as a reliable long-term service-level guarantee.

### Required benchmark report

For each metric, report:

| Metric | p50 | p95 | p99 | Max | Sample count |
|---|---:|---:|---:|---:|---:|
| Window + React ready | Measured | Measured | Measured | Measured | N |
| GLB load + parse | Measured | Measured | Measured | Measured | N |
| First usable frame | Measured | Measured | Measured | Measured | N |
| First animation start | Measured | Measured | Measured | Measured | N |
| Full session | Measured | Measured | Measured | Measured | N |
| Cleanup/destruction | Measured | Measured | Measured | Measured | N |

Populate these values only from real benchmark output.

---

## 5. Proposed Acceptance Targets

The following are initial engineering targets to evaluate, not predictions or established performance facts.

Use the medium scenario as a provisional baseline and adjust targets after collecting results on representative hardware.

| Metric | Initial target | Priority |
|---|---:|---|
| Window + React ready, p50 | ≤ 700 ms | High |
| Window + React ready, p95 | ≤ 1,200 ms | High |
| Time to first animation, p50 | ≤ 2.5 s | Critical |
| Time to first animation, p95 | ≤ 4.0 s | Critical |
| Time to first animation, p99 | ≤ 6.0 s | Diagnostic target |
| Frame rate during animation | Target 60 FPS on agreed hardware | High |
| Long-term memory trend | No sustained growth across repeated sessions | Critical |
| Animation correctness | All requested clips complete correctly | Critical |

The p99 target is provisional and should be revised after measuring the initial distribution. Do not claim compliance without actual measurements.

For frame rate, target 60 FPS on hardware capable of sustaining it. A 60 FPS budget allows approximately 16.67 ms per frame. On lower-end hardware, define a separate supported target, such as 30 FPS (33.33 ms per frame).

Measure frame pacing and dropped frames, not just average FPS.

---

## 6. GLB Asset and GPU Considerations

A GLB file's disk size does not directly predict loading time or GPU memory.

A model's preparation cost depends on:

- Compressed and uncompressed geometry.
- Texture count, resolution and formats.
- Number of materials and draw calls.
- Animation tracks and skinning complexity.
- Compression format and decode cost.
- Disk performance and operating-system caching.
- GPU capability and driver behavior.
- Shader compilation and first-render work.

### Example texture calculation

A single 4096 × 4096 RGBA texture at 4 bytes per pixel requires:

4096 × 4096 × 4 = 67,108,864 bytes = 64 MiB.

That excludes mipmaps, other textures, geometry buffers and additional copies.

A large asset can therefore consume substantial GPU memory even if its compressed file size appears manageable.

### Recommended asset optimization

1. Inspect the GLB with an asset-analysis tool before optimizing blindly.
2. Remove unused meshes, materials, textures, and animation data.
3. Reduce texture dimensions when high resolution is not visible in the rendered window.
4. Evaluate Meshopt or Draco geometry compression where appropriate.
5. Evaluate KTX2/Basis textures where supported by the rendering pipeline.
6. Measure decompression and parsing time separately from file-read time.
7. Measure the time from parse completion to the first rendered frame.
8. Test the real asset on the lowest-spec supported machine.

Compression can reduce transfer or storage size while increasing decoding cost. The best asset format is the one that produces the desired end-to-end result on target hardware.

---

## 7. Three.js Session Lifecycle

The required lifecycle is:

1. Create the Tauri window.
2. Wait for successful window creation and WebView content initialization.
3. Initialize the Three.js renderer and scene.
4. Load the GLB once.
5. Wait for the model and required resources to be ready.
6. Start animation clip 1.
7. Play clips 2–4 as required, reusing the same model and animation mixer.
8. Stop the animation loop.
9. Stop active animation actions and detach application event handlers.
10. Dispose of Three.js resources owned by the session.
11. Dispose of the renderer.
12. Destroy the Tauri window.
13. Record completion and cleanup metrics.

### Important cleanup rules

- Stop any requestAnimationFrame loop.
- Remove event listeners and resize handlers.
- Stop active `AnimationAction` instances and clean up the `AnimationMixer` as appropriate.
- Dispose of geometries, materials and textures owned by the scene.
- Dispose of render targets and other GPU resources created by the session.
- Dispose of the `WebGLRenderer`.
- Avoid disposing shared resources until their final consumer is finished.
- Await window destruction and record its completion time.
- Add failure handling for window creation, GLB loading, animation startup and destruction.

Three.js resource disposal is important because JavaScript garbage collection does not automatically release all GPU resources.

Reference: https://threejs.org/docs/pages/WebGLRenderer.html

### Example TypeScript structure

This is an architectural outline, not a complete drop-in implementation.

```ts
async function runAnimationSession() {
  const resources = createSessionResourceRegistry();

  try {
    const model = await loadGlb();
    resources.registerModel(model);

    await prepareRendererAndModel(model);

    for (const clip of selectAnimationClips(model, 4)) {
      await playClipToCompletion(clip);
    }
  } finally {
    stopAnimationLoop();
    stopActiveActions();
    removeSessionListeners();

    resources.disposeOwnedResources();
    renderer.dispose();

    await destroySessionWindow();
  }
}
```

The actual implementation must define resource ownership, asynchronous cancellation, renderer creation, and error handling. Do not dispose of resources shared with another active session.

---

## 8. Window Creation and Destruction Instrumentation

Use monotonic timestamps for durations. In browser code, `performance.now()` is appropriate for measuring intervals within the same performance clock.

Suggested milestones:

| Timestamp | Event |
|---|---|
| t0 | Window creation requested |
| t1 | Tauri window-created event received |
| t2 | React application ready |
| t3 | GLB load initiated |
| t4 | GLB parsing completed |
| t5 | Renderer and required resources prepared |
| t6 | First usable 3D frame rendered |
| t7 | First animation started |
| t8 | Last animation completed |
| t9 | Three.js cleanup started |
| t10 | Renderer/resource cleanup completed |
| t11 | Window destruction requested |
| t12 | Window destruction promise resolved |

Calculate:

- Window creation event: `t1 - t0`
- React readiness: `t2 - t0`
- GLB load and parse: `t4 - t3`
- Model preparation: `t5 - t4`
- Time to first usable frame: `t6 - t0`
- Time to first animation: `t7 - t0`
- Animation playback: `t8 - t7`
- Cleanup duration: `t10 - t9`
- Window destruction duration: `t12 - t11`
- Full session duration: `t12 - t0`

Also record total CPU time where available, GPU/frame metrics, process memory, and error counts.

Important: the first frame being submitted or a render function returning does not necessarily prove that the frame has been presented on the screen. Clearly document the first-frame measurement method and its limitations.

---

## 9. Benchmark Methodology

### Phase A: Establish a baseline

- Build using the actual Tauri production/release configuration.
- Use the real GLB and actual animation sequence.
- Disable development tooling and hot reload.
- Record OS build, CPU, RAM, GPU, GPU driver and WebView2 Runtime version.
- Record GLB file size, texture dimensions, compression formats, mesh counts and clip count.
- Run at least 30–100 sessions initially.
- Separate first application launch from warm repeated sessions.
- Record all milestone timestamps and failures.

### Phase B: Test tail latency

For p95 and p99, run a larger sample, ideally thousands of representative sessions when practical.

Report:

- Sample count.
- Cold versus warm classification.
- Percentile method.
- p50, p95, p99 and maximum.
- Confidence limitations for small samples.
- Any failed or timed-out runs.

Do not remove slow sessions unless there is a documented, reproducible reason to exclude them. Report failures separately rather than silently discarding them.

### Phase C: Test repeated-session stability

Run a sustained sequence of sessions to identify:

- Memory growth.
- WebGL context loss.
- Increasing GLB load times.
- Renderer disposal problems.
- Windows that fail to close.
- Animation timing errors.
- GPU driver or WebView2 failures.
- Resource leaks and unhandled promise rejections.

Capture memory at consistent lifecycle points, for example immediately after each session's cleanup and destruction. Compare equivalent states, not arbitrary points during model loading.

### Phase D: Compare architectures

Compare two implementations using the same assets and hardware:

**Architecture A:** Create a new window and WebView2 for each session, load the GLB, play animations, clean up, and destroy the window.

**Architecture B:** Keep one hidden WebView2 alive between sessions, retain the loaded GLB and renderer when safe, reveal the window when needed, play animations, then hide it again.

Measure latency, memory retention, frame performance, failure rate and recovery behavior.

Architecture B is not automatically superior if the retained renderer consumes too much memory or causes GPU resource pressure. Decide from measurements.

---

## 10. Recommended Architecture for This Application

### Initial recommendation: recreate the window per session, optimize the asset pipeline

Given the explicit requirement to destroy each window after 3–4 animations, implement Architecture A first.

Priorities:

1. Keep all four animation clips in one GLB when practical.
2. Load the model once per session.
3. Reuse the loaded scene and animation mixer for all clips.
4. Avoid repeated renderer or scene construction between clips.
5. Prepare the model before starting the first animation.
6. Stop loops and dispose of resources deterministically.
7. Instrument all lifecycle milestones.
8. Establish p50/p95/p99 from real release-build runs.
9. Compare a persistent hidden-window variant if startup latency exceeds the agreed target.

### When to use a persistent hidden WebView2

Consider retaining the window if measured startup or model loading dominates the user experience.

A persistent window may retain:

- The initialized WebView2.
- React runtime and application state.
- The loaded GLB scene.
- Geometry and textures.
- The renderer and shader state.

This can avoid repeated initialization, but it keeps memory and GPU resources allocated between sessions. Implement a cleanup/eviction policy if the model or renderer should not remain resident indefinitely.

Microsoft recommends avoiding unnecessary WebView2 instances and evaluating reuse when it fits the application architecture:

https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/performance

---

## 11. Required Deliverables from the Coding Agents

The implementation and benchmark task is complete only when the following are supplied:

- [ ] Production benchmark harness.
- [ ] Lifecycle instrumentation.
- [ ] GLB asset analysis summary.
- [ ] Session success/failure counts.
- [ ] p50/p95/p99/max tables with sample counts.
- [ ] Cold-start and warm-session results.
- [ ] Frame-time and dropped-frame measurements.
- [ ] Memory measurements across repeated sessions.
- [ ] Cleanup and WebGL context-loss checks.
- [ ] Comparison against the provisional targets.
- [ ] Architecture recommendation based on observed results.
- [ ] Reproducible steps for running the benchmark on another Windows machine.

Do not report estimated numbers as measured performance. If a metric cannot be captured reliably, label it unavailable and document the limitation.

---

## 12. Final Recommendation

Start by optimizing the GLB and implementing deterministic session cleanup. Measure the production build before making a more complex architectural change.

The primary performance metric is **time to first usable animation**, with p95 as the primary user-experience tail metric and p99 as a diagnostic measure once the sample size is large enough.

The initial medium scenario estimates approximately 2.45 seconds to the first animation and 10.53 seconds for a four-clip session. These are planning assumptions only. Actual p50, p95, p99 and maximum values must come from instrumented production-build runs on representative hardware.

The 100-session daily workload is not inherently problematic. The deciding factors are model preparation latency, frame pacing, GPU memory usage and reliable cleanup between sessions.
