import { mount, setTheme, Text, View } from "nsh";
import { Badge, Button } from "nsh-design";
import { designTheme } from "nsh-design/themes";

setTheme(designTheme("soft"));
mount(() => (
  <View testID="page" class="flex-1 gap-3 bg-background p-4">
    <View class="flex-row gap-2">
      <Each of={["soft", "blueprint", "studio"] as const} key={s => s}>
        {s => <Button testID={s()} onPress={() => setTheme(designTheme(s()))}>{s()}</Button>}
      </Each>
    </View>
    <View testID="card" class="gap-3 bg-card p-4">
      <View testID="muted" class="gap-3 bg-muted p-4">
        <Text class="text-muted-foreground">Secondary text</Text>
        <Each of={["success", "warning", "danger", "info", "destructive"] as const} key={v => v}>
          {v => <Badge testID={"badge-" + v()} variant={v()}>{"Badge " + v()}</Badge>}
        </Each>
        <Button testID="primary">Continue</Button>
        <Button testID="destructive" variant="destructive">Discard</Button>
      </View>
    </View>
  </View>
));
