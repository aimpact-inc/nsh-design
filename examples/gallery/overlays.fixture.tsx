// Adapted for NSH Design from byok-sdk. See NOTICE.
import { mount, signal, Text, View } from "nsh";
import { Button as NativeButton } from "nsh-design/native";
import {
  Button,
  Checkbox,
  Dialog,
  DialogBody,
  DialogDescription,
  DialogHeader,
  DialogTitle,
  DropdownMenu,
  DropdownMenuCheckboxItem,
  DropdownMenuItem,
  DropdownMenuSub,
  RadioGroup,
  RadioGroupItem,
  Select,
  Sheet,
  SheetHeader,
  SheetTitle,
  Toaster,
  overlayOpen,
  trackOverlay,
  type SheetProps,
} from "nsh-design";

/**
 * The kit's overlays for the screen-reader test (overlays.test.tsx): a `Dialog`, a `Sheet`, a controlled and an
 * uncontrolled `Select`, a `DropdownMenu` with submenus and a `Toaster`, each opened from a button, and the choice controls a finger
 * presses. It imports the kit only.
 */
const dialogOpen = signal(false);
const sheetOpen = signal(false);
const transientOpen = signal(false);
const sheetSide = signal<NonNullable<SheetProps["side"]>>("right");
const toasted = signal(false);
const choice = signal<string | null>("a");
const chosen = signal("");
const menuRow = signal<string | null>(null);

mount(() => {
  trackOverlay(() => transientOpen());
  return (
    <View testID="overlays-root" class="flex-1 gap-3 bg-background p-6">
      <Button testID="open-dialog" onPress={() => dialogOpen.set(true)}>Open dialog</Button>
      <Button testID="open-sheet" onPress={() => sheetOpen.set(true)}>Open sheet</Button>
      <Button testID="open-bottom-sheet" onPress={() => { sheetSide.set("bottom"); sheetOpen.set(true); }}>Open bottom sheet</Button>
      <Button testID="open-toast" onPress={() => toasted.set(true)}>Show toast</Button>
      <Button
        testID="blip-overlay"
        onPress={() => {
          transientOpen.set(true);
          transientOpen.set(false);
        }}
      >
        Blip overlay
      </Button>
      <Text testID="overlay-status" class="text-sm text-foreground">{`OverlayOpen: ${overlayOpen()}`}</Text>
      <Checkbox testID="demo-check" label="Remember" />
      <RadioGroup accessibilityLabel="Plan" value="free">
        <RadioGroupItem testID="demo-radio" value="free" label="Free" />
        <RadioGroupItem
          testID="demo-radio-leading"
          value="pro"
          label="Pro"
          leading={<View testID="demo-radio-leading-mark" class="size-3 rounded-full bg-primary" />}
        />
      </RadioGroup>
      <View class="flex-row items-center gap-2">
        <Button testID="demo-explicit-text-btn" variant="ghost">
          <Text testID="demo-btn-status" class="text-xs text-warning">Signed out</Text>
        </Button>
        <NativeButton testID="demo-native-raw-btn">Raw button</NativeButton>
        <NativeButton
          testID="demo-native-backdrop-btn"
          backdrop={<View testID="demo-btn-backdrop-mark" class="size-2 rounded-full bg-primary" />}
        >
          Backdrop button
        </NativeButton>
      </View>
      <Select
        testID="demo-select"
        accessibilityLabel="Fruit"
        items={[
          { value: "a", title: "Apple" },
          { value: "b", title: "Banana" },
        ]}
        value={choice()}
        onValueChange={(next) => choice.set(next)}
      />
      <Select
        testID="free-select"
        accessibilityLabel="Color"
        items={[
          { value: "r", title: "Red" },
          { value: "g", title: "Green" },
        ]}
        defaultValue="r"
      />
      <Select
        testID="unset-select"
        accessibilityLabel="Size"
        items={[
          { value: "s", title: "Small" },
          { value: "l", title: "Large" },
        ]}
        value={undefined}
      />
      <DropdownMenu
        testID="demo-menu"
        onOpenChange={(open) => menuRow.set(open ? "row" : null)}
        trigger={<Button testID="open-menu" accessibilityLabel="Menu">Menu</Button>}
      >
        <DropdownMenuSub testID="demo-sub-file" label="File">
          <DropdownMenuItem testID="demo-new" onSelect={() => chosen.set("new")}>New</DropdownMenuItem>
        </DropdownMenuSub>
        <DropdownMenuItem testID="demo-delete" onSelect={() => chosen.set(`delete ${menuRow()}`)}>Delete</DropdownMenuItem>
        <DropdownMenuCheckboxItem testID="demo-pin" checked={false} onSelect={() => chosen.set(`pin ${menuRow()}`)}>Pin</DropdownMenuCheckboxItem>
        <DropdownMenuItem
          testID="demo-leading-item"
          leading={<View testID="demo-menu-leading-mark" class="size-3 rounded-full bg-primary" />}
          onSelect={() => chosen.set("leading")}
        >
          With mark
        </DropdownMenuItem>
        <DropdownMenuItem testID="demo-rename" onSelect={() => dialogOpen.set(true)}>Rename…</DropdownMenuItem>
        <DropdownMenuSub testID="demo-sub-view" label="View">
          <DropdownMenuItem testID="demo-zoom" onSelect={() => chosen.set("zoom")}>Zoom</DropdownMenuItem>
        </DropdownMenuSub>
      </DropdownMenu>
      <Text testID="chosen" class="text-sm text-foreground">{`Chosen: ${chosen()}`}</Text>

      <Dialog testID="demo-dialog" open={dialogOpen()} onOpenChange={(open) => dialogOpen.set(open)}>
        <DialogHeader>
          <DialogTitle>Rename</DialogTitle>
          <DialogDescription>Give it a new name.</DialogDescription>
        </DialogHeader>
        <DialogBody>
          Plain dialog body copy.
          <Text testID="demo-dialog-alert" role="alert" class="text-sm text-destructive">Connection failed</Text>
        </DialogBody>
        <Button
          testID="blip-in-dialog"
          onPress={() => {
            transientOpen.set(true);
            transientOpen.set(false);
          }}
        >
          Blip inside dialog
        </Button>
      </Dialog>
      <Sheet testID="demo-sheet" side={sheetSide()} open={sheetOpen()} accessibilityLabel="Details" onOpenChange={(open) => sheetOpen.set(open)}>
        <SheetHeader>
          <SheetTitle>Details</SheetTitle>
        </SheetHeader>
        <Text testID="sheet-body">Body</Text>
      </Sheet>
      <Toaster
        toasts={toasted() ? [{ id: "t", type: "success", title: "Saved" }] : []}
        onDismiss={() => toasted.set(false)}
        onClearAll={() => toasted.set(false)}
      />
    </View>
  );
});
