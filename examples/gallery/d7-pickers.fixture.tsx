import { mount, signal, Text, View } from "nsh";
import {
  Button, Calendar, ColorPicker, Combobox, Command, CommandDialog, DatePicker, TimeField, Tree,
  type CalendarValue, type DatePickerValue,
} from "nsh-design";

function Fixture() {
  const day = signal<CalendarValue>("2026-12-09");
  const due = signal<DatePickerValue>(null);
  const time = signal("09:30");
  const ticker = signal<string[]>([]);
  const ran = signal<string[]>([]);
  const palette = signal(false);
  const selected = signal<string | null>(null);
  const color = signal("#3b82f6");
  const commands = [
    { id: "new", label: "New file", group: "File", shortcut: "mod+n" },
    { id: "open", label: "Open file", group: "File" },
    { id: "theme", label: "Toggle theme", group: "View" },
  ];
  return (
    <View testID="d7-pickers-root" class="gap-3 bg-background p-4">
      <View class="flex-row gap-3">
        <Calendar testID="cal" value={day()} min="2026-12-03" onChange={day.set} />
        <View class="w-60 gap-3">
          <DatePicker testID="due" value={due()} defaultMonth="2026-12-01" clearable accessibilityLabel="Due" onChange={due.set} />
          <TimeField testID="start" value={time()} accessibilityLabel="Start time" onChange={time.set} />
          <Combobox testID="ticker" items={[
            { value: "aapl", title: "Apple" },
            { value: "amzn", title: "Amazon" },
            { value: "msft", title: "Microsoft" },
          ]} value={ticker()} accessibilityLabel="Ticker" onChange={ticker.set} />
          <Tree testID="files" class="h-32" items={[
            { id: "src", label: "src", children: [{ id: "src/lib.rs", label: "lib.rs" }] },
            { id: "README.md", label: "README.md" },
          ]} icons selected={selected()} accessibilityLabel="Files" onSelectedChange={selected.set} />
        </View>
      </View>
      <View class="flex-row gap-3">
        <Command testID="palette" class="h-40 flex-1" items={commands} accessibilityLabel="Actions"
          onSelect={(id) => ran.set([...ran(), id])} />
        <ColorPicker testID="paint" class="w-56" value={color()} presets={["#ef4444", "#22c55e"]} accessibilityLabel="Paint"
          onChange={(_, formatted) => color.set(formatted)} />
      </View>
      <Button testID="open-palette" variant="outline" onPress={() => palette.set(true)}>Open palette</Button>
      <CommandDialog testID="palette-dialog" open={palette()} onOpenChange={palette.set} items={commands}
        onSelect={(id) => ran.set([...ran(), "dialog " + id])} />
      <Text>{"Day " + String(day())}</Text>
      <Text>{"Due " + String(due())}</Text>
      <Text>{"Time " + time()}</Text>
      <Text>{"Ticker " + ticker().join(",")}</Text>
      <Text>{"Ran " + ran().join(",")}</Text>
      <Text>{"Selected " + String(selected())}</Text>
      <Text>{"Color " + color()}</Text>
    </View>
  );
}

mount(() => <Fixture />);
