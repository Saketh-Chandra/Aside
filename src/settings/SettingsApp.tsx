import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { getVersion } from "@tauri-apps/api/app";
import { listen } from "@tauri-apps/api/event";
import { HugeiconsIcon, type IconSvgElement } from "@hugeicons/react";
import {
  BellIcon,
  BookOpen01Icon,
  Clock01Icon,
  CommandLineIcon,
  Download01Icon,
  HistoryIcon,
  InformationCircleIcon,
  LaptopIcon,
  Message01Icon,
  Moon01Icon,
  PlayIcon,
  RefreshIcon,
  Settings01Icon,
  Sun01Icon,
  UserIcon,
} from "@hugeicons/core-free-icons";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Select } from "@/components/ui/select";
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
import asideLogo from "@/assets/aside-logo.png";
import { useTheme, type ThemePreference } from "@/theme/theme";
import {
  exportDiagnosticLog,
  loadAutostartStatus,
  loadCharacterInventory,
  loadDisplays,
  loadRecentVisitsPage,
  loadSettings,
  loadTimerSnapshot,
  openReleaseNotes,
  openOnboarding,
  reportSettingsReady,
  saveSettings,
  setAutostartEnabled,
  triggerTestAppearance,
  type AutostartStatus,
  type DisplayInfo,
  type RecentVisit,
  type VisitCounts,
} from "./ipc";
import { CharactersSection } from "./CharactersSection";
import { LineCatalogSection } from "./LineCatalogSection";
import { PersonalRemindersSection } from "./PersonalRemindersSection";
import { CliSetupSection } from "./CliSetupSection";
import { SkillSection } from "./SkillSection";
import { AboutSection } from "./AboutSection";
import { isMacPlatform, WindowTitlebar } from "./WindowTitlebar";
import { StagePreview } from "./StagePreview";
import {
  settingsSchema,
  timerSnapshotSchema,
  type DisplayMode,
  type TimerSnapshot,
} from "./schema";
import { characterInventorySchema, type CharacterInventory } from "./characters";
import { messageOf } from "./errors";

type Page =
  | "general"
  | "schedules"
  | "characters"
  | "catalog"
  | "reminders"
  | "visits"
  | "cli"
  | "about";

type OutcomeFilter = "all" | RecentVisit["outcome"];

type ScheduleSection = "focus" | "random" | "nudges" | "advanced";

type ScheduleErrorField =
  | "workMinutes"
  | "breakMinutes"
  | "snoozeMinutes"
  | "activeHours"
  | "intervalRange"
  | "randomDailyCap"
  | "randomCooldown"
  | "waterMinutes"
  | "breakActiveMinutes"
  | "awayMinutes";

const FIELD_SECTION: Record<keyof FormState, ScheduleSection | null> = {
  workMinutes: "focus",
  breakMinutes: "focus",
  snoozeMinutes: "focus",
  randomEnabled: "random",
  randomActiveStart: "random",
  randomActiveEnd: "random",
  randomIntervalMin: "random",
  randomIntervalMax: "random",
  randomDailyCap: "advanced",
  randomCooldown: "advanced",
  waterEnabled: "nudges",
  waterMinutes: "nudges",
  breakEnabled: "nudges",
  breakActiveMinutes: "nudges",
  awayMinutes: "advanced",
  startHidden: null,
  displayMode: null,
  displayKey: null,
};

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
  displayMode: DisplayMode;
  displayKey: string | null;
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
  displayMode: "primary",
  displayKey: null,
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
    label: "Cast",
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
      { id: "about", label: "About", icon: InformationCircleIcon },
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

const DISPLAY_MODE_OPTIONS: {
  value: DisplayMode;
  label: string;
}[] = [
  { value: "primary", label: "Primary" },
  { value: "cursor", label: "Follow cursor" },
  { value: "specific", label: "Specific" },
];

const TRIGGER_KIND: Record<string, string> = {
  "tray.test": "Make an appearance",
  "pomodoro.work_completed": "Work completed",
  "pomodoro.break_completed": "Break completed",
  "random.appearance": "Random appearance",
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

const VISITS_PAGE_SIZE = 20;

const emptyVisitCounts: VisitCounts = {
  all: 0,
  presented: 0,
  missed: 0,
  dropped: 0,
  merged: 0,
  silenced: 0,
  replaced: 0,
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
  const [visitCounts, setVisitCounts] = useState<VisitCounts>(emptyVisitCounts);
  const [visitsTotal, setVisitsTotal] = useState(0);
  const [visitsOffset, setVisitsOffset] = useState(0);
  const [visitsBusy, setVisitsBusy] = useState(false);
  const [outcomeFilter, setOutcomeFilter] = useState<OutcomeFilter>("all");
  const visitsRequestRef = useRef(0);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const [saveState, setSaveState] = useState<"idle" | "saving" | "saved" | "error">("idle");
  const [saveMessage, setSaveMessage] = useState<string | null>(null);
  const [saveSection, setSaveSection] = useState<ScheduleSection | null>(null);
  const [fieldErrors, setFieldErrors] = useState<
    Partial<Record<ScheduleErrorField, string>>
  >({});
  const [appearanceBusy, setAppearanceBusy] = useState(false);
  const [stageFeedback, setStageFeedback] = useState<{
    tone: "info" | "error";
    text: string;
  } | null>(null);
  const feedbackTimerRef = useRef<number | null>(null);
  const [autostart, setAutostart] = useState<AutostartStatus | null>(null);
  const [autostartBusy, setAutostartBusy] = useState(false);
  const [displays, setDisplays] = useState<DisplayInfo[]>([]);
  const [displaysBusy, setDisplaysBusy] = useState(false);
  const [appVersion, setAppVersion] = useState<string>("");

  useEffect(() => {
    let active = true;
    void getVersion()
      .then((version) => {
        if (active) setAppVersion(version);
      })
      .catch(() => {});
    return () => {
      active = false;
    };
  }, []);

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
        const [settings, status, characters, startup, connectedDisplays] = await Promise.all([
          loadSettings(),
          loadTimerSnapshot(),
          loadCharacterInventory(),
          loadAutostartStatus().catch(() => null),
          loadDisplays().catch(() => []),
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
        setDisplays(connectedDisplays);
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

  const refreshVisits = useCallback(
    async (
      nextOutcome: OutcomeFilter = outcomeFilter,
      nextOffset: number = visitsOffset,
    ) => {
      const requestId = ++visitsRequestRef.current;
      setVisitsBusy(true);
      try {
        const result = await loadRecentVisitsPage({
          outcome: nextOutcome === "all" ? null : nextOutcome,
          offset: nextOffset,
          limit: VISITS_PAGE_SIZE,
        });
        if (requestId !== visitsRequestRef.current) {
          return;
        }
        if (result.total > 0 && result.offset >= result.total) {
          const lastOffset =
            Math.floor((result.total - 1) / VISITS_PAGE_SIZE) * VISITS_PAGE_SIZE;
          if (lastOffset !== nextOffset) {
            setVisitsOffset(lastOffset);
            return;
          }
        }
        setVisits(result.items);
        setVisitsTotal(result.total);
        setVisitCounts(result.counts);
      } catch (loadError) {
        if (requestId === visitsRequestRef.current) {
          setError(messageOf(loadError));
        }
      } finally {
        if (requestId === visitsRequestRef.current) {
          setVisitsBusy(false);
        }
      }
    },
    [outcomeFilter, visitsOffset],
  );

  useEffect(() => {
    if (page !== "visits") {
      return;
    }
    void refreshVisits(outcomeFilter, visitsOffset);
    const onFocus = () => {
      void refreshVisits(outcomeFilter, visitsOffset);
    };
    window.addEventListener("focus", onFocus);
    return () => {
      window.removeEventListener("focus", onFocus);
    };
  }, [page, outcomeFilter, visitsOffset, refreshVisits]);

  const commitForm = useCallback(
    async (candidate: FormState, section: ScheduleSection | null = null) => {
      if (!loadedRef.current) {
        return;
      }
      if (debounceRef.current !== null) {
        window.clearTimeout(debounceRef.current);
        debounceRef.current = null;
      }
      if (section) {
        setSaveSection(section);
      }

      const validation = validateScheduleForm(candidate);
      if (validation.errors || !validation.payload) {
        setFieldErrors(validation.errors ?? {});
        setSaveState("error");
        setSaveMessage("Fix highlighted values.");
        return;
      }

      setFieldErrors({});
      setSaveState("saving");
      setSaveMessage("Saving…");
      try {
        const settings = await saveSettings(validation.payload);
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
          setSaveSection(null);
        }, 2200);
      } catch (saveError) {
        setSaveState("error");
        setSaveMessage(messageOf(saveError));
      }
    },
    [],
  );

  function updateField<K extends keyof FormState>(
    key: K,
    value: FormState[K],
    immediate = false,
  ) {
    const next = { ...formRef.current, [key]: value };
    formRef.current = next;
    setForm(next);
    const section = FIELD_SECTION[key];
    if (savedTimerRef.current !== null) {
      window.clearTimeout(savedTimerRef.current);
      savedTimerRef.current = null;
    }
    if (immediate) {
      void commitForm(next, section);
      return;
    }
    if (debounceRef.current !== null) {
      window.clearTimeout(debounceRef.current);
    }
    debounceRef.current = window.setTimeout(() => {
      void commitForm(formRef.current, section);
    }, 350);
  }

  function flushSave(section?: ScheduleSection) {
    if (
      JSON.stringify(formRef.current) !== JSON.stringify(savedForm) ||
      Object.keys(fieldErrors).length > 0
    ) {
      void commitForm(formRef.current, section ?? saveSection);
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
      await openReleaseNotes();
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
    if (appearanceBusy) {
      return;
    }
    if (feedbackTimerRef.current !== null) {
      window.clearTimeout(feedbackTimerRef.current);
      feedbackTimerRef.current = null;
    }
    setAppearanceBusy(true);
    setError(null);
    setNotice(null);
    setStageFeedback(null);
    try {
      await triggerTestAppearance();
      setStageFeedback({
        tone: "info",
        text: `Asked ${selectedCharacter?.displayName ?? "Scout"} to step onto the Stage.`,
      });
      feedbackTimerRef.current = window.setTimeout(() => {
        setStageFeedback(null);
      }, 3200);
    } catch (triggerError) {
      setStageFeedback({
        tone: "error",
        text: messageOf(triggerError),
      });
    } finally {
      window.setTimeout(() => setAppearanceBusy(false), 600);
    }
  }

  function onSelectPage(next: Page) {
    setPage(next);
    setError(null);
    setNotice(null);
  }

  const refreshDisplays = useCallback(async () => {
    setDisplaysBusy(true);
    try {
      setDisplays(await loadDisplays());
    } catch (refreshError) {
      setError(messageOf(refreshError));
    } finally {
      setDisplaysBusy(false);
    }
  }, []);

  const primaryDisplay = useMemo(
    () => displays.find((display) => display.isPrimary) ?? displays[0] ?? null,
    [displays],
  );

  const selectedDisplay = useMemo(
    () =>
      form.displayKey
        ? (displays.find((display) => display.key === form.displayKey) ?? null)
        : null,
    [displays, form.displayKey],
  );

  const displayDescription = useMemo(() => {
    if (form.displayMode === "cursor") {
      return "Uses the screen under your cursor when your Character appears.";
    }
    if (form.displayMode === "specific") {
      if (form.displayKey && !selectedDisplay) {
        return primaryDisplay
          ? `Pinned display disconnected — using ${primaryDisplay.label}.`
          : "Pinned display disconnected — using Primary until it reconnects.";
      }
      return selectedDisplay
        ? `Pinned to ${selectedDisplay.label}.`
        : "Always uses the selected screen.";
    }
    return primaryDisplay
      ? `Currently: ${primaryDisplay.label}.`
      : "Uses your main screen.";
  }, [form.displayKey, form.displayMode, primaryDisplay, selectedDisplay]);

  const displayOptions = useMemo(() => {
    const connected = displays.map((display) => ({
      value: display.key,
      label: display.label,
    }));
    if (form.displayKey && !connected.some((opt) => opt.value === form.displayKey)) {
      return [
        {
          value: form.displayKey,
          label: "Disconnected Display (saved)",
          description: "Using Primary until it reconnects.",
        },
        ...connected,
      ];
    }
    return connected;
  }, [displays, form.displayKey]);

  const selectedCharacter = useMemo(
    () => inventory?.characters.find((character) => character.selected) ?? null,
    [inventory],
  );

  const groupedVisits = useMemo(() => {
    const groups: { dayKey: string; label: string; items: RecentVisit[] }[] = [];
    for (const visit of visits) {
      const date = new Date(visit.atUtcMs);
      const dayKey = `${date.getFullYear()}-${date.getMonth()}-${date.getDate()}`;
      const current = groups[groups.length - 1];
      if (current && current.dayKey === dayKey) {
        current.items.push(visit);
      } else {
        groups.push({
          dayKey,
          label: formatVisitDay(date),
          items: [visit],
        });
      }
    }
    return groups;
  }, [visits]);

  const visitsPageIndex = Math.floor(visitsOffset / VISITS_PAGE_SIZE);
  const visitsPageCount = Math.max(1, Math.ceil(visitsTotal / VISITS_PAGE_SIZE));
  const visitsRangeStart = visitsTotal === 0 ? 0 : visitsOffset + 1;
  const visitsRangeEnd = Math.min(visitsOffset + visits.length, visitsTotal);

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
  const sectionStatus = (section: ScheduleSection) =>
    saveSection === section ? saveMessage : null;
  const sectionHasError = (fields: ScheduleErrorField[]) =>
    fields.some((field) => Boolean(fieldErrors[field]));
  const statusFor = (section: ScheduleSection, fields: ScheduleErrorField[]) =>
    sectionHasError(fields)
      ? "Check values"
      : sectionStatus(section);
  const toneFor = (fields: ScheduleErrorField[]) =>
    sectionHasError(fields) ? "error" : statusTone;
  const mac = isMacPlatform();

  return (
    <div className="flex h-full border border-border bg-background text-foreground">
      <nav
        aria-label="Settings sections"
        className="flex w-[var(--sidebar-width)] shrink-0 flex-col border-r border-sidebar-border bg-sidebar"
      >
        <div
          data-tauri-drag-region
          className={cn(
            "flex h-[var(--titlebar-height)] shrink-0 items-center gap-1.5 select-none",
            mac ? "pl-[78px] pr-3" : "px-4",
          )}
        >
          <img
            src={asideLogo}
            alt=""
            aria-hidden="true"
            draggable={false}
            data-tauri-drag-region
            className="size-6 shrink-0 select-none [filter:drop-shadow(0_1px_1.5px_rgba(0,0,0,0.1))] dark:[filter:drop-shadow(0_0_0.6px_rgba(255,255,255,0.35))_drop-shadow(0_2px_6px_rgba(0,0,0,0.5))]"
          />
          <span
            data-tauri-drag-region
            className="text-[0.875rem] font-semibold tracking-[-0.01em] text-sidebar-foreground"
          >
            Aside
          </span>
        </div>

        <div className="flex min-h-0 flex-1 flex-col gap-5 overflow-auto px-2.5 pt-3 pb-3">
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

        <div className="flex items-center px-5 py-3 text-[0.6875rem] text-muted-foreground">
          {appVersion ? (
            <button
              type="button"
              onClick={() => onSelectPage("about")}
              className="cursor-pointer tabular-nums transition-colors outline-none hover:text-sidebar-foreground focus-visible:underline"
              title="About Aside"
            >
              v{appVersion}
            </button>
          ) : null}
        </div>
      </nav>

      <div className="flex min-w-0 flex-1 flex-col bg-background">
        <WindowTitlebar title={activeNavLabel} />

        <main className="min-h-0 flex-1 overflow-auto">
          <div className="mx-auto w-full max-w-3xl space-y-3 px-8 pt-2.5 pb-8">
            {page === "general" ? (
              <>
                <PageHeader
                  title="General"
                  description="Choose which screen hosts the Stage and manage preferences."
                />

                <SettingsCard title="Stage">
                  <StagePreview
                    embedded
                    live
                    characterId={selectedCharacter?.id ?? "scout"}
                    characterName={selectedCharacter?.displayName}
                    characterVersion={selectedCharacter?.version}
                    characterSource={selectedCharacter?.source}
                    feedback={stageFeedback}
                    action={
                      <Button
                        size="sm"
                        variant="outline"
                        disabled={appearanceBusy}
                        title="Triggers a real Visit on your desktop"
                        className="bg-card/85 backdrop-blur-sm hover:bg-card dark:bg-card/80 dark:hover:bg-card"
                        onClick={() => void onMakeAppearance()}
                      >
                        <HugeiconsIcon
                          icon={PlayIcon}
                          className="size-3.5"
                          strokeWidth={1.8}
                        />
                        {appearanceBusy ? "Appearing…" : "Make an appearance"}
                      </Button>
                    }
                  />
                  <SettingsRow
                    title="Display"
                    description={displayDescription}
                    control={
                      <SegmentedControl
                        ariaLabel="Display mode"
                        value={form.displayMode}
                        options={DISPLAY_MODE_OPTIONS}
                        onValueChange={(nextMode) => {
                          if (
                            nextMode === "specific" &&
                            !form.displayKey &&
                            displays.length > 0
                          ) {
                            const next: FormState = {
                              ...formRef.current,
                              displayMode: nextMode,
                              displayKey: displays[0]!.key,
                            };
                            formRef.current = next;
                            setForm(next);
                            void commitForm(next, null);
                          } else {
                            updateField("displayMode", nextMode, true);
                          }
                        }}
                      />
                    }
                    extra={
                      form.displayMode === "specific" ? (
                        <div className="flex items-center gap-2">
                          <div className="min-w-0 flex-1">
                            <Select
                              ariaLabel="Pinned Display"
                              value={form.displayKey ?? ""}
                              options={displayOptions}
                              placeholder="Choose a Display…"
                              disabled={displayOptions.length === 0}
                              onValueChange={(nextKey) =>
                                updateField("displayKey", nextKey, true)
                              }
                            />
                          </div>
                          <Button
                            size="icon-xs"
                            variant="outline"
                            aria-label="Refresh connected Displays"
                            disabled={displaysBusy}
                            onClick={() => void refreshDisplays()}
                          >
                            <HugeiconsIcon
                              icon={RefreshIcon}
                              className={cn(
                                "size-3.5",
                                displaysBusy && "animate-spin",
                              )}
                              strokeWidth={1.8}
                            />
                          </Button>
                        </div>
                      ) : null
                    }
                  />
                </SettingsCard>

                <SettingsCard title="Preferences">
                  <SettingsRow
                    title="Theme"
                    description="Follow your computer's theme, or lock Light or Dark."
                    control={
                      <SegmentedControl
                        ariaLabel="Theme"
                        value={theme}
                        options={THEME_OPTIONS}
                        onValueChange={setTheme}
                      />
                    }
                  />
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
                      title="Release notes"
                      description="Open the GitHub release notes for this version in your browser."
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
                  description="Changes save automatically."
                />

                <SettingsCard
                  title="Focus timer"
                  description="Interval durations apply the next time you press Start."
                  status={statusFor("focus", [
                    "workMinutes",
                    "breakMinutes",
                    "snoozeMinutes",
                  ])}
                  statusTone={toneFor([
                    "workMinutes",
                    "breakMinutes",
                    "snoozeMinutes",
                  ])}
                >
                  <NumberRow
                    id="work-minutes"
                    title="Work interval"
                    description="Minutes per focused stretch."
                    value={form.workMinutes}
                    min={1}
                    max={180}
                    unit="min"
                    error={fieldErrors.workMinutes}
                    onChange={(v) => updateField("workMinutes", v)}
                    onBlur={() => flushSave("focus")}
                  />
                  <NumberRow
                    id="break-minutes"
                    title="Break interval"
                    description="Minutes to step back between work stretches."
                    value={form.breakMinutes}
                    min={1}
                    max={180}
                    unit="min"
                    error={fieldErrors.breakMinutes}
                    onChange={(v) => updateField("breakMinutes", v)}
                    onBlur={() => flushSave("focus")}
                  />
                  <NumberRow
                    id="snooze-minutes"
                    title="Snooze appearances"
                    description="How long appearances stay quiet when snoozed from the tray."
                    value={form.snoozeMinutes}
                    min={5}
                    max={480}
                    unit="min"
                    error={fieldErrors.snoozeMinutes}
                    onChange={(v) => updateField("snoozeMinutes", v)}
                    onBlur={() => flushSave("focus")}
                  />
                </SettingsCard>

                <SettingsCard
                  title="Random appearances"
                  description="Occasional appearances during active hours. Skips work and never queues."
                  status={statusFor("random", ["activeHours", "intervalRange"])}
                  statusTone={toneFor(["activeHours", "intervalRange"])}
                >
                  <SettingsRow
                    title="Enable random appearances"
                    description="Let your character drop by on an irregular rhythm."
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
                    description="Only trigger inside this local window."
                    disabled={!form.randomEnabled}
                    error={fieldErrors.activeHours}
                    control={
                      <div className="flex items-center gap-1.5">
                        <Input
                          aria-label="Active hours start"
                          aria-invalid={Boolean(fieldErrors.activeHours)}
                          type="time"
                          disabled={!form.randomEnabled}
                          className="w-[7.25rem] tabular-nums"
                          value={form.randomActiveStart}
                          onChange={(e) =>
                            updateField("randomActiveStart", e.target.value, true)
                          }
                        />
                        <span className="text-xs text-muted-foreground">to</span>
                        <Input
                          aria-label="Active hours end"
                          aria-invalid={Boolean(fieldErrors.activeHours)}
                          type="time"
                          disabled={!form.randomEnabled}
                          className="w-[7.25rem] tabular-nums"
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
                    description="Minimum and maximum minutes between appearances."
                    disabled={!form.randomEnabled}
                    error={fieldErrors.intervalRange}
                    control={
                      <div className="flex items-center gap-1.5">
                        <Input
                          aria-label="Interval minimum (minutes)"
                          aria-invalid={Boolean(fieldErrors.intervalRange)}
                          type="number"
                          inputMode="numeric"
                          min={1}
                          max={180}
                          step={1}
                          disabled={!form.randomEnabled}
                          className="w-16 text-right tabular-nums"
                          value={form.randomIntervalMin}
                          onChange={(e) =>
                            updateField("randomIntervalMin", e.target.value)
                          }
                          onBlur={() => flushSave("random")}
                          onKeyDown={(event) => {
                            if (event.key === "Enter") {
                              flushSave("random");
                            }
                          }}
                        />
                        <span className="text-xs text-muted-foreground">–</span>
                        <Input
                          aria-label="Interval maximum (minutes)"
                          aria-invalid={Boolean(fieldErrors.intervalRange)}
                          type="number"
                          inputMode="numeric"
                          min={1}
                          max={180}
                          step={1}
                          disabled={!form.randomEnabled}
                          className="w-16 text-right tabular-nums"
                          value={form.randomIntervalMax}
                          onChange={(e) =>
                            updateField("randomIntervalMax", e.target.value)
                          }
                          onBlur={() => flushSave("random")}
                          onKeyDown={(event) => {
                            if (event.key === "Enter") {
                              flushSave("random");
                            }
                          }}
                        />
                        <span className="w-6 text-right text-xs text-muted-foreground">
                          min
                        </span>
                      </div>
                    }
                  />
                </SettingsCard>

                <SettingsCard
                  title="Nudges"
                  status={statusFor("nudges", [
                    "waterMinutes",
                    "breakActiveMinutes",
                  ])}
                  statusTone={toneFor(["waterMinutes", "breakActiveMinutes"])}
                >
                  <SettingsRow
                    htmlFor="water-minutes"
                    title="Water nudge"
                    description="Waits while you are away, then plays once you return."
                    error={fieldErrors.waterMinutes}
                    control={
                      <div className="flex items-center gap-2.5">
                        <div className="flex items-center gap-1.5">
                          <Input
                            id="water-minutes"
                            aria-label="Water (minutes)"
                            aria-invalid={Boolean(fieldErrors.waterMinutes)}
                            type="number"
                            inputMode="numeric"
                            min={1}
                            max={180}
                            step={1}
                            disabled={!form.waterEnabled}
                            className="w-16 text-right tabular-nums"
                            value={form.waterMinutes}
                            onChange={(e) => updateField("waterMinutes", e.target.value)}
                            onBlur={() => flushSave("nudges")}
                            onKeyDown={(event) => {
                              if (event.key === "Enter") {
                                flushSave("nudges");
                              }
                            }}
                          />
                          <span
                            className={cn(
                              "w-6 text-xs text-muted-foreground",
                              !form.waterEnabled && "opacity-50",
                            )}
                          >
                            min
                          </span>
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
                    htmlFor="take-break-minutes"
                    title="Take-a-break nudge"
                    description="Treats away time as a break and restarts its count."
                    error={fieldErrors.breakActiveMinutes}
                    control={
                      <div className="flex items-center gap-2.5">
                        <div className="flex items-center gap-1.5">
                          <Input
                            id="take-break-minutes"
                            aria-label="Take-a-break active minutes"
                            aria-invalid={Boolean(fieldErrors.breakActiveMinutes)}
                            type="number"
                            inputMode="numeric"
                            min={1}
                            max={180}
                            step={1}
                            disabled={!form.breakEnabled}
                            className="w-16 text-right tabular-nums"
                            value={form.breakActiveMinutes}
                            onChange={(e) =>
                              updateField("breakActiveMinutes", e.target.value)
                            }
                            onBlur={() => flushSave("nudges")}
                            onKeyDown={(event) => {
                              if (event.key === "Enter") {
                                flushSave("nudges");
                              }
                            }}
                          />
                          <span
                            className={cn(
                              "w-6 text-xs text-muted-foreground",
                              !form.breakEnabled && "opacity-50",
                            )}
                          >
                            min
                          </span>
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

                <AdvancedDisclosure
                  label="Advanced tuning"
                  defaultOpen={sectionHasError([
                    "randomDailyCap",
                    "randomCooldown",
                    "awayMinutes",
                  ])}
                >
                  <SettingsCard
                    status={statusFor("advanced", [
                      "randomDailyCap",
                      "randomCooldown",
                      "awayMinutes",
                    ])}
                    statusTone={toneFor([
                      "randomDailyCap",
                      "randomCooldown",
                      "awayMinutes",
                    ])}
                  >
                    <NumberRow
                      id="daily-cap"
                      title="Daily cap"
                      description="Maximum random appearances allowed per day."
                      value={form.randomDailyCap}
                      min={1}
                      max={24}
                      unit="visits"
                      unitClassName="w-9 text-left"
                      disabled={!form.randomEnabled}
                      error={fieldErrors.randomDailyCap}
                      onChange={(v) => updateField("randomDailyCap", v)}
                      onBlur={() => flushSave("advanced")}
                    />
                    <NumberRow
                      id="cooldown-minutes"
                      title="Send away cooldown"
                      description="Quiet period after you dismiss a character early."
                      value={form.randomCooldown}
                      min={1}
                      max={480}
                      unit="min"
                      unitClassName="w-9 text-left"
                      disabled={!form.randomEnabled}
                      error={fieldErrors.randomCooldown}
                      onChange={(v) => updateField("randomCooldown", v)}
                      onBlur={() => flushSave("advanced")}
                    />
                    <NumberRow
                      id="away-minutes"
                      title="Away threshold"
                      description="Minutes without input before Aside counts you as away."
                      value={form.awayMinutes}
                      min={1}
                      max={180}
                      unit="min"
                      unitClassName="w-9 text-left"
                      error={fieldErrors.awayMinutes}
                      onChange={(v) => updateField("awayMinutes", v)}
                      onBlur={() => flushSave("advanced")}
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
                  description="Shared lines used when a character does not define its own dialogue for a trigger."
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
                  description="The last seven days of triggers and visit outcomes, stored locally."
                  actions={
                    <Button
                      size="xs"
                      variant="outline"
                      disabled={visitsBusy}
                      onClick={() => void refreshVisits()}
                    >
                      <HugeiconsIcon
                        icon={RefreshIcon}
                        className="size-3.5"
                        strokeWidth={1.8}
                      />
                      Refresh
                    </Button>
                  }
                />

                {visitCounts.all > 0 ? (
                  <div className="overflow-x-auto pb-0.5">
                    <SegmentedControl
                      ariaLabel="Filter visits by outcome"
                      value={outcomeFilter}
                      options={filterOptions}
                      onValueChange={(next) => {
                        setOutcomeFilter(next);
                        setVisitsOffset(0);
                      }}
                    />
                  </div>
                ) : null}

                {visits.length === 0 ? (
                  <EmptyState
                    icon={HistoryIcon}
                    title={
                      visitCounts.all === 0
                        ? "No visits yet"
                        : "No matching visits"
                    }
                    description={
                      visitCounts.all === 0
                        ? "Trigger Make an appearance from General or the tray to see one here."
                        : "Try switching the outcome filter back to All."
                    }
                  />
                ) : (
                  <div className="space-y-4">
                    {groupedVisits.map((group) => (
                      <SettingsCard
                        key={group.dayKey}
                        title={group.label}
                        className="[contain:layout_style]"
                      >
                        {group.items.map((visit, index) => {
                          const detail = visitDetail(visit);
                          return (
                            <div
                              key={`${visit.atUtcMs}-${visit.trigger}-${visit.outcome}-${index}`}
                              className="flex items-center justify-between gap-4 px-4 py-2 text-sm"
                            >
                              <div className="min-w-0 flex-1 space-y-0.5">
                                <p className="truncate text-[0.8125rem] leading-5 font-medium text-foreground">
                                  {visit.label ?? TRIGGER_KIND[visit.trigger] ?? visit.trigger}
                                </p>
                                {detail ? (
                                  <p className="text-xs leading-4 text-muted-foreground">
                                    {detail}
                                  </p>
                                ) : null}
                              </div>
                              <div className="flex shrink-0 items-center gap-3">
                                <Badge variant={OUTCOME_BADGE[visit.outcome]} dot>
                                  {OUTCOME_LABEL[visit.outcome]}
                                </Badge>
                                <span
                                  title={formatVisitFullTime(visit.atUtcMs)}
                                  className="w-[4.25rem] text-right text-[0.6875rem] text-muted-foreground tabular-nums"
                                >
                                  {formatVisitTime(visit.atUtcMs)}
                                </span>
                              </div>
                            </div>
                          );
                        })}
                      </SettingsCard>
                    ))}

                    {visitsTotal > VISITS_PAGE_SIZE ? (
                      <div className="flex items-center justify-between gap-3 pt-1">
                        <p className="text-xs text-muted-foreground tabular-nums">
                          {visitsRangeStart}–{visitsRangeEnd} of {visitsTotal}
                          <span className="mx-1.5 text-muted-foreground/45">·</span>
                          Page {visitsPageIndex + 1} of {visitsPageCount}
                        </p>
                        <div className="flex items-center gap-1.5">
                          <Button
                            size="xs"
                            variant="outline"
                            disabled={visitsBusy || visitsOffset === 0}
                            onClick={() =>
                              setVisitsOffset((current) =>
                                Math.max(0, current - VISITS_PAGE_SIZE),
                              )
                            }
                          >
                            Previous
                          </Button>
                          <Button
                            size="xs"
                            variant="outline"
                            disabled={
                              visitsBusy ||
                              visitsOffset + VISITS_PAGE_SIZE >= visitsTotal
                            }
                            onClick={() =>
                              setVisitsOffset(
                                (current) => current + VISITS_PAGE_SIZE,
                              )
                            }
                          >
                            Next
                          </Button>
                        </div>
                      </div>
                    ) : null}
                  </div>
                )}
              </>
            ) : null}

            {page === "cli" ? (
              <>
                <PageHeader
                  title="CLI & skills"
                  description="Set up the local aside command and install the skill into your AI harnesses."
                />
                <CliSetupSection onNotice={setNotice} onError={setError} />
                <SkillSection onNotice={setNotice} onError={setError} />
              </>
            ) : null}

            {page === "about" ? (
              <>
                <PageHeader
                  title="About"
                  description="Version details, project links, license, and credits."
                />
                <AboutSection
                  appVersion={appVersion}
                  onNotice={setNotice}
                  onError={setError}
                />
              </>
            ) : null}

            {error ? <InlineAlert tone="error">{error}</InlineAlert> : null}
            {notice ? <InlineAlert tone="notice">{notice}</InlineAlert> : null}
          </div>
        </main>
      </div>
    </div>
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
  unitClassName = "w-6 text-right",
  disabled = false,
  error,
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
  unitClassName?: string;
  disabled?: boolean;
  error?: string | null;
  onChange: (value: string) => void;
  onBlur: () => void;
}) {
  return (
    <SettingsRow
      htmlFor={id}
      title={title}
      description={description}
      disabled={disabled}
      error={error}
      control={
        <div className="flex items-center gap-1.5">
          <Input
            id={id}
            type="number"
            inputMode="numeric"
            min={min}
            max={max}
            step={1}
            disabled={disabled}
            aria-invalid={Boolean(error)}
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
          <span
            className={cn(
              "text-xs text-muted-foreground",
              unitClassName,
              disabled && "opacity-50",
            )}
          >
            {unit}
          </span>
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
  displayMode: DisplayMode;
  displayKey: string | null;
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
    displayMode: settings.displayMode,
    displayKey: settings.displayKey,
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

function parseRange(
  value: string,
  label: string,
  min: number,
  max: number,
): { value: number | null; error: string | null } {
  if (value.trim() === "") {
    return { value: null, error: `${label} must be a whole number.` };
  }
  const parsed = Number(value);
  if (!Number.isInteger(parsed)) {
    return { value: null, error: `${label} must be a whole number.` };
  }
  if (parsed < min || parsed > max) {
    return { value: null, error: `Enter a number between ${min} and ${max}.` };
  }
  return { value: parsed, error: null };
}

function validateScheduleForm(candidate: FormState) {
  const errors: Partial<Record<ScheduleErrorField, string>> = {};

  const work = parseRange(candidate.workMinutes, "Work interval", 1, 180);
  if (work.error) errors.workMinutes = work.error;

  const rest = parseRange(candidate.breakMinutes, "Break interval", 1, 180);
  if (rest.error) errors.breakMinutes = rest.error;

  const snooze = parseRange(candidate.snoozeMinutes, "Snooze appearances", 5, 480);
  if (snooze.error) errors.snoozeMinutes = snooze.error;

  let activeStart: number | null = null;
  let activeEnd: number | null = null;
  try {
    activeStart = parseTime(candidate.randomActiveStart, "Active hours start");
    activeEnd = parseTime(candidate.randomActiveEnd, "Active hours end");
    if (activeStart >= activeEnd) {
      errors.activeHours = "Start time must be before end time.";
    }
  } catch (err) {
    errors.activeHours = messageOf(err);
  }

  const intervalMin = parseRange(
    candidate.randomIntervalMin,
    "Interval minimum",
    1,
    180,
  );
  const intervalMax = parseRange(
    candidate.randomIntervalMax,
    "Interval maximum",
    1,
    180,
  );
  if (intervalMin.error) {
    errors.intervalRange = intervalMin.error;
  } else if (intervalMax.error) {
    errors.intervalRange = intervalMax.error;
  } else if (
    intervalMin.value !== null &&
    intervalMax.value !== null &&
    intervalMin.value > intervalMax.value
  ) {
    errors.intervalRange = "Minimum must be at most the maximum.";
  }

  const dailyCap = parseRange(candidate.randomDailyCap, "Daily cap", 1, 24);
  if (dailyCap.error) errors.randomDailyCap = dailyCap.error;

  const cooldown = parseRange(
    candidate.randomCooldown,
    "Send away cooldown",
    1,
    480,
  );
  if (cooldown.error) errors.randomCooldown = cooldown.error;

  const water = parseRange(candidate.waterMinutes, "Water", 1, 180);
  if (water.error) errors.waterMinutes = water.error;

  const breakActive = parseRange(
    candidate.breakActiveMinutes,
    "Take-a-break",
    1,
    180,
  );
  if (breakActive.error) errors.breakActiveMinutes = breakActive.error;

  const away = parseRange(candidate.awayMinutes, "Away threshold", 1, 180);
  if (away.error) errors.awayMinutes = away.error;

  if (Object.keys(errors).length > 0) {
    return { errors, payload: null };
  }

  return {
    errors: null,
    payload: {
      workMinutes: work.value!,
      breakMinutes: rest.value!,
      snoozeMinutes: snooze.value!,
      randomEnabled: candidate.randomEnabled,
      randomActiveStartMinutes: activeStart!,
      randomActiveEndMinutes: activeEnd!,
      randomIntervalMinMinutes: intervalMin.value!,
      randomIntervalMaxMinutes: intervalMax.value!,
      randomDailyCap: dailyCap.value!,
      randomCooldownMinutes: cooldown.value!,
      waterEnabled: candidate.waterEnabled,
      waterMinutes: water.value!,
      breakEnabled: candidate.breakEnabled,
      breakActiveMinutes: breakActive.value!,
      awayMinutes: away.value!,
      startHidden: candidate.startHidden,
      displayMode: candidate.displayMode,
      displayKey: candidate.displayKey,
    },
  };
}

function visitDetail(visit: RecentVisit): string | null {
  if (!visit.reason) {
    return null;
  }
  if (
    visit.outcome === "presented" &&
    visit.reason === "The Character reached the Stage."
  ) {
    return null;
  }
  return visit.reason;
}

function formatVisitDay(date: Date) {
  const now = new Date();
  const startOfToday = new Date(now.getFullYear(), now.getMonth(), now.getDate()).getTime();
  const startOfDate = new Date(date.getFullYear(), date.getMonth(), date.getDate()).getTime();
  const diffDays = Math.round((startOfToday - startOfDate) / 86_400_000);
  if (diffDays === 0) {
    return "Today";
  }
  if (diffDays === 1) {
    return "Yesterday";
  }
  return date.toLocaleDateString(undefined, { month: "short", day: "numeric" });
}

function formatVisitTime(atUtcMs: number) {
  return new Date(atUtcMs).toLocaleTimeString(undefined, {
    hour: "numeric",
    minute: "2-digit",
  });
}

function formatVisitFullTime(atUtcMs: number) {
  return new Date(atUtcMs).toLocaleString();
}
