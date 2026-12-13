import { signal, type JSX } from "nsh";

/** What `nsh-design/liquid` gives the floating button. */
export interface Refraction {
  /** Read inside reactive expressions: whether the theme and the renderer allow the lens now. */
  wanted(): boolean;
  Layer(props: { onActive: (active: boolean) => void }): JSX.Element;
}

// NSH compiles its shader feature into every app whose bundle reaches `Shader`.
// The button must reach the lens only through this slot, never by an import.
const installed = signal<Refraction | undefined>(undefined);

export function installRefraction(value: Refraction): void {
  installed.set(value);
}

export function refraction(): Refraction | undefined {
  const current = installed();
  return current?.wanted() ? current : undefined;
}
