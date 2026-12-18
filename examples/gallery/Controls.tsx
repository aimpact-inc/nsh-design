import { signal, View, windowSize, type JSX } from "nsh";
import {
  Accordion, AccordionItem, AlertDialog, Badge, Breadcrumb, Button, Calendar, Card, Carousel, CarouselItem, Checkbox, ColorPicker,
  Combobox, Command, CommandDialog, CopyButton, DatePicker, DescriptionList, Dialog, DialogDescription, DialogFooter, DialogHeader,
  DialogTitle, Icon, IconButton, Input, Link, NumberInput, OtpInput, Pagination, Progress, ProgressCircle, ProgressSegments, RadioGroup,
  RadioGroupItem, Rating, Select, Slider, Stepper, Switch, Tag, TimeField, Toolbar, ToolbarButton, ToolbarGroup, ToolbarSeparator,
  ToolbarToggle, Tree, type CalendarValue, type CommandItem, type IconName, type TreeItem,
} from "nsh-design";
import { Text } from "nsh-design/typography";
import { Snippet } from "./Snippet";

function Example(props: { title: string; icon: IconName; code: string; children: JSX.Element }) {
  const show = signal(false);
  return (
    <Card size="sm" class="min-w-0 flex-1">
      <View class="flex-row items-center gap-2">
        <Icon name={props.icon} class="text-muted-foreground" size={17} />
        <Text role="header" class="flex-1 text-sm font-semibold text-card-foreground">{props.title}</Text>
        <IconButton compact icon="code-xml" testID={"code-" + props.icon} active={show()} expanded={show()}
          label={(show() ? "Hide" : "Show") + " code for " + props.title}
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
  { id: "new", label: "New project", group: "Projects", shortcut: "mod+n" },
  { id: "invite", label: "Invite a teammate", group: "Projects" },
  { id: "theme", label: "Toggle theme", group: "View", shortcut: "mod+shift+t" },
  { id: "sidebar", label: "Toggle sidebar", group: "View", shortcut: "mod+b" },
];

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
  const path = signal(["Home", "Markets", "AAPL"]);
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
        <Text role="header" class="text-3xl font-semibold tracking-tight text-foreground">Components</Text>
        <Text class="text-sm text-muted-foreground">Try a control or open its TSX snippet.</Text>
      </View>
      <Pair>
        <Example title="Buttons" icon="mouse-pointer-click" code={'<Button onPress={onSave}><Icon name="check" />Save</Button>'}>
          <View class="flex-row flex-wrap items-center gap-2">
            <Button testID="save" onPress={() => saved.set(true)} disabled={!project().trim()}>
              <Icon name={saved() ? "check" : "cloud-upload"} />{saved() ? "Saved" : "Save"}
            </Button>
            <Button variant="outline" testID="reset" onPress={() => {
              project.set("Northstar"); role.set("Editor"); saved.set(false); favorite.set(false);
            }}>Reset</Button>
            <Button variant="secondary" testID="favorite" selected={favorite()} onPress={() => favorite.set(!favorite())}>
              <Icon name="star" />{favorite() ? "Starred" : "Star"}
            </Button>
          </View>
          <Text class="text-sm text-muted-foreground">{saved() ? "Saved locally for this preview." : "Changes stay in this preview."}</Text>
        </Example>
        <Example title="Form fields" icon="text-select" code={'<Input value={name()} onChange={e => name.set(e.value)} />'}>
          <View class="gap-2">
            <Text class="text-sm font-medium text-foreground">Project and role</Text>
            <View class="flex-row items-center gap-2">
              <Input testID="name" accessibilityLabel="Project name" class="min-w-0 flex-1" placeholder="Name"
                value={project()} onChange={e => { project.set(e.value); saved.set(false); }} />
              <Select class="w-28" testID="role" accessibilityLabel="Role" value={role()}
                items={["Owner", "Editor", "Viewer"].map(title => ({ title, value: title }))}
                onValueChange={v => { if (v) { role.set(v); saved.set(false); } }} />
            </View>
          </View>
        </Example>
      </Pair>
      <Pair>
        <Example title="Selection" icon="sliders-horizontal" code={'<Switch label="Sync" checked={sync()} onChange={sync.set} />'}>
          <View class="flex-row flex-wrap items-center gap-4">
            <Switch testID="sync" label="Auto sync" checked={synced()} onChange={synced.set} />
            <Checkbox testID="alerts" label="Notify me" checked={alerts()} onChange={alerts.set} />
          </View>
          <RadioGroup accessibilityLabel="Release channel" axis="horizontal" value={channel()} onValueChange={channel.set}>
            <RadioGroupItem value="Stable" label="Stable" testID="stable" />
            <RadioGroupItem value="Beta" label="Beta" testID="beta" />
          </RadioGroup>
        </Example>
        <Example title="Status" icon="activity" code={'<Badge variant="success"><Icon name="check" />Ready</Badge>'}>
          <View class="flex-row flex-wrap gap-2">
            <Badge variant="success"><Icon name="circle-check" />Ready</Badge>
            <Badge variant="warning"><Icon name="clock" />Pending</Badge>
            <Badge variant="danger"><Icon name="circle-x" />Failed</Badge>
          </View>
          <View class="gap-2.5">
            <ProgressSegments segments={[{ variant: "success", value: 18 }, { variant: "warning", value: 4 }, { variant: "danger", value: 2 }]} />
            <Text class="text-xs tabular-nums text-muted-foreground">18 ready · 4 pending · 2 failed</Text>
          </View>
        </Example>
      </Pair>
      <Pair>
        <Example title="Progress" icon="gauge" code={'<Progress value={60} label="Setup" valueText="60%" />'}>
          <View class="flex-row items-center gap-3">
            <Progress class="flex-1" label="Setup" value={step() * 20} valueText={step() * 20 + "%"} />
            <IconButton testID="less" compact disabled={step() === 0} label="Previous step" icon="minus" onPress={() => step.set(step() - 1)} />
            <IconButton testID="more" compact disabled={step() === 5} label="Next step" icon="plus" onPress={() => step.set(step() + 1)} />
          </View>
        </Example>
        <Example title="Dialog" icon="panels-top-left" code={'<Dialog open={open()} onOpenChange={open.set}>\n  <DialogTitle>Invite a teammate</DialogTitle>\n</Dialog>'}>
          <View class="flex-row flex-wrap items-center gap-3">
            <Button testID="invite" variant="outline" onPress={() => dialog.set(true)}><Icon name="users-round" />Invite teammate</Button>
            <If when={invited()}><Text class="text-sm text-success">Preview confirmed</Text></If>
          </View>
        </Example>
      </Pair>
      <Pair>
        <Example title="Slider" icon="sliders-horizontal" code={'<Slider value={volume()} onChange={v => volume.set(v as number)} accessibilityLabel="Volume" />'}>
          <View class="flex-row items-center gap-3">
            <Icon name="volume-2" class="text-muted-foreground" size={16} />
            <Slider testID="volume" class="flex-1" accessibilityLabel="Volume" value={volume()} step={5}
              onChange={v => volume.set(v as number)} />
            <Text class="w-10 text-right text-sm tabular-nums text-muted-foreground">{volume() + "%"}</Text>
          </View>
          <Slider testID="price-range" accessibilityLabel="Highest price" startAccessibilityLabel="Lowest price"
            defaultValue={[20, 80]} />
        </Example>
        <Example title="Number input" icon="hash" code={'<NumberInput value={qty()} min={0} onChange={qty.set} />'}>
          <View class="flex-row flex-wrap items-center gap-3">
            <NumberInput testID="quantity" class="w-32" accessibilityLabel="Quantity" min={0} max={10}
              value={quantity()} onChange={quantity.set} />
            <NumberInput class="w-40" size="sm" controlsRight accessibilityLabel="Limit price" prefix="$" suffix="USD"
              defaultValue={182.5} step={0.5} />
          </View>
          <Text class="text-sm text-muted-foreground">{(quantity() ?? 0) + " seats in this preview."}</Text>
        </Example>
      </Pair>
      <Pair>
        <Example title="Accordion" icon="book-open" code={'<Accordion defaultValue={["ship"]}>\n  <AccordionItem value="ship" title="Shipping">…</AccordionItem>\n</Accordion>'}>
          <Accordion testID="faq" defaultValue={["ship"]}>
            <AccordionItem value="ship" title="When does my order ship?">
              <Text class="text-sm text-muted-foreground">Within two working days of payment.</Text>
            </AccordionItem>
            <AccordionItem value="returns" title="Can I return it?">
              <Text class="text-sm text-muted-foreground">Yes, within thirty days, in its box.</Text>
            </AccordionItem>
          </Accordion>
        </Example>
        <Example title="Navigation" icon="folder" code={'<Breadcrumb items={path()} onSelect={i => path.set(path().slice(0, i + 1))} />\n<Pagination page={page()} totalPages={12} onPageChange={page.set} />'}>
          <Breadcrumb testID="crumbs" items={path()} onSelect={i => path.set(path().slice(0, i + 1))} />
          <Pagination testID="pages" page={page()} totalPages={12} accessibilityLabel="Results" onPageChange={page.set} />
          <Text class="text-sm text-muted-foreground">{"Page " + page() + " of 12"}</Text>
        </Example>
      </Pair>
      <Pair>
        <Example title="Rating and progress" icon="star" code={'<Rating value={stars()} onChange={stars.set} />\n<ProgressCircle value={stars() * 20} label={stars() * 20 + "%"} />'}>
          <Rating testID="stars" value={stars()} accessibilityLabel="Quality" onChange={stars.set} />
          <View class="flex-row items-center gap-4">
            <ProgressCircle testID="ring" value={stars() * 20} label={stars() * 20 + "%"} size="lg" accessibilityLabel="Profile complete" />
            <ProgressCircle value={stars() * 20} accessibilityLabel="Profile complete" />
            <ProgressCircle indeterminate size="sm" accessibilityLabel="Syncing" />
          </View>
        </Example>
        <Example title="Steps" icon="list-checks" code={'<Stepper items={[{ title: "Account" }, …]} current={stage()} onSelect={stage.set} />'}>
          <Stepper testID="checkout" current={stage()} onSelect={stage.set} items={[
            { title: "Account", description: "Your details" },
            { title: "Shipping" },
            { title: "Payment" },
          ]} />
          <Text class="text-sm text-muted-foreground">{"Step " + (stage() + 1) + " of 3"}</Text>
        </Example>
      </Pair>
      <Pair>
        <Example title="Tags and links" icon="link" code={'<Tag variant="success" icon="check" onClose={…}>Rust</Tag>\n<Link href="https://nsh.dev" external>NSH docs</Link>\n<CopyButton value="npm i nsh-design" />'}>
          <View class="flex-row flex-wrap gap-2">
            <If when={rustTag()}><Tag variant="secondary" closeLabel="Remove Rust" onClose={() => rustTag.set(false)}>Rust</Tag></If>
            <If when={chartsTag()}><Tag variant="secondary" closeLabel="Remove Charts" onClose={() => chartsTag.set(false)}>Charts</Tag></If>
            <Tag variant="success" icon="check">Synced</Tag>
            <Tag variant="outline">Draft</Tag>
          </View>
          <View class="flex-row items-center gap-4">
            <Link href="https://github.com/aimpact-inc/nsh-design" external>Source</Link>
            <Link href="#changelog" openWith="app" variant="muted">Changelog</Link>
          </View>
          <View class="flex-row items-center gap-2">
            <Text class="font-mono text-sm text-foreground">npm i nsh-design</Text>
            <CopyButton testID="copy-install" value="npm i nsh-design" compact />
          </View>
        </Example>
        <Example title="Details" icon="list" code={'<DescriptionList columns={2} bordered items={[{ label: "Plan", value: "Pro" }, …]} />'}>
          <DescriptionList testID="details" columns={2} bordered items={[
            { label: "Plan", value: "Pro" },
            { label: "Seats", value: "12" },
            { label: "Renews", value: "Jan 1" },
            { label: "Region", value: "Hong Kong" },
          ]} />
        </Example>
      </Pair>
      <Pair>
        <Example title="Alert dialog" icon="trash-2" code={'<AlertDialog open={open()} onOpenChange={open.set} title="Delete the project?"\n  actionLabel="Delete" actionVariant="destructive" onAction={remove} />'}>
          <Button variant="destructive" testID="delete-project" onPress={() => deleting.set(true)} disabled={deleted()}>
            <Icon name="trash-2" />{deleted() ? "Deleted" : "Delete project"}
          </Button>
          <Text class="text-sm text-muted-foreground">Asks first: Escape or Cancel keeps it.</Text>
        </Example>
        <Example title="One-time code" icon="key-round" code={'<OtpInput separator value={code()} onChange={code.set} onComplete={verify} />'}>
          <OtpInput testID="gallery-otp" separator value={code()} onChange={code.set} />
          <Text class="text-sm text-muted-foreground">{code().length === 6 ? "Code " + code() + " entered." : "Type or paste six digits."}</Text>
        </Example>
      </Pair>
      <Pair>
        <Example title="Toolbar" icon="wrench" code={'<Toolbar accessibilityLabel="Formatting">\n  <ToolbarButton icon="undo-2" label="Undo" iconOnly />\n  <ToolbarSeparator />\n  <ToolbarToggle icon="bold" label="Bold" iconOnly pressed={bold()} onPressedChange={bold.set} />\n</Toolbar>'}>
          <Toolbar testID="gallery-toolbar" accessibilityLabel="Formatting" class="self-start rounded-md border border-border p-1">
            <ToolbarGroup accessibilityLabel="History">
              <ToolbarButton icon="undo-2" label="Undo" iconOnly />
              <ToolbarButton icon="redo-2" label="Redo" iconOnly disabled />
            </ToolbarGroup>
            <ToolbarSeparator />
            <ToolbarToggle icon="bold" label="Bold" iconOnly pressed={bold()} onPressedChange={bold.set} />
            <ToolbarToggle icon="italic" label="Italic" iconOnly pressed={italic()} onPressedChange={italic.set} />
            <ToolbarSeparator />
            <ToolbarButton icon="align-left" label="Align" />
          </Toolbar>
          <Text class="text-sm text-muted-foreground">{"Bold " + (bold() ? "on" : "off") + ", italic " + (italic() ? "on" : "off") + "."}</Text>
        </Example>
        <Example title="Carousel" icon="images" code={'<Carousel index={slide()} onIndexChange={slide.set}>\n  <CarouselItem accessibilityLabel="Harbor">…</CarouselItem>\n</Carousel>'}>
          <Carousel testID="gallery-carousel" accessibilityLabel="Places" index={slide()} onIndexChange={slide.set}>
            <CarouselItem accessibilityLabel="Harbor">
              <View class="h-28 items-center justify-center rounded-lg bg-muted">
                <Text class="text-lg font-semibold text-foreground">Harbor</Text>
              </View>
            </CarouselItem>
            <CarouselItem accessibilityLabel="Ridge">
              <View class="h-28 items-center justify-center rounded-lg bg-muted">
                <Text class="text-lg font-semibold text-foreground">Ridge</Text>
              </View>
            </CarouselItem>
            <CarouselItem accessibilityLabel="Dunes">
              <View class="h-28 items-center justify-center rounded-lg bg-muted">
                <Text class="text-lg font-semibold text-foreground">Dunes</Text>
              </View>
            </CarouselItem>
          </Carousel>
        </Example>
      </Pair>
      <Pair>
        <Example title="Calendar" icon="calendar-days" code={'<Calendar value={day()} onChange={day.set} />'}>
          <Calendar testID="gallery-calendar" value={day()} defaultMonth="2026-12-01" onChange={day.set} />
          <Text class="text-sm text-muted-foreground">{typeof day() === "string" ? "Picked " + day() : "Pick a day."}</Text>
        </Example>
        <Example title="Date and time" icon="clock" code={'<DatePicker value={due()} clearable onChange={due.set} />\n<TimeField value={time()} onChange={time.set} />'}>
          <DatePicker testID="gallery-date" value={due()} clearable placeholder="Due date" accessibilityLabel="Due date" onChange={due.set} />
          <TimeField testID="gallery-time" value={time()} accessibilityLabel="Start time" onChange={time.set} />
          <Text class="text-sm text-muted-foreground">{"Starts at " + time()}</Text>
        </Example>
      </Pair>
      <Pair>
        <Example title="Combobox" icon="search" code={'<Combobox items={tickers} value={ticker()} onChange={ticker.set} />'}>
          <Combobox testID="gallery-combobox" items={TICKERS} value={ticker()} clearable accessibilityLabel="Ticker" onChange={ticker.set} />
          <Text class="text-sm text-muted-foreground">{ticker().length ? "Watching " + ticker().join(", ") : "Nothing chosen."}</Text>
        </Example>
        <Example title="Command" icon="command" code={'<Command items={commands} onSelect={run} />\n<CommandDialog open={open()} onOpenChange={open.set} items={commands} onSelect={run} />'}>
          <Command testID="gallery-command" class="h-56" items={COMMANDS} onSelect={ran.set} />
          <View class="flex-row items-center gap-2">
            <Button variant="outline" size="sm" testID="open-palette" onPress={() => palette.set(true)}>Open palette</Button>
            <Text class="text-sm text-muted-foreground">{ran() ? "Ran " + ran() : "Nothing run yet."}</Text>
          </View>
          <CommandDialog testID="gallery-palette" open={palette()} onOpenChange={palette.set} items={COMMANDS} onSelect={ran.set} />
        </Example>
      </Pair>
      <Pair>
        <Example title="Tree" icon="list-tree" code={'<Tree items={files} icons selected={file()} onSelectedChange={file.set} />'}>
          <Tree testID="gallery-tree" class="h-48" items={FILES} icons defaultExpanded={["src"]} selected={file()}
            accessibilityLabel="Files" onSelectedChange={file.set} />
        </Example>
        <Example title="Color picker" icon="palette" code={'<ColorPicker value={color()} alpha presets={swatches} onChange={color.set} />'}>
          <ColorPicker testID="gallery-color" value={color()} alpha presets={["#ef4444", "#f59e0b", "#22c55e", "#3b82f6", "#8b5cf6"]}
            onChange={(_, formatted) => color.set(formatted)} />
        </Example>
      </Pair>
      <AlertDialog testID="delete-dialog" open={deleting()} onOpenChange={deleting.set} title="Delete the project?"
        description="This preview deletes nothing, but a real project would be gone." actionLabel="Delete" actionVariant="destructive"
        onAction={() => deleted.set(true)} />
      <Dialog testID="invite-dialog" open={dialog()} onOpenChange={dialog.set}>
        <DialogHeader>
          <DialogTitle>Invite a teammate</DialogTitle>
          <DialogDescription>{(project().trim() || "Untitled") + " · " + role() + ". This preview sends no invitation."}</DialogDescription>
        </DialogHeader>
        <DialogFooter>
          <Button variant="outline" onPress={() => dialog.set(false)}>Cancel</Button>
          <Button testID="confirm" onPress={() => { invited.set(true); dialog.set(false); }}>Confirm</Button>
        </DialogFooter>
      </Dialog>
    </View>
  );
}
