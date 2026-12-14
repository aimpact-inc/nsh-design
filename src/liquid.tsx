// Importing this entry lets floating buttons draw the lens.
import { cleanup, platform, Shader, shadersAvailable, signal, token, type Theme } from "nsh";
import { LIQUID_GLASS_EXTRA_TOKENS } from "./generated/themes.ts";
import { glassTokens, positive, type Target } from "./material.ts";
import { installRefraction } from "./refraction.ts";
import { colorToken, readToken } from "./tokens.ts";

/** Same fallback as glassTokens, with an opt-in lens on capable renderers. */
export const liquidGlassTokens = {
  ...glassTokens,
  theme: {
    ...glassTokens.theme,
    ...LIQUID_GLASS_EXTRA_TOKENS.theme,
  },
} satisfies Theme["cssVars"];

/** Whether to offer a custom lens. Apple platforms keep their system materials. */
export function canRefract(target: Target = platform, shaders = shadersAvailable()): boolean {
  if (!shaders || target.idiom === "terminal") return false;
  switch (target.name) {
    // NSH's Android backdrop reader requires HardwareRenderer and ImageReader.
    case "android": return Number.parseInt(target.version, 10) >= 29;
    case "linux":
    case "web":
    case "windows": return true;
    // NSH 0.9 on iOS captures the whole window except the shader itself,
    // which could include a second copy of the button's label.
    default: return false;
  }
}

function scalar(key: string, fallback: number, min: number, max: number) {
  const value = readToken(key);
  return typeof value === "number" && Number.isFinite(value) ? Math.min(max, Math.max(min, value)) : fallback;
}

function uniforms() {
  const defaults = liquidGlassTokens.theme;
  return {
    tint: colorToken("glass-tint", token("card")),
    edge: colorToken("glass-edge", token("border")),
    depth: scalar("glass-depth", 0, 0, 64),
    ior: scalar("glass-index", defaults["glass-index"], 1, 3),
    rim: scalar("glass-rim", Number.parseFloat(defaults["glass-rim"]), 0, 8),
    sheen: scalar("glass-sheen", defaults["glass-sheen"], 0, 1),
  };
}

/** A decoration inside the existing press target. Keep the fallback until a frame is ready. */
function Lens(props: { onActive: (active: boolean) => void }) {
  const failed = signal(false);
  function onError() {
    failed.set(true);
    props.onActive(false);
  }
  cleanup(() => props.onActive(false));
  return (
    <If when={!failed()}>
      <Shader class="absolute inset-0 rounded-full pointer-events-none" accessible={false}
        source={lens} uniforms={uniforms()}
        onReady={() => props.onActive(true)}
        onError={onError} />
    </If>
  );
}

// A pill-shaped lens over the backdrop. One sample, no clock.
// Approximate the curved perimeter as a bevel. Bend the incident ray
// towards the local normal, keeping the label out of the sampled layer.
const lens = /* wgsl */ `
struct Uniforms { tint: vec4f, edge: vec4f, depth: f32, ior: f32, rim: f32, sheen: f32 }

fn shade(uv: vec2f) -> vec4f {
  let size = max(nsh.size, vec2f(1.0));
  let radius = min(size.x, size.y) * 0.5;
  let p = (uv - vec2f(0.5)) * size;
  let axis = max(vec2f(0.0), size * 0.5 - vec2f(radius));
  let q = p - clamp(p, -axis, axis);
  let dist = length(q);
  let normal = q / max(dist, 0.001);
  let edge = radius - dist;
  let aa = 0.75 / max(nsh.scale, 1.0);
  let cover = smoothstep(-aa, aa, edge);
  let bevel = 1.0 - smoothstep(0.0, radius * 0.68, edge);
  let theta = 1.22 * bevel;
  let bend = theta - asin(sin(theta) / max(1.0, uniforms.ior));
  let offset = min(dist, uniforms.depth * tan(bend));
  let ray = uv - normal * offset / size;
  let under = sample_backdrop(ray);
  let base = mix(uniforms.tint.rgb, under.rgb, under.a);
  let fog = uniforms.tint.a * (1.0 - 0.81 * bevel);
  let body = mix(base, uniforms.tint.rgb, fog);

  let light = dot(normal, vec2f(-0.56, -0.82849));
  let rim = 1.0 - smoothstep(uniforms.rim - aa, uniforms.rim + aa, edge);
  let glint = rim * (0.33 + 0.67 * pow(abs(light), 1.45));
  let halo = 1.0 - smoothstep(0.0, 2.0, abs(edge - 4.0));
  let glow = max(light, 0.0) * bevel * 0.24 + max(-light, 0.0) * halo * 0.17;
  let shadeEdge = max(0.0, -light) * bevel * (1.0 - rim) * 0.25;
  let outColor = mix(body * (1.0 - shadeEdge), uniforms.edge.rgb,
                     clamp(uniforms.edge.a * uniforms.sheen * (glint + glow), 0.0, 1.0));
  return vec4f(outColor, cover);
}`;

function wantsRefraction() {
  return positive(readToken("glass-depth")) && positive(readToken("glass-blur")) && canRefract();
}

installRefraction({ wanted: wantsRefraction, Layer: Lens });
