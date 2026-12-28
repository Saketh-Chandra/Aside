import { cva, type VariantProps } from "class-variance-authority";
import { cn } from "@/lib/utils";

const badgeVariants = cva(
  "inline-flex shrink-0 items-center gap-1.5 rounded-full border px-2 py-0.5 text-[0.6875rem] leading-4 font-medium tabular-nums whitespace-nowrap select-none",
  {
    variants: {
      variant: {
        default: "border-border bg-secondary text-secondary-foreground",
        brand: "border-brand/25 bg-brand-soft text-brand",
        success:
          "border-status-success/25 bg-status-success-soft text-status-success",
        warning:
          "border-status-warning/25 bg-status-warning-soft text-status-warning",
        info: "border-status-info/25 bg-status-info-soft text-status-info",
        neutral:
          "border-border bg-status-neutral-soft text-status-neutral",
        destructive:
          "border-destructive/25 bg-destructive/10 text-destructive",
      },
    },
    defaultVariants: {
      variant: "default",
    },
  },
);

const DOT_CLASS: Record<NonNullable<VariantProps<typeof badgeVariants>["variant"]>, string> = {
  default: "bg-foreground/60",
  brand: "bg-brand",
  success: "bg-status-success",
  warning: "bg-status-warning",
  info: "bg-status-info",
  neutral: "bg-status-neutral",
  destructive: "bg-destructive",
};

export function Badge({
  className,
  variant = "default",
  dot = false,
  children,
}: {
  className?: string;
  variant?: NonNullable<VariantProps<typeof badgeVariants>["variant"]>;
  dot?: boolean;
  children: React.ReactNode;
}) {
  return (
    <span data-slot="badge" className={cn(badgeVariants({ variant }), className)}>
      {dot ? (
        <span
          aria-hidden="true"
          className={cn("size-1.5 shrink-0 rounded-full", DOT_CLASS[variant])}
        />
      ) : null}
      {children}
    </span>
  );
}
