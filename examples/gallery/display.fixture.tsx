import { mount, signal, View } from "nsh";
import {
  Alert, AlertDescription, AlertTitle, Avatar, Button, Kbd, Skeleton, setControlDefaults,
  type AlertVariant,
} from "nsh-design";

function Fixture() {
  const variant = signal<AlertVariant>("warning");
  const live = signal(false);
  const shortcut = signal("⌘K");
  return (
    <View class="flex-1 gap-3 bg-background p-4">
      <View class="flex-row flex-wrap items-center gap-2">
        <Button testID="separate" onPress={() => setControlDefaults({ statusColors: "separate-text" })}>
          Separate
        </Button>
        <Button testID="shared" onPress={() => setControlDefaults({})}>Shared</Button>
        <Button testID="toggle-live" onPress={() => live.set(!live())}>Toggle live</Button>
        <Button testID="to-destructive" onPress={() => variant.set("destructive")}>Destructive</Button>
        <Button testID="swap-kbd" onPress={() => shortcut.set("Ctrl+Shift+K")}>Swap kbd</Button>
      </View>

      <Alert testID="alert-default">
        <AlertTitle>Standing note</AlertTitle>
        <AlertDescription>Default alert details</AlertDescription>
      </Alert>

      <Alert testID="alert-success" variant="success" class="w-[300px]">
        <AlertTitle>Deployed</AlertTitle>
        <AlertDescription>Release is healthy</AlertDescription>
      </Alert>

      <Alert testID="alert-reactive" variant={variant()} live={live()}>
        <AlertTitle>Reactive alert</AlertTitle>
        <AlertDescription>Reactive description</AlertDescription>
      </Alert>

      <View class="flex-row items-center gap-2">
        <Avatar testID="avatar-md" name="Ada Lovelace" />
        <Avatar testID="avatar-xs" name="huacnlee" size="xs" />
        <Avatar testID="avatar-custom" name="Grace Hopper" class="size-12" accessibilityLabel="Captain" />
      </View>

      <View class="flex-row items-center gap-2">
        <Kbd testID="kbd-main">{shortcut()}</Kbd>
      </View>

      <View class="gap-2">
        <Skeleton testID="sk-default" />
        <Skeleton testID="sk-custom" class="h-10 w-32" />
      </View>
    </View>
  );
}

mount(Fixture);
