import { useEffect, useMemo, useRef, useState } from "react";
import { Delete02Icon, Edit02Icon, Message01Icon } from "@hugeicons/core-free-icons";
import { HugeiconsIcon } from "@hugeicons/react";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Select } from "@/components/ui/select";
import { Checkbox } from "@/components/ui/checkbox";
import { Badge } from "@/components/ui/badge";
import { ConfirmDialog } from "@/components/ui/dialog";
import {
  AdvancedDisclosure,
  EmptyState,
  FieldLabel,
  SettingsCard,
} from "@/components/ui/settings-primitives";
import { cn } from "@/lib/utils";
import { LINE_CATALOG, LINE_CATALOG_KEYS, type LineCatalogKey } from "../scene/lines";
import {
  addLineCatalogSentence,
  loadLineCatalogAdditions,
  removeLineCatalogSentence,
  updateLineCatalogSentence,
  type CatalogLine,
} from "./ipc";
import { messageOf } from "./errors";

const KEY_LABEL: Record<LineCatalogKey, string> = {
  testAppearance: "Make an appearance",
  workComplete: "Work completed",
  breakComplete: "Break completed",
  aside: "Random appearance",
  water: "Water",
  takeBreak: "Take-a-break",
  personalReminder: "Personal reminder opener",
};

const TRIGGER_OPTIONS = LINE_CATALOG_KEYS.map((dialogueKey) => ({
  value: dialogueKey,
  label: KEY_LABEL[dialogueKey],
}));

export function LineCatalogSection({
  onError,
  onNotice,
}: {
  onError: (message: string | null) => void;
  onNotice: (message: string | null) => void;
}) {
  const [lines, setLines] = useState<CatalogLine[]>([]);
  const [editingId, setEditingId] = useState<string | null>(null);
  const [removingLine, setRemovingLine] = useState<CatalogLine | null>(null);
  const [text, setText] = useState("");
  const [key, setKey] = useState<LineCatalogKey>("aside");
  const [longWork, setLongWork] = useState(false);
  const [busy, setBusy] = useState(false);
  const [formStatus, setFormStatus] = useState<string | null>(null);

  const inputRef = useRef<HTMLInputElement>(null);
  const statusTimerRef = useRef<number | null>(null);

  const builtInCount = useMemo(
    () =>
      LINE_CATALOG_KEYS.reduce((total, dialogueKey) => {
        const entry = LINE_CATALOG[dialogueKey];
        return total + entry.lines.length + (entry.longWork?.length ?? 0);
      }, 0),
    [],
  );

  useEffect(() => {
    void loadLineCatalogAdditions()
      .then(setLines)
      .catch((error) => onError(messageOf(error)));
    return () => {
      if (statusTimerRef.current !== null) {
        window.clearTimeout(statusTimerRef.current);
      }
    };
  }, [onError]);

  function flashStatus(message: string) {
    setFormStatus(message);
    if (statusTimerRef.current !== null) {
      window.clearTimeout(statusTimerRef.current);
    }
    statusTimerRef.current = window.setTimeout(() => {
      setFormStatus(null);
    }, 2200);
  }

  function resetForm() {
    setEditingId(null);
    setText("");
    setKey("aside");
    setLongWork(false);
  }

  async function onSubmit(event?: React.FormEvent<HTMLFormElement>) {
    event?.preventDefault();
    if (busy || text.trim() === "") {
      return;
    }
    setBusy(true);
    onError(null);
    onNotice(null);
    try {
      const payload = {
        key,
        text,
        longWork: key === "workComplete" && longWork,
      };
      if (editingId) {
        const updated = await updateLineCatalogSentence({ id: editingId, ...payload });
        setLines((current) =>
          current.map((line) => (line.id === updated.id ? updated : line)),
        );
        resetForm();
        flashStatus("Updated");
      } else {
        const line = await addLineCatalogSentence(payload);
        setLines((current) => [...current, line]);
        setText("");
        flashStatus("Added");
      }
    } catch (error) {
      onError(messageOf(error));
    } finally {
      setBusy(false);
    }
  }

  async function onRemove(id: string) {
    setBusy(true);
    onError(null);
    onNotice(null);
    try {
      await removeLineCatalogSentence(id);
      setLines((current) => current.filter((line) => line.id !== id));
      if (editingId === id) {
        resetForm();
      }
      flashStatus("Removed");
    } catch (error) {
      onError(messageOf(error));
    } finally {
      setBusy(false);
    }
  }

  return (
    <div className="space-y-4">
      <SettingsCard
        title={editingId ? "Edit sentence" : "Add a sentence"}
        status={formStatus}
      >
        <form onSubmit={(event) => void onSubmit(event)} className="space-y-3 px-4 py-3.5">
          <div className="space-y-1.5">
            <FieldLabel htmlFor="catalog-sentence">Sentence</FieldLabel>
            <Input
              ref={inputRef}
              id="catalog-sentence"
              value={text}
              placeholder="Stretch your shoulders for a moment."
              onChange={(event) => setText(event.target.value)}
            />
          </div>

          <div className="flex flex-col gap-3 sm:flex-row sm:items-end">
            <div className="min-w-0 flex-1 space-y-1.5">
              <FieldLabel htmlFor="catalog-trigger">Trigger</FieldLabel>
              <Select
                id="catalog-trigger"
                value={key}
                options={TRIGGER_OPTIONS}
                onValueChange={(next) => {
                  setKey(next);
                  if (next !== "workComplete") {
                    setLongWork(false);
                  }
                }}
              />
            </div>

            <div className="flex shrink-0 items-center gap-2">
              {editingId ? (
                <Button
                  type="button"
                  size="sm"
                  variant="outline"
                  disabled={busy}
                  onClick={resetForm}
                >
                  Cancel
                </Button>
              ) : null}
              <Button
                type="submit"
                size="sm"
                disabled={busy || text.trim() === ""}
              >
                {editingId ? "Save sentence" : "Add sentence"}
              </Button>
            </div>
          </div>

          {key === "workComplete" ? (
            <label className="flex w-fit cursor-pointer items-center gap-2 pt-0.5 text-xs text-foreground select-none">
              <Checkbox
                checked={longWork}
                onCheckedChange={(checked) => setLongWork(checked === true)}
              />
              <span className="font-medium">Long work only</span>
              <span className="text-muted-foreground">
                (intervals of 50 minutes or more)
              </span>
            </label>
          ) : null}
        </form>
      </SettingsCard>

      <section className="space-y-2">
        <div className="flex items-center justify-between gap-2 px-0.5">
          <h2 className="text-[0.875rem] leading-5 font-semibold tracking-[-0.005em] text-foreground">
            Your sentences
          </h2>
          {lines.length > 0 ? (
            <Badge variant="neutral" className="tabular-nums">
              {lines.length}
            </Badge>
          ) : null}
        </div>

        {lines.length === 0 ? (
          <EmptyState
            icon={Message01Icon}
            title="No custom sentences yet"
            description="Add a line above to personalize what characters say on any trigger."
          />
        ) : (
          <SettingsCard className="[contain:layout_style]">
            {lines.map((line) => {
              const editing = editingId === line.id;
              return (
                <div
                  key={line.id}
                  className={cn(
                    "flex items-center justify-between gap-4 px-4 py-2.5 text-sm transition-colors",
                    editing && "bg-brand-soft/40",
                  )}
                >
                  <div className="min-w-0 flex-1 space-y-1">
                    <p className="text-[0.8125rem] leading-5 break-words text-foreground">
                      {line.text}
                    </p>
                    <div className="flex flex-wrap items-center gap-1.5">
                      <Badge variant="neutral">{KEY_LABEL[line.key]}</Badge>
                      {line.longWork ? <Badge variant="info">Long work</Badge> : null}
                      {editing ? <Badge variant="brand">Editing</Badge> : null}
                    </div>
                  </div>
                  <div className="flex shrink-0 items-center gap-1">
                    <Button
                      size="xs"
                      variant="ghost"
                      aria-label={`Edit sentence ${line.text}`}
                      title="Edit"
                      className="size-7 px-0 text-muted-foreground hover:text-foreground"
                      disabled={busy}
                      onClick={() => {
                        setEditingId(line.id);
                        setText(line.text);
                        setKey(line.key);
                        setLongWork(line.longWork);
                        onError(null);
                        onNotice(null);
                        window.setTimeout(() => inputRef.current?.focus(), 0);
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
                      aria-label={`Remove sentence ${line.text}`}
                      title="Remove"
                      className="size-7 px-0 text-muted-foreground hover:bg-destructive/10 hover:text-destructive"
                      disabled={busy}
                      onClick={() => setRemovingLine(line)}
                    >
                      <HugeiconsIcon
                        icon={Delete02Icon}
                        className="size-3.5"
                        strokeWidth={1.8}
                      />
                    </Button>
                  </div>
                </div>
              );
            })}
          </SettingsCard>
        )}
      </section>

      <AdvancedDisclosure label={`Built-in lines (${builtInCount} read-only)`}>
        <SettingsCard>
          {LINE_CATALOG_KEYS.map((dialogueKey) => {
            const entry = LINE_CATALOG[dialogueKey];
            return (
              <div key={dialogueKey} className="space-y-1.5 px-4 py-2.5">
                <div className="flex items-center justify-between gap-2">
                  <p className="text-xs font-medium text-foreground">
                    {KEY_LABEL[dialogueKey]}
                  </p>
                  <Badge variant="neutral" className="tabular-nums">
                    {entry.lines.length + (entry.longWork?.length ?? 0)}
                  </Badge>
                </div>
                <ul className="space-y-0.5">
                  {entry.lines.map((sentence) => (
                    <li key={sentence} className="text-xs text-muted-foreground">
                      “{sentence}”
                    </li>
                  ))}
                  {entry.longWork?.map((sentence) => (
                    <li
                      key={sentence}
                      className="flex items-center gap-1.5 text-xs text-muted-foreground"
                    >
                      <span>“{sentence}”</span>
                      <Badge variant="info">Long work</Badge>
                    </li>
                  ))}
                </ul>
              </div>
            );
          })}
        </SettingsCard>
      </AdvancedDisclosure>

      <ConfirmDialog
        open={removingLine !== null}
        title="Remove sentence?"
        description={
          removingLine
            ? `“${removingLine.text}” will be removed from the line catalog.`
            : ""
        }
        confirmLabel="Remove"
        destructive
        onOpenChange={(open) => {
          if (!open) {
            setRemovingLine(null);
          }
        }}
        onConfirm={() => {
          if (removingLine) {
            void onRemove(removingLine.id);
          }
        }}
      />
    </div>
  );
}
