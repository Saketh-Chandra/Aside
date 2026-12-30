## Summary

- What changed and why?

## Type of change

- [ ] Bug fix
- [ ] Feature
- [ ] UI/UX polish
- [ ] Docs / repo hygiene / CI
- [ ] Character Package / Manifest Format

## Checklist

- [ ] Copy and identifiers match [CONTEXT.md](CONTEXT.md), [ASIDE_BRAND_CONTEXT.md](Docs/ASIDE_BRAND_CONTEXT.md), and [ASIDE_NAMING_SYSTEM.md](Docs/ASIDE_NAMING_SYSTEM.md) (Appearance, Character, Package, Moment, Stage, Built-in Character — no internal jargon in UI copy).
- [ ] Any third-party assets are properly licensed and recorded in [THIRD_PARTY_ASSETS.md](THIRD_PARTY_ASSETS.md).
- [ ] Verified locally:
  - [ ] `bun run check`
  - [ ] `bun test`
  - [ ] `bun run build`
  - [ ] `cargo test --manifest-path src-tauri/Cargo.toml`
- [ ] Manual OS verification noted below (if touching overlay, window chrome, startup, or installers).

## Screenshots / Verification Notes

_Add before/after screenshots for UI changes and note which OS you tested on (Windows 11 / macOS)._
