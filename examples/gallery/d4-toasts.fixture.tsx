import { mount, signal, Text, View } from "nsh";
import { Button, Toaster, setUiStrings, toast } from "nsh-design";
import { ToastStore } from "nsh-design/native";

function Fixture() {
  const locale = signal<"en" | "zh">("en");
  const ids = signal<string[]>([]);
  const count = signal(0);

  const refreshCount = () => {
    void ToastStore.count().then((n) => count.set(n));
  };

  setUiStrings(() =>
    locale() === "zh"
      ? { close: "关闭", loading: "加载中", select: "请选择", dismiss: (t) => `关闭 ${t}` }
      : { close: "Close", loading: "Loading", select: "Select", dismiss: (t) => `Dismiss ${t}` },
  );

  return (
    <View testID="d4-toasts-root" class="flex-1 gap-3 bg-background p-6">
      <View class="flex-row flex-wrap gap-2">
        <Button
          testID="push-native-first"
          onPress={() => {
            void ToastStore.push(
              null,
              "info",
              "Native first",
              "From native store",
              Number.POSITIVE_INFINITY,
              true,
              null,
              null,
              null,
              null,
              null,
            ).then((nativeId) => {
              ids.set([...ids(), nativeId]);
              refreshCount();
            });
          }}
        >
          Push native
        </Button>
        <Button
          testID="push-reactive-loading"
          onPress={() => {
            const id = toast.loading(
              () => (locale() === "zh" ? "正在保存" : "Saving workspace"),
              {
                description: () => (locale() === "zh" ? "请稍候片刻" : "Syncing files"),
              },
            );
            ids.set([...ids(), id]);
            refreshCount();
          }}
        >
          Push loading
        </Button>
        <Button
          testID="toggle-locale"
          onPress={() => locale.set(locale() === "en" ? "zh" : "en")}
        >
          {locale() === "en" ? "Locale: en" : "Locale: zh"}
        </Button>
        <Button
          testID="dismiss-all"
          onPress={() => {
            toast.dismiss();
            refreshCount();
          }}
        >
          Dismiss all
        </Button>
      </View>
      <Text>{`IDs:${ids().join(",")}|Count:${count()}`}</Text>
      <Toaster />
    </View>
  );
}

mount(Fixture);
