use std::collections::HashMap;

// ── Types ──────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub enum ComponentType {
    Text,
    Badge,
    Button,
    Input,
    Chart,
    List,
}

impl std::fmt::Display for ComponentType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Text => write!(f, "text"),
            Self::Badge => write!(f, "badge"),
            Self::Button => write!(f, "button"),
            Self::Input => write!(f, "input"),
            Self::Chart => write!(f, "chart"),
            Self::List => write!(f, "list"),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Component {
    pub id: String,
    pub component_type: ComponentType,
    pub attributes: HashMap<String, String>,
    pub action: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum LayoutDirection {
    Vertical,
    Horizontal,
    Grid,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Layout {
    pub direction: LayoutDirection,
    pub children: Vec<String>,
    pub gaps: Option<u32>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct UIDLDocument {
    components: Vec<Component>,
    layout: Layout,
}

impl UIDLDocument {
    pub fn components(&self) -> &[Component] {
        &self.components
    }

    pub fn layout(&self) -> &Layout {
        &self.layout
    }

    /// Lookup a component by id.
    pub fn get_component(&self, id: &str) -> Option<&Component> {
        self.components.iter().find(|c| c.id == id)
    }
}

// ── Parser ─────────────────────────────────────────────────────────────

pub struct UIDLParser;

impl UIDLParser {
    pub fn parse(text: &str) -> Result<UIDLDocument, String> {
        let mut components: Vec<Component> = Vec::new();
        let mut layout: Option<Layout> = None;

        for (lineno, line) in text.lines().enumerate() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }

            if trimmed.starts_with("component ") {
                let comp = Self::parse_component(lineno + 1, trimmed)?;
                components.push(comp);
            } else if trimmed.starts_with("layout ") {
                layout = Some(Self::parse_layout(lineno + 1, trimmed)?);
            } else {
                return Err(format!(
                    "line {}: unexpected directive – expected 'component' or 'layout'",
                    lineno + 1
                ));
            }
        }

        let layout = layout.unwrap_or(Layout {
            direction: LayoutDirection::Vertical,
            children: components.iter().map(|c| c.id.clone()).collect(),
            gaps: None,
        });

        Ok(UIDLDocument { components, layout })
    }

    fn parse_component(lineno: usize, line: &str) -> Result<Component, String> {
        // component <id> type=<type> [key=value ...]
        let rest = &line["component ".len()..];
        let mut tokens = Self::tokenize(rest)?;

        if tokens.is_empty() {
            return Err(format!("line {lineno}: component requires an id"));
        }

        let id = tokens.remove(0);

        let mut attributes: HashMap<String, String> = HashMap::new();
        let mut action: Option<String> = None;
        let mut component_type: Option<ComponentType> = None;

        for token in &tokens {
            let (key, value) = Self::split_kv(token)
                .ok_or_else(|| format!("line {lineno}: expected key=value, got '{token}'"))?;

            match key.as_str() {
                "type" => {
                    component_type = Some(match value.as_str() {
                        "text" => ComponentType::Text,
                        "badge" => ComponentType::Badge,
                        "button" => ComponentType::Button,
                        "input" => ComponentType::Input,
                        "chart" => ComponentType::Chart,
                        "list" => ComponentType::List,
                        other => return Err(format!("line {lineno}: unknown component type '{other}'")),
                    });
                }
                "action" => action = Some(value),
                _ => {
                    attributes.insert(key, value);
                }
            }
        }

        let component_type = component_type
            .ok_or_else(|| format!("line {lineno}: component '{id}' missing type="))?;

        Ok(Component {
            id,
            component_type,
            attributes,
            action,
        })
    }

    fn parse_layout(lineno: usize, line: &str) -> Result<Layout, String> {
        // layout <direction> [gap=<n>] [child1, child2, ...]
        let rest = &line["layout ".len()..];
        let tokens = Self::tokenize(rest)?;

        if tokens.is_empty() {
            return Err(format!("line {lineno}: layout requires a direction"));
        }

        let direction = match tokens[0].as_str() {
            "vertical" => LayoutDirection::Vertical,
            "horizontal" => LayoutDirection::Horizontal,
            "grid" => LayoutDirection::Grid,
            other => return Err(format!("line {lineno}: unknown layout direction '{other}'")),
        };

        let mut gaps: Option<u32> = None;
        let mut children: Vec<String> = Vec::new();

        // Remaining tokens: gap=N or [id1, id2, ...] (may be one bracketed token or bare ids)
        let remaining = &tokens[1..];
        for token in remaining {
            if let Some((k, v)) = Self::split_kv(token) {
                if k == "gap" {
                    gaps = Some(v.parse::<u32>().map_err(|_| {
                        format!("line {lineno}: invalid gap value '{v}'")
                    })?);
                }
            } else if token.starts_with('[') && token.ends_with(']') {
                // Bracketed list like [id1,id2,id3]
                let inner = &token[1..token.len() - 1];
                children = inner
                    .split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect();
            } else {
                // Could be part of a bracket list split across tokens, or bare ids
                let cleaned = token.trim_start_matches('[').trim_end_matches(']');
                for part in cleaned.split(',') {
                    let p = part.trim().to_string();
                    if !p.is_empty() {
                        children.push(p);
                    }
                }
            }
        }

        Ok(Layout {
            direction,
            children,
            gaps,
        })
    }

    /// Simple tokenizer: splits on whitespace but respects double-quoted strings.
    fn tokenize(input: &str) -> Result<Vec<String>, String> {
        let mut tokens = Vec::new();
        let mut current = String::new();
        let mut in_quotes = false;
        let mut chars = input.chars().peekable();

        while let Some(ch) = chars.next() {
            if ch == '"' {
                in_quotes = !in_quotes;
            } else if ch.is_whitespace() && !in_quotes {
                if !current.is_empty() {
                    tokens.push(std::mem::take(&mut current));
                }
            } else {
                current.push(ch);
            }
        }

        if in_quotes {
            return Err("unterminated double-quote".into());
        }
        if !current.is_empty() {
            tokens.push(current);
        }

        Ok(tokens)
    }

    fn split_kv(token: &str) -> Option<(String, String)> {
        let pos = token.find('=')?;
        let key = token[..pos].to_string();
        let value = token[pos + 1..].to_string();
        Some((key, value))
    }
}

// ── Render Plan ────────────────────────────────────────────────────────

#[derive(Debug)]
pub struct RenderPlan {
    pub components: Vec<Component>,
    pub layout: Layout,
}

impl RenderPlan {
    pub fn from_document(doc: &UIDLDocument) -> Self {
        Self {
            components: doc.components().to_vec(),
            layout: doc.layout().clone(),
        }
    }
}

// ── Target Renderer Trait ─────────────────────────────────────────────

pub trait TargetRenderer {
    fn render(&self, doc: &UIDLDocument) -> String;
}

// ── HTML Renderer ─────────────────────────────────────────────────────

pub struct HtmlRenderer;

impl TargetRenderer for HtmlRenderer {
    fn render(&self, doc: &UIDLDocument) -> String {
        let mut html = String::from("<div class=\"uidl-container\">\n");

        let direction_class = match doc.layout().direction {
            LayoutDirection::Vertical => "uidl-vertical",
            LayoutDirection::Horizontal => "uidl-horizontal",
            LayoutDirection::Grid => "uidl-grid",
        };
        html.push_str(&format!("  <div class=\"uidl-layout {direction_class}\">\n"));

        let gap_style = doc.layout().gaps.map_or(String::new(), |g| format!(" gap: {g}px;"));

        for id in &doc.layout().children {
            if let Some(comp) = doc.get_component(id) {
                html.push_str(&Self::render_component(comp));
            }
        }

        html.push_str("  </div>\n");
        html.push_str("</div>\n");

        // inject gap style if present
        if !gap_style.is_empty() {
            html = html.replace(
                "class=\"uidl-layout",
                &format!("style=\"{gap_style}\" class=\"uidl-layout"),
            );
        }

        html
    }
}

impl HtmlRenderer {
    fn render_component(comp: &Component) -> String {
        let mut s = String::new();
        let id = &comp.id;
        match comp.component_type {
            ComponentType::Text => {
                let content = comp.attributes.get("content").cloned().unwrap_or_default();
                s.push_str(&format!("    <p id=\"{id}\" class=\"uidl-text\">{content}</p>\n"));
            }
            ComponentType::Badge => {
                let status = comp.attributes.get("status").cloned().unwrap_or_default();
                let label = comp.attributes.get("label").cloned().unwrap_or(status.clone());
                s.push_str(&format!(
                    "    <span id=\"{id}\" class=\"uidl-badge uidl-badge-{status}\">{label}</span>\n"
                ));
            }
            ComponentType::Button => {
                let label = comp.attributes.get("label").cloned().unwrap_or_default();
                if let Some(ref action) = comp.action {
                    s.push_str(&format!(
                        "    <button id=\"{id}\" class=\"uidl-button\" onclick=\"uidl_action('{action}')\">{label}</button>\n"
                    ));
                } else {
                    s.push_str(&format!(
                        "    <button id=\"{id}\" class=\"uidl-button\">{label}</button>\n"
                    ));
                }
            }
            ComponentType::Input => {
                let placeholder = comp.attributes.get("placeholder").cloned().unwrap_or_default();
                s.push_str(&format!(
                    "    <input id=\"{id}\" class=\"uidl-input\" placeholder=\"{placeholder}\" />\n"
                ));
            }
            ComponentType::Chart => {
                s.push_str(&format!(
                    "    <div id=\"{id}\" class=\"uidl-chart\">chart</div>\n"
                ));
            }
            ComponentType::List => {
                s.push_str(&format!(
                    "    <ul id=\"{id}\" class=\"uidl-list\"></ul>\n"
                ));
            }
        }
        s
    }
}

// ── ANSI Renderer ─────────────────────────────────────────────────────

pub struct AnsiRenderer;

impl TargetRenderer for AnsiRenderer {
    fn render(&self, doc: &UIDLDocument) -> String {
        let mut out = String::new();

        for id in &doc.layout().children {
            if let Some(comp) = doc.get_component(id) {
                out.push_str(&Self::render_component(comp));
                out.push('\n');
            }
        }

        out
    }
}

impl AnsiRenderer {
    fn render_component(comp: &Component) -> String {
        match comp.component_type {
            ComponentType::Text => {
                let content = comp.attributes.get("content").cloned().unwrap_or_default();
                format!("  {content}")
            }
            ComponentType::Badge => {
                let status = comp.attributes.get("status").cloned().unwrap_or_default();
                let (color, reset) = match status.as_str() {
                    "online" | "active" | "success" => ("\x1b[32m", "\x1b[0m"),
                    "offline" | "error" | "danger" => ("\x1b[31m", "\x1b[0m"),
                    "warning" => ("\x1b[33m", "\x1b[0m"),
                    "info" => ("\x1b[34m", "\x1b[0m"),
                    _ => ("", ""),
                };
                format!("  [{color}{status}{reset}]")
            }
            ComponentType::Button => {
                let label = comp.attributes.get("label").cloned().unwrap_or_default();
                let action_suffix = comp
                    .action
                    .as_ref()
                    .map(|a| format!(" → {a}"))
                    .unwrap_or_default();
                format!("  [{label}]{action_suffix}")
            }
            ComponentType::Input => {
                let placeholder = comp.attributes.get("placeholder").cloned().unwrap_or_default();
                format!("  __{placeholder}__")
            }
            ComponentType::Chart => "  [chart]".into(),
            ComponentType::List => "  • (list)".into(),
        }
    }
}

// ── Voice Renderer ────────────────────────────────────────────────────

pub struct VoiceRenderer;

impl TargetRenderer for VoiceRenderer {
    fn render(&self, doc: &UIDLDocument) -> String {
        let mut parts: Vec<String> = Vec::new();

        for id in &doc.layout().children {
            if let Some(comp) = doc.get_component(id) {
                parts.push(Self::describe_component(comp));
            }
        }

        if parts.is_empty() {
            return String::new();
        }

        parts.join(". ") + "."
    }
}

impl VoiceRenderer {
    fn describe_component(comp: &Component) -> String {
        match comp.component_type {
            ComponentType::Text => {
                let content = comp.attributes.get("content").cloned().unwrap_or_default();
                format!("Text saying: {content}")
            }
            ComponentType::Badge => {
                let status = comp.attributes.get("status").cloned().unwrap_or_default();
                format!("Status indicator showing {status}")
            }
            ComponentType::Button => {
                let label = comp.attributes.get("label").cloned().unwrap_or_default();
                if let Some(ref action) = comp.action {
                    format!("Button labeled {label} which triggers {action}")
                } else {
                    format!("Button labeled {label}")
                }
            }
            ComponentType::Input => {
                let placeholder = comp.attributes.get("placeholder").cloned().unwrap_or_default();
                format!("Text input field with placeholder {placeholder}")
            }
            ComponentType::Chart => "A chart visualization".into(),
            ComponentType::List => "A list".into(),
        }
    }
}

// ── Tests ──────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_simple_text_component() {
        let uidl = r#"component greeting type=text content="Hello, agent""#;
        let doc = UIDLParser::parse(uidl).unwrap();
        assert_eq!(doc.components().len(), 1);
        let c = &doc.components()[0];
        assert_eq!(c.id, "greeting");
        assert_eq!(c.component_type, ComponentType::Text);
        assert_eq!(c.attributes.get("content").unwrap(), "Hello, agent");
    }

    #[test]
    fn parse_button_with_action() {
        let uidl = r#"component btn type=button label="Run Task" action="task.run""#;
        let doc = UIDLParser::parse(uidl).unwrap();
        let c = &doc.components()[0];
        assert_eq!(c.component_type, ComponentType::Button);
        assert_eq!(c.action.as_deref(), Some("task.run"));
        assert_eq!(c.attributes.get("label").unwrap(), "Run Task");
    }

    #[test]
    fn parse_layout_with_multiple_components() {
        let uidl = r#"
component a type=text content="first"
component b type=text content="second"
layout vertical [a, b]
"#;
        let doc = UIDLParser::parse(uidl).unwrap();
        assert_eq!(doc.layout().direction, LayoutDirection::Vertical);
        assert_eq!(doc.layout().children, vec!["a", "b"]);
    }

    #[test]
    fn parse_rejects_invalid_uidl() {
        let uidl = "garbage line here";
        assert!(UIDLParser::parse(uidl).is_err());
    }

    #[test]
    fn html_renderer_produces_valid_html() {
        let uidl = r#"component hello type=text content="Hi""#;
        let doc = UIDLParser::parse(uidl).unwrap();
        let html = HtmlRenderer.render(&doc);
        assert!(html.contains("<div class=\"uidl-container\">"));
        assert!(html.contains("<p id=\"hello\""));
        assert!(html.contains(">Hi<"));
    }

    #[test]
    fn html_renderer_includes_action_handlers() {
        let uidl = r#"component go type=button label="Go" action="do.thing""#;
        let doc = UIDLParser::parse(uidl).unwrap();
        let html = HtmlRenderer.render(&doc);
        assert!(html.contains("onclick=\"uidl_action('do.thing')\""));
    }

    #[test]
    fn ansi_renderer_produces_terminal_safe_output() {
        let uidl = r#"component msg type=text content="Hello world""#;
        let doc = UIDLParser::parse(uidl).unwrap();
        let ansi = AnsiRenderer.render(&doc);
        assert!(ansi.contains("Hello world"));
        assert!(!ansi.contains('<'));
    }

    #[test]
    fn voice_renderer_describes_components_in_words() {
        let uidl = r#"component greet type=text content="Hi there""#;
        let doc = UIDLParser::parse(uidl).unwrap();
        let voice = VoiceRenderer.render(&doc);
        assert!(voice.contains("Text saying: Hi there"));
    }

    #[test]
    fn empty_document_renders_to_empty_output() {
        let doc = UIDLParser::parse("").unwrap();
        let html = HtmlRenderer.render(&doc);
        let ansi = AnsiRenderer.render(&doc);
        let voice = VoiceRenderer.render(&doc);
        // All renderers produce container/structure but no component content
        assert!(!html.contains("<p"));
        assert!(!html.contains("<button"));
        assert!(!ansi.contains("  ")); // no component lines with content
        assert!(voice.is_empty());
    }

    #[test]
    fn multiple_components_in_layout_render_in_order() {
        let uidl = r#"
component first type=text content="A"
component second type=text content="B"
component third type=text content="C"
layout horizontal [first, second, third]
"#;
        let doc = UIDLParser::parse(uidl).unwrap();
        let voice = VoiceRenderer.render(&doc);
        let pos_a = voice.find("A").unwrap();
        let pos_b = voice.find("B").unwrap();
        let pos_c = voice.find("C").unwrap();
        assert!(pos_a < pos_b && pos_b < pos_c);
    }

    #[test]
    fn badge_renders_with_status_color() {
        let uidl = r#"component stat type=badge status=online"#;
        let doc = UIDLParser::parse(uidl).unwrap();

        let html = HtmlRenderer.render(&doc);
        assert!(html.contains("uidl-badge-online"));

        let ansi = AnsiRenderer.render(&doc);
        assert!(ansi.contains("\x1b[32m")); // green
        assert!(ansi.contains("online"));
    }

    #[test]
    fn grid_layout_positions_correctly() {
        let uidl = r#"
component a type=text content="x"
component b type=text content="y"
layout grid [a, b] gap=8
"#;
        let doc = UIDLParser::parse(uidl).unwrap();
        assert_eq!(doc.layout().direction, LayoutDirection::Grid);
        assert_eq!(doc.layout().gaps, Some(8));
        assert_eq!(doc.layout().children, vec!["a", "b"]);

        let html = HtmlRenderer.render(&doc);
        assert!(html.contains("uidl-grid"));
        assert!(html.contains("gap: 8px"));
    }

    #[test]
    fn parse_component_missing_type_is_error() {
        let uidl = "component foo label=bar";
        assert!(UIDLParser::parse(uidl).is_err());
    }

    #[test]
    fn default_layout_when_none_specified() {
        let uidl = "component x type=text content=\"hi\"";
        let doc = UIDLParser::parse(uidl).unwrap();
        assert_eq!(doc.layout().direction, LayoutDirection::Vertical);
        assert_eq!(doc.layout().children, vec!["x"]);
    }
}
