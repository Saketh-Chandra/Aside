import { useEffect, useState } from "react";
import { Button } from "@/components/ui/button";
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

const fieldClass =
  "h-9 w-full rounded-xl border border-input bg-input/30 px-3 text-sm outline-none focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50";

const DAYS = [
  ["mon", "Mon"],
  ["tue", "Tue"],
  ["wed", "Wed"],
  ["thu", "Thu"],
  ["fri", "Fri"],
  ["sat", "Sat"],
  ["sun", "Sun"],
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

export function PersonalRemindersSection({
  onError,
}: {
  onError: (message: string | null) => void;
}) {
  const [reminders, setReminders] = useState<PersonalReminder[]>([]);
  const [form, setForm] = useState<FormState>(emptyForm);
  const [editingId, setEditingId] = useState<string | null>(null);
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
      setForm(emptyForm);
      setEditingId(null);
      setOpen(false);
    } catch (error) {
      showFieldError(error);
    }
  }

  return (
    <section className="space-y-3">
      <div className="space-y-1">
        <h2 className="text-sm font-medium">Personal reminders</h2>
        <p className="text-sm text-muted-foreground">
          Your own text at a local time. The Character speaks a framing line and shows the text exactly.
        </p>
      </div>
      {reminders.length === 0 ? (
        <p className="text-sm text-muted-foreground">No Personal reminders yet.</p>
      ) : (
        <ul className="space-y-2">
          {reminders.map((reminder) => (
            <li
              key={reminder.id}
              className="rounded-2xl border border-border bg-card px-4 py-3 text-sm"
            >
              <div className="flex items-start justify-between gap-3">
                <div>
                  <p>{reminder.text}</p>
                  <p className="mt-1 text-muted-foreground">{reminder.summary}</p>
                </div>
                <label className="flex items-center gap-2 text-sm">
                  <input
                    type="checkbox"
                    checked={reminder.enabled}
                    onChange={(event) => {
                      void setPersonalReminderEnabled(reminder.id, event.target.checked)
                        .then((saved) =>
                          setReminders((current) =>
                            current.map((item) => (item.id === saved.id ? saved : item)),
                          ),
                        )
                        .catch((error) => onError(messageOf(error)));
                    }}
                  />
                  On
                </label>
              </div>
              <div className="mt-3 flex gap-2">
                <Button
                  size="sm"
                  variant="outline"
                  onClick={() => {
                    setEditingId(reminder.id);
                    setForm(formFromReminder(reminder));
                    setOpen(true);
                    setField(null);
                    setFieldMessage(null);
                  }}
                >
                  Edit
                </Button>
                <Button
                  size="sm"
                  variant="outline"
                  onClick={() => {
                    void removePersonalReminder(reminder.id)
                      .then(() =>
                        setReminders((current) =>
                          current.filter((item) => item.id !== reminder.id),
                        ),
                      )
                      .catch((error) => onError(messageOf(error)));
                  }}
                >
                  Remove
                </Button>
              </div>
            </li>
          ))}
        </ul>
      )}
      {open ? (
        <div className="space-y-3 rounded-2xl border border-border px-4 py-3">
          <label className="block space-y-1 text-sm">
            Text
            <input
              className={fieldClass}
              maxLength={80}
              value={form.text}
              onChange={(event) => setForm((current) => ({ ...current, text: event.target.value }))}
            />
            <span className="text-xs text-muted-foreground">{form.text.trim().length}/80</span>
            {field === "text" && fieldMessage ? (
              <span className="block text-xs text-destructive">{fieldMessage}</span>
            ) : null}
          </label>
          <label className="block space-y-1 text-sm">
            Repeat
            <select
              className={fieldClass}
              value={form.repeat}
              onChange={(event) =>
                setForm((current) => ({
                  ...current,
                  repeat: event.target.value as FormState["repeat"],
                }))
              }
            >
              <option value="once">Once</option>
              <option value="daily">Daily</option>
              <option value="weekdays">Weekdays</option>
              <option value="weekly">Weekly</option>
            </select>
          </label>
          {form.repeat === "once" ? (
            <label className="block space-y-1 text-sm">
              Date
              <input
                className={fieldClass}
                type="date"
                value={form.date}
                onChange={(event) => setForm((current) => ({ ...current, date: event.target.value }))}
              />
              {field === "date" && fieldMessage ? (
                <span className="block text-xs text-destructive">{fieldMessage}</span>
              ) : null}
            </label>
          ) : null}
          {form.repeat === "weekly" ? (
            <fieldset className="space-y-2">
              <legend className="text-sm">Days</legend>
              <div className="flex flex-wrap gap-3">
                {DAYS.map(([id, label]) => (
                  <label key={id} className="flex items-center gap-2 text-sm">
                    <input
                      type="checkbox"
                      checked={form.days.includes(id)}
                      onChange={(event) =>
                        setForm((current) => ({
                          ...current,
                          days: event.target.checked
                            ? [...current.days, id]
                            : current.days.filter((day) => day !== id),
                        }))
                      }
                    />
                    {label}
                  </label>
                ))}
              </div>
              {field === "days" && fieldMessage ? (
                <span className="block text-xs text-destructive">{fieldMessage}</span>
              ) : null}
            </fieldset>
          ) : null}
          <label className="block space-y-1 text-sm">
            Time
            <input
              className={fieldClass}
              type="time"
              value={form.time}
              onChange={(event) => setForm((current) => ({ ...current, time: event.target.value }))}
            />
            {field === "time" && fieldMessage ? (
              <span className="block text-xs text-destructive">{fieldMessage}</span>
            ) : null}
          </label>
          <label className="flex items-center gap-2 text-sm">
            <input
              type="checkbox"
              checked={form.showDuringWork}
              onChange={(event) =>
                setForm((current) => ({ ...current, showDuringWork: event.target.checked }))
              }
            />
            Show during Work
          </label>
          <div className="flex gap-2">
            <Button size="sm" onClick={() => void onSave()}>
              {editingId ? "Save reminder" : "Add reminder"}
            </Button>
            <Button
              size="sm"
              variant="outline"
              onClick={() => {
                setOpen(false);
                setEditingId(null);
                setForm(emptyForm);
              }}
            >
              Cancel
            </Button>
          </div>
        </div>
      ) : (
        <Button
          size="sm"
          variant="outline"
          onClick={() => {
            setOpen(true);
            setEditingId(null);
            setForm(emptyForm);
          }}
        >
          Add reminder
        </Button>
      )}
    </section>
  );
}
