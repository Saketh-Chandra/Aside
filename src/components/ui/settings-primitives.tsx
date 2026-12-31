import { useRef } from "react";
import { HugeiconsIcon, type IconSvgElement } from "@hugeicons/react";
import {
  AlertCircleIcon,
  ArrowRight01Icon,
  CheckmarkCircle02Icon,
  InformationCircleIcon,
} from "@hugeicons/core-free-icons";
import { cn } from "@/lib/utils";

export function PageHeader({
  title,
  description,
  actions,
}: {
  title: string;
  description: string;
  actions?: React.ReactNode;
}) {
  return (
    <header className="flex items-start justify-between gap-4">
      <div className="min-w-0">
        <h1 className="sr-only">{title}</h1>
        <p className="text-[0.8125rem] leading-5 text-muted-foreground">
          {description}
        </p>
      </div>
      {actions ? <div className="flex shrink-0 items-center gap-2">{actions}</div> : null}
    </header>
  );
}

export function SettingsCard({
  title,
  description,
  status,
  statusTone = "neutral",
  children,
  className,
}: {
  title?: string;
  description?: string;
  status?: string | null;
  statusTone?: "neutral" | "error";
  children: React.ReactNode;
  className?: string;
}) {
  const hasHeading = Boolean(title || description || status);
  return (
    <section className={cn("space-y-2", className)}>
      {hasHeading ? (
        <div className="flex items-baseline justify-between gap-3 px-0.5">
          <div className="min-w-0 space-y-0.5">
            {title ? (
              <h2 className="text-[0.875rem] leading-5 font-semibold tracking-[-0.005em] text-foreground">
                {title}
              </h2>
            ) : null}
            {description ? (
              <p className="text-xs leading-4 text-muted-foreground">{description}</p>
            ) : null}
          </div>
          {status ? (
            <p
              role="status"
              aria-live="polite"
              className={cn(
                "shrink-0 text-[0.6875rem] leading-4 font-medium tabular-nums",
                statusTone === "error" ? "text-destructive" : "text-muted-foreground",
              )}
            >
              {status}
            </p>
          ) : null}
        </div>
      ) : null}
      <div className="overflow-hidden rounded-[var(--radius)] border border-border bg-card divide-y divide-border">
        {children}
      </div>
    </section>
  );
}

export function SettingsRow({
  title,
  description,
  descriptionClassName,
  descriptionTitle,
  control,
  extra,
  error,
  htmlFor,
  disabled = false,
  className,
}: {
  title: string;
  description?: string;
  descriptionClassName?: string;
  descriptionTitle?: string;
  control?: React.ReactNode;
  extra?: React.ReactNode;
  error?: string | null;
  htmlFor?: string;
  disabled?: boolean;
  className?: string;
}) {
  return (
    <div className={cn("px-4 py-2.5", className)}>
      <div className="flex items-center justify-between gap-4">
        <div
          className={cn(
            "min-w-0 space-y-0.5 transition-opacity",
            disabled && "opacity-50",
          )}
        >
          {htmlFor ? (
            <label
              htmlFor={htmlFor}
              className="block text-[0.8125rem] leading-5 font-medium text-foreground"
            >
              {title}
            </label>
          ) : (
            <p className="text-[0.8125rem] leading-5 font-medium text-foreground">
              {title}
            </p>
          )}
          {description ? (
            <p
              title={descriptionTitle}
              className={cn(
                "text-xs leading-[1.125rem] text-muted-foreground",
                descriptionClassName,
              )}
            >
              {description}
            </p>
          ) : null}
        </div>
        {control ? (
          <div className="flex shrink-0 items-center gap-2">{control}</div>
        ) : null}
      </div>
      {error ? (
        <p role="alert" className="mt-1.5 text-xs font-medium text-destructive">
          {error}
        </p>
      ) : null}
      {extra ? <div className="mt-3">{extra}</div> : null}
    </div>
  );
}

export type SegmentOption<T extends string = string> = {
  value: T;
  label: string;
  icon?: IconSvgElement;
  count?: number;
};

export function SegmentedControl<T extends string>({
  value,
  onValueChange,
  options,
  ariaLabel,
  className,
}: {
  value: T;
  onValueChange: (value: T) => void;
  options: readonly SegmentOption<T>[];
  ariaLabel: string;
  className?: string;
}) {
  const buttonRefs = useRef<Array<HTMLButtonElement | null>>([]);
  const activeIndex = Math.max(
    0,
    options.findIndex((option) => option.value === value),
  );

  function moveFocusAndSelect(nextIndex: number) {
    const count = options.length;
    if (count === 0) {
      return;
    }
    const wrapped = ((nextIndex % count) + count) % count;
    const nextOption = options[wrapped];
    if (!nextOption) {
      return;
    }
    onValueChange(nextOption.value);
    buttonRefs.current[wrapped]?.focus();
  }

  return (
    <div
      role="radiogroup"
      aria-label={ariaLabel}
      className={cn(
        "inline-flex flex-wrap items-center gap-0.5 rounded-[var(--control-radius)] border border-border bg-muted/60 p-0.5",
        className,
      )}
    >
      {options.map((option, index) => {
        const checked = value === option.value;
        return (
          <button
            key={option.value}
            ref={(el) => {
              buttonRefs.current[index] = el;
            }}
            type="button"
            role="radio"
            aria-checked={checked}
            tabIndex={index === activeIndex ? 0 : -1}
            data-checked={checked ? "" : undefined}
            onClick={() => onValueChange(option.value)}
            onKeyDown={(event) => {
              if (event.key === "ArrowRight" || event.key === "ArrowDown") {
                event.preventDefault();
                moveFocusAndSelect(index + 1);
              } else if (event.key === "ArrowLeft" || event.key === "ArrowUp") {
                event.preventDefault();
                moveFocusAndSelect(index - 1);
              } else if (event.key === "Home") {
                event.preventDefault();
                moveFocusAndSelect(0);
              } else if (event.key === "End") {
                event.preventDefault();
                moveFocusAndSelect(options.length - 1);
              }
            }}
            className={cn(
              "inline-flex h-6 shrink-0 cursor-pointer items-center gap-1.5 rounded-[calc(var(--control-radius)-0.125rem)] px-2 text-xs font-medium whitespace-nowrap transition-colors outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset",
              checked
                ? "bg-card text-foreground shadow-[0_1px_1px_rgba(0,0,0,0.08)] ring-1 ring-black/5 dark:bg-accent dark:text-foreground dark:shadow-none dark:ring-white/12"
                : option.count === 0
                  ? "text-foreground/45 hover:text-foreground/80"
                  : "text-foreground/65 hover:text-foreground",
            )}
          >
            {option.icon ? (
              <HugeiconsIcon icon={option.icon} className="size-3.5" strokeWidth={1.8} />
            ) : null}
            <span>{option.label}</span>
            {option.count !== undefined ? (
              <span className="text-[0.6875rem] text-muted-foreground tabular-nums">
                {option.count}
              </span>
            ) : null}
          </button>
        );
      })}
    </div>
  );
}

export function AdvancedDisclosure({
  label = "Advanced",
  defaultOpen = false,
  children,
}: {
  label?: string;
  defaultOpen?: boolean;
  children: React.ReactNode;
}) {
  return (
    <details className="aside-disclosure group space-y-2" open={defaultOpen}>
      <summary className="inline-flex cursor-pointer items-center gap-1.5 rounded-[calc(var(--control-radius)-0.125rem)] px-1 py-0.5 text-xs font-medium text-muted-foreground transition-colors outline-none select-none hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring">
        <HugeiconsIcon
          icon={ArrowRight01Icon}
          className="aside-disclosure-chevron size-3.5"
          strokeWidth={2}
        />
        <span>{label}</span>
      </summary>
      <div>{children}</div>
    </details>
  );
}

export function EmptyState({
  icon,
  title,
  description,
  action,
}: {
  icon: IconSvgElement;
  title: string;
  description: string;
  action?: React.ReactNode;
}) {
  return (
    <div className="flex flex-col items-center justify-center rounded-[var(--radius)] border border-dashed border-border bg-card/40 px-6 py-8 text-center">
      <div className="mb-2.5 flex size-9 items-center justify-center rounded-full border border-border bg-muted/60 text-muted-foreground">
        <HugeiconsIcon icon={icon} className="size-4" strokeWidth={1.75} />
      </div>
      <p className="text-[0.8125rem] font-medium text-foreground">{title}</p>
      <p className="mt-1 max-w-xs text-xs leading-5 text-muted-foreground">
        {description}
      </p>
      {action ? <div className="mt-3">{action}</div> : null}
    </div>
  );
}

export function InlineAlert({
  tone,
  children,
  className,
}: {
  tone: "error" | "notice" | "info";
  children: React.ReactNode;
  className?: string;
}) {
  const Icon =
    tone === "error"
      ? AlertCircleIcon
      : tone === "notice"
        ? CheckmarkCircle02Icon
        : InformationCircleIcon;

  return (
    <div
      role={tone === "error" ? "alert" : "status"}
      aria-live="polite"
      className={cn(
        "flex items-start gap-2 rounded-[var(--control-radius)] border px-3 py-2 text-xs leading-5",
        tone === "error" &&
          "border-destructive/30 bg-destructive/10 text-destructive",
        tone === "notice" &&
          "border-status-success/25 bg-status-success-soft text-status-success",
        tone === "info" && "border-border bg-card text-muted-foreground",
        className,
      )}
    >
      <HugeiconsIcon icon={Icon} className="mt-0.5 size-3.5 shrink-0" strokeWidth={2} />
      <p className="min-w-0 flex-1 whitespace-pre-line">{children}</p>
    </div>
  );
}

export function FieldLabel({
  htmlFor,
  children,
  hint,
}: {
  htmlFor?: string;
  children: React.ReactNode;
  hint?: string;
}) {
  return (
    <div className="space-y-0.5">
      <label
        htmlFor={htmlFor}
        className="block text-xs font-medium text-foreground"
      >
        {children}
      </label>
      {hint ? (
        <p className="text-[0.6875rem] leading-4 text-muted-foreground">{hint}</p>
      ) : null}
    </div>
  );
}
