import { Select as SelectPrimitive } from "@base-ui/react/select";
import { HugeiconsIcon } from "@hugeicons/react";
import { ArrowDown01Icon, Tick02Icon } from "@hugeicons/core-free-icons";
import { cn } from "@/lib/utils";

export type SelectOption<T extends string = string> = {
  value: T;
  label: string;
  description?: string;
};

export function Select<T extends string>({
  value,
  onValueChange,
  options,
  placeholder = "Select…",
  disabled,
  className,
  ariaLabel,
  id,
}: {
  value: T;
  onValueChange: (value: T) => void;
  options: readonly SelectOption<T>[];
  placeholder?: string;
  disabled?: boolean;
  className?: string;
  ariaLabel?: string;
  id?: string;
}) {
  const currentLabel = options.find((opt) => opt.value === value)?.label;

  return (
    <SelectPrimitive.Root
      value={value}
      disabled={disabled}
      onValueChange={(next) => {
        if (typeof next === "string") {
          onValueChange(next as T);
        }
      }}
    >
      <SelectPrimitive.Trigger
        id={id}
        aria-label={ariaLabel}
        data-slot="select-trigger"
        className={cn(
          "flex h-8 w-full min-w-0 cursor-pointer items-center justify-between gap-2 rounded-[var(--control-radius)] border border-input bg-background/60 px-2.5 text-[0.8125rem] text-foreground transition-colors outline-none hover:bg-muted/50 focus-visible:border-ring focus-visible:ring-2 focus-visible:ring-ring/30 disabled:pointer-events-none disabled:opacity-50 dark:bg-input/30",
          className,
        )}
      >
        <span className="truncate">{currentLabel ?? placeholder}</span>
        <SelectPrimitive.Icon className="shrink-0 text-muted-foreground">
          <HugeiconsIcon icon={ArrowDown01Icon} className="size-3.5" strokeWidth={2} />
        </SelectPrimitive.Icon>
      </SelectPrimitive.Trigger>
      <SelectPrimitive.Portal>
        <SelectPrimitive.Positioner sideOffset={4} className="z-50">
          <SelectPrimitive.Popup
            data-slot="select-popup"
            className="max-h-64 min-w-[var(--anchor-width)] overflow-auto rounded-[var(--radius)] border border-border bg-popover p-1 text-popover-foreground shadow-lg outline-none"
          >
            <SelectPrimitive.List>
              {options.map((option) => (
                <SelectPrimitive.Item
                  key={option.value}
                  value={option.value}
                  className="flex cursor-pointer items-center justify-between gap-2 rounded-[calc(var(--control-radius)-0.125rem)] px-2 py-1.5 text-[0.8125rem] outline-none select-none data-highlighted:bg-accent data-highlighted:text-accent-foreground"
                >
                  <div className="min-w-0">
                    <SelectPrimitive.ItemText className="block truncate">
                      {option.label}
                    </SelectPrimitive.ItemText>
                    {option.description ? (
                      <p className="truncate text-[0.6875rem] text-muted-foreground">
                        {option.description}
                      </p>
                    ) : null}
                  </div>
                  <SelectPrimitive.ItemIndicator className="shrink-0 text-brand">
                    <HugeiconsIcon icon={Tick02Icon} className="size-3.5" strokeWidth={2.5} />
                  </SelectPrimitive.ItemIndicator>
                </SelectPrimitive.Item>
              ))}
            </SelectPrimitive.List>
          </SelectPrimitive.Popup>
        </SelectPrimitive.Positioner>
      </SelectPrimitive.Portal>
    </SelectPrimitive.Root>
  );
}
