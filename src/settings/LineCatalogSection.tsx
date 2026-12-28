import { useEffect, useState } from "react";
import { Button } from "@/components/ui/button";
import { LINE_CATALOG_KEYS, type LineCatalogKey } from "../scene/lines";
import {
  addLineCatalogSentence,
  loadLineCatalogAdditions,
  removeLineCatalogSentence,
  updateLineCatalogSentence,
  type CatalogLine,
} from "./ipc";
import { messageOf } from "./errors";

const fieldClass =
  "h-9 w-full rounded-xl border border-input bg-input/30 px-3 text-sm outline-none focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50";

const KEY_LABEL: Record<LineCatalogKey, string> = {
  testAppearance: "Make an appearance",
  workComplete: "Work completed",
  breakComplete: "Break completed",
  aside: "A random visit",
  water: "Water",
  takeBreak: "Take-a-break",
  personalReminder: "Personal reminder opener",
};

export function LineCatalogSection({
  onError,
  onNotice,
}: {
  onError: (message: string | null) => void;
  onNotice: (message: string | null) => void;
}) {
  const [lines, setLines] = useState<CatalogLine[]>([]);
  const [editingId, setEditingId] = useState<string | null>(null);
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
    <section className="space-y-3">
      <div className="space-y-1">
        <h2 className="text-sm font-medium">Line catalog</h2>
        <p className="text-sm text-muted-foreground">
          A Character with no Dialogue for a Trigger says one of these sentences. Long Work applies only when a finished Work interval was at least 50 minutes.
        </p>
      </div>
      <label className="block space-y-1 text-xs text-muted-foreground">
        Sentence
        <input className={fieldClass} value={text} onChange={(event) => setText(event.target.value)} />
      </label>
      <label className="block space-y-1 text-xs text-muted-foreground">
        Trigger
        <select
          className={fieldClass}
          value={key}
          onChange={(event) => {
            const next = event.target.value as LineCatalogKey;
            setKey(next);
            if (next !== "workComplete") {
              setLongWork(false);
            }
          }}
        >
          {LINE_CATALOG_KEYS.map((dialogueKey) => (
            <option key={dialogueKey} value={dialogueKey}>
              {KEY_LABEL[dialogueKey]}
            </option>
          ))}
        </select>
      </label>
      <label className="flex items-center gap-2 text-sm">
        <input
          type="checkbox"
          checked={key === "workComplete" && longWork}
          disabled={key !== "workComplete"}
          onChange={(event) => setLongWork(event.target.checked)}
        />
        Long Work
      </label>
      <div className="flex gap-2">
        <Button size="sm" disabled={busy || text.trim() === ""} onClick={() => void onSubmit()}>
          {editingId ? "Save sentence" : "Add sentence"}
        </Button>
        {editingId ? (
          <Button size="sm" variant="outline" disabled={busy} onClick={resetForm}>
            Cancel
          </Button>
        ) : null}
      </div>
      {lines.length > 0 ? (
        <ul className="space-y-2">
          {lines.map((line) => (
            <li
              key={line.id}
              className="flex items-start justify-between gap-3 rounded-2xl border border-border bg-card px-4 py-3 text-sm"
            >
              <div className="min-w-0">
                <p className="break-words">{line.text}</p>
                <p className="mt-1 text-xs text-muted-foreground">
                  {KEY_LABEL[line.key]}
                  {line.longWork ? " · Long Work" : ""}
                </p>
              </div>
              <div className="flex shrink-0 gap-2">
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
                  variant="outline"
                  disabled={busy}
                  onClick={() => void onRemove(line.id)}
                >
                  Remove
                </Button>
              </div>
            </li>
          ))}
        </ul>
      ) : null}
    </section>
  );
}
