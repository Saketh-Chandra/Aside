import { useEffect, useRef, useState } from "react";
import { Button } from "@/components/ui/button";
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
} from "./ipc";
import { messageOf } from "./errors";
import { AuthorCharacter } from "./AuthorCharacter";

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
  const [diagnostics, setDiagnostics] = useState<Diagnostic[]>([]);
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
      let result = await reloadCharacter(character.id, sourcePath, false);
      if (result.status === "needsConfirmation") {
        const confirmed = window.confirm(
          `${result.diagnostics.map((diagnostic) => diagnostic.message).join("\n")}\n\nReplace the installed copy anyway?`,
        );
        if (!confirmed) {
          setDiagnostics(result.diagnostics);
          return;
        }
        result = await reloadCharacter(character.id, sourcePath, true);
      }
      applyMutation(result, `Reloaded ${character.displayName}.`);
    });
  }

  async function onRemove(character: CharacterRecord) {
    await run(async () => {
      const confirmed = window.confirm(
        `Remove ${character.displayName} from Aside? The folder you imported from will not be changed.`,
      );
      if (!confirmed) {
        return;
      }
      applyMutation(await removeCharacter(character.id), `Removed ${character.displayName}.`);
    });
  }

  return (
    <section className="space-y-3">
      <div className="flex items-start justify-between gap-3">
        <div className="space-y-1">
          <h2 className="text-sm font-medium">Characters</h2>
          <p className="text-sm text-muted-foreground">
            Import a Character folder. Aside copies it in and uses the Selected Character for every visit.
          </p>
        </div>
        <div className="flex gap-2">
          <Button
            size="sm"
            variant="outline"
            disabled={busy}
            onClick={() => setEditor({ mode: "add" })}
          >
            Add from a model
          </Button>
          <Button size="sm" disabled={busy} onClick={() => void onImport()}>
            Import
          </Button>
        </div>
      </div>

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
              setEditor(null);
              onNotice(successNotice);
            }}
          />
        </div>
      ) : null}

      <button
        type="button"
        className="text-xs text-muted-foreground underline-offset-4 hover:underline"
        onClick={() => void openPackageFormatDocs()}
      >
        Character Package format
      </button>

      <div className="space-y-2">
        {(inventory?.characters ?? []).map((character) => (
          <CharacterRow
            key={character.id}
            character={character}
            pending={inventory?.pending ?? null}
            busy={busy}
            onSelect={() =>
              void run(async () => {
                onInventory(await selectCharacter(character.id));
                setDiagnostics([]);
                onNotice(`${character.displayName} is selected.`);
              })
            }
            onEnable={(enabled) =>
              void run(async () => {
                onInventory(await setCharacterEnabled(character.id, enabled));
                setDiagnostics([]);
                onNotice(
                  enabled
                    ? `${character.displayName} is enabled.`
                    : `${character.displayName} is disabled.`,
                );
              })
            }
            onEdit={() => setEditor({ mode: "edit", character })}
            onReload={() => void onReload(character)}
            onRemove={() => void onRemove(character)}
            onReveal={() =>
              void run(async () => {
                await revealCharacter(character.id);
              })
            }
          />
        ))}
      </div>

      {diagnostics.length > 0 ? <DiagnosticsList diagnostics={diagnostics} /> : null}
    </section>
  );
}

function CharacterRow({
  character,
  pending,
  busy,
  onSelect,
  onEnable,
  onEdit,
  onReload,
  onRemove,
  onReveal,
}: {
  character: CharacterRecord;
  pending: CharacterInventory["pending"];
  busy: boolean;
  onSelect: () => void;
  onEnable: (enabled: boolean) => void;
  onEdit: () => void;
  onReload: () => void;
  onRemove: () => void;
  onReveal: () => void;
}) {
  const imported = character.source === "imported";
  const waiting = pending?.id === character.id;
  const sourceLabel =
    character.source === "builtin"
      ? "Built-in"
      : character.source === "development"
        ? "Development"
        : "Imported";

  return (
    <article className="space-y-2 rounded-2xl border border-border bg-card px-4 py-3">
      <div className="flex items-start justify-between gap-3">
        <div className="min-w-0">
          <p className="truncate text-sm font-medium">{character.displayName}</p>
          <p className="text-xs text-muted-foreground">
            {sourceLabel}
            {character.version ? ` · ${character.version}` : ""}
            {character.selected ? " · Selected" : ""}
            {!character.enabled ? " · Disabled" : ""}
            {!character.available ? " · Unavailable" : ""}
          </p>
        </div>
        {character.available && character.enabled && !character.selected ? (
          <Button size="xs" variant="outline" disabled={busy} onClick={onSelect}>
            Select
          </Button>
        ) : null}
      </div>

      {character.author || character.description ? (
        <p className="text-xs text-muted-foreground">
          {[character.author, character.description].filter(Boolean).join(" — ")}
        </p>
      ) : null}

      {waiting ? (
        <p className="text-xs text-muted-foreground">
          Waiting for this Appearance to finish before{" "}
          {pending?.kind === "remove" ? "removing" : "reloading"}.
        </p>
      ) : null}

      {character.diagnostics.length > 0 ? (
        <p className="text-xs text-destructive">{character.diagnostics[0]?.message}</p>
      ) : null}

      {imported ? (
        <div className="flex flex-wrap gap-1.5">
          <Button size="xs" variant="outline" disabled={busy} onClick={onEdit}>
            Edit
          </Button>
          <Button
            size="xs"
            variant="outline"
            disabled={busy}
            onClick={() => onEnable(!character.enabled)}
          >
            {character.enabled ? "Disable" : "Enable"}
          </Button>
          <Button size="xs" variant="outline" disabled={busy} onClick={onReload}>
            Reload
          </Button>
          <Button size="xs" variant="outline" disabled={busy} onClick={onReveal}>
            Show in Explorer
          </Button>
          <Button size="xs" variant="destructive" disabled={busy} onClick={onRemove}>
            Remove
          </Button>
        </div>
      ) : null}
    </article>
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
    <div className="space-y-2 rounded-2xl border border-destructive/30 bg-destructive/5 px-4 py-3">
      <div className="flex items-center justify-between gap-2">
        <p className="text-sm text-destructive">Character Package diagnostics</p>
        <Button
          size="xs"
          variant="ghost"
          onClick={() => void navigator.clipboard.writeText(details)}
        >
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

