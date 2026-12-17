import { mount, signal, Text, View } from "nsh";
import { NumberInput, Slider, type SliderValue } from "nsh-design";

function show(value: SliderValue): string {
  return Array.isArray(value) ? value.join("-") : String(value);
}

function Fixture() {
  const volume = signal<SliderValue>(40);
  const ends = signal(0);
  const range = signal<SliderValue>([20, 60]);
  const qty = signal<number | null>(5);
  const submitted = signal<number | null>(null);
  return (
    <View testID="d6-inputs-root" class="gap-6 bg-background p-0">
      <View class="w-[200px]">
        <Slider testID="volume" accessibilityLabel="Volume" step={5} value={volume()}
          onChange={volume.set} onChangeEnd={() => ends.set(ends() + 1)} />
      </View>
      <View class="w-[200px]">
        <Slider testID="range" accessibilityLabel="High" startAccessibilityLabel="Low" step={5}
          value={range()} onChange={range.set} />
      </View>
      <View class="w-[200px]">
        <NumberInput testID="qty" accessibilityLabel="Quantity" min={0} max={8} value={qty()}
          onChange={qty.set} onSubmit={submitted.set} />
      </View>
      <View class="w-[200px]">
        <NumberInput testID="price" accessibilityLabel="Price" controlsRight size="sm" prefix="$" suffix="USD"
          defaultValue={10} step={0.5} />
      </View>
      <Text>{"Volume " + show(volume()) + " ends " + ends()}</Text>
      <Text>{"Range " + show(range())}</Text>
      <Text>{"Qty " + String(qty()) + " submitted " + String(submitted())}</Text>
    </View>
  );
}

mount(() => <Fixture />);
