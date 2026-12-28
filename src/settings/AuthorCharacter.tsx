import { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Select } from "@/components/ui/select";
import { ConfirmDialog } from "@/components/ui/dialog";
import {
  FieldLabel,
  SegmentedControl,
  SettingsCard,
} from "@/components/ui/settings-primitives";
import type { CharacterRecord, MutationResult } from "./characters";
import { clipsIncluding, editDraft, type VisitChoice } from "./editDraft";
import { messageOf } from "./errors";
import { authorCharacter, listGlbClips, pickGlb, testAuthoredAppearance } from "./ipc";
import { packageIdFromDisplayName, RESERVED_PACKAGE_IDS } from "./packageId";
import { parsePlayCount } from "./playCount";

const VISIT_OPTIONS = [
  { value: "walk-on", label: "Walk on" },
  { value: "in-place", label: "In place" },
] as const;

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
  const [replacePrompt, setReplacePrompt] = useState<{
    message: string;
    input: {
      sourceGlb: string;
      displayName: string;
      visit: VisitChoice;
      idle: string;
      talk: string;
      entrance?: string;
      talkPlays: number;
      entrancePlays: number;
      idlePlays: number | null;
    };
    pendingResult: MutationResult;
  } | null>(null);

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
      const result = await authorCharacter({ ...input, confirmReplace: false });
      if (result.status === "needsConfirmation") {
        setReplacePrompt({
          message: result.diagnostics.map((diagnostic) => diagnostic.message).join("\n"),
          input,
          pendingResult: result,
        });
        return;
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

  async function onConfirmReplace() {
    const prompt = replacePrompt;
    setReplacePrompt(null);
    if (!prompt) {
      return;
    }
    onBusy(true);
    try {
      const result = await authorCharacter({ ...prompt.input, confirmReplace: true });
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
    <SettingsCard
      title={editing ? `Edit ${character.displayName}` : "Add from a model"}
      description={
        editing
          ? "Update the GLB, name, visit style, Clips, or Play counts. Keeping the same Package ID preserves existing Dialogue."
          : "Choose a GLB, name the Character, and map idle, talk, and entrance Clips."
      }
    >
      <div className="space-y-4 px-4 py-4">
        <div className="flex items-center justify-between gap-2">
          <Button size="sm" variant="outline" disabled={busy} onClick={() => void onPick()}>
            {sourceGlb ? "Choose a different GLB" : "Choose GLB"}
          </Button>
          <Button size="xs" variant="ghost" disabled={busy} onClick={onCancel}>
            Close
          </Button>
        </div>

        {sourceGlb ? (
          <div
            title={sourceGlb}
            className="rounded-[var(--control-radius)] border border-border bg-muted/40 px-2.5 py-1.5"
          >
            <p className="truncate font-mono text-[0.6875rem] text-muted-foreground">
              {sourceGlb}
            </p>
          </div>
        ) : null}
        {clipError ? <p className="text-xs text-destructive">{clipError}</p> : null}

        <div className="space-y-1.5">
          <FieldLabel htmlFor="author-name">Name</FieldLabel>
          <Input
            id="author-name"
            value={displayName}
            placeholder="Companion name"
            onChange={(event) => setDisplayName(event.target.value)}
          />
          {packageId ? (
            <p className={`text-[0.6875rem] ${reserved ? "text-destructive" : "text-muted-foreground"}`}>
              {reserved
                ? `"${packageId}" is reserved. Spider-Man is reserved. Spider-Man No Way Home is a different Character.`
                : samePackage
                  ? `Package ID: ${packageId}`
                  : editing
                    ? `Package ID: ${packageId}. This adds another Character; ${character.displayName} stays.`
                    : `Package ID: ${packageId}`}
            </p>
          ) : displayName.trim() ? (
            <p className="text-[0.6875rem] text-destructive">
              That name does not make a Package ID.
            </p>
          ) : null}
        </div>

        <div className="space-y-1.5">
          <p className="text-xs font-medium text-foreground">Visit</p>
          <SegmentedControl
            ariaLabel="Visit style"
            value={visit}
            options={VISIT_OPTIONS}
            onValueChange={setVisit}
          />
        </div>

        <div className="grid items-end gap-x-4 gap-y-3 sm:grid-cols-[minmax(0,1fr)_13rem]">
          <ClipSelect
            id="author-idle"
            label="Idle"
            value={idle}
            clips={clipsIncluding(idle, clips)}
            onChange={setIdle}
          />
          <CountField
            id="author-idle-plays"
            label="Idle plays"
            hint="Optional. Empty keeps the landing frame."
            value={idlePlays}
            onChange={setIdlePlays}
            placeholder="Landing frame"
          />
          <ClipSelect
            id="author-talk"
            label="Talk"
            value={talk}
            clips={clipsIncluding(talk, clips)}
            onChange={setTalk}
          />
          <CountField
            id="author-talk-plays"
            label="Talk plays"
            hint="Whole passes while one line stays up."
            value={talkPlays}
            onChange={setTalkPlays}
          />
          {visit === "walk-on" ? (
            <>
              <ClipSelect
                id="author-entrance"
                label="Entrance"
                hint="Walk, fly, or swing."
                value={entrance}
                clips={clipsIncluding(entrance, clips)}
                onChange={setEntrance}
              />
              <CountField
                id="author-entrance-plays"
                label="Entrance plays"
                hint="Whole passes in and out."
                value={entrancePlays}
                onChange={setEntrancePlays}
              />
            </>
          ) : null}
        </div>

        {countsReady ? null : (
          <p className="text-xs text-destructive">
            A Play count is a whole number of at least 1. Leave idle empty for the landing frame.
          </p>
        )}

        <div className="flex flex-wrap items-center gap-2 border-t border-border pt-3.5">
          <Button size="sm" disabled={busy || !ready} onClick={() => void onSave()}>
            {editing ? "Save" : "Add Character"}
          </Button>
          <Button
            size="sm"
            variant="outline"
            disabled={busy || !canPreview}
            onClick={() => void onTest()}
          >
            Preview appearance
          </Button>
          <Button size="sm" variant="ghost" disabled={busy} onClick={onCancel}>
            Cancel
          </Button>
        </div>

        {previewError ? <p className="text-xs text-destructive">{previewError}</p> : null}
        {previewNote ? <p className="text-xs text-muted-foreground">{previewNote}</p> : null}
      </div>

      <ConfirmDialog
        open={replacePrompt !== null}
        title="Replace existing Character?"
        description={replacePrompt?.message ?? ""}
        confirmLabel="Replace"
        onOpenChange={(isOpen) => {
          if (!isOpen && replacePrompt) {
            onResult(replacePrompt.pendingResult, "");
            setReplacePrompt(null);
          }
        }}
        onConfirm={() => void onConfirmReplace()}
      />
    </SettingsCard>
  );
}

function CountField({
  id,
  label,
  hint,
  value,
  placeholder,
  onChange,
}: {
  id: string;
  label: string;
  hint: string;
  value: string;
  placeholder?: string;
  onChange: (value: string) => void;
}) {
  return (
    <div className="space-y-1.5">
      <FieldLabel htmlFor={id} hint={hint}>
        {label}
      </FieldLabel>
      <Input
        id={id}
        className="tabular-nums"
        inputMode="numeric"
        value={value}
        placeholder={placeholder}
        onChange={(event) => onChange(event.target.value)}
      />
    </div>
  );
}

function ClipSelect({
  id,
  label,
  hint,
  value,
  clips,
  onChange,
}: {
  id: string;
  label: string;
  hint?: string;
  value: string;
  clips: string[];
  onChange: (value: string) => void;
}) {
  const options =
    clips.length === 0
      ? [{ value: "", label: "No Clips" }]
      : clips.map((clip) => ({ value: clip, label: clip }));

  return (
    <div className="space-y-1.5">
      <FieldLabel htmlFor={id} hint={hint}>
        {label}
      </FieldLabel>
      <Select id={id} value={value} options={options} onValueChange={onChange} />
    </div>
  );
}
