import { useEffect, useState } from "react";
import {
  BellIcon,
  Delete02Icon,
  Edit02Icon,
  PlusSignIcon,
} from "@hugeicons/core-free-icons";
import { HugeiconsIcon } from "@hugeicons/react";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Select } from "@/components/ui/select";
import { Switch } from "@/components/ui/switch";
import { Checkbox } from "@/components/ui/checkbox";
import { Badge } from "@/components/ui/badge";
import { ConfirmDialog } from "@/components/ui/dialog";
import {
  EmptyState,
  FieldLabel,
  SettingsCard,
} from "@/components/ui/settings-primitives";
import { cn } from "@/lib/utils";
import {
  addPersonalReminder,
  listPersonalReminders,
  removePersonalReminder,
  setPersonalReminderEnabled,
  updatePersonalReminder,
  type PersonalReminder,
  type PersonalReminderInput,
} from "./ipc";
import { messageOf } from "./errors";

const DAYS = [
  ["mon", "Mon"],
  ["tue", "Tue"],
  ["wed", "Wed"],
  ["thu", "Thu"],
  ["fri", "Fri"],
  ["sat", "Sat"],
  ["sun", "Sun"],
] as const;

const REPEAT_OPTIONS = [
  { value: "once", label: "Once" },
  { value: "daily", label: "Daily" },
  { value: "weekdays", label: "Weekdays" },
  { value: "weekly", label: "Weekly" },
] as const;

type FormState = {
  text: string;
  repeat: "once" | "daily" | "weekdays" | "weekly";
  date: string;
  days: string[];
  time: string;
  showDuringWork: boolean;
  enabled: boolean;
};

const emptyForm: FormState = {
  text: "",
  repeat: "daily",
  date: "",
  days: [],
  time: "09:00",
  showDuringWork: true,
  enabled: true,
};

function formFromReminder(reminder: PersonalReminder): FormState {
  return {
    text: reminder.text,
    repeat: reminder.repeat.kind,
    date: reminder.repeat.date ?? "",
    days: reminder.repeat.days ?? [],
    time: `${String(reminder.hour).padStart(2, "0")}:${String(reminder.minute).padStart(2, "0")}`,
    showDuringWork: reminder.showDuringWork,
    enabled: reminder.enabled,
  };
}

function inputFromForm(form: FormState): PersonalReminderInput {
  const [hourText, minuteText] = form.time.split(":");
  return {
    text: form.text,
    hour: Number(hourText),
    minute: Number(minuteText),
    repeat: {
      kind: form.repeat,
      date: form.repeat === "once" ? form.date : undefined,
      days: form.repeat === "weekly" ? form.days : [],
    },
    showDuringWork: form.showDuringWork,
    enabled: form.enabled,
  };
}

function fieldError(error: unknown): { field: string; message: string } {
  if (typeof error === "string") {
    try {
      return fieldError(JSON.parse(error));
    } catch {
      return { field: "text", message: error };
    }
  }
  if (error && typeof error === "object" && "message" in error) {
    const field =
      "field" in error && typeof error.field === "string" ? error.field : "text";
    return { field, message: String(error.message) };
  }
  return { field: "text", message: messageOf(error) };
}

function parseLocalDate(dateText: string): { year: number; month: number; day: number } | null {
  const match = /^(\d{4})-(\d{2})-(\d{2})$/.exec(dateText);
  if (!match) {
    return null;
  }
  const year = Number(match[1]);
  const month = Number(match[2]);
  const day = Number(match[3]);
  if (month < 1 || month > 12 || day < 1 || day > 31) {
    return null;
  }
  return { year, month, day };
}

function isPastOneTime(reminder: PersonalReminder): boolean {
  if (reminder.repeat.kind !== "once" || !reminder.repeat.date) {
    return false;
  }
  const parsed = parseLocalDate(reminder.repeat.date);
  if (!parsed) {
    return false;
  }
  const scheduled = new Date(
    parsed.year,
    parsed.month - 1,
    parsed.day,
    reminder.hour,
    reminder.minute,
  );
  return scheduled.getTime() < Date.now();
}

function formatScheduleSummary(reminder: PersonalReminder): string {
  if (reminder.repeat.kind !== "once" || !reminder.repeat.date) {
    return reminder.summary;
  }
  const parsed = parseLocalDate(reminder.repeat.date);
  if (!parsed) {
    return reminder.summary;
  }
  const local = new Date(
    parsed.year,
    parsed.month - 1,
    parsed.day,
    reminder.hour,
    reminder.minute,
  );
  const dateLabel = new Intl.DateTimeFormat(undefined, {
    month: "short",
    day: "numeric",
    year: "numeric",
  }).format(local);
  const timeLabel = new Intl.DateTimeFormat(undefined, {
    hour: "numeric",
    minute: "2-digit",
  }).format(local);
  return `Once on ${dateLabel} at ${timeLabel}`;
}

export function PersonalRemindersSection({
  onError,
}: {
  onError: (message: string | null) => void;
}) {
  const [reminders, setReminders] = useState<PersonalReminder[]>([]);
  const [form, setForm] = useState<FormState>(emptyForm);
  const [editingId, setEditingId] = useState<string | null>(null);
  const [removingReminder, setRemovingReminder] = useState<PersonalReminder | null>(null);
  const [open, setOpen] = useState(false);
  const [field, setField] = useState<string | null>(null);
  const [fieldMessage, setFieldMessage] = useState<string | null>(null);

  useEffect(() => {
    void listPersonalReminders()
      .then(setReminders)
      .catch((error) => onError(messageOf(error)));
  }, [onError]);

  function showFieldError(error: unknown) {
    const next = fieldError(error);
    setField(next.field);
    setFieldMessage(next.message);
  }

  function resetForm() {
    setOpen(false);
    setEditingId(null);
    setForm(emptyForm);
    setField(null);
    setFieldMessage(null);
  }

  async function onSave() {
    setField(null);
    setFieldMessage(null);
    onError(null);
    try {
      const input = inputFromForm(form);
      const saved = editingId
        ? await updatePersonalReminder(editingId, input)
        : await addPersonalReminder(input);
      setReminders((current) =>
        editingId
          ? current.map((reminder) => (reminder.id === saved.id ? saved : reminder))
          : [...current, saved],
      );
      resetForm();
    } catch (error) {
      showFieldError(error);
    }
  }

  return (
    <div className="space-y-4">
      <div className="flex items-center justify-between gap-3">
        <h2 className="text-[0.875rem] leading-5 font-semibold tracking-[-0.005em] text-foreground">
          Personal reminders
        </h2>
        {!open ? (
          <Button
            size="sm"
            variant="outline"
            onClick={() => {
              setOpen(true);
              setEditingId(null);
              setForm(emptyForm);
              setField(null);
              setFieldMessage(null);
            }}
          >
            <HugeiconsIcon icon={PlusSignIcon} className="size-3.5" strokeWidth={2} />
            Add reminder
          </Button>
        ) : null}
      </div>

      {open ? (
        <SettingsCard
          title={editingId ? "Edit reminder" : "New reminder"}
          description="Up to 80 characters. Times use your computer's local clock."
        >
          <div className="space-y-3.5 px-4 py-3.5">
            <div className="space-y-1.5">
              <div className="flex items-center justify-between">
                <FieldLabel htmlFor="reminder-text">Text</FieldLabel>
                <span className="text-[0.6875rem] text-muted-foreground tabular-nums">
                  {form.text.trim().length}/80
                </span>
              </div>
              <Input
                id="reminder-text"
                maxLength={80}
                value={form.text}
                placeholder="Send weekly update"
                aria-invalid={field === "text" && fieldMessage ? true : undefined}
                onChange={(event) =>
                  setForm((current) => ({ ...current, text: event.target.value }))
                }
              />
              {field === "text" && fieldMessage ? (
                <p className="text-xs font-medium text-destructive">{fieldMessage}</p>
              ) : null}
            </div>

            <div className="grid gap-3 sm:grid-cols-2">
              <div className="space-y-1.5">
                <FieldLabel htmlFor="reminder-repeat">Repeat</FieldLabel>
                <Select
                  id="reminder-repeat"
                  value={form.repeat}
                  options={REPEAT_OPTIONS}
                  onValueChange={(repeat) =>
                    setForm((current) => ({ ...current, repeat }))
                  }
                />
              </div>

              <div className="space-y-1.5">
                <FieldLabel htmlFor="reminder-time">Time</FieldLabel>
                <Input
                  id="reminder-time"
                  type="time"
                  className="tabular-nums"
                  value={form.time}
                  aria-invalid={field === "time" && fieldMessage ? true : undefined}
                  onChange={(event) =>
                    setForm((current) => ({ ...current, time: event.target.value }))
                  }
                />
                {field === "time" && fieldMessage ? (
                  <p className="text-xs font-medium text-destructive">{fieldMessage}</p>
                ) : null}
              </div>
            </div>

            {form.repeat === "once" ? (
              <div className="space-y-1.5">
                <FieldLabel htmlFor="reminder-date">Date</FieldLabel>
                <Input
                  id="reminder-date"
                  type="date"
                  className="tabular-nums"
                  value={form.date}
                  aria-invalid={field === "date" && fieldMessage ? true : undefined}
                  onChange={(event) =>
                    setForm((current) => ({ ...current, date: event.target.value }))
                  }
                />
                {field === "date" && fieldMessage ? (
                  <p className="text-xs font-medium text-destructive">{fieldMessage}</p>
                ) : null}
              </div>
            ) : null}

            {form.repeat === "weekly" ? (
              <fieldset className="space-y-2">
                <legend className="text-xs font-medium text-foreground">Days</legend>
                <div className="flex flex-wrap gap-1.5">
                  {DAYS.map(([id, label]) => {
                    const active = form.days.includes(id);
                    return (
                      <button
                        key={id}
                        type="button"
                        aria-pressed={active}
                        onClick={() =>
                          setForm((current) => ({
                            ...current,
                            days: active
                              ? current.days.filter((day) => day !== id)
                              : [...current.days, id],
                          }))
                        }
                        className={cn(
                          "h-7 cursor-pointer rounded-[calc(var(--control-radius)-0.125rem)] border px-2.5 text-xs font-medium transition-colors outline-none focus-visible:ring-2 focus-visible:ring-ring",
                          active
                            ? "border-brand/40 bg-brand-soft text-brand"
                            : "border-border bg-background/60 text-muted-foreground hover:text-foreground",
                        )}
                      >
                        {label}
                      </button>
                    );
                  })}
                </div>
                {field === "days" && fieldMessage ? (
                  <p className="text-xs font-medium text-destructive">{fieldMessage}</p>
                ) : null}
              </fieldset>
            ) : null}

            <label className="flex cursor-pointer items-center gap-2 text-xs font-medium text-foreground select-none">
              <Checkbox
                checked={form.showDuringWork}
                onCheckedChange={(checked) =>
                  setForm((current) => ({ ...current, showDuringWork: checked === true }))
                }
              />
              Show during Work intervals
            </label>

            <div className="flex items-center gap-2 pt-0.5">
              <Button size="sm" onClick={() => void onSave()}>
                {editingId ? "Save reminder" : "Add reminder"}
              </Button>
              <Button size="sm" variant="outline" onClick={resetForm}>
                Cancel
              </Button>
            </div>
          </div>
        </SettingsCard>
      ) : null}

      {reminders.length === 0 ? (
        <EmptyState
          icon={BellIcon}
          title="No Personal reminders yet"
          description="Add a short note and local time so your Character can bring it up."
        />
      ) : (
        <SettingsCard className="[contain:layout_style]">
          {reminders.map((reminder) => {
            const past = isPastOneTime(reminder);
            const inactive = !reminder.enabled;
            return (
              <div
                key={reminder.id}
                className="flex items-center justify-between gap-4 px-4 py-3 text-sm"
              >
                <div className="min-w-0 flex-1 space-y-0.5">
                  <div className="flex min-w-0 items-center gap-2">
                    <p
                      className={cn(
                        "truncate text-[0.8125rem] leading-5 font-medium",
                        inactive ? "text-muted-foreground" : "text-foreground",
                      )}
                    >
                      {reminder.text}
                    </p>
                    {past ? (
                      <Badge variant="neutral">Past</Badge>
                    ) : inactive ? (
                      <Badge variant="neutral">Off</Badge>
                    ) : null}
                  </div>
                  <p
                    className={cn(
                      "flex flex-wrap items-center gap-x-1.5 text-xs tabular-nums",
                      inactive ? "text-muted-foreground/75" : "text-muted-foreground",
                    )}
                  >
                    <span>{formatScheduleSummary(reminder)}</span>
                    <span aria-hidden="true" className="text-muted-foreground/45">
                      ·
                    </span>
                    <span>
                      {reminder.showDuringWork ? "During work" : "Skips Work"}
                    </span>
                  </p>
                </div>

                <div className="flex shrink-0 items-center gap-1">
                  <Button
                    size="xs"
                    variant="ghost"
                    aria-label={`Edit reminder ${reminder.text}`}
                    title="Edit"
                    className="size-7 px-0 text-muted-foreground hover:text-foreground"
                    onClick={() => {
                      setEditingId(reminder.id);
                      setForm(formFromReminder(reminder));
                      setOpen(true);
                      setField(null);
                      setFieldMessage(null);
                    }}
                  >
                    <HugeiconsIcon
                      icon={Edit02Icon}
                      className="size-3.5"
                      strokeWidth={1.8}
                    />
                  </Button>
                  <Button
                    size="xs"
                    variant="ghost"
                    aria-label={`Remove reminder ${reminder.text}`}
                    title="Remove"
                    className="size-7 px-0 text-muted-foreground hover:bg-destructive/10 hover:text-destructive"
                    onClick={() => setRemovingReminder(reminder)}
                  >
                    <HugeiconsIcon
                      icon={Delete02Icon}
                      className="size-3.5"
                      strokeWidth={1.8}
                    />
                  </Button>
                  <div className="pl-2">
                    <Switch
                      aria-label={`Enable reminder ${reminder.text}`}
                      checked={reminder.enabled}
                      onCheckedChange={(checked) => {
                        void setPersonalReminderEnabled(reminder.id, checked)
                          .then((saved) =>
                            setReminders((current) =>
                              current.map((item) =>
                                item.id === saved.id ? saved : item,
                              ),
                            ),
                          )
                          .catch((error) => onError(messageOf(error)));
                      }}
                    />
                  </div>
                </div>
              </div>
            );
          })}
        </SettingsCard>
      )}

      <ConfirmDialog
        open={removingReminder !== null}
        title="Remove reminder?"
        description={
          removingReminder
            ? `“${removingReminder.text}” will no longer appear.`
            : ""
        }
        confirmLabel="Remove"
        destructive
        onOpenChange={(isOpen) => {
          if (!isOpen) {
            setRemovingReminder(null);
          }
        }}
        onConfirm={() => {
          if (!removingReminder) {
            return;
          }
          const targetId = removingReminder.id;
          void removePersonalReminder(targetId)
            .then(() =>
              setReminders((current) => current.filter((item) => item.id !== targetId)),
            )
            .catch((error) => onError(messageOf(error)));
        }}
      />
    </div>
  );
}
