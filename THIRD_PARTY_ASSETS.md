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

## Note on Vite / Tailwind scanning

Do not let Tailwind or Vite scan large local `.glb` files. `src/App.css` uses `@import "tailwindcss" source("../src")`, and `vite.config.ts` ignores `**/*.glb` and `**/Docs/asserts/**` in the watcher.
