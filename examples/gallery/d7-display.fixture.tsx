import { mount, signal, Text, View } from "nsh";
import { CopyButton, DescriptionList, Link, ProgressCircle, Rating, Stepper, Tag } from "nsh-design";

function Fixture() {
  const stars = signal(2);
  const stage = signal(0);
  const tagged = signal(true);
  const opened = signal("-");
  const copied = signal("-");
  return (
    <View testID="d7-display-root" class="gap-6 bg-background p-4">
      <Rating testID="rate" value={stars()} accessibilityLabel="Quality" onChange={stars.set} />
      <ProgressCircle testID="ring" value={stars() * 20} label={stars() * 20 + "%"} size="lg" accessibilityLabel="Upload" />
      <Stepper testID="flow" current={stage()} onSelect={stage.set} items={[
        { title: "Account", description: "Your details" },
        { title: "Shipping" },
        { title: "Review" },
      ]} />
      <If when={tagged()}>
        <Tag testID="rust" variant="success" icon="check" closeLabel="Remove Rust" onClose={() => tagged.set(false)}>Rust</Tag>
      </If>
      <DescriptionList testID="details" columns={2} bordered items={[{ label: "Plan", value: "Pro" }, { label: "Seats", value: "12" }]} />
      <Link testID="docs" href="/docs" openWith="app" onOpen={opened.set}>Read the docs</Link>
      <CopyButton testID="copy" value="sk-demo-123" onCopy={copied.set} />
      <Text>{"Stars " + stars()}</Text>
      <Text>{"Stage " + stage()}</Text>
      <Text>{"Opened " + opened()}</Text>
      <Text>{"Copied " + copied()}</Text>
      <Text>{"Tagged " + tagged()}</Text>
    </View>
  );
}

mount(() => <Fixture />);
