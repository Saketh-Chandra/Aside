import { useEffect, useState } from "react";
import { Button } from "@/components/ui/button";
import {
  installAsideSkill,
  loadSkillStatus,
  type HarnessId,
  type SkillStatus,
} from "./ipc";
import { messageOf } from "./errors";

const HARNESS_LABEL: Record<HarnessId, string> = {
  cursor: "Cursor",
  claude: "Claude Code",
  codex: "Codex",
};

export function SkillSection({
  onNotice,
  onError,
}: {
  onNotice: (message: string | null) => void;
  onError: (message: string | null) => void;
}) {
  const [statuses, setStatuses] = useState<SkillStatus[]>([]);
  const [busyHarness, setBusyHarness] = useState<HarnessId | null>(null);

  useEffect(() => {
    void loadSkillStatus()
      .then(setStatuses)
      .catch((error) => onError(messageOf(error)));
  }, [onError]);

  async function onInstall(harness: HarnessId) {
    setBusyHarness(harness);
    onError(null);
    onNotice(null);
    try {
      const updated = await installAsideSkill(harness);
      setStatuses((current) =>
        current.map((item) => (item.harness === updated.harness ? updated : item)),
      );
      onNotice(`Installed the aside skill for ${HARNESS_LABEL[harness]}.`);
    } catch (error) {
      onError(messageOf(error));
    } finally {
      setBusyHarness(null);
    }
  }

  return (
    <section className="space-y-3">
      <div className="space-y-1">
        <h2 className="text-sm font-medium">Agent skill</h2>
        <p className="text-sm text-muted-foreground">
          Install the aside skill into a local AI harness so it can manage Characters, Reminders, and settings through the aside command.
        </p>
      </div>
      {statuses.length > 0 ? (
        <ul className="space-y-2">
          {statuses.map((status) => (
            <li
              key={status.harness}
              className="flex items-start justify-between gap-3 rounded-2xl border border-border bg-card px-4 py-3 text-sm"
            >
              <div className="min-w-0">
                <p>
                  {HARNESS_LABEL[status.harness]}{" "}
                  <span className="text-xs text-muted-foreground">
                    · {status.installed ? "Installed" : "Not installed"}
                  </span>
                </p>
                <p className="mt-1 truncate text-xs text-muted-foreground">{status.path}</p>
              </div>
              <Button
                size="xs"
                variant="outline"
                disabled={busyHarness !== null}
                onClick={() => void onInstall(status.harness)}
              >
                {busyHarness === status.harness
                  ? "Installing"
                  : status.installed
                    ? "Update"
                    : "Install"}
              </Button>
            </li>
          ))}
        </ul>
      ) : null}
    </section>
  );
}
