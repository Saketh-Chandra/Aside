import { useEffect, useState } from "react";
import { Button } from "@/components/ui/button";
import { LINE_CATALOG_KEYS, type LineCatalogKey } from "../scene/lines";
import { addLineCatalogSentence, loadLineCatalogAdditions } from "./ipc";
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
  const [lines, setLines] = useState<Array<{ key: string; text: string; longWork: boolean }>>([]);
  const [text, setText] = useState("");
  const [key, setKey] = useState<LineCatalogKey>("aside");
  const [longWork, setLongWork] = useState(false);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    void loadLineCatalogAdditions()
      .then(setLines)
      .catch((error) => onError(messageOf(error)));
  }, [onError]);

  async function onAdd() {
    setBusy(true);
    onError(null);
    onNotice(null);
    try {
      const line = await addLineCatalogSentence({
        key,
        text,
        longWork: key === "workComplete" && longWork,
      });
      setLines((current) => [...current, line]);
      setText("");
      onNotice("Added to the Line catalog.");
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
      <Button size="sm" disabled={busy || text.trim() === ""} onClick={() => void onAdd()}>
        Add sentence
      </Button>
      {lines.length > 0 ? (
        <ul className="space-y-1">
          {lines.map((line, index) => (
            <li key={`${line.key}-${index}`} className="text-xs text-muted-foreground">
              {KEY_LABEL[line.key as LineCatalogKey] ?? line.key}
              {line.longWork ? " · Long Work" : ""}: {line.text}
            </li>
          ))}
        </ul>
      ) : null}
    </section>
  );
}
