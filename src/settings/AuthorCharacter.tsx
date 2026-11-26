import { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { Button } from "@/components/ui/button";
import type { CharacterRecord, MutationResult } from "./characters";
import { clipsIncluding, editDraft, type VisitChoice } from "./editDraft";
import { messageOf } from "./errors";
import { authorCharacter, listGlbClips, pickGlb, testAuthoredAppearance } from "./ipc";
import { packageIdFromDisplayName, RESERVED_PACKAGE_IDS } from "./packageId";
import { parsePlayCount } from "./playCount";

const fieldClass =
  "h-9 w-full rounded-xl border border-input bg-input/30 px-3 text-sm outline-none focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50";

export function AuthorCharacter({
  character,
  busy,
  onBusy,
  onResult,
  onError,
  onCancel,
}: {
  character?: CharacterRecord;
  busy: boolean;
  onBusy: (busy: boolean) => void;
  onResult: (result: MutationResult, successNotice: string) => void;
  onError: (message: string) => void;
  onCancel: () => void;
}) {
  const draft = character ? editDraft(character) : null;
  const [sourceGlb, setSourceGlb] = useState<string | null>(draft?.sourceGlb ?? null);
  const [clips, setClips] = useState<string[]>([]);
  const [clipError, setClipError] = useState<string | null>(null);
  const [displayName, setDisplayName] = useState(draft?.displayName ?? "");
  const [visit, setVisit] = useState<VisitChoice>(draft?.visit ?? "walk-on");
  const [idle, setIdle] = useState(draft?.idle ?? "");
  const [talk, setTalk] = useState(draft?.talk ?? "");
  const [entrance, setEntrance] = useState(draft?.entrance ?? "");
  const [talkPlays, setTalkPlays] = useState(String(draft?.talkPlays ?? 1));
  const [entrancePlays, setEntrancePlays] = useState(String(draft?.entrancePlays ?? 1));
  const [idlePlays, setIdlePlays] = useState(
    draft?.idlePlays === undefined ? "" : String(draft.idlePlays),
  );
  const [previewNote, setPreviewNote] = useState<string | null>(null);
  const [previewError, setPreviewError] = useState<string | null>(null);

  const packageId = packageIdFromDisplayName(displayName);
  const reserved = packageId !== null && RESERVED_PACKAGE_IDS.has(packageId);
  const editing = character !== undefined;
  const samePackage = editing && packageId === character.id;
  const talkCount = parsePlayCount(talkPlays);
  const entranceCount = parsePlayCount(entrancePlays);
  const idleCount = idlePlays.trim() === "" ? undefined : parsePlayCount(idlePlays);
  const countsReady =
    talkCount !== null &&
    (visit !== "walk-on" || entranceCount !== null) &&
    idleCount !== null;
  const canPreview =
    sourceGlb !== null &&
    idle !== "" &&
    talk !== "" &&
    (visit === "in-place" || entrance !== "") &&
    countsReady;
  const ready = canPreview && packageId !== null && !reserved;
  const playCounts = {
    talkPlays: talkCount ?? 1,
    entrancePlays: visit === "walk-on" ? (entranceCount ?? 1) : 1,
    idlePlays: idleCount ?? null,
  };

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    let cleaned = false;
    void listen<string>("settings://error", (event) => {
      if (typeof event.payload === "string" && event.payload) {
        setPreviewNote(null);
        setPreviewError(event.payload);
        onError(event.payload);
      }
    }).then((stop) => {
      if (cleaned) {
        stop();
        return;
      }
      unlisten = stop;
    });
    return () => {
      cleaned = true;
      unlisten?.();
    };
  }, [onError]);

  useEffect(() => {
    const installed = draft?.sourceGlb;
    if (!installed) {
      return;
    }
    let cancelled = false;
    onBusy(true);
    listGlbClips(installed)
      .then((names) => {
        if (cancelled) {
          return;
        }
        setClips(names);
        if (names.length === 0) {
          setClipError("This model has no Clips. Import needs an idle Clip.");
        }
      })
      .catch((error: unknown) => {
        if (cancelled) {
          return;
        }
        setClipError(error instanceof Error ? error.message : "That model could not be read.");
      })
      .finally(() => {
        if (!cancelled) {
          onBusy(false);
        }
      });
    return () => {
      cancelled = true;
      onBusy(false);
    };
    // The installed model is loaded once, when this editor opens.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  async function onPick() {
    onBusy(true);
    setClipError(null);
    try {
      const path = await pickGlb();
      if (!path) {
        return;
      }
      const names = await listGlbClips(path);
      setSourceGlb(path);
      setClips(names);
      setPreviewNote(null);
      setPreviewError(null);
      setIdle((current) => (names.includes(current) ? current : (names[0] ?? "")));
      setTalk((current) => (names.includes(current) ? current : (names[0] ?? "")));
      setEntrance((current) => (names.includes(current) ? current : (names[0] ?? "")));
      if (names.length === 0) {
        setClipError("This model has no Clips. Import needs an idle Clip.");
      }
    } catch (error) {
      setClipError(error instanceof Error ? error.message : "That model could not be read.");
    } finally {
      onBusy(false);
    }
  }

  async function onTest() {
    if (!sourceGlb || !canPreview) {
      return;
    }
    onBusy(true);
    setPreviewNote(null);
    setPreviewError(null);
    try {
      await testAuthoredAppearance({
        sourceGlb,
        displayName: displayName.trim(),
        visit,
        idle,
        talk,
        entrance: visit === "walk-on" ? entrance : undefined,
        ...playCounts,
      });
      setPreviewNote(
        "Watch the Stage. This visit uses the choices on this form, and it does not save them.",
      );
    } catch (error) {
      const message = messageOf(error);
      setPreviewError(message);
      onError(message);
    } finally {
      onBusy(false);
    }
  }

  async function onSave() {
    if (!sourceGlb || !ready || !packageId) {
      return;
    }
    onBusy(true);
    const input = {
      sourceGlb,
      displayName: displayName.trim(),
      visit,
      idle,
      talk,
      entrance: visit === "walk-on" ? entrance : undefined,
      ...playCounts,
    };
    try {
      let result = await authorCharacter({ ...input, confirmReplace: false });
      if (result.status === "needsConfirmation") {
        const confirmed = window.confirm(
          result.diagnostics.map((diagnostic) => diagnostic.message).join("\n"),
        );
        if (!confirmed) {
          onResult(result, "");
          return;
        }
        result = await authorCharacter({ ...input, confirmReplace: true });
      }
      const notice = samePackage
        ? `Saved. ${displayName.trim()} will make the next Appearance.`
        : "Added. That Character will make the next Appearance.";
      onResult(result, notice);
    } catch (error) {
      onError(
        error instanceof Error
          ? error.message
          : editing
            ? "The Character could not be saved."
            : "The Character could not be added.",
      );
    } finally {
      onBusy(false);
    }
  }

  return (
    <div className="space-y-3 rounded-2xl border border-border bg-card px-4 py-3">
      <div className="flex items-start justify-between gap-3">
        <div className="space-y-1">
          <h3 className="text-sm font-medium">
            {editing ? `Edit ${character.displayName}` : "Add from a model"}
          </h3>
          <p className="text-xs text-muted-foreground">
            {editing
              ? "Change the GLB, the name, the visit, which Clip is idle, talk, and the entrance, or how many Plays each step waits. Saving this Package ID replaces Aside's copy and keeps Dialogue. A different Package ID adds another Character."
              : "Choose a GLB, name the Character, and assign idle, talk, and the entrance. A Play count waits for that many whole passes of the Clip. Aside writes the Package. Dialogue stays empty until you give this Character sentences."}
          </p>
        </div>
        <Button size="xs" variant="ghost" disabled={busy} onClick={onCancel}>
          Close
        </Button>
      </div>

      <Button size="sm" variant="outline" disabled={busy} onClick={() => void onPick()}>
        {sourceGlb ? "Choose a different GLB" : "Choose GLB"}
      </Button>
      {sourceGlb ? <p className="truncate text-xs text-muted-foreground">{sourceGlb}</p> : null}
      {clipError ? <p className="text-xs text-destructive">{clipError}</p> : null}

      <label className="block space-y-1 text-xs text-muted-foreground">
        Name
        <input
          className={fieldClass}
          value={displayName}
          onChange={(event) => setDisplayName(event.target.value)}
        />
      </label>
      {packageId ? (
        <p className={`text-xs ${reserved ? "text-destructive" : "text-muted-foreground"}`}>
          {reserved
            ? `"${packageId}" is reserved. Spider-Man is reserved. Spider-Man No Way Home is a different Character.`
            : samePackage
              ? `Package ID ${packageId}`
              : editing
                ? `Package ID ${packageId}. This adds another Character. ${character.displayName} stays.`
                : `Package ID ${packageId}`}
        </p>
      ) : displayName.trim() ? (
        <p className="text-xs text-destructive">That name does not make a Package ID.</p>
      ) : null}

      <fieldset className="space-y-1">
        <legend className="text-xs text-muted-foreground">Visit</legend>
        <label className="flex items-center gap-2 text-sm">
          <input
            type="radio"
            name="author-visit"
            checked={visit === "walk-on"}
            onChange={() => setVisit("walk-on")}
          />
          Walk on
        </label>
        <label className="flex items-center gap-2 text-sm">
          <input
            type="radio"
            name="author-visit"
            checked={visit === "in-place"}
            onChange={() => setVisit("in-place")}
          />
          In place
        </label>
      </fieldset>

      <ClipSelect
        label="Idle"
        value={idle}
        clips={clipsIncluding(idle, clips)}
        onChange={setIdle}
      />
      <ClipSelect
        label="Talk"
        value={talk}
        clips={clipsIncluding(talk, clips)}
        onChange={setTalk}
      />
      <CountField
        label="Talk plays"
        hint="Whole Plays of the talk Clip. One line stays up for all of them."
        value={talkPlays}
        onChange={setTalkPlays}
      />
      {visit === "walk-on" ? (
        <>
          <ClipSelect
            label="Entrance"
            hint="Stored as walk. The Clip may be a walk, a fly, or a swing."
            value={entrance}
            clips={clipsIncluding(entrance, clips)}
            onChange={setEntrance}
          />
          <CountField
            label="Entrance plays"
            hint="Whole Plays of the entrance Clip, on the way in and the way out."
            value={entrancePlays}
            onChange={setEntrancePlays}
          />
        </>
      ) : null}
      <CountField
        label="Idle plays"
        hint="Optional. Empty keeps the landing frame. A number holds that many Plays before the line."
        value={idlePlays}
        onChange={setIdlePlays}
        placeholder="Landing frame"
      />
      {countsReady ? null : (
        <p className="text-xs text-destructive">
          A Play count is a whole number of at least 1. Leave idle empty for the landing frame.
        </p>
      )}

      <div className="flex flex-wrap gap-2">
        <Button size="sm" disabled={busy || !ready} onClick={() => void onSave()}>
          {editing ? "Save" : "Add Character"}
        </Button>
        <Button
          size="sm"
          variant="outline"
          disabled={busy || !canPreview}
          onClick={() => void onTest()}
        >
          Test Appearance
        </Button>
      </div>
      {previewError ? <p className="text-xs text-destructive">{previewError}</p> : null}
      {previewNote ? <p className="text-xs text-muted-foreground">{previewNote}</p> : null}
    </div>
  );
}

function CountField({
  label,
  hint,
  value,
  placeholder,
  onChange,
}: {
  label: string;
  hint: string;
  value: string;
  placeholder?: string;
  onChange: (value: string) => void;
}) {
  return (
    <label className="block space-y-1 text-xs text-muted-foreground">
      {label}
      <span className="block">{hint}</span>
      <input
        className={fieldClass}
        inputMode="numeric"
        value={value}
        placeholder={placeholder}
        onChange={(event) => onChange(event.target.value)}
      />
    </label>
  );
}

function ClipSelect({
  label,
  hint,
  value,
  clips,
  onChange,
}: {
  label: string;
  hint?: string;
  value: string;
  clips: string[];
  onChange: (value: string) => void;
}) {
  return (
    <label className="block space-y-1 text-xs text-muted-foreground">
      {label}
      {hint ? <span className="block">{hint}</span> : null}
      <select className={fieldClass} value={value} onChange={(event) => onChange(event.target.value)}>
        {clips.length === 0 ? <option value="">No Clips</option> : null}
        {clips.map((clip) => (
          <option key={clip} value={clip}>
            {clip}
          </option>
        ))}
      </select>
    </label>
  );
}
