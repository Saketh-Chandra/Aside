import { cn } from "@/lib/utils";
import { CharacterAvatar } from "./CharacterAvatar";

export function StagePreview({
  characterId,
  characterName,
  characterVersion,
  characterSource,
  sampleLine = "Just a little aside — stretch your shoulders for a moment.",
  className,
}: {
  characterId?: string;
  characterName?: string;
  characterVersion?: string | null;
  characterSource?: string;
  sampleLine?: string;
  className?: string;
}) {
  const speaker = characterName ?? "Scout";
  const avatarId = characterId ?? speaker.toLowerCase();

  return (
    <div
      aria-label="Live Stage preview"
      className={cn(
        "aside-dither-glow relative flex min-h-[11rem] flex-col items-center justify-between gap-3 rounded-[var(--radius)] border border-border bg-background p-4",
        className,
      )}
    >
      <div className="relative z-10 flex w-full items-center justify-between gap-2">
        <span className="inline-flex items-center gap-1.5 text-[0.6875rem] font-medium text-muted-foreground">
          <span aria-hidden="true" className="size-1.5 rounded-full bg-brand" />
          Stage preview
        </span>
        <span className="truncate text-[0.6875rem] font-medium text-muted-foreground">
          {speaker}
        </span>
      </div>

      {/* Frosted glass dialogue bubble matching src/App.tsx */}
      <div className="aside-glass relative z-10 max-w-sm rounded-2xl border px-4 py-2.5 text-center shadow-lg">
        <div className="flex items-center justify-center gap-2 text-[0.8125rem] leading-5 font-medium text-foreground">
          <span
            aria-hidden="true"
            className="size-1.5 shrink-0 rounded-full bg-brand"
          />
          <span className="break-words">{sampleLine}</span>
        </div>
      </div>

      {/* Cached 3D portrait thumbnail (or Bayer-dither fallback) */}
      <div className="relative z-10 flex flex-col items-center gap-1.5" aria-hidden="true">
        <CharacterAvatar
          id={avatarId}
          name={speaker}
          version={characterVersion}
          source={characterSource ?? "builtin"}
          size="md"
        />
        <div className="h-1 w-8 rounded-full bg-foreground/15" />
      </div>
    </div>
  );
}
