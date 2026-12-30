import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { HugeiconsIcon } from "@hugeicons/react";
import {
  ArrowLeft01Icon,
  ArrowRight01Icon,
  CheckmarkCircle02Icon,
  PlayIcon,
  Settings01Icon,
} from "@hugeicons/core-free-icons";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Switch } from "@/components/ui/switch";
import {
  InlineAlert,
  SettingsCard,
  SettingsRow,
} from "@/components/ui/settings-primitives";
import { cn } from "@/lib/utils";
import asideLogo from "@/assets/aside-logo.png";
import {
  completeOnboarding,
  loadAutostartStatus,
  loadCharacterInventory,
  loadSettings,
  openSettingsWindow,
  reportOnboardingReady,
  saveSettings,
  selectCharacter,
  setAutostartEnabled,
  triggerTestAppearance,
  type AutostartStatus,
} from "@/settings/ipc";
import {
  characterInventorySchema,
  type CharacterInventory,
} from "@/settings/characters";
import { settingsSchema, type Settings } from "@/settings/schema";
import { CliSetupSection } from "@/settings/CliSetupSection";
import { SkillSection } from "@/settings/SkillSection";
import { CharacterAvatar } from "@/settings/CharacterAvatar";
import { CharacterPreview3D } from "@/settings/CharacterPreview3D";
import { StagePreview } from "@/settings/StagePreview";
import { isMacPlatform, WindowTitlebar } from "@/settings/WindowTitlebar";
import { messageOf } from "@/settings/errors";

const STEPS = [
  { id: "welcome", label: "Welcome" },
  { id: "focus", label: "Character & focus" },
  { id: "cli", label: "CLI & skills" },
  { id: "startup", label: "Startup" },
  { id: "ready", label: "Ready" },
] as const;

function formatTime(totalMinutes: number): string {
  const clamped = Math.max(0, Math.min(24 * 60 - 1, totalMinutes));
  const hours = Math.floor(clamped / 60);
  const minutes = clamped % 60;
  return `${String(hours).padStart(2, "0")}:${String(minutes).padStart(2, "0")}`;
}

function formatDisplayTime(totalMinutes: number): string {
  const clamped = Math.max(0, Math.min(24 * 60 - 1, totalMinutes));
  const date = new Date();
  date.setHours(Math.floor(clamped / 60), clamped % 60, 0, 0);
  return date.toLocaleTimeString(undefined, {
    hour: "numeric",
    minute: "2-digit",
  });
}

function parseTime(value: string, label: string): number {
  const parts = value.split(":");
  if (parts.length !== 2) {
    throw new Error(`${label} must be a valid time.`);
  }
  const hours = Number(parts[0]);
  const minutes = Number(parts[1]);
  if (
    !Number.isInteger(hours) ||
    !Number.isInteger(minutes) ||
    hours < 0 ||
    hours > 23 ||
    minutes < 0 ||
    minutes > 59
  ) {
    throw new Error(`${label} must be a valid time.`);
  }
  return hours * 60 + minutes;
}

function parseInteger(value: string, label: string): number {
  const parsed = Number(value);
  if (!Number.isInteger(parsed)) {
    throw new Error(`${label} must be a whole number.`);
  }
  return parsed;
}

async function closeCurrentWindow() {
  try {
    await getCurrentWindow().close();
  } catch {
    // Ignore outside Tauri runtime.
  }
}

export function OnboardingApp() {
  const mac = isMacPlatform();
  const [stepIndex, setStepIndex] = useState(0);
  const [settings, setSettings] = useState<Settings | null>(null);
  const [inventory, setInventory] = useState<CharacterInventory | null>(null);
  const [autostart, setAutostart] = useState<AutostartStatus | null>(null);
  const [autostartBusy, setAutostartBusy] = useState(false);
  const [selectingId, setSelectingId] = useState<string | null>(null);
  const [finishing, setFinishing] = useState(false);
  const [notice, setNotice] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [saveMessage, setSaveMessage] = useState<string | null>(null);
  const [saveTone, setSaveTone] = useState<"neutral" | "error">("neutral");

  const [workMinutes, setWorkMinutes] = useState("25");
  const [breakMinutes, setBreakMinutes] = useState("5");
  const [activeStart, setActiveStart] = useState("09:00");
  const [activeEnd, setActiveEnd] = useState("18:00");
  const [dailyCap, setDailyCap] = useState("6");
  const [startHidden, setStartHidden] = useState(true);

  const mainRef = useRef<HTMLElement>(null);
  const settingsRef = useRef<Settings | null>(null);
  const saveTimerRef = useRef<number | null>(null);

  const syncFormFromSettings = useCallback((loaded: Settings) => {
    settingsRef.current = loaded;
    setSettings(loaded);
    setWorkMinutes(String(loaded.workMinutes));
    setBreakMinutes(String(loaded.breakMinutes));
    setActiveStart(formatTime(loaded.randomActiveStartMinutes));
    setActiveEnd(formatTime(loaded.randomActiveEndMinutes));
    setDailyCap(String(loaded.randomDailyCap));
    setStartHidden(loaded.startHidden);
  }, []);

  useEffect(() => {
    let cancelled = false;

    async function load() {
      try {
        const [loadedSettings, loadedInventory, loadedAutostart] =
          await Promise.all([
            loadSettings(),
            loadCharacterInventory().catch(() => null),
            loadAutostartStatus().catch(() => null),
          ]);
        if (cancelled) {
          return;
        }
        syncFormFromSettings(loadedSettings);
        if (loadedInventory) {
          setInventory(loadedInventory);
        }
        if (loadedAutostart) {
          setAutostart(loadedAutostart);
        }
      } catch (loadError) {
        if (!cancelled) {
          setError(messageOf(loadError));
        }
      } finally {
        if (!cancelled) {
          try {
            await reportOnboardingReady();
          } catch (readyError) {
            console.error("Failed to signal onboarding ready.", readyError);
          }
        }
      }
    }

    void load();
    return () => {
      cancelled = true;
    };
  }, [syncFormFromSettings]);

  useEffect(() => {
    let cleaned = false;
    let unlistenCharacters: (() => void) | undefined;
    let unlistenSettings: (() => void) | undefined;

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

    void listen("settings://changed", (event) => {
      const parsed = settingsSchema.safeParse(event.payload);
      if (parsed.success) {
        syncFormFromSettings(parsed.data);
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
      unlistenCharacters?.();
      unlistenSettings?.();
      if (saveTimerRef.current !== null) {
        window.clearTimeout(saveTimerRef.current);
      }
    };
  }, [syncFormFromSettings]);

  const availableCharacters = useMemo(() => {
    if (!inventory) {
      return [];
    }
    return inventory.characters.filter(
      (character) => character.available && character.enabled,
    );
  }, [inventory]);

  const selectedCharacter = useMemo(() => {
    if (!inventory) {
      return null;
    }
    return (
      inventory.characters.find(
        (character) => character.id === inventory.selectedId,
      ) ??
      availableCharacters[0] ??
      null
    );
  }, [inventory, availableCharacters]);

  const commitSettings = useCallback(
    async (overrides?: Partial<{
      workMinutes: string;
      breakMinutes: string;
      activeStart: string;
      activeEnd: string;
      dailyCap: string;
      startHidden: boolean;
    }>) => {
      const current = settingsRef.current;
      if (!current) {
        return true;
      }
      const nextWork = overrides?.workMinutes ?? workMinutes;
      const nextBreak = overrides?.breakMinutes ?? breakMinutes;
      const nextStart = overrides?.activeStart ?? activeStart;
      const nextEnd = overrides?.activeEnd ?? activeEnd;
      const nextCap = overrides?.dailyCap ?? dailyCap;
      const nextStartHidden = overrides?.startHidden ?? startHidden;

      try {
        const saved = await saveSettings({
          workMinutes: parseInteger(nextWork, "Work interval"),
          breakMinutes: parseInteger(nextBreak, "Break interval"),
          snoozeMinutes: current.snoozeMinutes,
          randomEnabled: current.randomEnabled,
          randomActiveStartMinutes: parseTime(nextStart, "Active hours start"),
          randomActiveEndMinutes: parseTime(nextEnd, "Active hours end"),
          randomIntervalMinMinutes: current.randomIntervalMinMinutes,
          randomIntervalMaxMinutes: current.randomIntervalMaxMinutes,
          randomDailyCap: parseInteger(nextCap, "Daily cap"),
          randomCooldownMinutes: current.randomCooldownMinutes,
          waterEnabled: current.waterEnabled,
          waterMinutes: current.waterMinutes,
          breakEnabled: current.breakEnabled,
          breakActiveMinutes: current.breakActiveMinutes,
          awayMinutes: current.awayMinutes,
          startHidden: nextStartHidden,
          displayMode: current.displayMode,
          displayKey: current.displayKey,
        });
        settingsRef.current = saved;
        setSettings(saved);
        setSaveMessage("Saved");
        setSaveTone("neutral");
        setError(null);
        if (saveTimerRef.current !== null) {
          window.clearTimeout(saveTimerRef.current);
        }
        saveTimerRef.current = window.setTimeout(() => {
          setSaveMessage(null);
          setSaveTone("neutral");
        }, 1800);
        return true;
      } catch (saveError) {
        const msg = messageOf(saveError);
        setSaveMessage(msg);
        setSaveTone("error");
        setError(msg);
        return false;
      }
    },
    [workMinutes, breakMinutes, activeStart, activeEnd, dailyCap, startHidden],
  );

  async function onTestAppearance() {
    setError(null);
    try {
      await triggerTestAppearance();
      setNotice(
        `${selectedCharacter?.displayName ?? "Scout"} is stepping onto your screen.`,
      );
    } catch (triggerError) {
      setError(messageOf(triggerError));
    }
  }

  async function onSelectCharacter(id: string) {
    if (selectingId || inventory?.selectedId === id) {
      return;
    }
    setSelectingId(id);
    setError(null);
    try {
      const updated = await selectCharacter(id);
      setInventory(updated);
    } catch (selectError) {
      setError(messageOf(selectError));
    } finally {
      setSelectingId(null);
    }
  }

  async function onToggleAutostart(checked: boolean) {
    setAutostartBusy(true);
    setError(null);
    try {
      const updated = await setAutostartEnabled(checked);
      setAutostart(updated);
    } catch (toggleError) {
      setError(messageOf(toggleError));
    } finally {
      setAutostartBusy(false);
    }
  }

  async function onFinish(alsoOpenSettings = false) {
    if (finishing) {
      return;
    }
    setFinishing(true);
    setError(null);
    try {
      await completeOnboarding();
      if (alsoOpenSettings) {
        await openSettingsWindow();
      }
      await closeCurrentWindow();
    } catch (finishError) {
      setError(messageOf(finishError));
      setFinishing(false);
    }
  }

  function goToStep(next: number) {
    setError(null);
    setNotice(null);
    setStepIndex(Math.max(0, Math.min(STEPS.length - 1, next)));
    mainRef.current?.scrollTo({ top: 0 });
  }

  const currentStep = STEPS[stepIndex]!;
  const isLastStep = stepIndex === STEPS.length - 1;
  const rawCompanionName = (selectedCharacter?.displayName ?? "Scout").trim();
  const companionName = rawCompanionName
    ? rawCompanionName[0]!.toUpperCase() + rawCompanionName.slice(1)
    : "Scout";

  return (
    <div
      className={cn(
        "flex h-screen flex-col overflow-hidden bg-background text-foreground",
        !mac && "border border-border",
      )}
    >
      <WindowTitlebar
        section="Aside"
        title="Getting started"
        leading={
          <img
            src={asideLogo}
            alt=""
            aria-hidden="true"
            draggable={false}
            data-tauri-drag-region
            className="size-6 shrink-0 select-none [filter:drop-shadow(0_1px_1.5px_rgba(0,0,0,0.1))] dark:[filter:drop-shadow(0_0_0.6px_rgba(255,255,255,0.35))_drop-shadow(0_2px_6px_rgba(0,0,0,0.5))]"
          />
        }
        showMaximize={false}
        onClose={() => void onFinish(false)}
      />

      {/* Step progress bar */}
      <div className="flex shrink-0 items-center justify-between gap-4 border-b border-border px-6 py-3">
        <nav aria-label="Onboarding steps" className="flex items-center gap-1.5 overflow-x-auto">
          {STEPS.map((step, index) => {
            const active = index === stepIndex;
            const done = index < stepIndex;
            return (
              <button
                key={step.id}
                type="button"
                aria-current={active ? "step" : undefined}
                onClick={() => goToStep(index)}
                className={cn(
                  "inline-flex shrink-0 cursor-pointer items-center gap-1.5 rounded-[var(--control-radius)] px-2.5 py-1 text-xs font-medium whitespace-nowrap transition-colors outline-none focus-visible:ring-2 focus-visible:ring-ring",
                  active
                    ? "bg-brand-soft text-foreground"
                    : done
                      ? "text-foreground/80 hover:bg-muted/60"
                      : "text-muted-foreground hover:bg-muted/50 hover:text-foreground",
                )}
              >
                <span
                  aria-hidden="true"
                  className={cn(
                    "flex size-4 items-center justify-center rounded-full text-[0.625rem] font-semibold tabular-nums",
                    active
                      ? "bg-brand text-brand-foreground"
                      : done
                        ? "bg-status-success/20 text-status-success"
                        : "bg-muted text-muted-foreground",
                  )}
                >
                  {done ? "✓" : index + 1}
                </span>
                <span>{step.label}</span>
              </button>
            );
          })}
        </nav>

        {!isLastStep ? (
          <Button
            size="xs"
            variant="ghost"
            disabled={finishing}
            onClick={() => void onFinish(false)}
          >
            Skip setup
          </Button>
        ) : null}
      </div>

      {/* Main step body */}
      <main ref={mainRef} className="min-h-0 flex-1 overflow-y-auto px-6 py-4">
        <div className="mx-auto flex w-full max-w-[38rem] flex-col gap-3.5">
          {currentStep.id === "welcome" ? (
            <>
              <div className="flex flex-col gap-1">
                <h1 className="text-[1.25rem] leading-7 font-semibold tracking-tight text-foreground">
                  Meet {companionName}
                </h1>
                <p className="text-[0.875rem] leading-5 text-muted-foreground">
                  Aside brings a quiet companion onto your screen between stretches of
                  work. Everything stays on this computer and no account is required.
                </p>
              </div>

              <div className="aside-dither-glow relative flex min-h-[14.75rem] flex-col items-center justify-between gap-3 rounded-[var(--radius)] border border-border bg-card p-4">
                <div className="relative z-10 flex w-full items-center justify-between">
                  <span className="inline-flex items-center gap-1.5 text-[0.6875rem] font-medium text-muted-foreground">
                    <span aria-hidden="true" className="size-1.5 rounded-full bg-brand" />
                    Live preview
                  </span>
                  <span className="text-[0.6875rem] text-muted-foreground/65">
                    Drag to turn
                  </span>
                </div>

                <div className="relative z-10 flex w-full flex-col items-center gap-3 sm:flex-row sm:justify-center sm:gap-5">
                  <CharacterPreview3D
                    characterId={selectedCharacter?.id ?? "scout"}
                    displayName={companionName}
                    frameless
                    className="h-[11.25rem] w-[11.25rem] shrink-0"
                  />
                  <div className="aside-glass flex max-w-[17.5rem] items-start gap-2 rounded-2xl border px-4 py-3 text-[0.8125rem] leading-5 font-medium text-foreground shadow-lg">
                    <span
                      aria-hidden="true"
                      className="mt-[0.4375rem] size-1.5 shrink-0 rounded-full bg-brand"
                    />
                    <span>
                      Hi. I will stay out of the way while you focus, then drop by when it
                      is time to pause.
                    </span>
                  </div>
                </div>

                <div className="relative z-10 flex items-center gap-2">
                  <Button
                    size="sm"
                    variant="outline"
                    className="bg-card/85 backdrop-blur-sm hover:bg-card dark:bg-card/80 dark:hover:bg-card"
                    onClick={() => void onTestAppearance()}
                  >
                    <HugeiconsIcon
                      icon={PlayIcon}
                      className="size-3.5"
                      strokeWidth={1.8}
                    />
                    Make an appearance
                  </Button>
                </div>
              </div>

              <p className="text-xs leading-5 text-muted-foreground">
                Automatic visits wait until you finish or skip setup. You can close this
                window anytime and Aside will stay quiet in your tray.
              </p>
            </>
          ) : null}

          {currentStep.id === "focus" ? (
            <>
              <div className="flex flex-col gap-1">
                <h1 className="text-[1.125rem] leading-6 font-semibold tracking-tight">
                  Character & focus defaults
                </h1>
                <p className="text-[0.8125rem] leading-5 text-muted-foreground">
                  Choose who visits and tune the basic rhythm. Every value saves right
                  away and can be adjusted later in Settings.
                </p>
              </div>

              <section className="space-y-2">
                <div className="space-y-0.5 px-0.5">
                  <h2 className="text-[0.875rem] leading-5 font-semibold tracking-[-0.005em] text-foreground">
                    Character
                  </h2>
                  <p className="text-xs leading-4 text-muted-foreground">
                    More characters can be imported later in Settings → Characters.
                  </p>
                </div>

                {availableCharacters.length > 0 ? (
                  <div className="grid grid-cols-2 gap-2 sm:grid-cols-3">
                    {availableCharacters.map((character) => {
                      const isSelected = inventory?.selectedId === character.id;
                      const subtitle =
                        character.author ||
                        (character.source === "builtin"
                          ? "Built-in"
                          : character.source === "development"
                            ? "Dev"
                            : "Imported");
                      return (
                        <button
                          key={character.id}
                          type="button"
                          aria-pressed={isSelected}
                          disabled={selectingId !== null}
                          onClick={() => void onSelectCharacter(character.id)}
                          className={cn(
                            "flex min-w-0 cursor-pointer items-center gap-2.5 rounded-[var(--control-radius)] border px-2.5 py-2 text-left transition-colors outline-none focus-visible:ring-2 focus-visible:ring-ring",
                            isSelected
                              ? "border-brand bg-brand-soft/45"
                              : "border-border bg-card hover:border-foreground/20 hover:bg-muted/35",
                          )}
                        >
                          <CharacterAvatar
                            id={character.id}
                            name={character.displayName}
                            version={character.version}
                            source={character.source}
                            size="sm"
                          />
                          <div className="min-w-0 flex-1">
                            <div className="flex items-center gap-1.5">
                              <span className="truncate text-[0.8125rem] leading-4 font-medium text-foreground">
                                {character.displayName}
                              </span>
                              {isSelected ? (
                                <span
                                  aria-label="Selected"
                                  className="ml-auto size-1.5 shrink-0 rounded-full bg-brand"
                                />
                              ) : null}
                            </div>
                            <div className="truncate text-[0.6875rem] leading-4 text-muted-foreground">
                              {subtitle}
                            </div>
                          </div>
                        </button>
                      );
                    })}
                  </div>
                ) : (
                  <div className="rounded-[var(--radius)] border border-border bg-card px-4 py-3 text-xs text-muted-foreground">
                    Scout is ready to visit.
                  </div>
                )}
              </section>

              <SettingsCard
                title="Focus rhythm"
                description="Set interval lengths and when random appearances may happen."
                status={saveMessage}
                statusTone={saveTone}
              >
                <SettingsRow
                  htmlFor="onboarding-work-minutes"
                  title="Work interval"
                  description="Minutes per focused stretch."
                  control={
                    <div className="flex items-center gap-1.5">
                      <Input
                        id="onboarding-work-minutes"
                        aria-label="Work interval (minutes)"
                        type="number"
                        inputMode="numeric"
                        min={1}
                        max={180}
                        step={1}
                        className="w-16 text-right tabular-nums"
                        value={workMinutes}
                        onChange={(e) => setWorkMinutes(e.target.value)}
                        onBlur={() => void commitSettings()}
                        onKeyDown={(e) => {
                          if (e.key === "Enter") {
                            void commitSettings();
                          }
                        }}
                      />
                      <span className="w-8 text-left text-xs text-muted-foreground">
                        min
                      </span>
                    </div>
                  }
                />
                <SettingsRow
                  htmlFor="onboarding-break-minutes"
                  title="Break interval"
                  description="Minutes to step back between work stretches."
                  control={
                    <div className="flex items-center gap-1.5">
                      <Input
                        id="onboarding-break-minutes"
                        aria-label="Break interval (minutes)"
                        type="number"
                        inputMode="numeric"
                        min={1}
                        max={180}
                        step={1}
                        className="w-16 text-right tabular-nums"
                        value={breakMinutes}
                        onChange={(e) => setBreakMinutes(e.target.value)}
                        onBlur={() => void commitSettings()}
                        onKeyDown={(e) => {
                          if (e.key === "Enter") {
                            void commitSettings();
                          }
                        }}
                      />
                      <span className="w-8 text-left text-xs text-muted-foreground">
                        min
                      </span>
                    </div>
                  }
                />
                <SettingsRow
                  title="Active hours"
                  description="Only trigger random appearances inside this local window."
                  control={
                    <div className="flex items-center gap-1.5">
                      <Input
                        aria-label="Active hours start"
                        type="time"
                        className="w-[7.25rem] tabular-nums"
                        value={activeStart}
                        onChange={(e) => {
                          setActiveStart(e.target.value);
                          void commitSettings({ activeStart: e.target.value });
                        }}
                      />
                      <span className="text-xs text-muted-foreground">to</span>
                      <Input
                        aria-label="Active hours end"
                        type="time"
                        className="w-[7.25rem] tabular-nums"
                        value={activeEnd}
                        onChange={(e) => {
                          setActiveEnd(e.target.value);
                          void commitSettings({ activeEnd: e.target.value });
                        }}
                      />
                    </div>
                  }
                />
                <SettingsRow
                  htmlFor="onboarding-daily-cap"
                  title="Daily cap"
                  description="Maximum random appearances per day."
                  control={
                    <div className="flex items-center gap-1.5">
                      <Input
                        id="onboarding-daily-cap"
                        aria-label="Daily cap"
                        type="number"
                        inputMode="numeric"
                        min={1}
                        max={24}
                        step={1}
                        className="w-16 text-right tabular-nums"
                        value={dailyCap}
                        onChange={(e) => setDailyCap(e.target.value)}
                        onBlur={() => void commitSettings()}
                        onKeyDown={(e) => {
                          if (e.key === "Enter") {
                            void commitSettings();
                          }
                        }}
                      />
                      <span className="w-8 text-left text-xs text-muted-foreground">
                        / day
                      </span>
                    </div>
                  }
                />
              </SettingsCard>
            </>
          ) : null}

          {currentStep.id === "cli" ? (
            <>
              <div className="flex flex-col gap-1">
                <h1 className="text-[1.125rem] leading-6 font-semibold tracking-tight">
                  CLI & agent skills
                </h1>
                <p className="text-[0.8125rem] leading-5 text-muted-foreground">
                  Optional setup so terminals and local AI harnesses can control Aside.
                  You can skip this and set it up anytime in Settings → CLI & skills.
                </p>
              </div>
              <CliSetupSection onNotice={setNotice} onError={setError} />
              <SkillSection onNotice={setNotice} onError={setError} />
            </>
          ) : null}

          {currentStep.id === "startup" ? (
            <>
              <div className="flex items-start justify-between gap-4">
                <div className="flex flex-col gap-1">
                  <h1 className="text-[1.125rem] leading-6 font-semibold tracking-tight">
                    Startup behavior
                  </h1>
                  <p className="text-[0.8125rem] leading-5 text-muted-foreground">
                    Decide how Aside starts on this computer.
                  </p>
                </div>
                {saveMessage ? (
                  <p
                    role="status"
                    aria-live="polite"
                    className={cn(
                      "shrink-0 pt-1 text-[0.6875rem] leading-4 font-medium tabular-nums",
                      saveTone === "error"
                        ? "text-destructive"
                        : "text-muted-foreground",
                    )}
                  >
                    {saveMessage}
                  </p>
                ) : null}
              </div>

              <SettingsCard>
                <SettingsRow
                  title="Start hidden"
                  description="Launch quietly into the system tray on startup without opening Settings."
                  control={
                    <Switch
                      aria-label="Start hidden"
                      checked={startHidden}
                      onCheckedChange={(checked) => {
                        setStartHidden(checked);
                        void commitSettings({ startHidden: checked });
                      }}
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

              <p className="text-xs leading-5 text-muted-foreground">
                You can change these anytime in Settings → General.
              </p>
            </>
          ) : null}

          {currentStep.id === "ready" ? (
            <>
              <div className="flex items-start gap-2.5">
                <HugeiconsIcon
                  icon={CheckmarkCircle02Icon}
                  className="mt-0.5 size-5 shrink-0 text-status-success"
                  strokeWidth={1.8}
                />
                <div className="flex flex-col gap-1">
                  <h1 className="text-[1.125rem] leading-6 font-semibold tracking-tight">
                    You are all set
                  </h1>
                  <p className="text-[0.8125rem] leading-5 text-muted-foreground">
                    Aside will sit quietly in the tray and let {companionName} visit
                    when it is time. Reopen this walkthrough anytime from Settings →
                    General → Advanced & diagnostics.
                  </p>
                </div>
              </div>

              <StagePreview
                characterId={selectedCharacter?.id}
                characterName={companionName}
                characterVersion={selectedCharacter?.version}
                characterSource={selectedCharacter?.source}
                sampleLine="I will stay quiet in the tray until you are ready."
              />

              <SettingsCard title="Summary">
                <div className="grid divide-y divide-border sm:grid-cols-2 sm:divide-x sm:divide-y-0">
                  <div className="divide-y divide-border">
                    <div className="flex flex-col gap-0.5 px-4 py-2.5">
                      <span className="text-[0.6875rem] font-medium text-muted-foreground">
                        Character
                      </span>
                      <span className="truncate text-[0.8125rem] font-medium text-foreground">
                        {companionName}
                      </span>
                    </div>
                    <div className="flex flex-col gap-0.5 px-4 py-2.5">
                      <span className="text-[0.6875rem] font-medium text-muted-foreground">
                        Focus timer
                      </span>
                      <span className="text-[0.8125rem] font-medium text-foreground tabular-nums">
                        {settings?.workMinutes ?? workMinutes} min work ·{" "}
                        {settings?.breakMinutes ?? breakMinutes} min break
                      </span>
                    </div>
                  </div>
                  <div className="divide-y divide-border">
                    <div className="flex flex-col gap-0.5 px-4 py-2.5">
                      <span className="text-[0.6875rem] font-medium text-muted-foreground">
                        Random window
                      </span>
                      <span className="text-[0.8125rem] font-medium text-foreground tabular-nums">
                        {settings?.randomEnabled === false
                          ? "Off"
                          : `${formatDisplayTime(settings?.randomActiveStartMinutes ?? 540)}–${formatDisplayTime(settings?.randomActiveEndMinutes ?? 1080)} · ${settings?.randomDailyCap ?? dailyCap}/day`}
                      </span>
                    </div>
                    <div className="flex flex-col gap-0.5 px-4 py-2.5">
                      <span className="text-[0.6875rem] font-medium text-muted-foreground">
                        Startup
                      </span>
                      <span className="truncate text-[0.8125rem] font-medium text-foreground">
                        {startHidden ? "Start hidden" : "Open Settings"}
                        {autostart?.enabled ? " · Launch at sign-in" : ""}
                      </span>
                    </div>
                  </div>
                </div>
              </SettingsCard>
            </>
          ) : null}

          {error ? <InlineAlert tone="error">{error}</InlineAlert> : null}
          {notice ? <InlineAlert tone="info">{notice}</InlineAlert> : null}
        </div>
      </main>

      {/* Footer navigation */}
      <footer className="flex shrink-0 items-center justify-between gap-3 border-t border-border bg-background px-6 py-3.5">
        <Button
          size="sm"
          variant="outline"
          disabled={stepIndex === 0 || finishing}
          onClick={() => goToStep(stepIndex - 1)}
        >
          <HugeiconsIcon icon={ArrowLeft01Icon} className="size-3.5" strokeWidth={1.8} />
          Back
        </Button>

        <span className="text-xs text-muted-foreground tabular-nums">
          Step {stepIndex + 1} of {STEPS.length}
        </span>

        <div className="flex items-center gap-2">
          {!isLastStep ? (
            <Button
              size="sm"
              onClick={() => goToStep(stepIndex + 1)}
            >
              Next
              <HugeiconsIcon
                icon={ArrowRight01Icon}
                className="size-3.5"
                strokeWidth={1.8}
              />
            </Button>
          ) : (
            <>
              <Button
                size="sm"
                variant="outline"
                disabled={finishing}
                onClick={() => void onFinish(true)}
              >
                <HugeiconsIcon
                  icon={Settings01Icon}
                  className="size-3.5"
                  strokeWidth={1.8}
                />
                Open Settings
              </Button>
              <Button
                size="sm"
                disabled={finishing}
                onClick={() => void onFinish(false)}
              >
                {finishing ? "Finishing…" : "Finish"}
              </Button>
            </>
          )}
        </div>
      </footer>
    </div>
  );
}
