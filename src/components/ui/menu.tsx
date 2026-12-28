import { Menu as MenuPrimitive } from "@base-ui/react/menu";
import { HugeiconsIcon, type IconSvgElement } from "@hugeicons/react";
import { MoreHorizontalIcon } from "@hugeicons/core-free-icons";
import { cn } from "@/lib/utils";

export function OverflowMenu({
  ariaLabel,
  disabled,
  children,
}: {
  ariaLabel: string;
  disabled?: boolean;
  children: React.ReactNode;
}) {
  return (
    <MenuPrimitive.Root>
      <MenuPrimitive.Trigger
        aria-label={ariaLabel}
        disabled={disabled}
        className="inline-flex size-7 shrink-0 cursor-pointer items-center justify-center rounded-[var(--control-radius)] border border-transparent text-muted-foreground transition-colors outline-none hover:border-border hover:bg-muted/60 hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring disabled:pointer-events-none disabled:opacity-40"
      >
        <HugeiconsIcon icon={MoreHorizontalIcon} className="size-4" strokeWidth={2} />
      </MenuPrimitive.Trigger>
      <MenuPrimitive.Portal>
        <MenuPrimitive.Positioner align="end" sideOffset={4} className="z-50">
          <MenuPrimitive.Popup
            data-slot="menu-popup"
            className="min-w-40 rounded-[var(--radius)] border border-border bg-popover p-1 text-popover-foreground shadow-xl outline-none"
          >
            {children}
          </MenuPrimitive.Popup>
        </MenuPrimitive.Positioner>
      </MenuPrimitive.Portal>
    </MenuPrimitive.Root>
  );
}

export function MenuItem({
  icon,
  destructive = false,
  disabled,
  onClick,
  children,
}: {
  icon?: IconSvgElement;
  destructive?: boolean;
  disabled?: boolean;
  onClick: () => void;
  children: React.ReactNode;
}) {
  return (
    <MenuPrimitive.Item
      disabled={disabled}
      onClick={onClick}
      className={cn(
        "flex h-7.5 cursor-pointer items-center gap-2 rounded-[calc(var(--control-radius)-0.125rem)] px-2 text-xs font-medium transition-colors outline-none select-none disabled:pointer-events-none disabled:opacity-40",
        destructive
          ? "text-destructive data-highlighted:bg-destructive/12"
          : "text-popover-foreground data-highlighted:bg-accent data-highlighted:text-accent-foreground",
      )}
    >
      {icon ? (
        <HugeiconsIcon icon={icon} className="size-3.5 shrink-0" strokeWidth={1.8} />
      ) : null}
      <span className="truncate">{children}</span>
    </MenuPrimitive.Item>
  );
}

export function MenuSeparator() {
  return <MenuPrimitive.Separator className="my-1 h-px bg-border" />;
}
