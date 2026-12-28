import { useEffect, useState } from "react";
import { Button } from "@/components/ui/button";
import { Badge } from "@/components/ui/badge";
import { SettingsCard, SettingsRow } from "@/components/ui/settings-primitives";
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
    <SettingsCard
      title="Agent skill"
      description="Install the aside skill into a local AI harness so it can manage characters, reminders, and schedules."
    >
      {statuses.length > 0 ? (
        statuses.map((status) => (
          <SettingsRow
            key={status.harness}
            title={HARNESS_LABEL[status.harness]}
            description={status.path}
            descriptionTitle={status.path}
            descriptionClassName="truncate font-mono text-[0.6875rem] leading-4"
            control={
              <>
                <Badge variant={status.installed ? "success" : "neutral"} dot>
                  {status.installed ? "Installed" : "Not installed"}
                </Badge>
                <Button
                  size="xs"
                  variant="outline"
                  className="min-w-[4.75rem]"
                  disabled={busyHarness === status.harness}
                  onClick={() => void onInstall(status.harness)}
                >
                  {busyHarness === status.harness
                    ? "Installing…"
                    : status.installed
                      ? "Update"
                      : "Install"}
                </Button>
              </>
            }
          />
        ))
      ) : (
        <div className="px-4 py-3 text-xs text-muted-foreground">
          Checking installed harnesses…
        </div>
      )}
    </SettingsCard>
  );
}
