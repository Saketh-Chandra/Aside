# Contributing to Aside

Thanks for checking out Aside. Bug reports, docs improvements, Character Package tests, and focused pull requests are welcome.

## Before you open a PR

1. Check [CONTEXT.md](CONTEXT.md), [Docs/ASIDE_BRAND_CONTEXT.md](Docs/ASIDE_BRAND_CONTEXT.md), and [Docs/ASIDE_NAMING_SYSTEM.md](Docs/ASIDE_NAMING_SYSTEM.md) so UI copy, docs, and identifiers sound like a brief scene rather than a notification system:
   - Use **Appearance** (not *notification*, *popup*, *session*, or *overlay event*), **Character** (not *avatar*, *mascot*, or *pet*), **Package** (for the on-disk folder and Manifest), **Moment**, **Stage**, and **Built-in Character** (for Scout).
   - Prefer audience phrases like *"Make an appearance"*, *"Send them on their way"*, and *"A little aside"*; avoid exposing internal words like *renderer*, *WebView*, *IPC*, *daemon*, *event bus*, or *native overlay* in user-facing copy.
   - Keep code naming aligned (`AppearanceSession`, `SceneRunner`, `CharacterManifest`, `Trigger`, `Stage`, `Action`, `Clip`, `Presentation`). Never use `NotificationManager`, `PopupManager`, `EncounterRenderer`, or a specific character's name for generic types.
2. Read [Docs/DESIGN_LANGUAGE.md](Docs/DESIGN_LANGUAGE.md) before changing Settings, Onboarding, or Stage overlay UI.
3. Read [Docs/adr/](Docs/adr/) before changing lifecycle, timer, CLI, scheduling, or Package-format behavior.

## Development setup

Prerequisites:
- [Bun](https://bun.sh/)
- Stable [Rust](https://www.rust-lang.org/tools/install)
- [Tauri 2 prerequisites](https://v2.tauri.app/start/prerequisites/) for your OS

```bash
bun install
bun tauri dev
```

## Verification checklist

Run these before submitting a pull request:

```bash
bun run check
bun test
bun run build
cargo test --manifest-path src-tauri/Cargo.toml
```

When touching window chrome, the transparent overlay, startup behavior, or installers, also note which OS (Windows 11 / macOS) you verified manually and attach screenshots for UI changes.

## Character assets & licensing

- Do **not** commit copyrighted or trademarked third-party models (even if a third-party site labels them CC BY).
- Any third-party asset added to the repo must have its source, creator, license, attribution, and verification date recorded in [THIRD_PARTY_ASSETS.md](THIRD_PARTY_ASSETS.md).
- Production builds exclude development-only Characters (`public/characters/fox/`). Only Aside-owned assets or explicitly approved, properly attributed assets may ship in release builds.

## Pull requests

- Branch off `dev` with a descriptive name (`feat/...`, `fix/...`, `docs/...`, `chore/...`) and open pull requests against `dev`. Releases promote `dev` into `main`.
- Keep changes focused and describe any behavior or schema change in your PR description.
- Use [GitHub Issues](https://github.com/Saketh-Chandra/Aside/issues) to discuss larger changes, such as new Manifest Formats, CLI contracts, or OS-level packaging changes, before writing a lot of code.
