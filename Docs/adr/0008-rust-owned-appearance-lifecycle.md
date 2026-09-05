---
status: accepted
date: 2026-09-05
---

# Rust owns Appearance lifecycle coordination

Aside will treat the Rust runtime as the authority for each Appearance while React and Three.js own its presentation. Rust maintains `Idle | Presenting | Cancelling`, assigns a unique Appearance ID, owns the tray and native overlay, and emits start and cancellation events. React validates event payloads with Zod, mirrors serializable presentation state in Zustand, keeps Three.js resources outside the store, and reports `completed | cancelled | failed` through typed Rust commands. Rust accepts terminal reports only for the active Appearance ID.

This boundary keeps tray dismissal and hidden-window behavior reliable when frontend loading or rendering fails or completes late. Making React authoritative would couple native lifecycle recovery to the WebView, while mirroring detailed presentation phases in Rust would duplicate state across the boundary. Using bidirectional events for terminal reports was also rejected in favor of typed commands.

## Consequences

- A Start request outside `Idle` is ignored. “Send away” transitions `Presenting` to `Cancelling` and is otherwise a no-op.
- Cancellation is immediate: React stops RAF, invalidates pending loads, and disposes temporary resources before reporting completion. Rust uses a bounded watchdog to force-hide an unresponsive overlay.
- Phase 1 Appearances are ambient and click-through. An interactive mode will be introduced only when a real interactive Scene requires it.
- Zod provides runtime validation, not a security boundary; Tauri capabilities and Rust-side validation remain authoritative.
