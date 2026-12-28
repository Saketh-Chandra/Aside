import * as React from "react";
import { Switch as SwitchPrimitive } from "@base-ui/react/switch";
import { cn } from "@/lib/utils";

const Switch = React.forwardRef<HTMLButtonElement, SwitchPrimitive.Root.Props>(
  ({ className, ...props }, ref) => (
    <SwitchPrimitive.Root
      ref={ref}
      data-slot="switch"
      className={cn(
        "peer inline-flex h-[1.125rem] w-8 shrink-0 cursor-pointer items-center rounded-full border border-transparent bg-black/14 p-0.5 transition-colors duration-150 outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:cursor-not-allowed disabled:opacity-50 data-checked:bg-brand dark:bg-white/15 dark:data-checked:bg-brand",
        className,
      )}
      {...props}
    >
      <SwitchPrimitive.Thumb
        data-slot="switch-thumb"
        className="pointer-events-none block size-3.5 translate-x-0 rounded-full bg-white shadow-xs transition-transform duration-150 data-checked:translate-x-3.5 dark:bg-neutral-400 dark:data-checked:bg-white"
      />
    </SwitchPrimitive.Root>
  ),
);
Switch.displayName = "Switch";

export { Switch };
