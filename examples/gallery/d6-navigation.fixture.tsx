import { mount, signal, Text, View } from "nsh";
import { Accordion, AccordionItem, Breadcrumb, Pagination } from "nsh-design";

function Fixture() {
  const open = signal<string[]>(["ship"]);
  const page = signal(1);
  const path = signal(["Home", "Markets", "AAPL"]);
  return (
    <View testID="d6-navigation-root" class="gap-6 bg-background p-4">
      <Accordion testID="faq" value={open()} onValueChange={open.set}>
        <AccordionItem value="ship" title="Shipping"><Text>Ships in two days.</Text></AccordionItem>
        <AccordionItem value="returns" title="Returns"><Text>Thirty days to return.</Text></AccordionItem>
      </Accordion>
      <Pagination testID="pages" page={page()} totalPages={20} accessibilityLabel="Results" onPageChange={page.set} />
      <Breadcrumb testID="crumbs" items={path()} onSelect={(i) => path.set(path().slice(0, i + 1))} />
      <Text>{"Open " + open().join(",")}</Text>
      <Text>{"Page " + page()}</Text>
      <Text>{"At " + path()[path().length - 1]}</Text>
    </View>
  );
}

mount(() => <Fixture />);
