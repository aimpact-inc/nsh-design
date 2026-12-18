import { mount, signal, Text, View } from "nsh";
import { AlertDialog, Button, Carousel, CarouselItem, OtpInput, Toolbar, ToolbarButton, ToolbarSeparator, ToolbarToggle } from "nsh-design";

function Fixture() {
  const open = signal(false);
  const log = signal<string[]>([]);
  const code = signal("");
  const done = signal("");
  const bold = signal(false);
  const slide = signal(0);
  const note = (entry: string) => log.set([...log(), entry]);
  return (
    <View testID="d7-overlays-root" class="gap-6 bg-background p-4">
      <Button testID="ask" onPress={() => open.set(true)}>Remove</Button>
      <AlertDialog testID="ask-dialog" open={open()} onOpenChange={open.set} title="Remove the file?"
        description="It goes to the trash." actionLabel="Remove" actionVariant="destructive"
        onAction={() => note("action")} onCancel={() => note("cancel")} />
      <OtpInput testID="otp" separator value={code()} onChange={code.set} onComplete={done.set} />
      <Toolbar testID="bar" accessibilityLabel="Formatting">
        <ToolbarButton icon="undo-2" label="Undo" iconOnly onPress={() => note("undo")} />
        <ToolbarSeparator />
        <ToolbarToggle icon="bold" label="Bold" iconOnly pressed={bold()} onPressedChange={bold.set} />
      </Toolbar>
      <Carousel testID="slides" accessibilityLabel="Places" index={slide()} onIndexChange={slide.set}>
        <CarouselItem accessibilityLabel="Harbor"><View class="h-20"><Text>Harbor</Text></View></CarouselItem>
        <CarouselItem accessibilityLabel="Ridge"><View class="h-20"><Text>Ridge</Text></View></CarouselItem>
      </Carousel>
      <Text>{"Log " + log().join(",")}</Text>
      <Text>{"Code " + code() + " done " + done()}</Text>
      <Text>{"Bold " + bold()}</Text>
      <Text>{"Slide " + slide()}</Text>
    </View>
  );
}

mount(() => <Fixture />);
