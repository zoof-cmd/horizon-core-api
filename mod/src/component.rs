//! Mojang-shaped owned text components.
pub use crate::pure::chat_formatting::ChatFormatting;
pub use mod_api::text::TextStyle;
use mod_api::Text;

#[derive(Clone, Debug, PartialEq)]
pub struct Component(pub Text);
impl Component {
    pub fn literal(text: impl Into<String>) -> Self { Self(Text::literal(text)) }
    pub fn translatable(key: impl Into<String>, args: Vec<Component>) -> Self {
        Self(Text::translate(key, args.into_iter().map(|arg| arg.0).collect()))
    }
    pub fn with_style(mut self, format: ChatFormatting) -> Self {
        use ChatFormatting::*;
        if let Some(color) = format.color_name() {
            self.0.style.color = Some(color.to_owned());
        } else {
            match format {
                Obfuscated => self.0.style.obfuscated = Some(true),
                Bold => self.0.style.bold = Some(true),
                Strikethrough => self.0.style.strikethrough = Some(true),
                Underline => self.0.style.underlined = Some(true),
                Italic => self.0.style.italic = Some(true),
                Reset => self.0.style = TextStyle::default(),
                _ => {}
            }
        }
        self
    }
    /// Replace the component's complete SDK style, retaining children and translation arguments.
    pub fn with_text_style(mut self, style: TextStyle) -> Self {
        self.0.style = style;
        self
    }
    pub fn append(mut self, child: Component) -> Self { self.0.children.push(child.0); self }
    pub fn into_text(self) -> Text { self.0 }
    pub fn as_text(&self) -> &Text { &self.0 }
}
