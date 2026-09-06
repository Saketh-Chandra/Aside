import { describe, expect, test } from "bun:test";
import {
  BUILTIN_PACKAGE_ID,
  DEVELOPMENT_PACKAGE_ID,
  isLoadablePackage,
} from "./loadPackage";

describe("loadable packages", () => {
  test("Fox is always loadable", () => {
    expect(isLoadablePackage(BUILTIN_PACKAGE_ID)).toBe(true);
  });

  test("unknown ids are not loadable", () => {
    expect(isLoadablePackage("unknown")).toBe(false);
  });

  test("Spider-Man is only loadable when development Packages are enabled", () => {
    const allowed = isLoadablePackage(DEVELOPMENT_PACKAGE_ID);
    const debug =
      import.meta.env.DEV === true ||
      import.meta.env.TAURI_ENV_DEBUG === "true";
    expect(allowed).toBe(debug);
  });
});
