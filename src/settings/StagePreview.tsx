import { cn } from "@/lib/utils";
import { CharacterAvatar } from "./CharacterAvatar";

function formatSpeakerName(value: string): string {
  const trimmed = value.trim();
  if (!trimmed) {
    return "Scout";
  }
  return trimmed[0]!.toUpperCase() + trimmed.slice(1);
}

export function StagePreview({
  characterId,
  characterName,
  characterVersion,
  characterSource,
  sampleLine = "Just a little aside. Stretch your shoulders for a moment.",
  action,
  className,
}: {
  characterId?: string;
  characterName?: string;
  characterVersion?: string | null;
  characterSource?: string;
  sampleLine?: string;
  action?: React.ReactNode;
  className?: string;
}) {
  const speaker = formatSpeakerName(characterName ?? "Scout");
  const avatarId = characterId ?? speaker.toLowerCase();

  return (
    <div
      aria-label="Live Stage preview"
      className={cn(
        "aside-dither-glow relative flex min-h-[9.5rem] flex-col items-center justify-between gap-2 rounded-[var(--radius)] border border-border/60 bg-background/70 px-4 pt-2.5 pb-2",
        className,
      )}
    >
      <div className="relative z-10 flex w-full items-center justify-between gap-2">
        <div className="flex min-w-0 items-center gap-2 text-[0.6875rem] font-medium text-muted-foreground">
          <span>Stage preview</span>
          <span aria-hidden="true" className="text-muted-foreground/40">
            ·
          </span>
          <span className="truncate text-foreground/80">{speaker}</span>
        </div>
        {action ? <div className="shrink-0">{action}</div> : null}
      </div>

      {/* Frosted glass dialogue bubble matching src/App.tsx */}
      <div className="aside-glass relative z-10 max-w-sm rounded-2xl border px-4 py-2 text-center shadow-lg">
        <div className="flex items-center justify-center gap-2 text-[0.8125rem] leading-5 font-medium text-foreground">
          <span
            aria-hidden="true"
            className="size-1.5 shrink-0 rounded-full bg-brand"
          />
          <span className="break-words">{sampleLine}</span>
        </div>
      </div>

      {/* Frameless 3D portrait standing directly over the dither floor */}
      <div className="relative z-10 flex flex-col items-center" aria-hidden="true">
        <CharacterAvatar
          id={avatarId}
          name={speaker}
          version={characterVersion}
          source={characterSource ?? "builtin"}
          size="md"
          frameless
          className="size-[4.5rem] drop-shadow-[0_4px_8px_rgba(0,0,0,0.14)] dark:drop-shadow-[0_6px_12px_rgba(0,0,0,0.45)]"
        />
        <div className="-mt-1 h-1 w-12 rounded-full bg-foreground/8 blur-[1px] dark:bg-foreground/12" />
      </div>
    </div>
  );
}
