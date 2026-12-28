import { AlertDialog } from "@base-ui/react/alert-dialog";
import { Button } from "./button";

export function ConfirmDialog({
  open,
  title,
  description,
  confirmLabel = "Confirm",
  cancelLabel = "Cancel",
  destructive = false,
  onOpenChange,
  onConfirm,
}: {
  open: boolean;
  title: string;
  description: string;
  confirmLabel?: string;
  cancelLabel?: string;
  destructive?: boolean;
  onOpenChange: (open: boolean) => void;
  onConfirm: () => void;
}) {
  return (
    <AlertDialog.Root open={open} onOpenChange={onOpenChange}>
      <AlertDialog.Portal>
        <AlertDialog.Backdrop className="fixed inset-0 z-50 bg-black/45 backdrop-blur-[2px]" />
        <AlertDialog.Popup
          data-slot="confirm-dialog"
          className="fixed top-1/2 left-1/2 z-50 w-[min(24rem,calc(100vw-2rem))] -translate-x-1/2 -translate-y-1/2 space-y-4 rounded-[var(--radius)] border border-border bg-popover p-5 text-popover-foreground shadow-xl outline-none"
        >
          <div className="space-y-1.5">
            <AlertDialog.Title className="text-sm font-semibold">
              {title}
            </AlertDialog.Title>
            <AlertDialog.Description className="text-[0.8125rem] leading-relaxed whitespace-pre-line text-muted-foreground">
              {description}
            </AlertDialog.Description>
          </div>
          <div className="flex items-center justify-end gap-2">
            <AlertDialog.Close
              render={<Button size="sm" variant="outline" />}
            >
              {cancelLabel}
            </AlertDialog.Close>
            <Button
              size="sm"
              variant={destructive ? "destructive" : "default"}
              onClick={() => {
                onOpenChange(false);
                onConfirm();
              }}
            >
              {confirmLabel}
            </Button>
          </div>
        </AlertDialog.Popup>
      </AlertDialog.Portal>
    </AlertDialog.Root>
  );
}
