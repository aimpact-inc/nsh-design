//! Dual-language parity, per-engine isolation, reset, asset, and spec tests for NSH Design D0.

use std::sync::{Arc, Mutex};

use nsh_core::{
    ApproxTextEngine, Core, EventKind, EventPayload, MountItem, NodeId,
    element::{
        AdaptiveColor, AnyValue, Children, Component, Interactive, IntoElement, NoEvent, PropError,
        PropSpec, Props, Root, Scope, Slot, Tokens, TsTypes, px, size, view,
    },
};
use nsh_design::{
    CardRadius, ControlDefaults, DarkSelection, DesignStyle, DesignTokens, FontKind, FontStacks,
    GlassMaterial, GlassTarget, INTER_VERSION, INTER_WOFF2, JETBRAINS_MONO_VERSION,
    JETBRAINS_MONO_WOFF2, LICENSE_INTER, LICENSE_JETBRAINS_MONO, LICENSE_LUCIDE, LUCIDE_VERSION,
    ProgressColor, RadioIndicator, StatusColors, TokenValue, apply_design_theme, apply_tokens,
    color_token, control_defaults, current_color_token, current_font_family, design_theme,
    design_tokens, glass_material, glass_tokens, has_theme_snapshot, icon_names, icon_shape,
    icon_svg, liquid_glass_tokens, merge_tokens, reset_control_defaults, reset_theme,
    resolve_font_family, resolved_color_hex, set_control_defaults, set_theme, specs,
    theme_from_tokens,
};
use serde_json::Value;

const PARITY_JSON: &str = include_str!("../fixtures/theme-parity.json");

type Action = Box<dyn FnOnce() + Send>;

#[derive(Clone, Default)]
struct ActionSlot(Arc<Mutex<Option<Action>>>);

impl PartialEq for ActionSlot {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl Props for ActionSlot {
    fn spec(_types: &mut TsTypes) -> Vec<PropSpec> {
        Vec::new()
    }

    fn initial() -> Self {
        Self::default()
    }

    fn set(&mut self, _name: &str, _value: Option<AnyValue>) -> Result<bool, PropError> {
        Ok(false)
    }

    fn set_slot(&mut self, _name: &str, _slot: Option<Slot>) -> bool {
        false
    }

    fn set_children(&mut self, _children: Children) -> bool {
        false
    }
}

struct Runner;

impl Component for Runner {
    type Props = ActionSlot;
    type Event = NoEvent;

    fn view(slot: Self::Props, _cx: Scope<Self::Event>) -> impl IntoElement {
        view().on_press(move |_: &nsh_core::PressEvent| {
            if let Some(action) = slot.0.lock().unwrap().take() {
                action();
            }
        })
    }
}

struct EngineHarness {
    core: Core<ApproxTextEngine>,
    trigger_id: NodeId,
    pending: Arc<Mutex<Option<Action>>>,
}

impl EngineHarness {
    fn new(manifest: Tokens) -> Self {
        let pending: Arc<Mutex<Option<Action>>> = Arc::new(Mutex::new(None));
        let slot = ActionSlot(pending.clone());

        let mut core = Core::new(ApproxTextEngine, size(px(640.0), px(480.0)));
        core.set_tokens(manifest.clone());
        let root = Root::new::<Runner>(move || slot.clone()).tokens(manifest);
        core.mount_root(&root);

        let mut trigger_id = None;
        while let Some(batch) = core.commit() {
            for item in batch.items {
                if let MountItem::Events { id, events } = item
                    && events.contains(EventKind::Press)
                {
                    trigger_id = Some(id);
                }
            }
        }
        Self {
            core,
            trigger_id: trigger_id.expect("runner view should register a press handler"),
            pending,
        }
    }

    fn run<R: Send + 'static>(&mut self, f: impl FnOnce() -> R + Send + 'static) -> R {
        let out: Arc<Mutex<Option<R>>> = Arc::new(Mutex::new(None));
        let out_slot = out.clone();
        *self.pending.lock().unwrap() = Some(Box::new(move || {
            let value = f();
            *out_slot.lock().unwrap() = Some(value);
        }));
        assert!(
            self.core
                .component_event(self.trigger_id, EventKind::Press, &EventPayload::None),
            "dispatching action press to runner failed"
        );
        while self.core.commit().is_some() {}
        out.lock()
            .unwrap()
            .take()
            .expect("runner action did not execute")
    }

    fn tokens(&self) -> Arc<Tokens> {
        self.core.tokens().clone()
    }
}

fn parse_case_layers(entry: &Value) -> Vec<DesignTokens> {
    let mut layers = Vec::new();
    if entry
        .get("includeGlass")
        .and_then(Value::as_bool)
        .unwrap_or(false)
    {
        layers.push(glass_tokens());
    }
    if entry
        .get("includeLiquidGlass")
        .and_then(Value::as_bool)
        .unwrap_or(false)
    {
        layers.push(liquid_glass_tokens());
    }
    if let Some(raw_layers) = entry.get("layers").and_then(Value::as_array) {
        for raw in raw_layers {
            layers.push(DesignTokens::from_json_value(raw).expect("valid fixture layer"));
        }
    }
    layers
}

fn parse_font_stacks(entry: &Value) -> Option<FontStacks> {
    let obj = entry.get("fontStacks")?.as_object()?;
    Some(FontStacks {
        sans: obj.get("sans").and_then(Value::as_str).map(str::to_owned),
        mono: obj.get("mono").and_then(Value::as_str).map(str::to_owned),
    })
}

fn assert_tokens_match_expected(
    case_id: &str,
    scheme: &str,
    tokens: &Tokens,
    expected: &serde_json::Map<String, Value>,
) {
    let dark = scheme == "dark";
    for (key, want) in expected {
        match want {
            Value::Null => {
                assert!(
                    tokens.get(key).is_none(),
                    "[{case_id} ({scheme})] expected token `{key}` to be absent, got {:?}",
                    tokens.get(key)
                );
            }
            Value::String(want_str) => {
                if want_str.starts_with('#') {
                    let got = resolved_color_hex(tokens, key, dark);
                    assert_eq!(
                        got.as_deref(),
                        Some(want_str.as_str()),
                        "[{case_id} ({scheme})] color token `{key}` mismatch"
                    );
                } else {
                    let got = tokens.font(key).map(|f| f.as_ref());
                    assert_eq!(
                        got,
                        Some(want_str.as_str()),
                        "[{case_id} ({scheme})] font token `{key}` mismatch"
                    );
                }
            }
            Value::Number(want_num) => {
                let want_f = want_num.as_f64().unwrap() as f32;
                let got = tokens.number(key);
                assert!(
                    got.is_some_and(|v| (v - want_f).abs() < 1e-4),
                    "[{case_id} ({scheme})] numeric token `{key}` mismatch: got {got:?}, want {want_f}"
                );
            }
            other => panic!("unexpected expected value type for `{key}`: {other}"),
        }
    }
}

#[test]
fn shared_theme_parity_fixtures_match_rust_and_reset_manifest() {
    let fixture: Value = serde_json::from_str(PARITY_JSON).expect("parse theme-parity.json");
    let manifest_tokens =
        DesignTokens::from_json_value(&fixture["manifest"]).expect("parse manifest tokens");
    let manifest_theme = theme_from_tokens(&manifest_tokens).expect("resolve manifest theme");

    let mut engine = EngineHarness::new(manifest_theme.into_tokens());
    assert!(!engine.run(has_theme_snapshot));

    let cases = fixture["cases"].as_array().expect("fixture cases array");
    assert_eq!(cases.len(), 10);

    for entry in cases {
        let id = entry["id"].as_str().unwrap().to_owned();
        let style = entry["style"].as_str().map(|s| {
            DesignStyle::from_name(s).unwrap_or_else(|| panic!("unknown preset `{s}`"))
        });
        let layers = parse_case_layers(entry);
        let stacks = parse_font_stacks(entry);

        // 1. Verify pure composition API matches expected tokens in both schemes.
        let direct_theme = match style {
            Some(s) => design_theme(s, &layers).expect("design_theme should resolve"),
            None => theme_from_tokens(&merge_tokens(&layers)).expect("merge_tokens should resolve"),
        };
        for scheme in ["light", "dark"] {
            let expected = entry["expected"][scheme].as_object().unwrap();
            assert_tokens_match_expected(&id, scheme, direct_theme.tokens(), expected);
        }

        // 2. Verify live engine application via set_theme / apply_design_theme / apply_tokens.
        let layers_for_engine = layers.clone();
        let stacks_for_engine = stacks.clone();
        engine.run(move || {
            set_control_defaults(ControlDefaults {
                font_stacks: stacks_for_engine,
                ..ControlDefaults::default()
            });
            match style {
                Some(s) => apply_design_theme(s, &layers_for_engine).unwrap(),
                None => apply_tokens(&merge_tokens(&layers_for_engine)).unwrap(),
            }
        });
        assert!(engine.run(has_theme_snapshot));

        let live_tokens = engine.tokens();
        for scheme in ["light", "dark"] {
            let expected = entry["expected"][scheme].as_object().unwrap();
            assert_tokens_match_expected(&id, scheme, &live_tokens, expected);
        }

        let want_sans = entry["expected"]["resolvedFonts"]["sans"].as_str().unwrap();
        let want_mono = entry["expected"]["resolvedFonts"]["mono"].as_str().unwrap();
        let (live_sans, live_mono) = engine.run(|| {
            (
                current_font_family(FontKind::Sans),
                current_font_family(FontKind::Mono),
            )
        });
        assert_eq!(live_sans, want_sans, "[{id}] resolved sans stack mismatch");
        assert_eq!(live_mono, want_mono, "[{id}] resolved mono stack mismatch");
    }

    // 3. Explicit manifest reset matches TSX `setTheme(null)` identically.
    engine.run(|| {
        reset_control_defaults();
        reset_theme();
    });
    let restored = engine.tokens();
    for scheme in ["light", "dark"] {
        let expected = fixture["manifestResetExpected"][scheme].as_object().unwrap();
        assert_tokens_match_expected("manifest-reset", scheme, &restored, expected);
    }
    let (restored_sans, restored_mono) = engine.run(|| {
        (
            current_font_family(FontKind::Sans),
            current_font_family(FontKind::Mono),
        )
    });
    assert_eq!(
        restored_sans,
        fixture["manifestResetExpected"]["resolvedFonts"]["sans"]
            .as_str()
            .unwrap()
    );
    assert_eq!(
        restored_mono,
        fixture["manifestResetExpected"]["resolvedFonts"]["mono"]
            .as_str()
            .unwrap()
    );
}

#[test]
fn shared_cjk_font_stack_sequence_follows_only_active_host_family() {
    let fixture: Value = serde_json::from_str(PARITY_JSON).expect("parse theme-parity.json");
    let manifest_tokens =
        DesignTokens::from_json_value(&fixture["manifest"]).expect("parse manifest tokens");
    let manifest_theme = theme_from_tokens(&manifest_tokens).expect("resolve manifest theme");
    let cases = fixture["cases"].as_array().unwrap();

    let mut engine = EngineHarness::new(manifest_theme.into_tokens());
    let stacks = parse_font_stacks(&fixture["fontStackSequence"]).expect("sequence fontStacks");
    engine.run(move || {
        set_control_defaults(ControlDefaults {
            font_stacks: Some(stacks),
            ..ControlDefaults::default()
        });
    });

    for (idx, step) in fixture["fontStackSequence"]["steps"]
        .as_array()
        .unwrap()
        .iter()
        .enumerate()
    {
        match step["caseId"].as_str() {
            Some(case_id) => {
                let entry = cases
                    .iter()
                    .find(|c| c["id"].as_str() == Some(case_id))
                    .unwrap_or_else(|| panic!("missing case `{case_id}`"));
                let style = entry["style"].as_str().map(|s| DesignStyle::from_name(s).unwrap());
                let layers = parse_case_layers(entry);
                engine.run(move || match style {
                    Some(s) => apply_design_theme(s, &layers).unwrap(),
                    None => apply_tokens(&merge_tokens(&layers)).unwrap(),
                });
            }
            None => {
                engine.run(reset_theme);
            }
        }
        let (got_sans, got_mono) = engine.run(|| {
            (
                current_font_family(FontKind::Sans),
                current_font_family(FontKind::Mono),
            )
        });
        assert_eq!(
            got_sans,
            step["expectedSans"].as_str().unwrap(),
            "fontStackSequence step {idx} sans mismatch"
        );
        assert_eq!(
            got_mono,
            step["expectedMono"].as_str().unwrap(),
            "fontStackSequence step {idx} mono mismatch"
        );
    }
}

#[test]
fn per_engine_state_is_isolated_without_process_global_statics() {
    let manifest_a = theme_from_tokens(
        &DesignTokens::new()
            .with_light("primary", "#112233")
            .with_dark("primary", "#445566")
            .with_theme("radius", "7px"),
    )
    .unwrap();
    let manifest_b = theme_from_tokens(
        &DesignTokens::new()
            .with_light("primary", "#aa1122")
            .with_dark("primary", "#ff8899")
            .with_theme("radius", "14px"),
    )
    .unwrap();

    let mut engine_a = EngineHarness::new(manifest_a.into_tokens());
    let mut engine_b = EngineHarness::new(manifest_b.into_tokens());

    engine_a.run(|| {
        set_control_defaults(ControlDefaults {
            card_radius: CardRadius::Xl,
            radio_indicator: RadioIndicator::Ring,
            status_colors: StatusColors::SeparateText,
            progress_color: ProgressColor::Progress,
            dark_selection: DarkSelection::Input,
            title_font: Some("font-serif".into()),
            field_font: Some("font-mono".into()),
            font_stacks: Some(FontStacks {
                sans: Some("\"Georgia\", \"PingFang SC\", serif".into()),
                mono: None,
            }),
        });
        apply_design_theme(DesignStyle::Lime, &[]).unwrap();
    });

    // Engine B must remain completely unaffected by Engine A's defaults and theme.
    let defaults_b = engine_b.run(control_defaults);
    assert_eq!(defaults_b, ControlDefaults::default());
    assert!(!engine_b.run(has_theme_snapshot));
    assert_eq!(
        resolved_color_hex(&engine_b.tokens(), "primary", false).as_deref(),
        Some("#aa1122ff")
    );
    assert_eq!(engine_b.tokens().number("radius"), Some(14.0));

    // Apply Blueprint to Engine B, then reset both and ensure each restores its own manifest.
    engine_b.run(|| {
        apply_design_theme(DesignStyle::Blueprint, &[]).unwrap();
    });
    assert_eq!(
        resolved_color_hex(&engine_a.tokens(), "primary", false).as_deref(),
        Some("#0a0c10ff")
    );
    assert_eq!(
        resolved_color_hex(&engine_b.tokens(), "primary", false).as_deref(),
        Some("#1351c5ff")
    );

    engine_a.run(reset_theme);
    assert_eq!(
        resolved_color_hex(&engine_a.tokens(), "primary", false).as_deref(),
        Some("#112233ff")
    );
    assert_eq!(engine_a.tokens().number("radius"), Some(7.0));
    // Engine B is still on Blueprint until it resets itself.
    assert_eq!(
        resolved_color_hex(&engine_b.tokens(), "primary", false).as_deref(),
        Some("#1351c5ff")
    );

    engine_b.run(reset_theme);
    assert_eq!(
        resolved_color_hex(&engine_b.tokens(), "primary", false).as_deref(),
        Some("#aa1122ff")
    );
    assert_eq!(engine_b.tokens().number("radius"), Some(14.0));

    // Re-applying and resetting again continues to restore the original manifest snapshot,
    // and nsh_base::theme() reactively reflects both changes.
    engine_a.run(|| {
        set_theme(design_theme(DesignStyle::Studio, &[]).unwrap());
    });
    assert_eq!(engine_a.tokens().number("radius"), Some(16.0));
    let (studio_radius, studio_primary_light) = engine_a.run(|| {
        let active = nsh_base::theme();
        (active.radius, nsh_core::Color::from(active.primary.light).0)
    });
    assert_eq!(studio_radius, px(16.0));
    assert_eq!(studio_primary_light, 0x262824ff);

    engine_a.run(reset_theme);
    assert_eq!(engine_a.tokens().number("radius"), Some(7.0));
    let (reset_radius, reset_primary_light) = engine_a.run(|| {
        let active = nsh_base::theme();
        (active.radius, nsh_core::Color::from(active.primary.light).0)
    });
    assert_eq!(reset_radius, px(7.0));
    assert_eq!(reset_primary_light, 0x112233ff);

    // Fallback color token lookup inside an engine works reactively.
    let fallback = AdaptiveColor::rgb(0x123456, 0x654321);
    let read = engine_a.run(move || current_color_token("nonexistent-extension", fallback));
    assert_eq!(read, fallback);
    assert_eq!(
        color_token(&engine_a.tokens(), "primary", fallback),
        AdaptiveColor::rgb(0x112233, 0x445566)
    );
}

#[test]
fn merge_tokens_preserves_layer_order_without_mutating_inputs() {
    let original = design_tokens(DesignStyle::Studio, &[]);
    let shared = DesignTokens::new()
        .with_theme("primary", "#3a5945")
        .with_theme("radius", "4px")
        .with_theme("host-emphasis", "var(--primary)");
    let dark_only = DesignTokens::new().with_dark("primary", "#aaffaa");

    let merged = design_tokens(DesignStyle::Studio, &[shared.clone(), dark_only.clone()]);
    assert_eq!(
        merged.theme.get("primary"),
        Some(&TokenValue::Str("#3a5945".into()))
    );
    assert_eq!(merged.light.get("primary"), None);
    assert_eq!(
        merged.dark.get("primary"),
        Some(&TokenValue::Str("#aaffaa".into()))
    );
    assert_eq!(
        merged.theme.get("radius"),
        Some(&TokenValue::Str("4px".into()))
    );
    assert_eq!(
        merged.light.get("background"),
        original.light.get("background")
    );
    assert_eq!(
        merged.light.get("ring"),
        Some(&TokenValue::Str("var(--primary)".into()))
    );
    assert_eq!(design_tokens(DesignStyle::Studio, &[]), original);

    // Pure mergeTokens with no preset keeps theme empty.
    let plain = merge_tokens(&[
        DesignTokens::new().with_light("app-only", "#efefef"),
        DesignTokens::new().with_dark("app-only", "#212121"),
    ]);
    assert!(plain.theme.is_empty());
    assert_eq!(
        plain.light.get("app-only"),
        Some(&TokenValue::Str("#efefef".into()))
    );
    assert_eq!(
        plain.dark.get("app-only"),
        Some(&TokenValue::Str("#212121".into()))
    );
}

#[test]
fn strict_theme_validation_rejects_invalid_and_cyclic_tokens() {
    let bad_color = DesignTokens::new().with_light("primary", "#not-a-color");
    assert!(theme_from_tokens(&bad_color).is_err());

    let cyclic = DesignTokens::new()
        .with_light("a", "var(--b)")
        .with_light("b", "var(--a)");
    assert!(theme_from_tokens(&cyclic).is_err());
}

#[test]
fn glass_material_policy_matches_tsx_material_tests() {
    for version in ["24", "30", "unknown"] {
        assert_eq!(
            glass_material(
                GlassTarget {
                    name: "android",
                    version,
                    idiom: "phone"
                },
                Some(12.0)
            ),
            GlassMaterial::Solid
        );
    }
    for version in ["31", "32", "33", "36"] {
        assert_eq!(
            glass_material(
                GlassTarget {
                    name: "android",
                    version,
                    idiom: "phone"
                },
                Some(12.0)
            ),
            GlassMaterial::Blur
        );
    }
    for name in ["ios", "macos"] {
        assert_eq!(
            glass_material(
                GlassTarget {
                    name,
                    version: "26.1",
                    idiom: "phone"
                },
                Some(12.0)
            ),
            GlassMaterial::Native
        );
        assert_eq!(
            glass_material(
                GlassTarget {
                    name,
                    version: "18.0",
                    idiom: "phone"
                },
                Some(12.0)
            ),
            GlassMaterial::Blur
        );
        assert_eq!(
            glass_material(
                GlassTarget {
                    name,
                    version: "26.1",
                    idiom: "phone"
                },
                Some(0.0)
            ),
            GlassMaterial::Solid
        );
    }
    for blur in [None, Some(0.0), Some(-1.0), Some(f32::NAN), Some(f32::INFINITY)] {
        assert_eq!(
            glass_material(
                GlassTarget {
                    name: "web",
                    version: "1",
                    idiom: "desktop"
                },
                blur
            ),
            GlassMaterial::Solid
        );
    }
    assert_eq!(
        glass_material(
            GlassTarget {
                name: "web",
                version: "1",
                idiom: "desktop"
            },
            Some(12.0)
        ),
        GlassMaterial::Blur
    );
    assert_eq!(
        glass_material(
            GlassTarget {
                name: "linux",
                version: "1",
                idiom: "desktop"
            },
            Some(12.0)
        ),
        GlassMaterial::Solid
    );
    assert_eq!(
        glass_material(
            GlassTarget {
                name: "ios",
                version: "26.1",
                idiom: "terminal"
            },
            Some(12.0)
        ),
        GlassMaterial::Solid
    );
}

#[test]
fn offline_assets_woff2_icons_licenses_and_specs_are_consistent() {
    // Raw WOFF2 bytes start with the standard "wOF2" signature (no base64 inflation).
    assert!(INTER_WOFF2.starts_with(b"wOF2"));
    assert!(JETBRAINS_MONO_WOFF2.starts_with(b"wOF2"));
    assert_eq!(INTER_VERSION, "5.3.2");
    assert_eq!(JETBRAINS_MONO_VERSION, "5.3.1");
    assert_eq!(LUCIDE_VERSION, "1.91.0");
    assert!(LICENSE_INTER.contains("SIL OPEN FONT LICENSE"));
    assert!(LICENSE_JETBRAINS_MONO.contains("SIL OPEN FONT LICENSE"));
    assert!(LICENSE_LUCIDE.contains("ISC License"));

    // Exact 197 bundled Lucide icons, sorted, with valid currentColor SVG output.
    assert_eq!(icon_names().len(), 197);
    assert!(icon_shape("cloud-upload").is_some());
    assert!(icon_shape("nonexistent-icon").is_none());
    let svg = icon_svg("check").expect("check icon should exist");
    assert!(svg.contains(r#"stroke="currentColor""#));
    assert!(svg.contains(r#"stroke-width="1.9""#));

    // Shared control specs lookups match D1-D4 definitions.
    assert_eq!(specs::card_size("default").unwrap().padding_pt, 24.0);
    assert_eq!(specs::card_size("sm").unwrap().padding_pt, 16.0);
    assert_eq!(specs::card_size("xs").unwrap().padding_pt, 12.0);
    assert_eq!(specs::card_variant("warning").unwrap().border_opacity, 0.6);
    assert_eq!(specs::badge_variant("success").unwrap().bg_opacity, 0.15);
    assert_eq!(specs::badge_variant("destructive").unwrap().dark_bg_opacity, 0.6);
    assert_eq!(specs::button_size("default").unwrap().height_pt, 36.0);
    assert_eq!(specs::button_size("icon-lg").unwrap().width_pt, Some(40.0));
    assert!(!specs::button_variant("overlay").unwrap().uses_hit_slop);
    assert!(specs::button_variant("floating").unwrap().pill);
    assert_eq!(specs::switch_size("lg").unwrap().track_width_pt, 44.0);
    assert_eq!(specs::tabs_variant("line").unwrap().indicator_height_pt, Some(2.0));
    for tone in specs::STATUS_ICON_TONES {
        assert!(
            icon_shape(tone.icon).is_some(),
            "status icon tone `{}` references missing icon `{}`",
            tone.tone,
            tone.icon
        );
    }

    // Pure resolve_font_family works outside an engine too.
    let soft = design_theme(DesignStyle::Soft, &[]).unwrap();
    let sans = resolve_font_family(soft.tokens(), &ControlDefaults::default(), FontKind::Sans);
    assert!(sans.starts_with("Inter, "));
    assert!(sans.contains("PingFang SC"));
}
