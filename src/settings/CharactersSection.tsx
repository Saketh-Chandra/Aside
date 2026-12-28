import { useEffect, useRef, useState } from "react";
import { HugeiconsIcon } from "@hugeicons/react";
import {
  ArrowUpRight01Icon,
  CancelCircleIcon,
  CheckmarkCircle02Icon,
  Copy01Icon,
  Delete02Icon,
  Edit02Icon,
  Folder01Icon,
  PlayIcon,
  PlusSignIcon,
  RefreshIcon,
} from "@hugeicons/core-free-icons";
import { Button } from "@/components/ui/button";
import { Badge } from "@/components/ui/badge";
import { ConfirmDialog } from "@/components/ui/dialog";
import { MenuItem, MenuSeparator, OverflowMenu } from "@/components/ui/menu";
import { PageHeader, SettingsCard } from "@/components/ui/settings-primitives";
import type {
  CharacterInventory,
  CharacterRecord,
  Diagnostic,
  MutationResult,
} from "./characters";
import {
  importCharacter,
  openPackageFormatDocs,
  pickCharacterFolder,
  reloadCharacter,
  removeCharacter,
  revealCharacter,
  selectCharacter,
  setCharacterEnabled,
  triggerTestAppearance,
} from "./ipc";
import { messageOf } from "./errors";
import { AuthorCharacter } from "./AuthorCharacter";
import { CharacterAvatar } from "./CharacterAvatar";
import { CharacterPreview3D } from "./CharacterPreview3D";
import { invalidateCharacterThumbnail } from "./characterThumbnails";

type PendingConfirm =
  | { kind: "remove"; character: CharacterRecord }
  | {
      kind: "reload";
      character: CharacterRecord;
      sourcePath: string;
      diagnostics: Diagnostic[];
    };

function sourceLabelOf(source: CharacterRecord["source"]): string {
  if (source === "builtin") {
    return "Built-in";
  }
  if (source === "development") {
    return "Development";
  }
  return "Imported";
}

function visitLabelOf(character: CharacterRecord): string | null {
  if (!character.visit || character.visit.length === 0) {
    return null;
  }
  return character.visit.includes("walk-on") ? "Walk on" : "In place";
}

export function CharactersSection({
  inventory,
  onInventory,
  onNotice,
  onError,
}: {
  inventory: CharacterInventory | null;
  onInventory: (inventory: CharacterInventory) => void;
  onNotice: (message: string | null) => void;
  onError: (message: string | null) => void;
}) {
  const [busy, setBusy] = useState(false);
  const [testing, setTesting] = useState(false);
  const [diagnostics, setDiagnostics] = useState<Diagnostic[]>([]);
  const [pendingConfirm, setPendingConfirm] = useState<PendingConfirm | null>(null);
  const [editor, setEditor] = useState<
    { mode: "add" } | { mode: "edit"; character: CharacterRecord } | null
  >(null);
  const editorRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (editor?.mode === "edit") {
      editorRef.current?.scrollIntoView({ block: "nearest" });
    }
  }, [editor]);

  async function run(action: () => Promise<void>) {
    setBusy(true);
    onError(null);
    onNotice(null);
    try {
      await action();
    } catch (error) {
      onError(messageOf(error));
    } finally {
      setBusy(false);
    }
  }

  function applyMutation(result: MutationResult, successNotice: string) {
    onInventory(result.inventory);
    setDiagnostics(result.diagnostics);
    if (result.status === "failed") {
      onError(result.diagnostics[0]?.message ?? "The Character Package could not be used.");
      return;
    }
    if (result.status === "waiting") {
      onNotice("Waiting for this Appearance to finish.");
      return;
    }
    if (result.status === "needsConfirmation") {
      return result;
    }
    onNotice(successNotice);
    return result;
  }

  async function onImport() {
    await run(async () => {
      const sourcePath = await pickCharacterFolder("Import a Character");
      if (!sourcePath) {
        return;
      }
      applyMutation(
        await importCharacter(sourcePath),
        "Imported. That Character will make the next Appearance.",
      );
    });
  }

  async function onReload(character: CharacterRecord) {
    await run(async () => {
      const sourcePath = await pickCharacterFolder(`Reload ${character.displayName}`);
      if (!sourcePath) {
        return;
      }
      const result = await reloadCharacter(character.id, sourcePath, false);
      if (result.status === "needsConfirmation") {
        setDiagnostics(result.diagnostics);
        setPendingConfirm({
          kind: "reload",
          character,
          sourcePath,
          diagnostics: result.diagnostics,
        });
        return;
      }
      invalidateCharacterThumbnail(character.id);
      applyMutation(result, `Reloaded ${character.displayName}.`);
    });
  }

  async function onTestVisit() {
    setTesting(true);
    onError(null);
    onNotice(null);
    try {
      await triggerTestAppearance();
      onNotice("Your Character is stepping onto the Stage.");
    } catch (error) {
      onError(messageOf(error));
    } finally {
      window.setTimeout(() => setTesting(false), 600);
    }
  }

  async function onConfirmPending() {
    const confirm = pendingConfirm;
    setPendingConfirm(null);
    if (!confirm) {
      return;
    }
    if (confirm.kind === "remove") {
      await run(async () => {
        invalidateCharacterThumbnail(confirm.character.id);
        applyMutation(
          await removeCharacter(confirm.character.id),
          `Removed ${confirm.character.displayName}.`,
        );
      });
      return;
    }
    await run(async () => {
      invalidateCharacterThumbnail(confirm.character.id);
      const result = await reloadCharacter(
        confirm.character.id,
        confirm.sourcePath,
        true,
      );
      applyMutation(result, `Reloaded ${confirm.character.displayName}.`);
    });
  }

  const allCharacters = inventory?.characters ?? [];
  const selectedCharacter = allCharacters.find((c) => c.selected) ?? allCharacters[0] ?? null;
  const importedRoster = allCharacters.filter(
    (c) => c.source === "imported" && c.id !== selectedCharacter?.id,
  );
  const builtinRoster = allCharacters.filter(
    (c) => c.source !== "imported" && c.id !== selectedCharacter?.id,
  );

  function renderOverflow(character: CharacterRecord) {
    if (character.source !== "imported") {
      return null;
    }
    return (
      <OverflowMenu
        ariaLabel={`Actions for ${character.displayName}`}
        disabled={busy}
      >
        <MenuItem
          icon={Edit02Icon}
          onClick={() => setEditor({ mode: "edit", character })}
        >
          Edit
        </MenuItem>
        <MenuItem
          icon={character.enabled ? CancelCircleIcon : CheckmarkCircle02Icon}
          onClick={() =>
            void run(async () => {
              onInventory(await setCharacterEnabled(character.id, !character.enabled));
              setDiagnostics([]);
              onNotice(
                !character.enabled
                  ? `${character.displayName} is enabled.`
                  : `${character.displayName} is disabled.`,
              );
            })
          }
        >
          {character.enabled ? "Disable" : "Enable"}
        </MenuItem>
        <MenuItem icon={RefreshIcon} onClick={() => void onReload(character)}>
          Reload
        </MenuItem>
        <MenuItem
          icon={Folder01Icon}
          onClick={() =>
            void run(async () => {
              await revealCharacter(character.id);
            })
          }
        >
          Show folder
        </MenuItem>
        <MenuSeparator />
        <MenuItem
          icon={Delete02Icon}
          destructive
          onClick={() => setPendingConfirm({ kind: "remove", character })}
        >
          Remove
        </MenuItem>
      </OverflowMenu>
    );
  }

  return (
    <div className="space-y-6">
      <PageHeader
        title="Characters"
        description="The selected Character makes every visit."
        actions={
          <>
            <Button
              size="sm"
              variant="outline"
              disabled={busy}
              onClick={() => setEditor({ mode: "add" })}
            >
              <HugeiconsIcon icon={PlusSignIcon} className="size-3.5" strokeWidth={2} />
              Add from a model
            </Button>
            <Button
              size="sm"
              variant="outline"
              disabled={busy}
              onClick={() => void onImport()}
            >
              <HugeiconsIcon icon={Folder01Icon} className="size-3.5" strokeWidth={1.8} />
              Import folder
            </Button>
          </>
        }
      />

      {selectedCharacter ? (
        <SettingsCard title="On stage">
          <div className="flex flex-col gap-5 p-4 sm:flex-row sm:items-center">
            <CharacterPreview3D
              key={selectedCharacter.id}
              characterId={selectedCharacter.id}
              displayName={selectedCharacter.displayName}
            />

            <div className="flex min-w-0 flex-1 flex-col gap-3">
              <div className="space-y-1">
                <div className="flex flex-wrap items-center gap-2">
                  <h3 className="truncate text-[1rem] leading-6 font-semibold text-foreground">
                    {selectedCharacter.displayName}
                  </h3>
                  {!selectedCharacter.available ? (
                    <Badge variant="warning">Unavailable</Badge>
                  ) : null}
                </div>
                <p className="text-xs text-muted-foreground tabular-nums">
                  {[
                    sourceLabelOf(selectedCharacter.source),
                    selectedCharacter.version ? `v${selectedCharacter.version}` : null,
                    visitLabelOf(selectedCharacter),
                    selectedCharacter.author ?? null,
                  ]
                    .filter(Boolean)
                    .join(" · ")}
                </p>
              </div>

              {selectedCharacter.description ? (
                <p className="text-[0.8125rem] leading-5 text-muted-foreground">
                  {selectedCharacter.description}
                </p>
              ) : null}

              {inventory?.pending?.id === selectedCharacter.id ? (
                <p className="text-xs text-muted-foreground">
                  Waiting for this Appearance to finish before{" "}
                  {inventory.pending.kind === "remove" ? "removing" : "reloading"}.
                </p>
              ) : null}

              {selectedCharacter.diagnostics.length > 0 ? (
                <p className="text-xs text-destructive">
                  {selectedCharacter.diagnostics[0]?.message}
                </p>
              ) : null}

              <div className="flex flex-wrap items-center gap-2 pt-0.5">
                <Button
                  size="sm"
                  disabled={busy || testing}
                  onClick={() => void onTestVisit()}
                >
                  <HugeiconsIcon icon={PlayIcon} className="size-3.5" strokeWidth={2} />
                  Make an appearance
                </Button>
                {selectedCharacter.source === "imported" ? (
                  <Button
                    size="sm"
                    variant="outline"
                    disabled={busy}
                    onClick={() =>
                      setEditor({ mode: "edit", character: selectedCharacter })
                    }
                  >
                    <HugeiconsIcon icon={Edit02Icon} className="size-3.5" strokeWidth={1.8} />
                    Edit
                  </Button>
                ) : null}
                {renderOverflow(selectedCharacter)}
              </div>
            </div>
          </div>
        </SettingsCard>
      ) : null}

      {editor ? (
        <div ref={editorRef}>
          <AuthorCharacter
            key={editor.mode === "edit" ? editor.character.id : "add"}
            character={editor.mode === "edit" ? editor.character : undefined}
            busy={busy}
            onBusy={setBusy}
            onCancel={() => setEditor(null)}
            onError={onError}
            onResult={(result, successNotice) => {
              onInventory(result.inventory);
              setDiagnostics(result.diagnostics);
              if (result.status === "failed") {
                onError(
                  result.diagnostics[0]?.message ??
                    (editor.mode === "edit"
                      ? "The Character could not be saved."
                      : "The Character could not be added."),
                );
                return;
              }
              if (result.status === "needsConfirmation") {
                setDiagnostics(result.diagnostics);
                return;
              }
              if (result.status === "waiting") {
                onNotice("Waiting for this Appearance to finish.");
                return;
              }
              if (editor.mode === "edit") {
                invalidateCharacterThumbnail(editor.character.id);
              }
              setEditor(null);
              onNotice(successNotice);
            }}
          />
        </div>
      ) : null}

      {importedRoster.length > 0 ? (
        <SettingsCard title="Your characters" className="[contain:layout_style]">
          {importedRoster.map((character) => (
            <CompactCharacterRow
              key={character.id}
              character={character}
              waiting={inventory?.pending?.id === character.id}
              pendingKind={inventory?.pending?.kind}
              busy={busy}
              onSelect={() =>
                void run(async () => {
                  onInventory(await selectCharacter(character.id));
                  setDiagnostics([]);
                  onNotice(`${character.displayName} is selected.`);
                })
              }
              overflow={renderOverflow(character)}
            />
          ))}
        </SettingsCard>
      ) : null}

      {builtinRoster.length > 0 ? (
        <SettingsCard title="Built-in & dev" className="[contain:layout_style]">
          {builtinRoster.map((character) => (
            <CompactCharacterRow
              key={character.id}
              character={character}
              waiting={inventory?.pending?.id === character.id}
              pendingKind={inventory?.pending?.kind}
              busy={busy}
              onSelect={() =>
                void run(async () => {
                  onInventory(await selectCharacter(character.id));
                  setDiagnostics([]);
                  onNotice(`${character.displayName} is selected.`);
                })
              }
              overflow={null}
            />
          ))}
        </SettingsCard>
      ) : null}

      <div className="px-0.5">
        <button
          type="button"
          className="inline-flex cursor-pointer items-center gap-1 text-xs text-muted-foreground underline-offset-4 transition-colors hover:text-foreground hover:underline"
          onClick={() => void openPackageFormatDocs()}
        >
          <span>Character Package format</span>
          <HugeiconsIcon
            icon={ArrowUpRight01Icon}
            className="size-3"
            strokeWidth={1.8}
          />
        </button>
      </div>

      {diagnostics.length > 0 ? <DiagnosticsList diagnostics={diagnostics} /> : null}

      <ConfirmDialog
        open={pendingConfirm !== null}
        title={
          pendingConfirm?.kind === "reload"
            ? `Replace ${pendingConfirm.character.displayName}?`
            : pendingConfirm
              ? `Remove ${pendingConfirm.character.displayName}?`
              : ""
        }
        description={
          pendingConfirm?.kind === "reload"
            ? `${pendingConfirm.diagnostics.map((d) => d.message).join("\n")}\n\nReplace the installed copy anyway?`
            : pendingConfirm
              ? `Remove ${pendingConfirm.character.displayName} from Aside? The folder you imported from will not be changed.`
              : ""
        }
        confirmLabel={pendingConfirm?.kind === "reload" ? "Replace" : "Remove"}
        destructive={pendingConfirm?.kind === "remove"}
        onOpenChange={(open) => {
          if (!open) {
            setPendingConfirm(null);
          }
        }}
        onConfirm={() => void onConfirmPending()}
      />
    </div>
  );
}

function CompactCharacterRow({
  character,
  waiting,
  pendingKind,
  busy,
  onSelect,
  overflow,
}: {
  character: CharacterRecord;
  waiting: boolean;
  pendingKind?: "remove" | "reload";
  busy: boolean;
  onSelect: () => void;
  overflow: React.ReactNode;
}) {
  const sourceTag =
    character.source === "builtin"
      ? "Built-in"
      : character.source === "development"
        ? "Dev"
        : null;
  const meta = [
    sourceTag,
    character.version ? `v${character.version}` : null,
    visitLabelOf(character),
  ]
    .filter(Boolean)
    .join(" · ");

  return (
    <div className="flex items-center justify-between gap-3 px-4 py-2.5">
      <div className="flex min-w-0 items-center gap-3">
        <CharacterAvatar
          id={character.id}
          name={character.displayName}
          version={character.version}
          source={character.source}
          size="md"
        />
        <div className="min-w-0">
          <div className="flex flex-wrap items-center gap-1.5">
            <p className="truncate text-[0.8125rem] leading-5 font-medium text-foreground">
              {character.displayName}
            </p>
            {!character.enabled ? <Badge variant="neutral">Disabled</Badge> : null}
            {!character.available ? <Badge variant="warning">Unavailable</Badge> : null}
          </div>
          <p className="truncate text-xs text-muted-foreground tabular-nums">
            {waiting
              ? `Waiting to ${pendingKind === "remove" ? "remove" : "reload"}…`
              : character.diagnostics.length > 0
                ? character.diagnostics[0]?.message
                : meta}
          </p>
        </div>
      </div>

      <div className="flex shrink-0 items-center gap-1.5">
        {character.available && character.enabled ? (
          <Button size="xs" variant="outline" disabled={busy} onClick={onSelect}>
            Select
          </Button>
        ) : null}
        {overflow ?? <span aria-hidden="true" className="size-7 shrink-0" />}
      </div>
    </div>
  );
}

function DiagnosticsList({ diagnostics }: { diagnostics: Diagnostic[] }) {
  const details = diagnostics
    .map((diagnostic) => {
      const parts = [`${diagnostic.code}: ${diagnostic.message}`];
      if (diagnostic.field) {
        parts.push(`field: ${diagnostic.field}`);
      }
      if (diagnostic.path) {
        parts.push(`path: ${diagnostic.path}`);
      }
      if (diagnostic.remedy) {
        parts.push(diagnostic.remedy);
      }
      return parts.join("\n");
    })
    .join("\n\n");

  return (
    <div className="space-y-2 rounded-[var(--radius)] border border-destructive/30 bg-destructive/10 px-4 py-3">
      <div className="flex items-center justify-between gap-2">
        <p className="text-xs font-semibold text-destructive">
          Character Package diagnostics
        </p>
        <Button
          size="xs"
          variant="ghost"
          onClick={() => void navigator.clipboard.writeText(details)}
        >
          <HugeiconsIcon icon={Copy01Icon} className="size-3" strokeWidth={1.8} />
          Copy
        </Button>
      </div>
      <ul className="space-y-2">
        {diagnostics.map((diagnostic, index) => (
          <li key={`${diagnostic.code}-${index}`} className="text-xs text-destructive">
            <p>{diagnostic.message}</p>
            {diagnostic.remedy ? (
              <p className="mt-0.5 text-muted-foreground">{diagnostic.remedy}</p>
            ) : null}
          </li>
        ))}
      </ul>
    </div>
  );
}
