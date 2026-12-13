//! Strict literal-only command construction; never accepts entity selectors.
fn token(value: &str) -> Option<&str> {
    if !value.is_empty() && value.len() <= 128 && value.bytes().all(|b|
        b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.' | b':')
    ) { Some(value) } else { None }
}

pub fn json_literal(text: &str) -> String {
    let mut out = String::from("{\"text\":\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c < ' ' => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push_str("\"}");
    out
}

fn quoted(value: &str) -> String {
    let literal = json_literal(value);
    literal[8..literal.len()-1].to_owned()
}

#[derive(Default)]
pub struct Component {
    pub content: Content,
    pub style: Style,
    pub children: Vec<Component>,
}
#[derive(Default)]
pub enum Content {
    #[default]
    Empty,
    Literal(String),
    Translate { key: String, fallback: Option<String>, arguments: Vec<Component> },
}
#[derive(Default)]
pub struct Style {
    pub color: Option<String>, pub bold: Option<bool>, pub italic: Option<bool>,
    pub underlined: Option<bool>, pub strikethrough: Option<bool>, pub obfuscated: Option<bool>,
}
impl Component {
    pub fn json(&self) -> String {
        let mut fields = Vec::new();
        match &self.content {
            Content::Empty => fields.push("\"text\":\"\"".to_owned()),
            Content::Literal(s) => fields.push(format!("\"text\":{}", quoted(s))),
            Content::Translate { key, fallback, arguments } => {
                fields.push(format!("\"translate\":{}", quoted(key)));
                if let Some(s) = fallback { fields.push(format!("\"fallback\":{}", quoted(s))); }
                if !arguments.is_empty() { fields.push(format!("\"with\":[{}]", arguments.iter().map(Self::json).collect::<Vec<_>>().join(","))); }
            }
        }
        if let Some(s) = &self.style.color { fields.push(format!("\"color\":{}", quoted(s))); }
        for (name, value) in [("bold", self.style.bold), ("italic", self.style.italic), ("underlined", self.style.underlined), ("strikethrough", self.style.strikethrough), ("obfuscated", self.style.obfuscated)] {
            if let Some(value) = value { fields.push(format!("\"{name}\":{value}")); }
        }
        if !self.children.is_empty() { fields.push(format!("\"extra\":[{}]", self.children.iter().map(Self::json).collect::<Vec<_>>().join(","))); }
        format!("{{{}}}", fields.join(","))
    }
}

pub fn title_json_commands(player: &str, title: &str, subtitle: &str, fade_in: u32, stay: u32, fade_out: u32) -> Option<[String; 3]> {
    let player = token(player)?;
    if [fade_in, stay, fade_out].into_iter().any(|n| n > i32::MAX as u32) { return None; }
    Some([format!("title {player} times {fade_in} {stay} {fade_out}"), format!("title {player} subtitle {subtitle}"), format!("title {player} title {title}")])
}

pub fn objective_add(name: &str, criteria: &str, display: &str) -> Option<String> {
    Some(format!("scoreboard objectives add {} {} {}", token(name)?, token(criteria)?, json_literal(display)))
}
pub fn objective_remove(name: &str) -> Option<String> { Some(format!("scoreboard objectives remove {}", token(name)?)) }
pub fn score_set(holder: &str, objective: &str, value: i32) -> Option<String> {
    Some(format!("scoreboard players set {} {} {value}", token(holder)?, token(objective)?))
}
pub fn score_add(holder: &str, objective: &str, value: u32) -> Option<String> {
    if value > i32::MAX as u32 { return None; }
    Some(format!("scoreboard players add {} {} {value}", token(holder)?, token(objective)?))
}
pub fn score_get(holder: &str, objective: &str) -> Option<String> {
    Some(format!("scoreboard players get {} {}", token(holder)?, token(objective)?))
}
pub fn display_objective(slot: &str, objective: Option<&str>) -> Option<String> {
    if !matches!(slot, "sidebar" | "list" | "below_name") { return None; }
    let mut out = format!("scoreboard objectives setdisplay {slot}");
    if let Some(objective) = objective { out.push(' '); out.push_str(token(objective)?); }
    Some(out)
}
pub fn team_option(team: &str, option: &str, value: &str) -> Option<String> {
    let valid = match option {
        "friendlyFire" => matches!(value, "true" | "false"),
        "nametagVisibility" => matches!(value, "always" | "never" | "hideForOtherTeams" | "hideForOwnTeam"),
        "collisionRule" => matches!(value, "always" | "never" | "pushOtherTeams" | "pushOwnTeam"),
        _ => false,
    };
    valid.then_some(())?;
    Some(format!("team modify {} {option} {value}", token(team)?))
}
pub fn team_text(team: &str, option: &str, value: &str) -> Option<String> {
    if !matches!(option, "prefix" | "suffix") { return None; }
    Some(format!("team modify {} {option} {}", token(team)?, json_literal(value)))
}

pub fn title_commands(player: &str, title: &str, subtitle: &str, fade_in: u32, stay: u32, fade_out: u32) -> Option<[String; 3]> {
    let player = token(player)?;
    if [fade_in, stay, fade_out].into_iter().any(|n| n > i32::MAX as u32) { return None; }
    Some([
        format!("title {player} times {fade_in} {stay} {fade_out}"),
        format!("title {player} subtitle {}", json_literal(subtitle)),
        format!("title {player} title {}", json_literal(title)),
    ])
}
