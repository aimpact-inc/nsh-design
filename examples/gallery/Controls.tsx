import { signal, View, windowSize, type JSX } from "nsh";
import {
  Accordion, AccordionItem, AlertDialog, Badge, Breadcrumb, Button, Calendar, Card, Carousel, CarouselItem, Checkbox, ColorPicker,
  Combobox, Command, CommandDialog, CopyButton, DatePicker, DescriptionList, Dialog, DialogDescription, DialogFooter, DialogHeader,
  DialogTitle, Icon, IconButton, Input, Link, NumberInput, OtpInput, Pagination, Progress, ProgressCircle, ProgressSegments, RadioGroup,
  RadioGroupItem, Rating, Select, Slider, Stepper, Switch, Tag, TimeField, Toolbar, ToolbarButton, ToolbarGroup, ToolbarSeparator,
  ToolbarToggle, Tree, type CalendarValue, type CommandItem, type IconName, type TreeItem,
} from "nsh-design";
import { Text } from "nsh-design/typography";
import { t } from "./language";
import { Snippet } from "./Snippet";

function Example(props: { title: string; icon: IconName; code: string; children: JSX.Element }) {
  const show = signal(false);
  return (
    <Card size="sm" class="min-w-0 flex-1">
      <View class="flex-row items-center gap-2">
        <Icon name={props.icon} class="text-muted-foreground" size={17} />
        <Text role="header" class="flex-1 text-sm font-semibold text-card-foreground">{props.title}</Text>
        <IconButton compact icon="code-xml" testID={"code-" + props.icon} active={show()} expanded={show()}
          label={show() ? t(`Hide code for ${props.title}`, `隐藏「${props.title}」的代码`) : t(`Show code for ${props.title}`, `显示「${props.title}」的代码`)}
          onPress={() => show.set(!show())} />
      </View>
      <View class="flex-1 justify-center gap-4 pb-2">{props.children}</View>
      <If when={show()}><Snippet code={props.code} /></If>
    </Card>
  );
}

function Pair(props: { children: JSX.Element }) {
  return <View class={windowSize().width >= 760 ? "flex-row gap-5" : "gap-4"}>{props.children}</View>;
}

const TICKERS = [
  { value: "aapl", title: "Apple" },
  { value: "amzn", title: "Amazon" },
  { value: "msft", title: "Microsoft" },
  { value: "nvda", title: "Nvidia" },
];

const COMMANDS: CommandItem[] = [
  { id: "new", label: t("New project", "新建项目"), group: t("Projects", "项目"), shortcut: "mod+n" },
  { id: "invite", label: t("Invite a teammate", "邀请成员"), group: t("Projects", "项目") },
  { id: "theme", label: t("Toggle theme", "切换主题"), group: t("View", "视图"), shortcut: "mod+shift+t" },
  { id: "sidebar", label: t("Toggle sidebar", "切换侧边栏"), group: t("View", "视图"), shortcut: "mod+b" },
];

const ROLES = [
  { value: "Owner", title: t("Owner", "所有者") },
  { value: "Editor", title: t("Editor", "编辑者") },
  { value: "Viewer", title: t("Viewer", "查看者") },
];

const commandText = {
  placeholder: t("Type a command or search…", "输入命令或搜索…"),
  emptyText: t("No results found.", "没有找到结果。"),
};

const FILES: TreeItem[] = [
  {
    id: "src", label: "src", children: [
      { id: "src/app.tsx", label: "app.tsx" },
      { id: "src/native", label: "native", children: [{ id: "src/native/tree.rs", label: "tree.rs" }] },
    ],
  },
  { id: "README.md", label: "README.md" },
];

export function Controls() {
  const saved = signal(false);
  const favorite = signal(false);
  const project = signal("Northstar");
  const role = signal("Editor");
  const synced = signal(true);
  const alerts = signal(false);
  const channel = signal("Stable");
  const step = signal(3);
  const dialog = signal(false);
  const invited = signal(false);
  const volume = signal(40);
  const quantity = signal<number | null>(2);
  const path = signal([t("Home", "首页"), t("Markets", "市场"), "AAPL"]);
  const page = signal(1);
  const stars = signal(4);
  const stage = signal(1);
  const rustTag = signal(true);
  const chartsTag = signal(true);
  const deleting = signal(false);
  const deleted = signal(false);
  const code = signal("");
  const bold = signal(true);
  const italic = signal(false);
  const slide = signal(0);
  const day = signal<CalendarValue>(null);
  const due = signal<string | [string | null, string | null] | null>(null);
  const time = signal("09:30");
  const ticker = signal<string[]>(["msft"]);
  const palette = signal(false);
  const ran = signal("");
  const file = signal<string | null>("src/app.tsx");
  const color = signal("#3b82f6");
  return (
    <View class="gap-5">
      <View class="gap-1.5">
        <Text role="header" class="text-3xl font-semibold tracking-tight text-foreground">{t("Components", "组件")}</Text>
        <Text class="text-sm text-muted-foreground">{t("Try a control or open its TSX snippet.", "试用控件，或打开它的 TSX 代码。")}</Text>
      </View>
      <Pair>
        <Example title={t("Buttons", "按钮")} icon="mouse-pointer-click" code={'<Button onPress={onSave}><Icon name="check" />Save</Button>'}>
          <View class="flex-row flex-wrap items-center gap-2">
            <Button testID="save" onPress={() => saved.set(true)} disabled={!project().trim()}>
              <Icon name={saved() ? "check" : "cloud-upload"} />{saved() ? t("Saved", "已保存") : t("Save", "保存")}
            </Button>
            <Button variant="outline" testID="reset" onPress={() => {
              project.set("Northstar"); role.set("Editor"); saved.set(false); favorite.set(false);
            }}>{t("Reset", "重置")}</Button>
            <Button variant="secondary" testID="favorite" selected={favorite()} onPress={() => favorite.set(!favorite())}>
              <Icon name="star" />{favorite() ? t("Starred", "已收藏") : t("Star", "收藏")}
            </Button>
          </View>
          <Text class="text-sm text-muted-foreground">{saved()
            ? t("Saved locally for this preview.", "已保存在这个预览里。")
            : t("Changes stay in this preview.", "改动只留在这个预览里。")}</Text>
        </Example>
        <Example title={t("Form fields", "表单")} icon="text-select" code={'<Input value={name()} onChange={e => name.set(e.value)} />'}>
          <View class="gap-2">
            <Text class="text-sm font-medium text-foreground">{t("Project and role", "项目和角色")}</Text>
            <View class="flex-row items-center gap-2">
              <Input testID="name" accessibilityLabel={t("Project name", "项目名称")} class="min-w-0 flex-1" placeholder={t("Name", "名称")}
                value={project()} onChange={e => { project.set(e.value); saved.set(false); }} />
              <Select class="w-28" testID="role" accessibilityLabel={t("Role", "角色")} value={role()}
                items={ROLES}
                onValueChange={v => { if (v) { role.set(v); saved.set(false); } }} />
            </View>
          </View>
        </Example>
      </Pair>
      <Pair>
        <Example title={t("Selection", "选择")} icon="sliders-horizontal" code={'<Switch label="Sync" checked={sync()} onChange={sync.set} />'}>
          <View class="flex-row flex-wrap items-center gap-4">
            <Switch testID="sync" label={t("Auto sync", "自动同步")} checked={synced()} onChange={synced.set} />
            <Checkbox testID="alerts" label={t("Notify me", "通知我")} checked={alerts()} onChange={alerts.set} />
          </View>
          <RadioGroup accessibilityLabel={t("Release channel", "发布渠道")} axis="horizontal" value={channel()} onValueChange={channel.set}>
            <RadioGroupItem value="Stable" label={t("Stable", "稳定版")} testID="stable" />
            <RadioGroupItem value="Beta" label={t("Beta", "测试版")} testID="beta" />
          </RadioGroup>
        </Example>
        <Example title={t("Status", "状态")} icon="activity" code={'<Badge variant="success"><Icon name="check" />Ready</Badge>'}>
          <View class="flex-row flex-wrap gap-2">
            <Badge variant="success"><Icon name="circle-check" />{t("Ready", "就绪")}</Badge>
            <Badge variant="warning"><Icon name="clock" />{t("Pending", "等待中")}</Badge>
            <Badge variant="danger"><Icon name="circle-x" />{t("Failed", "失败")}</Badge>
          </View>
          <View class="gap-2.5">
            <ProgressSegments segments={[{ variant: "success", value: 18 }, { variant: "warning", value: 4 }, { variant: "danger", value: 2 }]} />
            <Text class="text-xs tabular-nums text-muted-foreground">{t("18 ready · 4 pending · 2 failed", "18 就绪 · 4 等待中 · 2 失败")}</Text>
          </View>
        </Example>
      </Pair>
      <Pair>
        <Example title={t("Progress", "进度")} icon="gauge" code={'<Progress value={60} label="Setup" valueText="60%" />'}>
          <View class="flex-row items-center gap-3">
            <Progress class="flex-1" label={t("Setup", "设置")} value={step() * 20} valueText={step() * 20 + "%"} />
            <IconButton testID="less" compact disabled={step() === 0} label={t("Previous step", "上一步")} icon="minus" onPress={() => step.set(step() - 1)} />
            <IconButton testID="more" compact disabled={step() === 5} label={t("Next step", "下一步")} icon="plus" onPress={() => step.set(step() + 1)} />
          </View>
        </Example>
        <Example title={t("Dialog", "对话框")} icon="panels-top-left" code={'<Dialog open={open()} onOpenChange={open.set}>\n  <DialogTitle>Invite a teammate</DialogTitle>\n</Dialog>'}>
          <View class="flex-row flex-wrap items-center gap-3">
            <Button testID="invite" variant="outline" onPress={() => dialog.set(true)}><Icon name="users-round" />{t("Invite teammate", "邀请成员")}</Button>
            <If when={invited()}><Text class="text-sm text-success">{t("Preview confirmed", "已在预览中确认")}</Text></If>
          </View>
        </Example>
      </Pair>
      <Pair>
        <Example title={t("Slider", "滑块")} icon="sliders-horizontal" code={'<Slider value={volume()} onChange={v => volume.set(v as number)} accessibilityLabel="Volume" />'}>
          <View class="flex-row items-center gap-3">
            <Icon name="volume-2" class="text-muted-foreground" size={16} />
            <Slider testID="volume" class="flex-1" accessibilityLabel={t("Volume", "音量")} value={volume()} step={5}
              onChange={v => volume.set(v as number)} />
            <Text class="w-10 text-right text-sm tabular-nums text-muted-foreground">{volume() + "%"}</Text>
          </View>
          <Slider testID="price-range" accessibilityLabel={t("Highest price", "最高价")} startAccessibilityLabel={t("Lowest price", "最低价")}
            defaultValue={[20, 80]} />
        </Example>
        <Example title={t("Number input", "数字输入")} icon="hash" code={'<NumberInput value={qty()} min={0} onChange={qty.set} />'}>
          <View class="flex-row flex-wrap items-center gap-3">
            <NumberInput testID="quantity" class="w-32" accessibilityLabel={t("Quantity", "数量")} min={0} max={10}
              value={quantity()} onChange={quantity.set} />
            <NumberInput class="w-40" size="sm" controlsRight accessibilityLabel={t("Limit price", "限价")} prefix="$" suffix="USD"
              defaultValue={182.5} step={0.5} />
          </View>
          <Text class="text-sm text-muted-foreground">{t(`${quantity() ?? 0} seats in this preview.`, `这个预览有 ${quantity() ?? 0} 个席位。`)}</Text>
        </Example>
      </Pair>
      <Pair>
        <Example title={t("Accordion", "折叠面板")} icon="book-open" code={'<Accordion defaultValue={["ship"]}>\n  <AccordionItem value="ship" title="Shipping">…</AccordionItem>\n</Accordion>'}>
          <Accordion testID="faq" defaultValue={["ship"]}>
            <AccordionItem value="ship" title={t("When does my order ship?", "我的订单什么时候发货？")}>
              <Text class="text-sm text-muted-foreground">{t("Within two working days of payment.", "付款后两个工作日内。")}</Text>
            </AccordionItem>
            <AccordionItem value="returns" title={t("Can I return it?", "可以退货吗？")}>
              <Text class="text-sm text-muted-foreground">{t("Yes, within thirty days, in its box.", "可以，三十天内连同原包装退回。")}</Text>
            </AccordionItem>
          </Accordion>
        </Example>
        <Example title={t("Navigation", "导航")} icon="folder" code={'<Breadcrumb items={path()} onSelect={i => path.set(path().slice(0, i + 1))} />\n<Pagination page={page()} totalPages={12} onPageChange={page.set} />'}>
          <Breadcrumb testID="crumbs" items={path()} onSelect={i => path.set(path().slice(0, i + 1))} />
          <Pagination testID="pages" page={page()} totalPages={12} accessibilityLabel={t("Results", "结果")}
            previousLabel={t("Previous", "上一页")} nextLabel={t("Next", "下一页")} onPageChange={page.set} />
          <Text class="text-sm text-muted-foreground">{t(`Page ${page()} of 12`, `第 ${page()} 页，共 12 页`)}</Text>
        </Example>
      </Pair>
      <Pair>
        <Example title={t("Rating and progress", "评分与进度")} icon="star" code={'<Rating value={stars()} onChange={stars.set} />\n<ProgressCircle value={stars() * 20} label={stars() * 20 + "%"} />'}>
          <Rating testID="stars" value={stars()} accessibilityLabel={t("Quality", "质量")} onChange={stars.set} />
          <View class="flex-row items-center gap-4">
            <ProgressCircle testID="ring" value={stars() * 20} label={stars() * 20 + "%"} size="lg" accessibilityLabel={t("Profile complete", "资料完整度")} />
            <ProgressCircle value={stars() * 20} accessibilityLabel={t("Profile complete", "资料完整度")} />
            <ProgressCircle indeterminate size="sm" accessibilityLabel={t("Syncing", "同步中")} />
          </View>
        </Example>
        <Example title={t("Steps", "步骤")} icon="list-checks" code={'<Stepper items={[{ title: "Account" }, …]} current={stage()} onSelect={stage.set} />'}>
          <Stepper testID="checkout" current={stage()} onSelect={stage.set} items={[
            { title: t("Account", "账户"), description: t("Your details", "你的资料") },
            { title: t("Shipping", "配送") },
            { title: t("Payment", "付款") },
          ]} />
          <Text class="text-sm text-muted-foreground">{t(`Step ${stage() + 1} of 3`, `第 ${stage() + 1} 步，共 3 步`)}</Text>
        </Example>
      </Pair>
      <Pair>
        <Example title={t("Tags and links", "标签与链接")} icon="link" code={'<Tag variant="success" icon="check" onClose={…}>Rust</Tag>\n<Link href="https://nsh.dev" external>NSH docs</Link>\n<CopyButton value="npm i nsh-design" />'}>
          <View class="flex-row flex-wrap gap-2">
            <If when={rustTag()}><Tag variant="secondary" closeLabel={t("Remove Rust", "移除 Rust")} onClose={() => rustTag.set(false)}>Rust</Tag></If>
            <If when={chartsTag()}><Tag variant="secondary" closeLabel={t("Remove Charts", "移除图表")} onClose={() => chartsTag.set(false)}>{t("Charts", "图表")}</Tag></If>
            <Tag variant="success" icon="check">{t("Synced", "已同步")}</Tag>
            <Tag variant="outline">{t("Draft", "草稿")}</Tag>
          </View>
          <View class="flex-row items-center gap-4">
            <Link href="https://github.com/aimpact-inc/nsh-design" external>{t("Source", "源代码")}</Link>
            <Link href="#changelog" openWith="app" variant="muted">{t("Changelog", "更新日志")}</Link>
          </View>
          <View class="flex-row items-center gap-2">
            <Text class="font-mono text-sm text-foreground">npm i nsh-design</Text>
            <CopyButton testID="copy-install" value="npm i nsh-design" compact label={t("Copy", "复制")} copiedLabel={t("Copied", "已复制")} />
          </View>
        </Example>
        <Example title={t("Details", "详情")} icon="list" code={'<DescriptionList columns={2} bordered items={[{ label: "Plan", value: "Pro" }, …]} />'}>
          <DescriptionList testID="details" columns={2} bordered items={[
            { label: t("Plan", "方案"), value: "Pro" },
            { label: t("Seats", "席位"), value: "12" },
            { label: t("Renews", "续期"), value: t("Jan 1", "1 月 1 日") },
            { label: t("Region", "地区"), value: t("Hong Kong", "香港") },
          ]} />
        </Example>
      </Pair>
      <Pair>
        <Example title={t("Alert dialog", "确认对话框")} icon="trash-2" code={'<AlertDialog open={open()} onOpenChange={open.set} title="Delete the project?"\n  actionLabel="Delete" actionVariant="destructive" onAction={remove} />'}>
          <Button variant="destructive" testID="delete-project" onPress={() => deleting.set(true)} disabled={deleted()}>
            <Icon name="trash-2" />{deleted() ? t("Deleted", "已删除") : t("Delete project", "删除项目")}
          </Button>
          <Text class="text-sm text-muted-foreground">{t("Asks first: Escape or Cancel keeps it.", "会先询问：按 Esc 或「取消」就会保留。")}</Text>
        </Example>
        <Example title={t("One-time code", "验证码")} icon="key-round" code={'<OtpInput separator value={code()} onChange={code.set} onComplete={verify} />'}>
          <OtpInput testID="gallery-otp" separator accessibilityLabel={t("Verification code, 6 digits", "验证码，6 位数字")} value={code()} onChange={code.set} />
          <Text class="text-sm text-muted-foreground">{code().length === 6
            ? t(`Code ${code()} entered.`, `已输入验证码 ${code()}。`)
            : t("Type or paste six digits.", "输入或粘贴六位数字。")}</Text>
        </Example>
      </Pair>
      <Pair>
        <Example title={t("Toolbar", "工具栏")} icon="wrench" code={'<Toolbar accessibilityLabel="Formatting">\n  <ToolbarButton icon="undo-2" label="Undo" iconOnly />\n  <ToolbarSeparator />\n  <ToolbarToggle icon="bold" label="Bold" iconOnly pressed={bold()} onPressedChange={bold.set} />\n</Toolbar>'}>
          <Toolbar testID="gallery-toolbar" accessibilityLabel={t("Formatting", "格式")} class="self-start rounded-md border border-border p-1">
            <ToolbarGroup accessibilityLabel={t("History", "历史")}>
              <ToolbarButton icon="undo-2" label={t("Undo", "撤销")} iconOnly />
              <ToolbarButton icon="redo-2" label={t("Redo", "重做")} iconOnly disabled />
            </ToolbarGroup>
            <ToolbarSeparator />
            <ToolbarToggle icon="bold" label={t("Bold", "粗体")} iconOnly pressed={bold()} onPressedChange={bold.set} />
            <ToolbarToggle icon="italic" label={t("Italic", "斜体")} iconOnly pressed={italic()} onPressedChange={italic.set} />
            <ToolbarSeparator />
            <ToolbarButton icon="align-left" label={t("Align", "对齐")} />
          </Toolbar>
          <Text class="text-sm text-muted-foreground">{t(
            `Bold ${bold() ? "on" : "off"}, italic ${italic() ? "on" : "off"}.`,
            `粗体${bold() ? "开" : "关"}，斜体${italic() ? "开" : "关"}。`,
          )}</Text>
        </Example>
        <Example title={t("Carousel", "轮播")} icon="images" code={'<Carousel index={slide()} onIndexChange={slide.set}>\n  <CarouselItem accessibilityLabel="Harbor">…</CarouselItem>\n</Carousel>'}>
          <Carousel testID="gallery-carousel" accessibilityLabel={t("Places", "地点")} index={slide()} onIndexChange={slide.set}>
            <CarouselItem accessibilityLabel={t("Harbor", "港湾")}>
              <View class="h-28 items-center justify-center rounded-lg bg-muted">
                <Text class="text-lg font-semibold text-foreground">{t("Harbor", "港湾")}</Text>
              </View>
            </CarouselItem>
            <CarouselItem accessibilityLabel={t("Ridge", "山脊")}>
              <View class="h-28 items-center justify-center rounded-lg bg-muted">
                <Text class="text-lg font-semibold text-foreground">{t("Ridge", "山脊")}</Text>
              </View>
            </CarouselItem>
            <CarouselItem accessibilityLabel={t("Dunes", "沙丘")}>
              <View class="h-28 items-center justify-center rounded-lg bg-muted">
                <Text class="text-lg font-semibold text-foreground">{t("Dunes", "沙丘")}</Text>
              </View>
            </CarouselItem>
          </Carousel>
        </Example>
      </Pair>
      <Pair>
        <Example title={t("Calendar", "日历")} icon="calendar-days" code={'<Calendar value={day()} onChange={day.set} />'}>
          <Calendar testID="gallery-calendar" value={day()} defaultMonth="2026-12-01"
            previousLabel={t("Previous month", "上个月")} nextLabel={t("Next month", "下个月")} onChange={day.set} />
          <Text class="text-sm text-muted-foreground">{typeof day() === "string" ? t(`Picked ${day()}`, `已选 ${day()}`) : t("Pick a day.", "选择一天。")}</Text>
        </Example>
        <Example title={t("Date and time", "日期与时间")} icon="clock" code={'<DatePicker value={due()} clearable onChange={due.set} />\n<TimeField value={time()} onChange={time.set} />'}>
          <DatePicker testID="gallery-date" value={due()} clearable placeholder={t("Due date", "截止日期")} accessibilityLabel={t("Due date", "截止日期")} onChange={due.set} />
          <TimeField testID="gallery-time" value={time()} accessibilityLabel={t("Start time", "开始时间")} onChange={time.set} />
          <Text class="text-sm text-muted-foreground">{t(`Starts at ${time()}`, `${time()} 开始`)}</Text>
        </Example>
      </Pair>
      <Pair>
        <Example title={t("Combobox", "组合框")} icon="search" code={'<Combobox items={tickers} value={ticker()} onChange={ticker.set} />'}>
          <Combobox testID="gallery-combobox" items={TICKERS} value={ticker()} clearable placeholder={t("Search…", "搜索…")} emptyText={t("No results.", "没有结果。")}
            accessibilityLabel={t("Ticker", "股票")} onChange={ticker.set} />
          <Text class="text-sm text-muted-foreground">{ticker().length ? t("Watching ", "关注中：") + ticker().join(", ") : t("Nothing chosen.", "还没有选择。")}</Text>
        </Example>
        <Example title={t("Command", "命令")} icon="command" code={'<Command items={commands} onSelect={run} />\n<CommandDialog open={open()} onOpenChange={open.set} items={commands} onSelect={run} />'}>
          <Command testID="gallery-command" class="h-56" items={COMMANDS} {...commandText} onSelect={ran.set} />
          <View class="flex-row items-center gap-2">
            <Button variant="outline" size="sm" testID="open-palette" onPress={() => palette.set(true)}>{t("Open palette", "打开命令面板")}</Button>
            <Text class="text-sm text-muted-foreground">{ran() ? t(`Ran ${ran()}`, `已执行 ${ran()}`) : t("Nothing run yet.", "还没有执行命令。")}</Text>
          </View>
          <CommandDialog testID="gallery-palette" open={palette()} onOpenChange={palette.set} items={COMMANDS} {...commandText}
            accessibilityLabel={t("Command palette", "命令面板")} onSelect={ran.set} />
        </Example>
      </Pair>
      <Pair>
        <Example title={t("Tree", "树")} icon="list-tree" code={'<Tree items={files} icons selected={file()} onSelectedChange={file.set} />'}>
          <Tree testID="gallery-tree" class="h-48" items={FILES} icons defaultExpanded={["src"]} selected={file()}
            accessibilityLabel={t("Files", "文件")} onSelectedChange={file.set} />
        </Example>
        <Example title={t("Color picker", "取色器")} icon="palette" code={'<ColorPicker value={color()} alpha presets={swatches} onChange={color.set} />'}>
          <ColorPicker testID="gallery-color" accessibilityLabel={t("Color", "颜色")} value={color()} alpha presets={["#ef4444", "#f59e0b", "#22c55e", "#3b82f6", "#8b5cf6"]}
            onChange={(_, formatted) => color.set(formatted)} />
        </Example>
      </Pair>
      <AlertDialog testID="delete-dialog" open={deleting()} onOpenChange={deleting.set} title={t("Delete the project?", "删除这个项目？")}
        description={t("This preview deletes nothing, but a real project would be gone.", "预览不会真的删除，但实际的项目会就此消失。")}
        cancelLabel={t("Cancel", "取消")} actionLabel={t("Delete", "删除")} actionVariant="destructive"
        onAction={() => deleted.set(true)} />
      <Dialog testID="invite-dialog" open={dialog()} onOpenChange={dialog.set}>
        <DialogHeader>
          <DialogTitle>{t("Invite a teammate", "邀请成员")}</DialogTitle>
          <DialogDescription>{(project().trim() || t("Untitled", "未命名")) + " · " + ROLES.find(r => r.value === role())!.title
            + t(". This preview sends no invitation.", "。预览不会真的发出邀请。")}</DialogDescription>
        </DialogHeader>
        <DialogFooter>
          <Button variant="outline" onPress={() => dialog.set(false)}>{t("Cancel", "取消")}</Button>
          <Button testID="confirm" onPress={() => { invited.set(true); dialog.set(false); }}>{t("Confirm", "确认")}</Button>
        </DialogFooter>
      </Dialog>
    </View>
  );
}
