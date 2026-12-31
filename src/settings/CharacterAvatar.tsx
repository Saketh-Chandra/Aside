import { useEffect, useState } from "react";
import { cn } from "@/lib/utils";
import { DitherAvatar } from "./DitherAvatar";
import {
  readCachedThumbnail,
  requestCharacterThumbnail,
  thumbnailCacheKey,
  type ThumbnailVariant,
} from "./characterThumbnails";

export function CharacterAvatar({
  id,
  name,
  version,
  source,
  size = "md",
  variant = "portrait",
  frameless = false,
  className,
}: {
  id: string;
  name: string;
  version?: string | null;
  source: string;
  size?: "sm" | "md";
  variant?: ThumbnailVariant;
  frameless?: boolean;
  className?: string;
}) {
  const key = thumbnailCacheKey(id, version, source, variant);
  const [src, setSrc] = useState<string | null>(() => readCachedThumbnail(key));

  useEffect(() => {
    const cached = readCachedThumbnail(key);
    if (cached) {
      setSrc(cached);
      return;
    }
    setSrc(null);
    return requestCharacterThumbnail(
      id,
      version,
      source,
      (url) => {
        setSrc(url);
      },
      variant,
    );
  }, [id, version, source, variant, key]);

  const boxClass = size === "sm" ? "size-8" : "size-10";

  if (!src) {
    return (
      <DitherAvatar
        id={id}
        name={name}
        size={size === "sm" ? "sm" : "md"}
        className={cn(size === "md" ? "size-10" : "", className)}
      />
    );
  }

  return (
    <div
      className={cn(
        "relative flex shrink-0 items-center justify-center overflow-hidden",
        !frameless &&
          "rounded-[var(--control-radius)] border border-border bg-muted/40 dark:bg-white/[0.04]",
        boxClass,
        className,
      )}
    >
      <img
        src={src}
        alt=""
        aria-hidden="true"
        draggable={false}
        className="size-full object-contain"
      />
    </div>
  );
}
