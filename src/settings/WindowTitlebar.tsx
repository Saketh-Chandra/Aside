import { useEffect, useState, type ReactNode } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { HugeiconsIcon } from "@hugeicons/react";
import {
  Cancel01Icon,
  MaximizeScreenIcon,
  MinusSignIcon,
  SquareIcon,
} from "@hugeicons/core-free-icons";
import { cn } from "@/lib/utils";

export function isMacPlatform(): boolean {
  if (typeof navigator === "undefined") {
    return false;
  }
  return /mac/i.test(navigator.platform || navigator.userAgent);
}

export function WindowTitlebar({
  title,
  section = "Settings",
  leading,
  showMaximize = true,
  inset = "default",
  onClose: customOnClose,
}: {
  title: string;
  section?: string;
  leading?: ReactNode;
  showMaximize?: boolean;
  inset?: "default" | "compact";
  onClose?: () => void;
}) {
  const mac = isMacPlatform();
  const [maximized, setMaximized] = useState(false);

  useEffect(() => {
    if (mac) {
      return;
    }
    let disposed = false;
    let unlisten: (() => void) | undefined;

    try {
      const win = getCurrentWindow();
      void win
        .isMaximized()
        .then((value) => {
          if (!disposed) {
            setMaximized(value);
          }
        })
        .catch(() => {});

      void win
        .onResized(() => {
          void win
            .isMaximized()
            .then((value) => {
              if (!disposed) {
                setMaximized(value);
              }
            })
            .catch(() => {});
        })
        .then((fn) => {
          if (disposed) {
            fn();
            return;
          }
          unlisten = fn;
        })
        .catch(() => {});
    } catch {
      // Non-Tauri browser preview.
    }

    return () => {
      disposed = true;
      unlisten?.();
    };
  }, [mac]);

  async function onMinimize() {
    try {
      await getCurrentWindow().minimize();
    } catch {
      // Ignore outside Tauri runtime.
    }
  }

  async function onToggleMaximize() {
    try {
      await getCurrentWindow().toggleMaximize();
    } catch {
      // Ignore outside Tauri runtime.
    }
  }

  async function onClose() {
    if (customOnClose) {
      customOnClose();
      return;
    }
    try {
      await getCurrentWindow().close();
    } catch {
      // Ignore outside Tauri runtime.
    }
  }

  return (
    <div
      data-tauri-drag-region
      className={cn(
        "flex h-[var(--titlebar-height)] shrink-0 items-center justify-between bg-background select-none",
        inset === "compact"
          ? mac
            ? "px-6"
            : "pl-6 pr-0"
          : mac
            ? "px-8"
            : "pl-8 pr-0",
      )}
    >
      <div
        data-tauri-drag-region
        className={cn(
          "flex min-w-0 flex-1 items-center gap-2 text-[0.8125rem]",
          mac && "pl-[var(--window-controls-left)]",
        )}
      >
        {leading}
        <span
          data-tauri-drag-region
          className="font-medium text-muted-foreground"
        >
          {section}
        </span>
        <span
          aria-hidden="true"
          data-tauri-drag-region
          className="text-muted-foreground/50"
        >
          /
        </span>
        <span
          data-tauri-drag-region
          className="truncate font-semibold text-foreground"
        >
          {title}
        </span>
      </div>

      {!mac ? (
        <div className="flex h-full shrink-0 items-center">
          <button
            type="button"
            aria-label="Minimize window"
            onClick={() => void onMinimize()}
            className="flex h-full w-11 cursor-pointer items-center justify-center text-muted-foreground transition-colors outline-none hover:bg-muted/70 hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset"
          >
            <HugeiconsIcon icon={MinusSignIcon} className="size-3.5" strokeWidth={1.8} />
          </button>
          {showMaximize ? (
            <button
              type="button"
              aria-label={maximized ? "Restore window" : "Maximize window"}
              onClick={() => void onToggleMaximize()}
              className="flex h-full w-11 cursor-pointer items-center justify-center text-muted-foreground transition-colors outline-none hover:bg-muted/70 hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset"
            >
              <HugeiconsIcon
                icon={maximized ? MaximizeScreenIcon : SquareIcon}
                className="size-3"
                strokeWidth={1.8}
              />
            </button>
          ) : null}
          <button
            type="button"
            aria-label="Close window"
            onClick={() => void onClose()}
            className="flex h-full w-11 cursor-pointer items-center justify-center text-muted-foreground transition-colors outline-none hover:bg-[#c42b1c] hover:text-white focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset"
          >
            <HugeiconsIcon icon={Cancel01Icon} className="size-3.5" strokeWidth={1.8} />
          </button>
        </div>
      ) : null}
    </div>
  );
}
