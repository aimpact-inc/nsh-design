use std::collections::BTreeMap;

use nsh_design::{
    CardRadius, ColorProperty, ColorScheme, ControlDefaults, DarkSelection, DesignStyle,
    DesignTokens, FONTS, FontKind, FontStacks, ICON_CATALOG, ProgressColor, RadioIndicator,
    RuntimeSettings, StatusColors, Theme, TokenMap, TokenValue, color_class, color_token,
    design_theme, destructive_text, font_by_family, font_by_id, glass_tokens, icon_body,
    icon_names, icon_svg, merge_tokens, resolve_font_family, resolve_var,
};

const FIXTURE_JSON: &str = include_str!("../fixtures/d0-theme-fixtures.json");

#[derive(Debug, Clone, PartialEq)]
enum Json {
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<Json>),
    Object(BTreeMap<String, Json>),
}

impl Json {
    fn as_object(&self) -> &BTreeMap<String, Json> {
        match self {
            Self::Object(map) => map,
            other => panic!("expected JSON object, got {other:?}"),
        }
    }

    fn as_array(&self) -> &[Json] {
        match self {
            Self::Array(items) => items,
            other => panic!("expected JSON array, got {other:?}"),
        }
    }

    fn as_str(&self) -> &str {
        match self {
            Self::String(s) => s,
            other => panic!("expected JSON string, got {other:?}"),
        }
    }

    fn as_bool(&self) -> bool {
        match self {
            Self::Bool(b) => *b,
            other => panic!("expected JSON bool, got {other:?}"),
        }
    }

    fn as_usize(&self) -> usize {
        match self {
            Self::Number(n) => *n as usize,
            other => panic!("expected JSON number, got {other:?}"),
        }
    }

    fn as_token_value(&self) -> TokenValue {
        match self {
            Self::String(s) => TokenValue::String(s.clone()),
            Self::Number(n) => TokenValue::Number(*n),
            other => panic!("expected string or number token value, got {other:?}"),
        }
    }

    fn get(&self, key: &str) -> Option<&Json> {
        self.as_object().get(key)
    }
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn parse(input: &'a str) -> Json {
        let mut parser = Self {
            bytes: input.as_bytes(),
            pos: 0,
        };
        let value = parser.parse_value();
        parser.skip_ws();
        assert_eq!(
            parser.pos,
            parser.bytes.len(),
            "unexpected trailing JSON input at byte {}",
            parser.pos
        );
        value
    }

    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }

    fn peek(&self) -> u8 {
        self.bytes[self.pos]
    }

    fn parse_value(&mut self) -> Json {
        self.skip_ws();
        match self.peek() {
            b'{' => self.parse_object(),
            b'[' => self.parse_array(),
            b'"' => Json::String(self.parse_string()),
            b't' => {
                self.expect_bytes(b"true");
                Json::Bool(true)
            }
            b'f' => {
                self.expect_bytes(b"false");
                Json::Bool(false)
            }
            b'n' => {
                self.expect_bytes(b"null");
                Json::Null
            }
            b'-' | b'0'..=b'9' => Json::Number(self.parse_number()),
            byte => panic!("unexpected byte 0x{byte:02x} at {}", self.pos),
        }
    }

    fn expect_bytes(&mut self, expected: &[u8]) {
        assert!(
            self.bytes[self.pos..].starts_with(expected),
            "expected {:?} at {}",
            std::str::from_utf8(expected),
            self.pos
        );
        self.pos += expected.len();
    }

    fn parse_object(&mut self) -> Json {
        self.pos += 1; // '{'
        let mut map = BTreeMap::new();
        self.skip_ws();
        if self.peek() == b'}' {
            self.pos += 1;
            return Json::Object(map);
        }
        loop {
            self.skip_ws();
            let key = self.parse_string();
            self.skip_ws();
            assert_eq!(self.peek(), b':', "expected ':' at {}", self.pos);
            self.pos += 1;
            let value = self.parse_value();
            map.insert(key, value);
            self.skip_ws();
            match self.peek() {
                b',' => self.pos += 1,
                b'}' => {
                    self.pos += 1;
                    break;
                }
                byte => panic!("expected ',' or '}}' at {}, got 0x{byte:02x}", self.pos),
            }
        }
        Json::Object(map)
    }

    fn parse_array(&mut self) -> Json {
        self.pos += 1; // '['
        let mut items = Vec::new();
        self.skip_ws();
        if self.peek() == b']' {
            self.pos += 1;
            return Json::Array(items);
        }
        loop {
            items.push(self.parse_value());
            self.skip_ws();
            match self.peek() {
                b',' => self.pos += 1,
                b']' => {
                    self.pos += 1;
                    break;
                }
                byte => panic!("expected ',' or ']' at {}, got 0x{byte:02x}", self.pos),
            }
        }
        Json::Array(items)
    }

    fn parse_string(&mut self) -> String {
        assert_eq!(self.peek(), b'"', "expected '\"' at {}", self.pos);
        self.pos += 1;
        let mut out = String::new();
        while self.pos < self.bytes.len() {
            let start = self.pos;
            while self.pos < self.bytes.len()
                && self.bytes[self.pos] != b'"'
                && self.bytes[self.pos] != b'\\'
            {
                self.pos += 1;
            }
            out.push_str(std::str::from_utf8(&self.bytes[start..self.pos]).unwrap());
            match self.bytes[self.pos] {
                b'"' => {
                    self.pos += 1;
                    return out;
                }
                b'\\' => {
                    self.pos += 1;
                    let escaped = self.bytes[self.pos];
                    self.pos += 1;
                    match escaped {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{0008}'),
                        b'f' => out.push('\u{000c}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let code = self.parse_hex4();
                            if (0xD800..=0xDBFF).contains(&code) {
                                self.expect_bytes(b"\\u");
                                let low = self.parse_hex4();
                                let combined = 0x10000
                                    + (((u32::from(code) - 0xD800) << 10)
                                        | (u32::from(low) - 0xDC00));
                                out.push(char::from_u32(combined).unwrap());
                            } else {
                                out.push(char::from_u32(u32::from(code)).unwrap());
                            }
                        }
                        other => panic!("invalid JSON escape \\{}", other as char),
                    }
                }
                _ => unreachable!(),
            }
        }
        panic!("unterminated JSON string");
    }

    fn parse_hex4(&mut self) -> u16 {
        let hex = std::str::from_utf8(&self.bytes[self.pos..self.pos + 4]).unwrap();
        self.pos += 4;
        u16::from_str_radix(hex, 16).unwrap()
    }

    fn parse_number(&mut self) -> f64 {
        let start = self.pos;
        if self.bytes[self.pos] == b'-' {
            self.pos += 1;
        }
        while self.pos < self.bytes.len()
            && matches!(
                self.bytes[self.pos],
                b'0'..=b'9' | b'.' | b'e' | b'E' | b'+' | b'-'
            )
        {
            self.pos += 1;
        }
        let slice = std::str::from_utf8(&self.bytes[start..self.pos]).unwrap();
        slice.parse::<f64>().unwrap()
    }
}

fn json_to_token_map(value: &Json) -> TokenMap {
    value
        .as_object()
        .iter()
        .map(|(key, val)| (key.clone(), val.as_token_value()))
        .collect()
}

fn json_to_design_tokens(value: &Json) -> DesignTokens {
    DesignTokens {
        theme: value
            .get("theme")
            .map(json_to_token_map)
            .unwrap_or_default(),
        light: value
            .get("light")
            .map(json_to_token_map)
            .unwrap_or_default(),
        dark: value.get("dark").map(json_to_token_map).unwrap_or_default(),
    }
}

#[test]
fn shared_theme_fixtures_match_exact_resolved_tokens() {
    let fixture = Parser::parse(FIXTURE_JSON);
    let cases = fixture.get("themeCases").unwrap().as_array();
    assert_eq!(cases.len(), 9);

    for case in cases {
        let name = case.get("name").unwrap().as_str();
        let include_glass = case.get("includeGlassTokens").unwrap().as_bool();
        let mut layers: Vec<DesignTokens> = Vec::new();
        if include_glass {
            layers.push(glass_tokens());
        }
        for raw_layer in case.get("layers").unwrap().as_array() {
            layers.push(json_to_design_tokens(raw_layer));
        }
        let snapshot = layers.clone();

        let composed = match case.get("style").unwrap() {
            Json::Null => Theme::new(merge_tokens(&layers)),
            Json::String(style_name) => {
                let style = DesignStyle::parse(style_name)
                    .unwrap_or_else(|| panic!("unknown style {style_name} in {name}"));
                design_theme(style, &layers)
            }
            other => panic!("invalid style {other:?} in {name}"),
        };

        // Ensure inputs were not mutated.
        assert_eq!(layers, snapshot, "case {name} mutated input layers");

        // Verify exact full resolved maps in both light and dark modes.
        let expected_resolved = case.get("expectedResolved").unwrap();
        for scheme in [ColorScheme::Light, ColorScheme::Dark] {
            let expected_map = json_to_token_map(expected_resolved.get(scheme.as_str()).unwrap());
            let actual_map = composed.resolve(scheme);
            assert_eq!(
                actual_map, expected_map,
                "case {name} ({scheme}) resolved token mismatch"
            );
            for (key, expected_value) in &expected_map {
                assert_eq!(
                    composed.resolve_token(scheme, key),
                    Some(expected_value),
                    "case {name} ({scheme}) resolve_token({key}) mismatch"
                );
            }
        }

        // Verify later common `theme` keys cleared earlier scheme-specific overrides.
        let absent = case.get("expectedAbsentFromBuckets").unwrap().as_object();
        if let Some(light_absent) = absent.get("light") {
            for key in light_absent.as_array() {
                let key = key.as_str();
                assert!(
                    !composed.css_vars.light.contains_key(key),
                    "case {name}: expected {key} to be cleared from light bucket"
                );
            }
        }
        if let Some(dark_absent) = absent.get("dark") {
            for key in dark_absent.as_array() {
                let key = key.as_str();
                assert!(
                    !composed.css_vars.dark.contains_key(key),
                    "case {name}: expected {key} to be cleared from dark bucket"
                );
            }
        }

        // Verify host extension color resolution (`var(--...)` + fallback).
        if let Some(expected_colors) = case.get("expectedColorTokens") {
            for scheme in [ColorScheme::Light, ColorScheme::Dark] {
                if let Some(scheme_colors) = expected_colors.get(scheme.as_str()) {
                    let resolved = composed.resolve(scheme);
                    for (token_name, expected_val) in scheme_colors.as_object() {
                        assert_eq!(
                            color_token(&resolved, token_name, "fallback"),
                            expected_val.as_str(),
                            "case {name} ({scheme}) color_token({token_name}) mismatch"
                        );
                    }
                }
            }
        }

        // Verify Theme::to_json() outputs valid `{ "cssVars": { "theme", "light", "dark" } }`.
        let serialized = composed.to_json();
        let reparsed = Parser::parse(&serialized);
        let reparsed_vars = json_to_design_tokens(reparsed.get("cssVars").unwrap());
        assert_eq!(
            reparsed_vars, composed.css_vars,
            "case {name}: Theme::to_json() round-trip mismatch"
        );
    }
}

#[test]
fn shared_font_fallback_fixtures_preserve_cjk_stacks() {
    let fixture = Parser::parse(FIXTURE_JSON);
    let cases = fixture.get("fontFallbackCases").unwrap().as_array();
    assert!(!cases.is_empty());

    for case in cases {
        let name = case.get("name").unwrap().as_str();
        let kind = match case.get("kind").unwrap().as_str() {
            "sans" => FontKind::Sans,
            "mono" => FontKind::Mono,
            other => panic!("unknown font kind {other} in {name}"),
        };
        let active_token = match case.get("activeToken").unwrap() {
            Json::Null => None,
            Json::String(s) => Some(s.as_str()),
            other => panic!("invalid activeToken {other:?} in {name}"),
        };
        let host_stack = match case.get("hostStacks").unwrap() {
            Json::Null => None,
            obj => obj
                .get(case.get("kind").unwrap().as_str())
                .map(Json::as_str),
        };
        let expected = case.get("expected").unwrap().as_str();
        assert_eq!(
            resolve_font_family(active_token, host_stack, kind),
            expected,
            "font fallback case {name} failed"
        );
    }
}

#[test]
fn shared_control_defaults_fixtures_are_scoped_and_match_contract() {
    let fixture = Parser::parse(FIXTURE_JSON);
    let cases = fixture.get("controlDefaultCases").unwrap().as_array();
    assert_eq!(cases.len(), 2);

    for case in cases {
        let name = case.get("name").unwrap().as_str();
        let input = case.get("input").unwrap();
        let defaults = ControlDefaults {
            title_font: None,
            field_font: None,
            font_stacks: None,
            card_radius: input
                .get("cardRadius")
                .map(|v| CardRadius::parse(v.as_str()).unwrap()),
            radio_indicator: input
                .get("radioIndicator")
                .map(|v| RadioIndicator::parse(v.as_str()).unwrap()),
            status_colors: input
                .get("statusColors")
                .map(|v| StatusColors::parse(v.as_str()).unwrap()),
            progress_color: input
                .get("progressColor")
                .map(|v| ProgressColor::parse(v.as_str()).unwrap()),
            dark_selection: input
                .get("darkSelection")
                .map(|v| DarkSelection::parse(v.as_str()).unwrap()),
        };

        let expected = case.get("expected").unwrap();
        assert_eq!(
            defaults.effective_card_radius().as_str(),
            expected.get("cardRadius").unwrap().as_str(),
            "case {name}: cardRadius"
        );
        assert_eq!(
            defaults.effective_radio_indicator().as_str(),
            expected.get("radioIndicator").unwrap().as_str(),
            "case {name}: radioIndicator"
        );
        assert_eq!(
            defaults.effective_status_colors().as_str(),
            expected.get("statusColors").unwrap().as_str(),
            "case {name}: statusColors"
        );
        assert_eq!(
            defaults.effective_progress_color().as_str(),
            expected.get("progressColor").unwrap().as_str(),
            "case {name}: progressColor"
        );
        assert_eq!(
            defaults.effective_dark_selection().as_str(),
            expected.get("darkSelection").unwrap().as_str(),
            "case {name}: darkSelection"
        );

        let expected_status = expected.get("statusText").unwrap();
        let actual_status = defaults.status_text();
        assert_eq!(
            actual_status.success,
            expected_status.get("success").unwrap().as_str()
        );
        assert_eq!(
            actual_status.warning,
            expected_status.get("warning").unwrap().as_str()
        );
        assert_eq!(
            actual_status.danger,
            expected_status.get("danger").unwrap().as_str()
        );
        assert_eq!(
            actual_status.danger_muted,
            expected_status.get("dangerMuted").unwrap().as_str()
        );
        assert_eq!(
            actual_status.info,
            expected_status.get("info").unwrap().as_str()
        );
        assert_eq!(
            actual_status.accent,
            expected_status.get("accent").unwrap().as_str()
        );
    }
}

#[test]
fn shared_runtime_reset_fixture_is_isolated_per_runtime() {
    let fixture = Parser::parse(FIXTURE_JSON);
    let reset_case = fixture.get("runtimeResetCase").unwrap();
    let manifest_theme = Theme::new(json_to_design_tokens(
        reset_case.get("manifestTheme").unwrap(),
    ));
    let override_style =
        DesignStyle::parse(reset_case.get("overrideStyle").unwrap().as_str()).unwrap();
    let override_layer = json_to_design_tokens(reset_case.get("overrideLayer").unwrap());
    let stacks_json = reset_case.get("hostFontStacks").unwrap();
    let host_stacks = FontStacks {
        sans: stacks_json
            .get("sans")
            .map(|v| v.as_str().to_owned()),
        mono: stacks_json
            .get("mono")
            .map(|v| v.as_str().to_owned()),
    };

    for scheme in [ColorScheme::Light, ColorScheme::Dark] {
        // Two independent runtimes verify there is zero process-global mutable state.
        let mut runtime_a = RuntimeSettings::new(manifest_theme.clone(), scheme);
        let runtime_b = RuntimeSettings::new(manifest_theme.clone(), scheme);

        runtime_a.set_theme(Some(design_theme(override_style, [&override_layer])));
        runtime_a.set_control_defaults(ControlDefaults {
            font_stacks: Some(host_stacks.clone()),
            status_colors: Some(StatusColors::SeparateText),
            ..ControlDefaults::default()
        });

        let expected_apply = reset_case
            .get("expectedAfterApply")
            .unwrap()
            .get(scheme.as_str())
            .unwrap();
        assert_eq!(
            runtime_a.token("radius"),
            Some(&TokenValue::from(
                expected_apply.get("radius").unwrap().as_str()
            ))
        );
        assert_eq!(
            runtime_a.color_token("primary", "missing"),
            expected_apply.get("primary").unwrap().as_str()
        );
        assert_eq!(
            runtime_a.color_token("host-emphasis", "automatic"),
            expected_apply.get("hostEmphasisColor").unwrap().as_str()
        );
        assert_eq!(
            runtime_a.font_family(FontKind::Sans),
            expected_apply.get("fontSans").unwrap().as_str()
        );
        assert_eq!(
            runtime_a.font_family(FontKind::Mono),
            expected_apply.get("fontMono").unwrap().as_str()
        );

        // Runtime B stays completely isolated on the original manifest theme and default controls.
        assert_eq!(runtime_b.color_token("host-emphasis", "automatic"), "automatic");
        assert_eq!(
            runtime_b.control_defaults().effective_status_colors(),
            StatusColors::Shared
        );

        // Reset runtime A back to the host manifest theme.
        runtime_a.reset_theme();
        runtime_a.reset_control_defaults();
        let expected_reset = reset_case
            .get("expectedAfterReset")
            .unwrap()
            .get(scheme.as_str())
            .unwrap();
        assert_eq!(
            runtime_a.token("radius"),
            Some(&TokenValue::from(
                expected_reset.get("radius").unwrap().as_str()
            ))
        );
        assert_eq!(
            runtime_a.color_token("host-emphasis", "automatic"),
            expected_reset.get("hostEmphasisFallback").unwrap().as_str()
        );
        assert_eq!(
            runtime_a.color_token("success", "missing"),
            expected_reset.get("success").unwrap().as_str()
        );
        assert_eq!(
            runtime_a.color_token("success-text", "missing"),
            expected_reset.get("successText").unwrap().as_str()
        );
        assert_eq!(
            runtime_a.control_defaults().effective_status_colors(),
            StatusColors::Shared
        );
    }
}

#[test]
fn shared_asset_contract_and_offline_licenses_match() {
    let fixture = Parser::parse(FIXTURE_JSON);
    let contract = fixture.get("assetContract").unwrap();

    let lucide = contract.get("lucide").unwrap();
    assert_eq!(ICON_CATALOG.package, lucide.get("package").unwrap().as_str());
    assert_eq!(ICON_CATALOG.version, lucide.get("version").unwrap().as_str());
    assert_eq!(ICON_CATALOG.count, lucide.get("count").unwrap().as_usize());
    assert_eq!(icon_names().len(), ICON_CATALOG.count);
    assert!(
        ICON_CATALOG.license_text.contains("ISC License"),
        "expected Lucide license notice"
    );

    // Ensure icon list is strictly sorted and unique.
    let all_icons: Vec<&str> = icon_names().collect();
    for pair in all_icons.windows(2) {
        assert!(pair[0] < pair[1], "icons must stay strictly sorted");
    }

    for sample in lucide.get("sampleIcons").unwrap().as_array() {
        let name = sample.as_str();
        let body = icon_body(name).unwrap_or_else(|| panic!("missing icon {name}"));
        assert!(!body.is_empty());
        let svg = icon_svg(name).unwrap();
        assert!(svg.starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\""));
        assert!(svg.contains(body));
        assert!(svg.ends_with("</svg>"));
    }
    assert!(icon_body("not-a-real-icon").is_none());

    let expected_fonts = contract.get("fonts").unwrap().as_array();
    assert_eq!(FONTS.len(), expected_fonts.len());
    for expected in expected_fonts {
        let id = expected.get("id").unwrap().as_str();
        let family = expected.get("family").unwrap().as_str();
        let font = font_by_id(id).unwrap_or_else(|| panic!("missing font id {id}"));
        assert_eq!(font_by_family(family), Some(font));
        assert_eq!(font.family, family);
        assert_eq!(font.package, expected.get("package").unwrap().as_str());
        assert_eq!(font.version, expected.get("version").unwrap().as_str());
        assert!(
            font.license_text.contains("SIL OPEN FONT LICENSE"),
            "expected OFL license for {family}"
        );
        assert!(
            font.woff2.starts_with(b"wOF2"),
            "expected valid WOFF2 header for {family}"
        );
    }
}

#[test]
fn token_helpers_handle_var_cycles_and_fallbacks() {
    let mut tokens = TokenMap::new();
    tokens.insert("a".to_owned(), TokenValue::from("var(--b)"));
    tokens.insert("b".to_owned(), TokenValue::from("var(--a)"));
    assert_eq!(resolve_var(&tokens, "a"), None);
    assert_eq!(color_token(&tokens, "a", "#fallback"), "#fallback");
    assert_eq!(destructive_text(&tokens), "text-white");

    tokens.insert("destructive-foreground".to_owned(), TokenValue::from("#25101e"));
    assert_eq!(destructive_text(&tokens), "text-[#25101e]");
    assert_eq!(
        color_class(&tokens, ColorProperty::Bg, "destructive-foreground", "bg-card"),
        "bg-[#25101e]"
    );
    assert_eq!(
        color_class(&tokens, ColorProperty::Border, "missing", "border-border"),
        "border-border"
    );

    // Default style check and no liquid tokens in default glass_tokens().
    assert_eq!(DesignStyle::default(), DesignStyle::Soft);
    assert_eq!(DesignStyle::ALL.len(), 4);
    let glass = glass_tokens();
    assert!(glass.theme.contains_key("glass-blur"));
    assert!(!glass.theme.contains_key("glass-depth"));
    assert!(!glass.theme.contains_key("glass-index"));
    assert!(!glass.theme.contains_key("glass-rim"));
    assert!(!glass.theme.contains_key("glass-sheen"));
}
