import { useEffect, useState } from "react";
import { Button } from "@/components/ui/button";
import { installAsideCli, loadCliStatus, type CliStatus } from "./ipc";
import { messageOf } from "./errors";

export function CliSetupSection({
  onNotice,
  onError,
}: {
  onNotice: (message: string | null) => void;
  onError: (message: string | null) => void;
}) {
  const [status, setStatus] = useState<CliStatus | null>(null);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    void loadCliStatus()
      .then(setStatus)
      .catch((error) => onError(messageOf(error)));
  }, [onError]);

  async function onSetup() {
    setBusy(true);
    onError(null);
    onNotice(null);
    try {
      const updated = await installAsideCli();
      setStatus(updated);
      onNotice(
        updated.platform === "macos"
          ? "Linked the aside command at /usr/local/bin/aside."
          : "Set up the aside command. Open a new terminal to use it.",
      );
    } catch (error) {
      onError(messageOf(error));
    } finally {
      setBusy(false);
    }
  }

  return (
    <section className="space-y-3">
      <div className="space-y-1">
        <h2 className="text-sm font-medium">Aside command</h2>
        <p className="text-sm text-muted-foreground">
          Put the aside command on your PATH so terminals and AI agents can control Aside without clicking through Settings.
        </p>
      </div>
      {status ? (
        <div className="flex items-start justify-between gap-3 rounded-2xl border border-border bg-card px-4 py-3 text-sm">
          <div className="min-w-0">
            <p>
              aside{" "}
              <span className="text-xs text-muted-foreground">
                · {status.installed ? "Installed" : "Not installed"}
              </span>
            </p>
            {status.targetPath ? (
              <p className="mt-1 truncate text-xs text-muted-foreground">{status.targetPath}</p>
            ) : null}
            <p className="mt-1 text-xs text-muted-foreground">{status.detail}</p>
          </div>
          {status.platform !== "other" ? (
            <Button
              size="xs"
              variant="outline"
              disabled={busy}
              onClick={() => void onSetup()}
            >
              {busy ? "Setting up" : status.installed ? "Update" : "Set up"}
            </Button>
          ) : null}
        </div>
      ) : null}
    </section>
  );
}
