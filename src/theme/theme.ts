import { useEffect, useState } from "react";
import { emit, listen } from "@tauri-apps/api/event";

export type ThemePreference = "system" | "light" | "dark";
export type ResolvedTheme = "light" | "dark";

const STORAGE_KEY = "aside.theme";
const THEME_EVENT = "theme://changed";

export function parseThemePreference(value: string | null): ThemePreference {
  if (value === "light" || value === "dark" || value === "system") {
    return value;
  }
  return "system";
}

export function readThemePreference(): ThemePreference {
  try {
    return parseThemePreference(window.localStorage.getItem(STORAGE_KEY));
  } catch {
    return "system";
  }
}

export function resolveTheme(
  preference: ThemePreference,
  systemPrefersDark: boolean,
): ResolvedTheme {
  if (preference === "light" || preference === "dark") {
    return preference;
  }
  return systemPrefersDark ? "dark" : "light";
}

function systemPrefersDark(): boolean {
  if (typeof window === "undefined" || typeof window.matchMedia !== "function") {
    return false;
  }
  return window.matchMedia("(prefers-color-scheme: dark)").matches;
}

export function applyTheme(preference: ThemePreference): ResolvedTheme {
  const resolved = resolveTheme(preference, systemPrefersDark());
  const root = document.documentElement;
  root.classList.toggle("dark", resolved === "dark");
  root.dataset.theme = resolved;
  root.dataset.themePreference = preference;
  root.style.colorScheme = resolved;
  return resolved;
}

export function persistAndBroadcastTheme(preference: ThemePreference): ResolvedTheme {
  try {
    window.localStorage.setItem(STORAGE_KEY, preference);
  } catch {
    // Ignore storage failures in restricted contexts.
  }
  const resolved = applyTheme(preference);
  void emit(THEME_EVENT, preference).catch(() => {
    // Non-Tauri environments (e.g. Vite preview / tests) skip IPC broadcast.
  });
  return resolved;
}

export function initTheme(): () => void {
  let current = readThemePreference();
  applyTheme(current);

  const media =
    typeof window !== "undefined" && typeof window.matchMedia === "function"
      ? window.matchMedia("(prefers-color-scheme: dark)")
      : null;

  const onMediaChange = () => {
    if (current === "system") {
      applyTheme("system");
    }
  };
  media?.addEventListener?.("change", onMediaChange);

  const onStorage = (event: StorageEvent) => {
    if (event.key === STORAGE_KEY) {
      current = parseThemePreference(event.newValue);
      applyTheme(current);
    }
  };
  window.addEventListener("storage", onStorage);

  let unlisten: (() => void) | undefined;
  let cleaned = false;
  void listen<string>(THEME_EVENT, (event) => {
    current = parseThemePreference(typeof event.payload === "string" ? event.payload : null);
    applyTheme(current);
  })
    .then((fn) => {
      if (cleaned) {
        fn();
        return;
      }
      unlisten = fn;
    })
    .catch(() => {
      // Ignore outside Tauri runtime.
    });

  return () => {
    cleaned = true;
    media?.removeEventListener?.("change", onMediaChange);
    window.removeEventListener("storage", onStorage);
    unlisten?.();
  };
}

export function useTheme() {
  const [preference, setPreference] = useState<ThemePreference>(() => readThemePreference());
  const [resolved, setResolved] = useState<ResolvedTheme>(() =>
    resolveTheme(readThemePreference(), systemPrefersDark()),
  );

  useEffect(() => {
    const media =
      typeof window !== "undefined" && typeof window.matchMedia === "function"
        ? window.matchMedia("(prefers-color-scheme: dark)")
        : null;

    const sync = (next: ThemePreference) => {
      setPreference(next);
      setResolved(applyTheme(next));
    };

    const onMediaChange = () => {
      const current = readThemePreference();
      if (current === "system") {
        setResolved(applyTheme("system"));
      }
    };
    media?.addEventListener?.("change", onMediaChange);

    let unlisten: (() => void) | undefined;
    let cleaned = false;
    void listen<string>(THEME_EVENT, (event) => {
      sync(parseThemePreference(typeof event.payload === "string" ? event.payload : null));
    })
      .then((fn) => {
        if (cleaned) {
          fn();
          return;
        }
        unlisten = fn;
      })
      .catch(() => {});

    return () => {
      cleaned = true;
      media?.removeEventListener?.("change", onMediaChange);
      unlisten?.();
    };
  }, []);

  function setTheme(next: ThemePreference) {
    setPreference(next);
    setResolved(persistAndBroadcastTheme(next));
  }

  return { preference, resolved, setTheme };
}
