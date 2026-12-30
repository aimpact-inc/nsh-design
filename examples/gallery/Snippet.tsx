import { Clipboard, signal, View } from "nsh";
import { IconButton } from "nsh-design";
import { Text } from "nsh-design/typography";
import { t } from "./language";

export function Snippet(props: { code: string }) {
  const copied = signal("");
  const failed = signal("");
  async function copy() {
    const tsx = props.code;
    try {
      if (await Clipboard.writeText(tsx) === "failed") throw new Error("Clipboard unavailable");
      copied.set(tsx);
      failed.set("");
    } catch {
      copied.set("");
      failed.set(tsx);
    }
  }
  return (
    <View class="gap-1 rounded-lg bg-muted px-3 py-2">
      <View class="flex-row items-center gap-2">
        <Text class="min-w-0 flex-1 font-mono text-xs leading-5 text-foreground">{props.code}</Text>
        <IconButton compact label={t("Copy TSX", "复制 TSX")} icon={copied() === props.code ? "check" : "copy"} onPress={copy} />
      </View>
      <If when={failed() === props.code}><Text class="text-xs text-destructive">{t("Clipboard unavailable", "无法使用剪贴板")}</Text></If>
    </View>
  );
}
