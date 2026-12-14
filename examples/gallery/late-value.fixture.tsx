import { mount, signal, Text, View } from "nsh";
import { Button, Input, InputGroup, InputGroupInput, Textarea } from "nsh-design";
import { Input as TypographyInput, Text as TypographyText } from "nsh-design/typography";

// Each field stands for a form that mounts before its data arrives.
function Fields(props: { id: string; value?: string; defaultValue?: string }) {
  const common = (name: string) => ({
    testID: `${props.id}-${name}`,
    accessibilityLabel: `${props.id} ${name}`,
  });
  return (
    <View class="flex-row gap-2">
      <View class="flex-1"><Input {...common("input")} value={props.value} defaultValue={props.defaultValue} /></View>
      <View class="flex-1"><Textarea {...common("textarea")} value={props.value} defaultValue={props.defaultValue} /></View>
      <View class="flex-1">
        <InputGroup>
          <InputGroupInput {...common("group")} value={props.value} defaultValue={props.defaultValue} />
        </InputGroup>
      </View>
      <View class="flex-1"><TypographyInput {...common("typography")} value={props.value} defaultValue={props.defaultValue} /></View>
    </View>
  );
}

mount(() => {
  const loaded = signal<string | undefined>(undefined);
  const emptied = signal<string | undefined>(undefined);
  const released = signal<string | undefined>("held");
  const initial = signal<string | undefined>(undefined);
  const presses = signal(0);
  const focusEntries = signal(0);
  return (
    <View class="flex-1 gap-3 bg-background p-4">
      <Fields id="loaded" value={loaded()} />
      <Fields id="emptied" value={emptied()} />
      <Fields id="released" value={released()} />
      <Fields id="initial" defaultValue={initial()} />
      <Button testID="arrive" onPress={() => {
        loaded.set("late");
        emptied.set("");
        released.set(undefined);
        initial.set("late default");
      }}>Data arrives</Button>
      <TypographyText testID="link" onPress={() => presses.set(presses() + 1)}>Link</TypographyText>
      <TypographyInput testID="host-events" accessibilityLabel="Host events" onFocusIn={() => focusEntries.set(focusEntries() + 1)} />
      <Text>{`presses=${presses()}|focusEntries=${focusEntries()}`}</Text>
    </View>
  );
});
