import { useEffect, useState } from "react";
import { cn } from "@/lib/utils";
import { CharacterAvatar } from "./CharacterAvatar";
import { CharacterPreview3D } from "./CharacterPreview3D";
import { readCachedThumbnail, thumbnailCacheKey } from "./characterThumbnails";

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
  feedback,
  embedded = false,
  live = false,
  layout = "stacked",
  className,
}: {
  characterId?: string;
  characterName?: string;
  characterVersion?: string | null;
  characterSource?: string;
  sampleLine?: string;
  action?: React.ReactNode;
  feedback?: { tone: "info" | "error"; text: string } | null;
  embedded?: boolean;
  live?: boolean;
  layout?: "stacked" | "split";
  className?: string;
}) {
  const speaker = formatSpeakerName(characterName ?? "Scout");
  const avatarId = characterId ?? speaker.toLowerCase();
  const source = characterSource ?? "builtin";
  const [liveStatus, setLiveStatus] = useState<"loading" | "ready" | "fallback">(
    "loading",
  );
  const [interacted, setInteracted] = useState(false);

  const cachedFull =
    live && characterId
      ? readCachedThumbnail(
          thumbnailCacheKey(characterId, characterVersion, source, "full"),
        )
      : null;

  useEffect(() => {
    setLiveStatus("loading");
    setInteracted(false);
  }, [characterId]);

  const showLiveDot = live && liveStatus === "ready";

  const characterFigure = (
    <div className="relative flex flex-col items-center">
      {live ? (
        <div
          className={cn(
            "relative flex items-end justify-center",
            layout === "split"
              ? "h-[10.5rem] w-[10.5rem] shrink-0"
              : "h-[7.25rem] w-[12.5rem]",
          )}
        >
          {cachedFull ? (
            <img
              src={cachedFull}
              alt=""
              aria-hidden="true"
              draggable={false}
              className={cn(
                "pointer-events-none absolute inset-0 m-auto object-contain transition-opacity duration-200",
                layout === "split" ? "size-[9rem]" : "size-[6.25rem]",
                liveStatus === "loading" ? "opacity-100" : "opacity-0",
              )}
            />
          ) : null}
          {characterId ? (
            <CharacterPreview3D
              key={characterId}
              characterId={characterId}
              displayName={speaker}
              frameless
              hideLoadingFallback
              onStatusChange={setLiveStatus}
              onInteract={() => setInteracted(true)}
              className={cn(
                layout === "split"
                  ? "h-[10.5rem] w-[10.5rem]"
                  : "h-[7.25rem] w-[12.5rem]",
              )}
            />
          ) : null}
        </div>
      ) : (
        <CharacterAvatar
          id={avatarId}
          name={speaker}
          version={characterVersion}
          source={source}
          size="md"
          variant="full"
          frameless
          className={cn(
            "drop-shadow-[0_6px_14px_rgba(0,0,0,0.22)] dark:drop-shadow-[0_8px_16px_rgba(0,0,0,0.55)]",
            layout === "split" ? "size-[9rem]" : "size-[6.25rem]",
          )}
        />
      )}
      <div
        aria-hidden="true"
        className={cn(
          "pointer-events-none rounded-full bg-foreground/12 blur-[2px] dark:bg-black/60",
          layout === "split" ? "-mt-3 h-1.5 w-16" : "-mt-2 h-1.5 w-12",
        )}
      />
    </div>
  );

  const bubble = (
    <div
      className={cn(
        "aside-glass relative rounded-2xl border border-[var(--glass-border)] text-[0.8125rem] leading-5 font-medium text-foreground shadow-lg",
        layout === "split"
          ? "flex max-w-[18.5rem] items-start gap-2 px-4 py-2.5 text-left"
          : "max-w-sm px-4 py-1.5 text-center",
      )}
    >
      {layout === "split" ? (
        <>
          <span
            aria-hidden="true"
            className="mt-[0.4375rem] size-1.5 shrink-0 rounded-full bg-brand"
          />
          <span className="break-words">{sampleLine}</span>
        </>
      ) : (
        <div className="flex items-center justify-center gap-2">
          <span
            aria-hidden="true"
            className="size-1.5 shrink-0 rounded-full bg-brand"
          />
          <span className="break-words">{sampleLine}</span>
        </div>
      )}
    </div>
  );

  return (
    <div
      role="region"
      aria-label={
        showLiveDot ? `Live preview of ${speaker}` : `Preview of ${speaker}`
      }
      className={cn(
        "aside-dither-glow relative flex flex-col items-center bg-background/70 px-4",
        layout === "split"
          ? "min-h-[13.5rem] justify-between gap-2.5 py-3.5"
          : "min-h-[9.25rem] gap-1 pt-2.5 pb-1.5",
        !embedded && "rounded-[var(--radius)] border border-border/60",
        className,
      )}
    >
      <div className="relative z-10 flex w-full items-center justify-between gap-2">
        <div className="flex min-w-0 items-center gap-1.5 text-[0.6875rem] font-medium text-muted-foreground">
          {showLiveDot ? (
            <span
              aria-hidden="true"
              className="size-1.5 shrink-0 rounded-full bg-brand"
            />
          ) : null}
          <span className="truncate text-foreground/85">{speaker}</span>
          {showLiveDot ? (
            <span className="text-muted-foreground">· Live</span>
          ) : null}
        </div>
        <div className="flex shrink-0 items-center gap-2.5">
          {live && liveStatus === "ready" ? (
            <span
              aria-hidden={interacted}
              className={cn(
                "text-[0.6875rem] text-muted-foreground transition-opacity duration-200",
                interacted ? "pointer-events-none opacity-0" : "opacity-100",
              )}
            >
              Drag to turn
            </span>
          ) : null}
          {layout === "stacked" && action ? action : null}
        </div>
      </div>

      {layout === "split" ? (
        <div className="relative z-10 flex w-full flex-col items-center gap-3 sm:flex-row sm:justify-center sm:gap-5">
          {characterFigure}
          {bubble}
        </div>
      ) : (
        <div className="relative z-10 mt-auto flex w-full flex-col items-center gap-0.5 pt-0.5">
          {bubble}
          {characterFigure}
        </div>
      )}

      {layout === "split" && action ? (
        <div className="relative z-10 flex items-center gap-2">{action}</div>
      ) : null}

      {feedback ? (
        <p
          role={feedback.tone === "error" ? "alert" : "status"}
          aria-live={feedback.tone === "error" ? undefined : "polite"}
          className={cn(
            "relative z-10 text-[0.6875rem] leading-4 font-medium",
            feedback.tone === "error"
              ? "text-destructive"
              : "text-foreground/80",
          )}
        >
          {feedback.text}
        </p>
      ) : null}
    </div>
  );
}
