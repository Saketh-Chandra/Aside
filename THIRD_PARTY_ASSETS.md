# Third-party assets

Record source, creator, license, attribution, and the date the license was last verified. Development-only assets are not part of the runtime's shipped build.

## Scout (Aside original)

- **Path:** `public/characters/scout/character.glb`
- **Role:** Built-in Character
- **Source:** `blender/scout.blend` (Scout Clean Matte, exported with Khronos glTF Blender I/O v5.3.43)
- **Credits:** Aside-owned original mesh, rig, materials, and Clips (`idle`, `walk`, `talk`, plus unused `leave`, `look_side`, `look_up`, `walk_2`)
- **License files:** `public/characters/scout/LICENSE.md` and `blender/LICENSE.md`
- **Package:** `public/characters/scout/`
- **Verified:** 2026-12-29
- **Distribution:** Ships with Aside. No third-party mesh. Contains one embedded roughness texture (`Scout_Roughness`).

Rubber Ducky was a superseded prototype Built-in Character and is not shipped.

## Fox — Khronos glTF sample

- **Path:** `public/characters/fox/Fox.glb`
- **Role:** Development-only Character Package (debug fixture; stripped from production builds in `vite.config.ts`)
- **Source:** https://github.com/KhronosGroup/glTF-Sample-Assets/tree/main/Models/Fox
- **Credits:**
  - Model: © 2014, PixelMannen — CC0 1.0 Universal
  - Rigging and animation: © 2014, tomkranis — CC BY 4.0 International
  - glTF conversion: © 2017, @AsoboStudio and @scurest — CC BY 4.0 International
- **License files:** `public/characters/fox/LICENSE.md`
- **Package:** `public/characters/fox/`
- **Verified:** 2026-09-06
- **Distribution:** Dev/test only today. CC BY 4.0 allows modification and redistribution with attribution and a summary of changes if bundled in a future release.

## UI fonts and icons

### Figtree Variable (`@fontsource-variable/figtree`)

- **Imported from:** `src/App.css` (`@import "@fontsource-variable/figtree";`)
- **Role:** Primary UI typeface
- **Version:** `5.3.0`
- **Source:** https://fontsource.org/fonts/figtree (upstream: https://github.com/erikdkennedy/figtree)
- **Credits:** Copyright 2022 The Figtree Project Authors
- **License:** SIL Open Font License 1.1 (`OFL-1.1`)
- **Verified:** 2026-12-30
- **Distribution:** Bundled into production UI builds.

### Hugeicons (`@hugeicons/react` and `@hugeicons/core-free-icons`)

- **Declared in:** `package.json`
- **Role:** UI icon set (free tier only)
- **Versions:** `@hugeicons/react` `1.1.10`, `@hugeicons/core-free-icons` `4.3.0`
- **Source:** https://hugeicons.com (https://github.com/hugeicons/hugeicons)
- **Credits:** Copyright (c) 2025 Hugeicons
- **License:** MIT License (`MIT`; `LICENSE.md` ships with `@hugeicons/react`; `@hugeicons/core-free-icons` declares `"license": "MIT"` in `package.json`)
- **Verified:** 2026-12-30
- **Distribution:** Bundled into production UI builds.

## Note on Vite / Tailwind scanning

Do not let Tailwind or Vite scan large local `.glb` files. `src/App.css` uses `@import "tailwindcss" source("../src")`, and `vite.config.ts` ignores `**/*.glb` and `**/Docs/asserts/**` in the watcher.
