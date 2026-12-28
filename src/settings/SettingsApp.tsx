import { useEffect, useMemo, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { Button } from "@/components/ui/button";
import {
  loadSettings,
  loadTimerSnapshot,
  loadCharacterInventory,
  loadRecentVisits,
  reportSettingsReady,
  saveSettings,
  exportDiagnosticLog,
  openAlphaNotes,
  type RecentVisit,
} from "./ipc";
import { CharactersSection } from "./CharactersSection";
import { LineCatalogSection } from "./LineCatalogSection";
import { PersonalRemindersSection } from "./PersonalRemindersSection";
import { CliSetupSection } from "./CliSetupSection";
import { SkillSection } from "./SkillSection";
import { timerSnapshotSchema, type TimerSnapshot } from "./schema";
import { characterInventorySchema, type CharacterInventory } from "./characters";
import { messageOf } from "./errors";

type Page = "settings" | "reminders" | "visits" | "cli";

type FormState = {
  workMinutes: string;
  breakMinutes: string;
  snoozeMinutes: string;
  randomEnabled: boolean;
  randomActiveStart: string;
  randomActiveEnd: string;
  randomIntervalMin: string;
  randomIntervalMax: string;
  randomDailyCap: string;
  randomCooldown: string;
  waterEnabled: boolean;
  waterMinutes: string;
  breakEnabled: boolean;
  breakActiveMinutes: string;
  awayMinutes: string;
};

const emptyForm: FormState = {
  workMinutes: "25",
  breakMinutes: "5",
  snoozeMinutes: "60",
  randomEnabled: true,
  randomActiveStart: "09:00",
  randomActiveEnd: "18:00",
  randomIntervalMin: "25",
  randomIntervalMax: "55",
  randomDailyCap: "6",
  randomCooldown: "20",
  waterEnabled: true,
  waterMinutes: "60",
  breakEnabled: true,
  breakActiveMinutes: "50",
  awayMinutes: "5",
};

const TRIGGER_KIND: Record<string, string> = {
  "tray.test": "Make an appearance",
  "pomodoro.work_completed": "Work completed",
  "pomodoro.break_completed": "Break completed",
  "random.appearance": "Random schedule",
  "reminder.water": "Water",
  "reminder.take_break": "Take-a-break",
  "reminder.personal": "Personal reminder",
};

const OUTCOME_LABEL: Record<RecentVisit["outcome"], string> = {
  presented: "Presented",
  missed: "Missed",
  dropped: "Dropped",
  merged: "Merged",
  silenced: "Silenced",
  replaced: "Replaced",
};

export function SettingsApp() {
  const [page, setPage] = useState<Page>("settings");
  const [form, setForm] = useState<FormState>(emptyForm);
  const [saved, setSaved] = useState<FormState>(emptyForm);
  const [snapshot, setSnapshot] = useState<TimerSnapshot | null>(null);
  const [inventory, setInventory] = useState<CharacterInventory | null>(null);
  const [visits, setVisits] = useState<RecentVisit[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);

  const dirty = useMemo(() => JSON.stringify(form) !== JSON.stringify(saved), [form, saved]);

  useEffect(() => {
    let cancelled = false;

    async function load() {
      try {
        const [settings, status, characters] = await Promise.all([
          loadSettings(),
          loadTimerSnapshot(),
          loadCharacterInventory(),
        ]);
        if (cancelled) {
          return;
        }
        const next = formFromSettings(settings);
        setForm(next);
        setSaved(next);
        setSnapshot(status);
        setInventory(characters);
      } catch (loadError) {
        if (!cancelled) {
          setError(messageOf(loadError));
        }
      } finally {
        if (!cancelled) {
          try {
            await reportSettingsReady();
          } catch (readyError) {
            console.error("Failed to signal settings ready.", readyError);
          }
        }
      }
    }

    void load();
    return () => {
      cancelled = true;
    };
  }, []);

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    let cleaned = false;

    void listen("pomodoro://status", (event) => {
      const parsed = timerSnapshotSchema.safeParse(event.payload);
      if (parsed.success) {
        setSnapshot(parsed.data);
      }
    }).then((fn) => {
      if (cleaned) {
        fn();
        return;
      }
      unlisten = fn;
    });

    let unlistenCharacters: (() => void) | undefined;
    void listen("characters://inventory", (event) => {
      const parsed = characterInventorySchema.safeParse(event.payload);
      if (parsed.success) {
        setInventory(parsed.data);
      }
    }).then((fn) => {
      if (cleaned) {
        fn();
        return;
      }
      unlistenCharacters = fn;
    });

    return () => {
      cleaned = true;
      unlisten?.();
      unlistenCharacters?.();
    };
  }, []);

  useEffect(() => {
    if (page !== "visits") {
      return;
    }
    void loadRecentVisits()
      .then(setVisits)
      .catch((loadError) => setError(messageOf(loadError)));
  }, [page]);

  async function onSave() {
    setSaving(true);
    setError(null);
    setNotice(null);
    try {
      const settings = await saveSettings({
        workMinutes: parseInteger(form.workMinutes, "Work"),
        breakMinutes: parseInteger(form.breakMinutes, "Break"),
        snoozeMinutes: parseInteger(form.snoozeMinutes, "Snooze appearances"),
        randomEnabled: form.randomEnabled,
        randomActiveStartMinutes: parseTime(form.randomActiveStart, "Active hours start"),
        randomActiveEndMinutes: parseTime(form.randomActiveEnd, "Active hours end"),
        randomIntervalMinMinutes: parseInteger(form.randomIntervalMin, "Interval minimum"),
        randomIntervalMaxMinutes: parseInteger(form.randomIntervalMax, "Interval maximum"),
        randomDailyCap: parseInteger(form.randomDailyCap, "Daily cap"),
        randomCooldownMinutes: parseInteger(form.randomCooldown, "Send away cooldown"),
        waterEnabled: form.waterEnabled,
        waterMinutes: parseInteger(form.waterMinutes, "Water"),
        breakEnabled: form.breakEnabled,
        breakActiveMinutes: parseInteger(form.breakActiveMinutes, "Take-a-break"),
        awayMinutes: parseInteger(form.awayMinutes, "Away"),
      });
      const next = formFromSettings(settings);
      setForm(next);
      setSaved(next);
      setNotice("Saved. Timer durations apply the next time you start.");
    } catch (saveError) {
      setError(messageOf(saveError));
    } finally {
      setSaving(false);
    }
  }

  async function onExportLog() {
    setError(null);
    setNotice(null);
    try {
      await exportDiagnosticLog();
      setNotice("Diagnostic log exported.");
    } catch (exportError) {
      setError(messageOf(exportError));
    }
  }

  async function onOpenNotes() {
    setError(null);
    try {
      await openAlphaNotes();
    } catch (notesError) {
      setError(messageOf(notesError));
    }
  }

  return (
    <main className="flex h-full bg-background text-foreground">
      <nav className="flex w-40 shrink-0 flex-col gap-1 border-r border-border px-3 py-6">
        <p className="px-2 pb-3 text-xs tracking-[0.2em] text-muted-foreground uppercase">
          Aside
        </p>
        <NavButton current={page} id="settings" onSelect={setPage}>
          Settings
        </NavButton>
        <NavButton current={page} id="reminders" onSelect={setPage}>
          Reminders
        </NavButton>
        <NavButton current={page} id="visits" onSelect={setPage}>
          Recent visits
        </NavButton>
        <NavButton current={page} id="cli" onSelect={setPage}>
          CLI & skills
        </NavButton>
      </nav>

      <div className="flex min-w-0 flex-1 flex-col">
        <div className="min-h-0 flex-1 space-y-5 overflow-auto px-6 pt-6 pb-4">
          {page === "settings" ? (
            <>
              <header className="space-y-1">
                <h1 className="text-xl font-medium">Settings</h1>
                <p className="text-sm text-muted-foreground">
                  Timer durations apply to the next Start. Random visits skip Work and never queue.
                </p>
              </header>

              <CharactersSection
                inventory={inventory}
                onInventory={setInventory}
                onNotice={setNotice}
                onError={setError}
              />

              <LineCatalogSection onError={setError} onNotice={setNotice} />

              <section className="space-y-4">
                <Field
                  label="Work (minutes)"
                  value={form.workMinutes}
                  min={1}
                  max={180}
                  onChange={(workMinutes) => setForm((current) => ({ ...current, workMinutes }))}
                />
                <Field
                  label="Break (minutes)"
                  value={form.breakMinutes}
                  min={1}
                  max={180}
                  onChange={(breakMinutes) => setForm((current) => ({ ...current, breakMinutes }))}
                />
                <Field
                  label="Snooze appearances (minutes)"
                  value={form.snoozeMinutes}
                  min={5}
                  max={480}
                  onChange={(snoozeMinutes) => setForm((current) => ({ ...current, snoozeMinutes }))}
                />
              </section>

              <section className="space-y-4">
                <label className="flex items-center gap-2 text-sm">
                  <input
                    type="checkbox"
                    checked={form.randomEnabled}
                    onChange={(event) =>
                      setForm((current) => ({ ...current, randomEnabled: event.target.checked }))
                    }
                  />
                  Random appearances
                </label>
                <TimeField
                  label="Active hours start"
                  value={form.randomActiveStart}
                  onChange={(randomActiveStart) =>
                    setForm((current) => ({ ...current, randomActiveStart }))
                  }
                />
                <TimeField
                  label="Active hours end"
                  value={form.randomActiveEnd}
                  onChange={(randomActiveEnd) =>
                    setForm((current) => ({ ...current, randomActiveEnd }))
                  }
                />
                <Field
                  label="Interval minimum (minutes)"
                  value={form.randomIntervalMin}
                  min={1}
                  max={180}
                  onChange={(randomIntervalMin) =>
                    setForm((current) => ({ ...current, randomIntervalMin }))
                  }
                />
                <Field
                  label="Interval maximum (minutes)"
                  value={form.randomIntervalMax}
                  min={1}
                  max={180}
                  onChange={(randomIntervalMax) =>
                    setForm((current) => ({ ...current, randomIntervalMax }))
                  }
                />
                <Field
                  label="Daily cap"
                  value={form.randomDailyCap}
                  min={1}
                  max={24}
                  onChange={(randomDailyCap) => setForm((current) => ({ ...current, randomDailyCap }))}
                />
                <Field
                  label="Send away cooldown (minutes)"
                  value={form.randomCooldown}
                  min={1}
                  max={480}
                  onChange={(randomCooldown) => setForm((current) => ({ ...current, randomCooldown }))}
                />
              </section>

              {snapshot ? <StatusCard snapshot={snapshot} /> : null}

              <section className="flex flex-wrap gap-2">
                <Button variant="outline" onClick={() => void onExportLog()}>
                  Export diagnostic log
                </Button>
                <Button variant="outline" onClick={() => void onOpenNotes()}>
                  Alpha notes
                </Button>
              </section>
            </>
          ) : null}

          {page === "reminders" ? (
            <>
              <header className="space-y-1">
                <h1 className="text-xl font-medium">Reminders</h1>
                <p className="text-sm text-muted-foreground">
                  Water waits while you are Away, then plays one visit when you are back. Take-a-break treats Away as a break and restarts its count. A long video or a meeting without typing counts as Away.
                </p>
              </header>
              <section className="space-y-4">
                <label className="flex items-center gap-2 text-sm">
                  <input
                    type="checkbox"
                    checked={form.waterEnabled}
                    onChange={(event) =>
                      setForm((current) => ({ ...current, waterEnabled: event.target.checked }))
                    }
                  />
                  Water
                </label>
                <Field
                  label="Water (minutes)"
                  value={form.waterMinutes}
                  min={1}
                  max={180}
                  onChange={(waterMinutes) => setForm((current) => ({ ...current, waterMinutes }))}
                />
                <label className="flex items-center gap-2 text-sm">
                  <input
                    type="checkbox"
                    checked={form.breakEnabled}
                    onChange={(event) =>
                      setForm((current) => ({ ...current, breakEnabled: event.target.checked }))
                    }
                  />
                  Take-a-break
                </label>
                <Field
                  label="Take-a-break active minutes"
                  value={form.breakActiveMinutes}
                  min={1}
                  max={180}
                  onChange={(breakActiveMinutes) =>
                    setForm((current) => ({ ...current, breakActiveMinutes }))
                  }
                />
                <Field
                  label="Away (minutes)"
                  value={form.awayMinutes}
                  min={1}
                  max={180}
                  onChange={(awayMinutes) => setForm((current) => ({ ...current, awayMinutes }))}
                />
              </section>
              <PersonalRemindersSection onError={setError} />
            </>
          ) : null}

          {page === "visits" ? (
            <>
              <header className="space-y-1">
                <h1 className="text-xl font-medium">Recent visits</h1>
                <p className="text-sm text-muted-foreground">
                  The last seven days of Triggers and their Visit outcomes, kept on this computer.
                </p>
              </header>
              {visits.length === 0 ? (
                <p className="text-sm text-muted-foreground">No Recent visits yet.</p>
              ) : (
                <ul className="space-y-2">
                  {visits.map((visit, index) => (
                    <li
                      key={`${visit.atUtcMs}-${visit.trigger}-${visit.outcome}-${index}`}
                      className="rounded-2xl border border-border bg-card px-4 py-3 text-sm"
                    >
                      <p>
                        {formatVisitTime(visit.atUtcMs)} · {visit.label ?? TRIGGER_KIND[visit.trigger] ?? visit.trigger}
                      </p>
                      <p className="mt-1 text-muted-foreground">
                        {OUTCOME_LABEL[visit.outcome]} · {visit.reason}
                      </p>
                    </li>
                  ))}
                </ul>
              )}
            </>
          ) : null}

          {page === "cli" ? (
            <>
              <header className="space-y-1">
                <h1 className="text-xl font-medium">CLI & skills</h1>
                <p className="text-sm text-muted-foreground">
                  Set up the local aside command and install the skill into your AI harnesses. Changes apply right away.
                </p>
              </header>
              <CliSetupSection onNotice={setNotice} onError={setError} />
              <SkillSection onNotice={setNotice} onError={setError} />
            </>
          ) : null}

          {error ? <p className="text-sm whitespace-pre-line text-destructive">{error}</p> : null}
          {notice ? <p className="text-sm text-muted-foreground">{notice}</p> : null}
        </div>

        {page === "settings" || page === "reminders" ? (
          <div className="flex shrink-0 items-center justify-end border-t border-border px-6 py-3">
            <Button disabled={saving || !dirty} onClick={() => void onSave()}>
              {saving ? "Saving" : "Save"}
            </Button>
          </div>
        ) : null}
      </div>
    </main>
  );
}

function NavButton({
  current,
  id,
  onSelect,
  children,
}: {
  current: Page;
  id: Page;
  onSelect: (page: Page) => void;
  children: string;
}) {
  return (
    <Button
      variant={current === id ? "secondary" : "ghost"}
      className="justify-start"
      onClick={() => onSelect(id)}
    >
      {children}
    </Button>
  );
}

function StatusCard({ snapshot }: { snapshot: TimerSnapshot }) {
  const activeNote =
    snapshot.status === "running" || snapshot.status === "paused"
      ? `This ${snapshot.phase} interval is ${snapshot.durationMinutes} minutes.`
      : null;

  return (
    <section className="rounded-2xl border border-border bg-card px-4 py-3 text-sm">
      <p>{snapshot.label}</p>
      {snapshot.snoozed ? (
        <p className="mt-1 text-muted-foreground">Appearances are snoozed.</p>
      ) : null}
      {activeNote ? (
        <p className="mt-1 text-muted-foreground">{activeNote}</p>
      ) : null}
      {snapshot.randomEnabled ? (
        <p className="mt-1 text-muted-foreground">
          Random visits today: {snapshot.randomPresentedToday}/{snapshot.randomDailyCap}
        </p>
      ) : (
        <p className="mt-1 text-muted-foreground">Random appearances are off.</p>
      )}
    </section>
  );
}

function Field({
  label,
  value,
  min,
  max,
  onChange,
}: {
  label: string;
  value: string;
  min: number;
  max: number;
  onChange: (value: string) => void;
}) {
  return (
    <label className="flex flex-col gap-1.5 text-sm">
      <span>{label}</span>
      <input
        className="h-9 rounded-xl border border-input bg-input/30 px-3 outline-none focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50"
        type="number"
        inputMode="numeric"
        min={min}
        max={max}
        step={1}
        value={value}
        onChange={(event) => onChange(event.target.value)}
      />
    </label>
  );
}

function TimeField({
  label,
  value,
  onChange,
}: {
  label: string;
  value: string;
  onChange: (value: string) => void;
}) {
  return (
    <label className="flex flex-col gap-1.5 text-sm">
      <span>{label}</span>
      <input
        className="h-9 rounded-xl border border-input bg-input/30 px-3 outline-none focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50"
        type="time"
        value={value}
        onChange={(event) => onChange(event.target.value)}
      />
    </label>
  );
}

function formFromSettings(settings: {
  workMinutes: number;
  breakMinutes: number;
  snoozeMinutes: number;
  randomEnabled: boolean;
  randomActiveStartMinutes: number;
  randomActiveEndMinutes: number;
  randomIntervalMinMinutes: number;
  randomIntervalMaxMinutes: number;
  randomDailyCap: number;
  randomCooldownMinutes: number;
  waterEnabled: boolean;
  waterMinutes: number;
  breakEnabled: boolean;
  breakActiveMinutes: number;
  awayMinutes: number;
}): FormState {
  return {
    workMinutes: String(settings.workMinutes),
    breakMinutes: String(settings.breakMinutes),
    snoozeMinutes: String(settings.snoozeMinutes),
    randomEnabled: settings.randomEnabled,
    randomActiveStart: minutesToTime(settings.randomActiveStartMinutes),
    randomActiveEnd: minutesToTime(settings.randomActiveEndMinutes),
    randomIntervalMin: String(settings.randomIntervalMinMinutes),
    randomIntervalMax: String(settings.randomIntervalMaxMinutes),
    randomDailyCap: String(settings.randomDailyCap),
    randomCooldown: String(settings.randomCooldownMinutes),
    waterEnabled: settings.waterEnabled,
    waterMinutes: String(settings.waterMinutes),
    breakEnabled: settings.breakEnabled,
    breakActiveMinutes: String(settings.breakActiveMinutes),
    awayMinutes: String(settings.awayMinutes),
  };
}

function minutesToTime(minutes: number) {
  const hours = Math.floor(minutes / 60);
  const mins = minutes % 60;
  return `${String(hours).padStart(2, "0")}:${String(mins).padStart(2, "0")}`;
}

function parseTime(value: string, label: string) {
  const match = /^(\d{1,2}):(\d{2})$/.exec(value);
  if (!match) {
    throw new Error(`${label} must be a time.`);
  }
  const hours = Number(match[1]);
  const minutes = Number(match[2]);
  if (hours > 23 || minutes > 59) {
    throw new Error(`${label} must be a time.`);
  }
  return hours * 60 + minutes;
}

function parseInteger(value: string, label: string) {
  const parsed = Number(value);
  if (!Number.isInteger(parsed)) {
    throw new Error(`${label} must be a whole number.`);
  }
  return parsed;
}

function formatVisitTime(atUtcMs: number) {
  return new Date(atUtcMs).toLocaleString();
}
