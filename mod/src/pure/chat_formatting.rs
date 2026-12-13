//! Named Java component colours and decorations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChatFormatting {
    Black, DarkBlue, DarkGreen, DarkAqua, DarkRed, DarkPurple, Gold, Gray,
    DarkGray, Blue, Green, Aqua, Red, LightPurple, Yellow, White,
    Obfuscated, Bold, Strikethrough, Underline, Italic, Reset,
}
impl ChatFormatting {
    /// Vanilla colour name, or `None` for decorations and reset.
    pub fn color_name(self) -> Option<&'static str> {
        use ChatFormatting::*;
        Some(match self {
            Black => "black", DarkBlue => "dark_blue", DarkGreen => "dark_green",
            DarkAqua => "dark_aqua", DarkRed => "dark_red", DarkPurple => "dark_purple",
            Gold => "gold", Gray => "gray", DarkGray => "dark_gray", Blue => "blue",
            Green => "green", Aqua => "aqua", Red => "red", LightPurple => "light_purple",
            Yellow => "yellow", White => "white", _ => return None,
        })
    }
}
