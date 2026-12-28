import { useEffect, useState } from "react";
import { Message01Icon } from "@hugeicons/core-free-icons";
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
  aside: "A random visit",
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

  useEffect(() => {
    void loadLineCatalogAdditions()
      .then(setLines)
      .catch((error) => onError(messageOf(error)));
  }, [onError]);

  function resetForm() {
    setEditingId(null);
    setText("");
    setKey("aside");
    setLongWork(false);
  }

  async function onSubmit() {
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
        onNotice("Updated Line catalog sentence.");
      } else {
        const line = await addLineCatalogSentence(payload);
        setLines((current) => [...current, line]);
        setText("");
        onNotice("Added to the Line catalog.");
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
      onNotice("Removed from the Line catalog.");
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
        description="Characters without custom dialogue speak from this catalog. Long Work applies to intervals of 50 minutes or more."
      >
        <div className="space-y-3 px-4 py-3.5">
          <div className="space-y-1.5">
            <FieldLabel htmlFor="catalog-sentence">Sentence</FieldLabel>
            <Input
              id="catalog-sentence"
              value={text}
              placeholder="Stretch your shoulders for a moment."
              onChange={(event) => setText(event.target.value)}
            />
          </div>

          <div className="grid gap-3 sm:grid-cols-[1fr_auto] sm:items-end">
            <div className="space-y-1.5">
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

            <label className="flex h-8 cursor-pointer items-center gap-2 rounded-[var(--control-radius)] border border-border bg-muted/40 px-2.5 text-xs font-medium text-foreground select-none">
              <Checkbox
                checked={key === "workComplete" && longWork}
                disabled={key !== "workComplete"}
                onCheckedChange={(checked) => setLongWork(checked === true)}
              />
              <span className={key !== "workComplete" ? "text-muted-foreground" : undefined}>
                Long Work only
              </span>
            </label>
          </div>

          <div className="flex items-center gap-2 pt-0.5">
            <Button
              size="sm"
              disabled={busy || text.trim() === ""}
              onClick={() => void onSubmit()}
            >
              {editingId ? "Save sentence" : "Add sentence"}
            </Button>
            {editingId ? (
              <Button size="sm" variant="outline" disabled={busy} onClick={resetForm}>
                Cancel
              </Button>
            ) : null}
          </div>
        </div>
      </SettingsCard>

      <div className="space-y-2">
        <div className="flex items-center justify-between">
          <h2 className="text-xs font-semibold text-foreground">Your sentences</h2>
          <Badge variant="neutral">{lines.length}</Badge>
        </div>

        {lines.length === 0 ? (
          <EmptyState
            icon={Message01Icon}
            title="No custom sentences yet"
            description="Add a line above to personalize what Characters say on any trigger."
          />
        ) : (
          <SettingsCard className="[contain:layout_style]">
            {lines.map((line) => (
              <div
                key={line.id}
                className="flex items-start justify-between gap-3 px-4 py-3 text-sm"
              >
                <div className="min-w-0 space-y-1">
                  <p className="text-[0.8125rem] leading-5 break-words text-foreground">
                    {line.text}
                  </p>
                  <div className="flex flex-wrap items-center gap-1.5">
                    <Badge variant="neutral">{KEY_LABEL[line.key]}</Badge>
                    {line.longWork ? <Badge variant="info">Long Work</Badge> : null}
                  </div>
                </div>
                <div className="flex shrink-0 gap-1.5">
                  <Button
                    size="xs"
                    variant="outline"
                    disabled={busy}
                    onClick={() => {
                      setEditingId(line.id);
                      setText(line.text);
                      setKey(line.key);
                      setLongWork(line.longWork);
                      onError(null);
                      onNotice(null);
                    }}
                  >
                    Edit
                  </Button>
                  <Button
                    size="xs"
                    variant="ghost"
                    className="text-destructive hover:bg-destructive/10 hover:text-destructive"
                    disabled={busy}
                    onClick={() => setRemovingLine(line)}
                  >
                    Remove
                  </Button>
                </div>
              </div>
            ))}
          </SettingsCard>
        )}
      </div>

      <AdvancedDisclosure label="Built-in lines (read-only)">
        <SettingsCard>
          {LINE_CATALOG_KEYS.map((dialogueKey) => {
            const entry = LINE_CATALOG[dialogueKey];
            return (
              <div key={dialogueKey} className="space-y-1.5 px-4 py-3">
                <div className="flex items-center justify-between gap-2">
                  <p className="text-xs font-medium text-foreground">
                    {KEY_LABEL[dialogueKey]}
                  </p>
                  <Badge variant="neutral">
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
                      <Badge variant="info">Long Work</Badge>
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
            ? `“${removingLine.text}” will be removed from the Line catalog.`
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
