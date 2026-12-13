import { mount, setTheme, Text, View } from "nsh";
import { Badge, Button } from "nsh-design";
import { glassTokens, mergeTokens } from "nsh-design/themes";
import { themes } from "./brands.ts";

setTheme(themes[0]!.theme);
mount(() => (
  <View testID="page" class="flex-1 gap-3 bg-background p-4">
    <View class="flex-row gap-2">
      <Each of={themes} key={s => s.value}>
        {s => <Button testID={s().value} onPress={() => setTheme({
          cssVars: mergeTokens(s().theme.cssVars, glassTokens),
        })}>{s().title}</Button>}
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
        <Button testID="float" variant="floating">Floating action</Button>
      </View>
    </View>
  </View>
));
