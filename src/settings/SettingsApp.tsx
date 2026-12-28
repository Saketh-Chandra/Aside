import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { HugeiconsIcon, type IconSvgElement } from "@hugeicons/react";
import {
  BellIcon,
  BookOpen01Icon,
  Clock01Icon,
  CommandLineIcon,
  Download01Icon,
  HistoryIcon,
  LaptopIcon,
  Message01Icon,
  Moon01Icon,
  PlayIcon,
  Settings01Icon,
  Sun01Icon,
  UserIcon,
} from "@hugeicons/core-free-icons";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Switch } from "@/components/ui/switch";
import { Badge } from "@/components/ui/badge";
import {
  AdvancedDisclosure,
  EmptyState,
  InlineAlert,
  PageHeader,
  SegmentedControl,
  SettingsCard,
  SettingsRow,
} from "@/components/ui/settings-primitives";
import { cn } from "@/lib/utils";
import { useTheme, type ThemePreference } from "@/theme/theme";
import {
  exportDiagnosticLog,
  loadAutostartStatus,
  loadCharacterInventory,
  loadRecentVisits,
  loadSettings,
  loadTimerSnapshot,
  openAlphaNotes,
  openOnboarding,
  reportSettingsReady,
  saveSettings,
  setAutostartEnabled,
  triggerTestAppearance,
  type AutostartStatus,
  type RecentVisit,
} from "./ipc";
import { CharactersSection } from "./CharactersSection";
import { LineCatalogSection } from "./LineCatalogSection";
import { PersonalRemindersSection } from "./PersonalRemindersSection";
import { CliSetupSection } from "./CliSetupSection";
import { SkillSection } from "./SkillSection";
import { isMacPlatform, WindowTitlebar } from "./WindowTitlebar";
import { StagePreview } from "./StagePreview";
import { settingsSchema, timerSnapshotSchema, type TimerSnapshot } from "./schema";
import { characterInventorySchema, type CharacterInventory } from "./characters";
import { messageOf } from "./errors";

type Page =
  | "general"
  | "schedules"
  | "characters"
  | "catalog"
  | "reminders"
  | "visits"
  | "cli";

type OutcomeFilter = "all" | RecentVisit["outcome"];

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
  startHidden: boolean;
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
  startHidden: true,
};

const NAV_GROUPS: {
  label?: string;
  items: { id: Page; label: string; icon: IconSvgElement }[];
}[] = [
  {
    items: [
      { id: "general", label: "General", icon: Settings01Icon },
      { id: "schedules", label: "Focus & schedules", icon: Clock01Icon },
    ],
  },
  {
    label: "Companion",
    items: [
      { id: "characters", label: "Characters", icon: UserIcon },
      { id: "catalog", label: "Line catalog", icon: Message01Icon },
      { id: "reminders", label: "Reminders", icon: BellIcon },
    ],
  },
  {
    label: "System",
    items: [
      { id: "visits", label: "Recent visits", icon: HistoryIcon },
      { id: "cli", label: "CLI & skills", icon: CommandLineIcon },
    ],
  },
];

const NAV_ITEMS = NAV_GROUPS.flatMap((group) => group.items);

const THEME_OPTIONS: {
  value: ThemePreference;
  label: string;
  icon: IconSvgElement;
}[] = [
  { value: "system", label: "System", icon: LaptopIcon },
  { value: "light", label: "Light", icon: Sun01Icon },
  { value: "dark", label: "Dark", icon: Moon01Icon },
];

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

const OUTCOME_BADGE: Record<
  RecentVisit["outcome"],
  "success" | "warning" | "info" | "neutral"
> = {
  presented: "success",
  dropped: "warning",
  merged: "info",
  replaced: "info",
  missed: "neutral",
  silenced: "neutral",
};

export function SettingsApp() {
  const { preference: theme, setTheme } = useTheme();
  const [page, setPage] = useState<Page>("general");
  const [form, setForm] = useState<FormState>(emptyForm);
  const [savedForm, setSavedForm] = useState<FormState>(emptyForm);
  const [snapshot, setSnapshot] = useState<TimerSnapshot | null>(null);
  const [inventory, setInventory] = useState<CharacterInventory | null>(null);
  const [visits, setVisits] = useState<RecentVisit[]>([]);
  const [outcomeFilter, setOutcomeFilter] = useState<OutcomeFilter>("all");
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const [saveState, setSaveState] = useState<"idle" | "saving" | "saved" | "error">("idle");
  const [saveMessage, setSaveMessage] = useState<string | null>(null);
  const [appearanceBusy, setAppearanceBusy] = useState(false);
  const [autostart, setAutostart] = useState<AutostartStatus | null>(null);
  const [autostartBusy, setAutostartBusy] = useState(false);

  const formRef = useRef<FormState>(emptyForm);
  const debounceRef = useRef<number | null>(null);
  const savedTimerRef = useRef<number | null>(null);
  const loadedRef = useRef(false);

  useEffect(() => {
    formRef.current = form;
  }, [form]);

  useEffect(() => {
    let cancelled = false;

    async function load() {
      try {
        const [settings, status, characters, startup] = await Promise.all([
          loadSettings(),
          loadTimerSnapshot(),
          loadCharacterInventory(),
          loadAutostartStatus().catch(() => null),
        ]);
        if (cancelled) {
          return;
        }
        const next = formFromSettings(settings);
        setForm(next);
        setSavedForm(next);
        formRef.current = next;
        loadedRef.current = true;
        setSnapshot(status);
        setInventory(characters);
        setAutostart(startup);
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

    let unlistenSettings: (() => void) | undefined;
    void listen("settings://changed", (event) => {
      const parsed = settingsSchema.safeParse(event.payload);
      if (parsed.success) {
        const nextForm = formFromSettings(parsed.data);
        formRef.current = nextForm;
        setForm(nextForm);
        setSavedForm(nextForm);
      }
    }).then((fn) => {
      if (cleaned) {
        fn();
        return;
      }
      unlistenSettings = fn;
    });

    return () => {
      cleaned = true;
      unlisten?.();
      unlistenCharacters?.();
      unlistenSettings?.();
      if (debounceRef.current !== null) {
        window.clearTimeout(debounceRef.current);
      }
      if (savedTimerRef.current !== null) {
        window.clearTimeout(savedTimerRef.current);
      }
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

  const commitForm = useCallback(async (candidate: FormState) => {
    if (!loadedRef.current) {
      return;
    }
    if (debounceRef.current !== null) {
      window.clearTimeout(debounceRef.current);
      debounceRef.current = null;
    }
    setSaveState("saving");
    setSaveMessage("Saving…");
    try {
      const settings = await saveSettings({
        workMinutes: parseInteger(candidate.workMinutes, "Work"),
        breakMinutes: parseInteger(candidate.breakMinutes, "Break"),
        snoozeMinutes: parseInteger(candidate.snoozeMinutes, "Snooze appearances"),
        randomEnabled: candidate.randomEnabled,
        randomActiveStartMinutes: parseTime(candidate.randomActiveStart, "Active hours start"),
        randomActiveEndMinutes: parseTime(candidate.randomActiveEnd, "Active hours end"),
        randomIntervalMinMinutes: parseInteger(candidate.randomIntervalMin, "Interval minimum"),
        randomIntervalMaxMinutes: parseInteger(candidate.randomIntervalMax, "Interval maximum"),
        randomDailyCap: parseInteger(candidate.randomDailyCap, "Daily cap"),
        randomCooldownMinutes: parseInteger(candidate.randomCooldown, "Send away cooldown"),
        waterEnabled: candidate.waterEnabled,
        waterMinutes: parseInteger(candidate.waterMinutes, "Water"),
        breakEnabled: candidate.breakEnabled,
        breakActiveMinutes: parseInteger(candidate.breakActiveMinutes, "Take-a-break"),
        awayMinutes: parseInteger(candidate.awayMinutes, "Away"),
        startHidden: candidate.startHidden,
      });
      const persisted = formFromSettings(settings);
      setSavedForm(persisted);
      setSaveState("saved");
      setSaveMessage("Saved");
      if (savedTimerRef.current !== null) {
        window.clearTimeout(savedTimerRef.current);
      }
      savedTimerRef.current = window.setTimeout(() => {
        setSaveState("idle");
        setSaveMessage(null);
      }, 2200);
    } catch (saveError) {
      setSaveState("error");
      setSaveMessage(messageOf(saveError));
    }
  }, []);

  function updateField<K extends keyof FormState>(
    key: K,
    value: FormState[K],
    immediate = false,
  ) {
    const next = { ...formRef.current, [key]: value };
    formRef.current = next;
    setForm(next);
    if (savedTimerRef.current !== null) {
      window.clearTimeout(savedTimerRef.current);
      savedTimerRef.current = null;
    }
    if (immediate) {
      void commitForm(next);
      return;
    }
    if (debounceRef.current !== null) {
      window.clearTimeout(debounceRef.current);
    }
    debounceRef.current = window.setTimeout(() => {
      void commitForm(formRef.current);
    }, 350);
  }

  function flushSave() {
    if (JSON.stringify(formRef.current) !== JSON.stringify(savedForm)) {
      void commitForm(formRef.current);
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

  async function onToggleAutostart(enabled: boolean) {
    setAutostartBusy(true);
    setError(null);
    setNotice(null);
    try {
      const updated = await setAutostartEnabled(enabled);
      setAutostart(updated);
      setNotice(
        updated.enabled
          ? "Aside will launch when you sign in."
          : "Aside will no longer launch at sign-in.",
      );
    } catch (toggleError) {
      setError(messageOf(toggleError));
    } finally {
      setAutostartBusy(false);
    }
  }

  async function onMakeAppearance() {
    setAppearanceBusy(true);
    setError(null);
    setNotice(null);
    try {
      await triggerTestAppearance();
      setNotice("Your Character is stepping onto the Stage.");
    } catch (triggerError) {
      setError(messageOf(triggerError));
    } finally {
      window.setTimeout(() => setAppearanceBusy(false), 600);
    }
  }

  function onSelectPage(next: Page) {
    setPage(next);
    setError(null);
    setNotice(null);
  }

  const selectedCharacter = useMemo(
    () => inventory?.characters.find((character) => character.selected) ?? null,
    [inventory],
  );

  const visitCounts = useMemo(() => {
    const counts: Record<OutcomeFilter, number> = {
      all: visits.length,
      presented: 0,
      missed: 0,
      dropped: 0,
      merged: 0,
      silenced: 0,
      replaced: 0,
    };
    for (const visit of visits) {
      counts[visit.outcome] += 1;
    }
    return counts;
  }, [visits]);

  const filteredVisits = useMemo(
    () =>
      outcomeFilter === "all"
        ? visits
        : visits.filter((visit) => visit.outcome === outcomeFilter),
    [visits, outcomeFilter],
  );

  const filterOptions = useMemo(
    () => [
      { value: "all" as const, label: "All", count: visitCounts.all },
      { value: "presented" as const, label: "Presented", count: visitCounts.presented },
      { value: "missed" as const, label: "Missed", count: visitCounts.missed },
      { value: "dropped" as const, label: "Dropped", count: visitCounts.dropped },
      { value: "merged" as const, label: "Merged", count: visitCounts.merged },
      { value: "silenced" as const, label: "Silenced", count: visitCounts.silenced },
      { value: "replaced" as const, label: "Replaced", count: visitCounts.replaced },
    ],
    [visitCounts],
  );

  const activeNavLabel = NAV_ITEMS.find((item) => item.id === page)?.label ?? "Settings";
  const statusTone = saveState === "error" ? "error" : "neutral";
  const mac = isMacPlatform();

  return (
    <main className="flex h-full border border-border bg-background text-foreground">
      <nav
        aria-label="Settings sections"
        className="flex w-[var(--sidebar-width)] shrink-0 flex-col border-r border-sidebar-border bg-sidebar"
      >
        <div
          data-tauri-drag-region
          className={cn(
            "flex h-[var(--titlebar-height)] shrink-0 items-center gap-2 select-none",
            mac ? "pl-[78px] pr-3" : "px-4",
          )}
        >
          <span
            aria-hidden="true"
            className="size-2 shrink-0 rounded-full bg-brand shadow-[0_0_8px_var(--brand)]"
          />
          <span
            data-tauri-drag-region
            className="text-[0.8125rem] font-semibold tracking-[0.01em] text-sidebar-foreground"
          >
            Aside
          </span>
        </div>

        <div className="flex min-h-0 flex-1 flex-col gap-5 overflow-auto px-2.5 pt-1 pb-3">
          {NAV_GROUPS.map((group, groupIndex) => (
            <div key={group.label ?? `group-${groupIndex}`} className="space-y-0.5">
              {group.label ? (
                <p className="px-2.5 pb-1 text-[0.6875rem] font-medium text-muted-foreground/80">
                  {group.label}
                </p>
              ) : null}
              {group.items.map((item) => {
                const active = page === item.id;
                return (
                  <button
                    key={item.id}
                    type="button"
                    aria-current={active ? "page" : undefined}
                    onClick={() => onSelectPage(item.id)}
                    className={cn(
                      "flex h-8 w-full cursor-pointer items-center gap-2.5 rounded-[var(--control-radius)] px-2.5 text-left text-[0.8125rem] font-medium whitespace-nowrap transition-colors outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset",
                      active
                        ? "aside-nav-active bg-sidebar-accent text-sidebar-accent-foreground"
                        : "text-muted-foreground hover:bg-sidebar-accent/50 hover:text-sidebar-foreground",
                    )}
                  >
                    <HugeiconsIcon
                      icon={item.icon}
                      className={cn(
                        "size-4 shrink-0",
                        active ? "text-sidebar-accent-foreground" : "text-muted-foreground/90",
                      )}
                      strokeWidth={1.7}
                    />
                    <span className="truncate">{item.label}</span>
                  </button>
                );
              })}
            </div>
          ))}
        </div>

        <div className="flex items-center px-4 py-3 text-[0.6875rem] text-muted-foreground/75">
          <span className="tabular-nums">v0.1.0</span>
        </div>
      </nav>

      <div className="flex min-w-0 flex-1 flex-col bg-background">
        <WindowTitlebar title={activeNavLabel} />

        <div className="min-h-0 flex-1 overflow-auto">
          <div className="mx-auto w-full max-w-3xl space-y-5 px-8 pt-6 pb-12">
            {page === "general" ? (
              <>
                <PageHeader
                  title="General"
                  description="Choose how Aside looks, preview the Stage, and manage startup."
                />

                <SettingsCard
                  title="Appearance"
                  description="Theme applies to both Settings and the Stage dialogue bubble."
                >
                  <SettingsRow
                    title="Theme"
                    description="Follow your computer's appearance, or lock Light or Dark."
                    control={
                      <SegmentedControl
                        ariaLabel="Theme"
                        value={theme}
                        options={THEME_OPTIONS}
                        onValueChange={setTheme}
                      />
                    }
                    extra={
                      <StagePreview
                        characterId={selectedCharacter?.id}
                        characterName={selectedCharacter?.displayName}
                        characterVersion={selectedCharacter?.version}
                        characterSource={selectedCharacter?.source}
                        action={
                          <Button
                            size="xs"
                            variant="outline"
                            disabled={appearanceBusy}
                            onClick={() => void onMakeAppearance()}
                          >
                            <HugeiconsIcon
                              icon={PlayIcon}
                              className="size-3"
                              strokeWidth={2}
                            />
                            Make an appearance
                          </Button>
                        }
                      />
                    }
                  />
                </SettingsCard>

                <SettingsCard title="Startup">
                  <SettingsRow
                    title="Start hidden"
                    description="Launch quietly into the system tray without opening Settings."
                    control={
                      <Switch
                        aria-label="Start hidden"
                        checked={form.startHidden}
                        onCheckedChange={(checked) =>
                          updateField("startHidden", checked, true)
                        }
                      />
                    }
                  />
                  <SettingsRow
                    title="Launch on startup"
                    description={
                      autostart?.detail ??
                      "Start Aside automatically when you sign in to this computer."
                    }
                    control={
                      <Switch
                        aria-label="Launch on startup"
                        checked={autostart?.enabled ?? false}
                        disabled={autostartBusy || autostart?.supported === false}
                        onCheckedChange={(checked) => void onToggleAutostart(checked)}
                      />
                    }
                  />
                </SettingsCard>

                {snapshot ? <StatusCard snapshot={snapshot} /> : null}

                <AdvancedDisclosure label="Advanced & diagnostics">
                  <SettingsCard>
                    <SettingsRow
                      title="Diagnostic log"
                      description="Export recent local events to troubleshoot missed visits or setup issues."
                      control={
                        <Button
                          size="xs"
                          variant="outline"
                          onClick={() => void onExportLog()}
                        >
                          <HugeiconsIcon
                            icon={Download01Icon}
                            className="size-3.5"
                            strokeWidth={1.8}
                          />
                          Export log
                        </Button>
                      }
                    />
                    <SettingsRow
                      title="Alpha notes"
                      description="Read what is included in this build and what is still evolving."
                      control={
                        <Button
                          size="xs"
                          variant="outline"
                          onClick={() => void onOpenNotes()}
                        >
                          <HugeiconsIcon
                            icon={BookOpen01Icon}
                            className="size-3.5"
                            strokeWidth={1.8}
                          />
                          Open notes
                        </Button>
                      }
                    />
                    <SettingsRow
                      title="First-run onboarding"
                      description="Reopen the guided setup walkthrough anytime."
                      control={
                        <Button
                          size="xs"
                          variant="outline"
                          onClick={() => {
                            void openOnboarding().catch((openError) =>
                              setError(messageOf(openError)),
                            );
                          }}
                        >
                          Reopen onboarding
                        </Button>
                      }
                    />
                  </SettingsCard>
                </AdvancedDisclosure>
              </>
            ) : null}

            {page === "schedules" ? (
              <>
                <PageHeader
                  title="Focus & schedules"
                  description="Changes save automatically. Timer durations apply the next time you press Start."
                />

                <SettingsCard
                  title="Focus timer"
                  description="Set interval lengths and how long snooze holds back visits."
                  status={saveMessage}
                  statusTone={statusTone}
                >
                  <NumberRow
                    id="work-minutes"
                    title="Work interval"
                    description="Minutes per focused stretch."
                    value={form.workMinutes}
                    min={1}
                    max={180}
                    unit="min"
                    onChange={(v) => updateField("workMinutes", v)}
                    onBlur={flushSave}
                  />
                  <NumberRow
                    id="break-minutes"
                    title="Break interval"
                    description="Minutes to step back between Work stretches."
                    value={form.breakMinutes}
                    min={1}
                    max={180}
                    unit="min"
                    onChange={(v) => updateField("breakMinutes", v)}
                    onBlur={flushSave}
                  />
                  <NumberRow
                    id="snooze-minutes"
                    title="Snooze appearances"
                    description="How long visits stay quiet when snoozed from the tray."
                    value={form.snoozeMinutes}
                    min={5}
                    max={480}
                    unit="min"
                    onChange={(v) => updateField("snoozeMinutes", v)}
                    onBlur={flushSave}
                  />
                </SettingsCard>

                <SettingsCard
                  title="Random appearances"
                  description="Occasional visits during active hours. Skips Work and never queues."
                >
                  <SettingsRow
                    title="Enable random visits"
                    description="Let your Character drop by on an irregular rhythm."
                    control={
                      <Switch
                        aria-label="Enable random appearances"
                        checked={form.randomEnabled}
                        onCheckedChange={(checked) =>
                          updateField("randomEnabled", checked, true)
                        }
                      />
                    }
                  />
                  <SettingsRow
                    title="Active hours"
                    description="Only trigger random visits inside this local window."
                    control={
                      <div className="flex items-center gap-1.5">
                        <Input
                          aria-label="Active hours start"
                          type="time"
                          className="w-[6.75rem] tabular-nums"
                          value={form.randomActiveStart}
                          onChange={(e) =>
                            updateField("randomActiveStart", e.target.value, true)
                          }
                        />
                        <span className="text-xs text-muted-foreground">to</span>
                        <Input
                          aria-label="Active hours end"
                          type="time"
                          className="w-[6.75rem] tabular-nums"
                          value={form.randomActiveEnd}
                          onChange={(e) =>
                            updateField("randomActiveEnd", e.target.value, true)
                          }
                        />
                      </div>
                    }
                  />
                  <SettingsRow
                    title="Interval range"
                    description="Minimum and maximum minutes between random visits."
                    control={
                      <div className="flex items-center gap-1.5">
                        <Input
                          aria-label="Interval minimum (minutes)"
                          type="number"
                          inputMode="numeric"
                          min={1}
                          max={180}
                          className="w-16 text-right tabular-nums"
                          value={form.randomIntervalMin}
                          onChange={(e) =>
                            updateField("randomIntervalMin", e.target.value)
                          }
                          onBlur={flushSave}
                        />
                        <span className="text-xs text-muted-foreground">–</span>
                        <Input
                          aria-label="Interval maximum (minutes)"
                          type="number"
                          inputMode="numeric"
                          min={1}
                          max={180}
                          className="w-16 text-right tabular-nums"
                          value={form.randomIntervalMax}
                          onChange={(e) =>
                            updateField("randomIntervalMax", e.target.value)
                          }
                          onBlur={flushSave}
                        />
                        <span className="text-xs text-muted-foreground">min</span>
                      </div>
                    }
                  />
                </SettingsCard>

                <SettingsCard
                  title="Nudges"
                  description="Water waits while you are Away, then plays once you return. Take-a-break treats Away as a break and restarts its count."
                >
                  <SettingsRow
                    title="Water nudge"
                    description="Gentle reminder to take a sip."
                    control={
                      <div className="flex items-center gap-2.5">
                        <div className="flex items-center gap-1.5">
                          <Input
                            aria-label="Water (minutes)"
                            type="number"
                            inputMode="numeric"
                            min={1}
                            max={180}
                            className="w-16 text-right tabular-nums"
                            value={form.waterMinutes}
                            onChange={(e) => updateField("waterMinutes", e.target.value)}
                            onBlur={flushSave}
                          />
                          <span className="text-xs text-muted-foreground">min</span>
                        </div>
                        <Switch
                          aria-label="Water"
                          checked={form.waterEnabled}
                          onCheckedChange={(checked) =>
                            updateField("waterEnabled", checked, true)
                          }
                        />
                      </div>
                    }
                  />
                  <SettingsRow
                    title="Take-a-break nudge"
                    description="Prompt to step away after continuous activity."
                    control={
                      <div className="flex items-center gap-2.5">
                        <div className="flex items-center gap-1.5">
                          <Input
                            aria-label="Take-a-break active minutes"
                            type="number"
                            inputMode="numeric"
                            min={1}
                            max={180}
                            className="w-16 text-right tabular-nums"
                            value={form.breakActiveMinutes}
                            onChange={(e) =>
                              updateField("breakActiveMinutes", e.target.value)
                            }
                            onBlur={flushSave}
                          />
                          <span className="text-xs text-muted-foreground">min</span>
                        </div>
                        <Switch
                          aria-label="Take-a-break"
                          checked={form.breakEnabled}
                          onCheckedChange={(checked) =>
                            updateField("breakEnabled", checked, true)
                          }
                        />
                      </div>
                    }
                  />
                </SettingsCard>

                <AdvancedDisclosure label="Advanced tuning">
                  <SettingsCard>
                    <NumberRow
                      id="daily-cap"
                      title="Daily cap"
                      description="Maximum random visits allowed per day."
                      value={form.randomDailyCap}
                      min={1}
                      max={24}
                      unit="visits"
                      onChange={(v) => updateField("randomDailyCap", v)}
                      onBlur={flushSave}
                    />
                    <NumberRow
                      id="cooldown-minutes"
                      title="Send away cooldown"
                      description="Quiet period after you dismiss a Character early."
                      value={form.randomCooldown}
                      min={1}
                      max={480}
                      unit="min"
                      onChange={(v) => updateField("randomCooldown", v)}
                      onBlur={flushSave}
                    />
                    <NumberRow
                      id="away-minutes"
                      title="Away threshold"
                      description="Minutes without input before Aside counts you as Away."
                      value={form.awayMinutes}
                      min={1}
                      max={180}
                      unit="min"
                      onChange={(v) => updateField("awayMinutes", v)}
                      onBlur={flushSave}
                    />
                  </SettingsCard>
                </AdvancedDisclosure>
              </>
            ) : null}

            {page === "characters" ? (
              <CharactersSection
                inventory={inventory}
                onInventory={setInventory}
                onNotice={setNotice}
                onError={setError}
              />
            ) : null}

            {page === "catalog" ? (
              <>
                <PageHeader
                  title="Line catalog"
                  description="Shared lines used when a Character does not define its own Dialogue for a Trigger."
                />
                <LineCatalogSection onError={setError} onNotice={setNotice} />
              </>
            ) : null}

            {page === "reminders" ? (
              <>
                <PageHeader
                  title="Reminders"
                  description="Your companion opens with a short line and shows your note verbatim."
                />
                <PersonalRemindersSection onError={setError} />
              </>
            ) : null}

            {page === "visits" ? (
              <>
                <PageHeader
                  title="Recent visits"
                  description="The last seven days of Triggers and Visit outcomes, stored locally."
                />

                {visits.length > 0 ? (
                  <div className="overflow-x-auto pb-1">
                    <SegmentedControl
                      ariaLabel="Filter visits by outcome"
                      value={outcomeFilter}
                      options={filterOptions}
                      onValueChange={setOutcomeFilter}
                    />
                  </div>
                ) : null}

                {filteredVisits.length === 0 ? (
                  <EmptyState
                    icon={HistoryIcon}
                    title={
                      visits.length === 0
                        ? "No visits yet"
                        : "No matching visits"
                    }
                    description={
                      visits.length === 0
                        ? "Trigger Make an appearance from General or the tray to see one here."
                        : "Try switching the outcome filter back to All."
                    }
                  />
                ) : (
                  <SettingsCard className="[contain:layout_style]">
                    {filteredVisits.map((visit, index) => (
                      <div
                        key={`${visit.atUtcMs}-${visit.trigger}-${visit.outcome}-${index}`}
                        className="flex items-start justify-between gap-3 px-4 py-3 text-sm"
                      >
                        <div className="min-w-0 space-y-1">
                          <div className="flex flex-wrap items-center gap-2">
                            <p className="text-[0.8125rem] font-medium text-foreground">
                              {visit.label ?? TRIGGER_KIND[visit.trigger] ?? visit.trigger}
                            </p>
                            <Badge variant={OUTCOME_BADGE[visit.outcome]} dot>
                              {OUTCOME_LABEL[visit.outcome]}
                            </Badge>
                          </div>
                          {visit.reason ? (
                            <p className="text-xs text-muted-foreground">{visit.reason}</p>
                          ) : null}
                        </div>
                        <span className="shrink-0 text-[0.6875rem] text-muted-foreground tabular-nums">
                          {formatVisitTime(visit.atUtcMs)}
                        </span>
                      </div>
                    ))}
                  </SettingsCard>
                )}
              </>
            ) : null}

            {page === "cli" ? (
              <>
                <PageHeader
                  title="CLI & skills"
                  description="Set up the local aside command and install the skill into your AI harnesses. Changes apply right away."
                />
                <CliSetupSection onNotice={setNotice} onError={setError} />
                <SkillSection onNotice={setNotice} onError={setError} />
              </>
            ) : null}

            {error ? <InlineAlert tone="error">{error}</InlineAlert> : null}
            {notice ? <InlineAlert tone="notice">{notice}</InlineAlert> : null}
          </div>
        </div>
      </div>
    </main>
  );
}

function StatusCard({ snapshot }: { snapshot: TimerSnapshot }) {
  const activeNote =
    snapshot.status === "running" || snapshot.status === "paused"
      ? `Current ${snapshot.phase} interval: ${snapshot.durationMinutes} min`
      : "No interval running right now.";

  return (
    <SettingsCard title="Right now">
      <SettingsRow
        title={snapshot.label}
        description={
          snapshot.snoozed ? "Appearances are currently snoozed." : activeNote
        }
        control={
          snapshot.randomEnabled ? (
            <Badge variant="brand" dot>
              {snapshot.randomPresentedToday}/{snapshot.randomDailyCap} random today
            </Badge>
          ) : (
            <Badge variant="neutral">Random off</Badge>
          )
        }
      />
    </SettingsCard>
  );
}

function NumberRow({
  id,
  title,
  description,
  value,
  min,
  max,
  unit,
  onChange,
  onBlur,
}: {
  id: string;
  title: string;
  description: string;
  value: string;
  min: number;
  max: number;
  unit: string;
  onChange: (value: string) => void;
  onBlur: () => void;
}) {
  return (
    <SettingsRow
      htmlFor={id}
      title={title}
      description={description}
      control={
        <div className="flex items-center gap-1.5">
          <Input
            id={id}
            type="number"
            inputMode="numeric"
            min={min}
            max={max}
            step={1}
            className="w-16 text-right tabular-nums"
            value={value}
            onChange={(event) => onChange(event.target.value)}
            onBlur={onBlur}
            onKeyDown={(event) => {
              if (event.key === "Enter") {
                onBlur();
              }
            }}
          />
          <span className="w-9 text-xs text-muted-foreground">{unit}</span>
        </div>
      }
    />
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
  startHidden: boolean;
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
    startHidden: settings.startHidden,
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
  if (value.trim() === "") {
    throw new Error(`${label} must be a whole number.`);
  }
  const parsed = Number(value);
  if (!Number.isInteger(parsed)) {
    throw new Error(`${label} must be a whole number.`);
  }
  return parsed;
}

function formatVisitTime(atUtcMs: number) {
  return new Date(atUtcMs).toLocaleString();
}
