import { cn } from "@/lib/utils";

type AvatarStyle = {
  hue: number;
  shape: string;
};

const HUES = [266, 200, 158, 38, 16, 295, 340, 182] as const;

const SHAPES = [
  "polygon(18% 0%, 82% 0%, 100% 18%, 100% 82%, 82% 100%, 18% 100%, 0% 82%, 0% 18%)", // octagon
  "inset(0% round 30%)", // squircle
  "circle(50% at 50% 50%)", // circle
  "inset(0% round 40% 18% 40% 18%)", // leaf
  "inset(0% round 18% 40% 18% 40%)", // reverse leaf
] as const;

function hashString(input: string): number {
  let hash = 2166136261;
  for (let i = 0; i < input.length; i += 1) {
    hash ^= input.charCodeAt(i);
    hash = Math.imul(hash, 16777619);
  }
  return hash >>> 0;
}

export function avatarStyleFor(id: string): AvatarStyle {
  const hash = hashString(id.toLowerCase());
  return {
    hue: HUES[hash % HUES.length] ?? 266,
    shape: SHAPES[(hash >>> 4) % SHAPES.length] ?? SHAPES[0],
  };
}

export function DitherAvatar({
  id,
  name,
  size = "md",
  className,
}: {
  id: string;
  name: string;
  size?: "sm" | "md" | "lg";
  className?: string;
}) {
  const { hue, shape } = avatarStyleFor(id);
  const label = (name.trim().slice(0, 1) || "?").toUpperCase();

  const sizeClass =
    size === "sm"
      ? "size-8 text-[0.6875rem]"
      : size === "lg"
        ? "size-14 text-lg"
        : "size-9 text-xs";

  return (
    <div
      aria-hidden="true"
      className={cn(
        "relative flex shrink-0 items-center justify-center overflow-hidden font-semibold text-white select-none",
        sizeClass,
        className,
      )}
      style={{
        clipPath: shape,
        backgroundColor: `oklch(0.46 0.16 ${hue})`,
        backgroundImage: `var(--dither-tile), radial-gradient(circle at 30% 25%, oklch(0.76 0.19 ${hue} / 0.85), transparent 65%), radial-gradient(circle at 75% 80%, oklch(0.32 0.12 ${hue} / 0.9), transparent 70%)`,
        backgroundSize: "8px 8px, 100% 100%, 100% 100%",
        backgroundBlendMode: "soft-light, normal, normal",
      }}
    >
      <span className="relative z-10 drop-shadow-[0_1px_2px_rgba(0,0,0,0.45)]">
        {label}
      </span>
    </div>
  );
}
