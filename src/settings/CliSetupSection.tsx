import { useEffect, useState } from "react";
import { HugeiconsIcon } from "@hugeicons/react";
import { CommandLineIcon } from "@hugeicons/core-free-icons";
import { Button } from "@/components/ui/button";
import { Badge } from "@/components/ui/badge";
import { SettingsCard, SettingsRow } from "@/components/ui/settings-primitives";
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
    <SettingsCard
      title="Aside command"
      description="Link the aside command onto your PATH so scripts and agents can reach Aside."
    >
      {status ? (
        <SettingsRow
          title="aside CLI"
          description={status.detail}
          control={
            <>
              <Badge variant={status.installed ? "success" : "neutral"} dot>
                {status.installed ? "Installed" : "Not installed"}
              </Badge>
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
            </>
          }
          extra={
            status.targetPath ? (
              <div className="flex items-center gap-2 rounded-[var(--control-radius)] border border-border bg-muted/40 px-2.5 py-1.5">
                <HugeiconsIcon
                  icon={CommandLineIcon}
                  className="size-3.5 shrink-0 text-muted-foreground"
                  strokeWidth={1.8}
                />
                <code className="truncate font-mono text-[0.6875rem] text-muted-foreground">
                  {status.targetPath}
                </code>
              </div>
            ) : null
          }
        />
      ) : (
        <div className="px-4 py-3 text-xs text-muted-foreground">Checking status…</div>
      )}
    </SettingsCard>
  );
}
