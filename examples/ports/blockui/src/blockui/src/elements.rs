//! The typed pane tree: what each XML element means, with BlockUI's defaults (`Loader`'s
//! factories and each pane's `PaneParams` constructor). Sizes and positions stay unresolved here
//! (percentages need the parent); texts stay untranslated (`$(key)` needs the language).

use crate::parsers::{self, Alignment, Scaled};
use crate::{Error, PaneParams};

/// `Pane`'s attributes, common to all panes.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PaneAttrs {
    pub id: String,
    /// `size`: scaled against the parent's interior width and height.
    pub size: Option<[Scaled; 2]>,
    /// `pos`: scaled against the parent's x and y (as Java does).
    pub pos: Option<[Scaled; 2]>,
    pub align: Alignment,
    pub visible: bool,
    pub enabled: bool,
    pub on_hover_id: String,
    /// Raw, translated and split into lines when the window is shown.
    pub tooltip: Option<String>,
    /// A cursor texture, or `blockui_std:<name>` for a standard cursor.
    pub cursor: Option<String>,
}

/// The text part of text panes, buttons and gradients (`AbstractTextElement`).
#[derive(Debug, Clone, PartialEq)]
pub struct TextAttrs {
    pub align: Alignment,
    pub color: i32,
    pub hover_color: i32,
    pub disabled_color: i32,
    pub shadow: bool,
    pub wrap: bool,
    pub scale: f64,
    pub linespace: i32,
    /// The `label` or `text` attribute, untranslated.
    pub text: Option<String>,
}

pub const DEFAULT_TEXT_COLOR: i32 = 0xffffff;

/// An image region: texture, offset and size in it (0 = the whole texture).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ImageRef {
    pub source: Option<String>,
    pub offset: [i32; 2],
    pub size: [i32; 2],
}

/// `ButtonImage`'s images and text box.
#[derive(Debug, Clone, PartialEq)]
pub struct ButtonImageAttrs {
    pub text: TextAttrs,
    pub image: ImageRef,
    pub highlight: ImageRef,
    pub disabled: ImageRef,
    pub text_offset: [i32; 2],
    /// `textbox`: `None` keeps the pane's size.
    pub text_box: Option<[i32; 2]>,
}

/// `Button.construct`: an image button when there is a `source`, else a vanilla one.
#[derive(Debug, Clone, PartialEq)]
pub enum ButtonKind {
    Image(ButtonImageAttrs),
    /// Default size 200×20 when not given.
    Vanilla(TextAttrs),
}

/// `ScrollingList`'s own attributes.
#[derive(Debug, Clone, PartialEq)]
pub struct ListAttrs {
    pub padding: i32,
    pub child_spacing: i32,
    pub empty_color: i32,
    pub empty_scale: f64,
    pub empty_text: Option<String>,
    pub scrollbar_offset: [i32; 2],
}

/// `BOWindow.WindowRenderType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WindowRenderType {
    Vanilla,
    Fullscreen,
    FullscreenVanilla,
    Fixed,
    FixedVanilla,
    Oversized,
    #[default]
    OversizedVanilla,
}

impl WindowRenderType {
    pub fn from_name(n: &str) -> Option<Self> {
        Some(match n {
            "VANILLA" => Self::Vanilla,
            "FULLSCREEN" => Self::Fullscreen,
            "FULLSCREEN_VANILLA" => Self::FullscreenVanilla,
            "FIXED" => Self::Fixed,
            "FIXED_VANILLA" => Self::FixedVanilla,
            "OVERSIZED" => Self::Oversized,
            "OVERSIZED_VANILLA" => Self::OversizedVanilla,
            _ => return None,
        })
    }
}

/// What a pane is.
#[derive(Debug, Clone, PartialEq)]
pub enum Kind {
    /// The root `window` element (`BOWindow.loadParams`). Size is plain pixels, default 420×240.
    Window {
        inherit: Option<String>,
        size: [i32; 2],
        lightbox: bool,
        pause: bool,
        render_type: WindowRenderType,
    },
    /// `layout source=…`: another window file's children go here.
    Layout {
        source: Option<String>,
    },
    View {
        padding: i32,
    },
    Group {
        padding: i32,
        spacing: i32,
    },
    ScrollGroup {
        padding: i32,
        child_spacing: i32,
        scrollbar_offset: [i32; 2],
    },
    /// The first child is the row template.
    List(ListAttrs),
    Text(TextAttrs),
    Button(ButtonKind),
    Toggle {
        button: ButtonImageAttrs,
        /// `options`: the states, as written.
        options: String,
    },
    CheckBox {
        button: ButtonImageAttrs,
        checkmark: Option<String>,
    },
    /// `input` (`TextFieldVanilla`).
    Input {
        max_length: i32,
        color: i32,
        color_disabled: i32,
        shadow: bool,
        text: String,
        tab: Option<String>,
        background: bool,
        background_outer: i32,
        background_inner: i32,
    },
    Image(ImageRef),
    ImageRepeat {
        source: Option<String>,
        texture_offset: [i32; 2],
        texture_size: [i32; 2],
        repeat_offset: [i32; 2],
        repeat_size: [i32; 2],
    },
    Box {
        padding: i32,
        line_width: i32,
        color: i32,
    },
    ItemIcon {
        item: Option<String>,
        render_decorations: bool,
        /// `ItemIconWithBlockState`: SNBT of the item.
        nbt: Option<String>,
        always_block_state_tooltip: bool,
        /// `ItemIconWithProperties`: SNBT of item property overrides.
        properties: Option<String>,
    },
    EntityIcon {
        entity: Option<String>,
        count: i32,
        yaw: f32,
        pitch: f32,
        head_yaw: f32,
    },
    Switch {
        padding: i32,
        default_view: Option<String>,
        endless: bool,
    },
    DropDown {
        padding: i32,
        /// `dropDownSize`; `None` uses the pane's size.
        drop_size: Option<[i32; 2]>,
        max_content_height: i32,
        button: ButtonKind,
        list: ListAttrs,
    },
    Overlay {
        padding: i32,
    },
    Gradient {
        text: TextAttrs,
        start: i32,
        end: i32,
    },
    ZoomDrag {
        padding: i32,
        drag_factor: f64,
        drag_enabled: bool,
        zoom_factor: f64,
        zoom_enabled: bool,
        min_scale: f64,
        max_scale: f64,
    },
    /// No factory for this tag: Java logs it and leaves it (and its children) out.
    Unknown(String),
}

/// A pane and its children.
#[derive(Debug, Clone, PartialEq)]
pub struct Element {
    pub attrs: PaneAttrs,
    pub kind: Kind,
    pub children: Vec<Element>,
}

/// Typed attribute access with Java's defaults.
struct P<'a>(&'a PaneParams);

impl P<'_> {
    fn string(&self, n: &str) -> Option<String> {
        self.0.get(n).map(str::to_owned)
    }
    fn int(&self, n: &str, def: i32) -> Result<i32, Error> {
        self.0.get(n).map_or(Ok(def), parsers::int)
    }
    fn double(&self, n: &str, def: f64) -> Result<f64, Error> {
        self.0.get(n).map_or(Ok(def), parsers::double)
    }
    fn boolean(&self, n: &str, def: bool) -> bool {
        self.0.get(n).map_or(def, parsers::boolean)
    }
    fn color(&self, n: &str, def: i32) -> Result<i32, Error> {
        Ok(match self.0.get(n) {
            Some(v) => parsers::color(v)?.unwrap_or(def),
            None => def,
        })
    }
    fn resource(&self, n: &str) -> Result<Option<String>, Error> {
        self.0.get(n).map(parsers::resource).transpose()
    }
    /// `applyShorthand(name, INT, 2, …)`.
    fn pair(&self, n: &str) -> Result<Option<[i32; 2]>, Error> {
        Ok(match self.0.get(n) {
            Some(v) => {
                let a = parsers::int_shorthand(v)?;
                Some([a[0], a[1]])
            }
            None => None,
        })
    }
    fn pair_or(&self, n: &str, def: [i32; 2]) -> Result<[i32; 2], Error> {
        Ok(self.pair(n)?.unwrap_or(def))
    }
    fn scaled(&self, n: &str) -> Result<Option<[Scaled; 2]>, Error> {
        match self.0.get(n) {
            Some(v) => match parsers::scaled_pair(v)? {
                [Some(a), Some(b)] => Ok(Some([a, b])),
                _ => Err(Error::Null(format!("{n}=\"{v}\""))),
            },
            None => Ok(None),
        }
    }
    fn alignment(&self, n: &str, def: Alignment) -> Alignment {
        self.0.get(n).and_then(Alignment::from_name).unwrap_or(def)
    }
}

fn pane_attrs(p: &P) -> Result<PaneAttrs, Error> {
    let cursor = p.resource("cursor")?.filter(|c| !c.ends_with(':'));
    Ok(PaneAttrs {
        id: p.string("id").unwrap_or_default(),
        size: p.scaled("size")?,
        pos: p.scaled("pos")?,
        align: p.alignment("align", Alignment::TopLeft),
        visible: p.boolean("visible", true),
        enabled: p.boolean("enabled", true),
        on_hover_id: p.string("onHoverId").unwrap_or_default(),
        tooltip: p.string("tooltip"),
        cursor,
    })
}

/// `AbstractTextElement(params, defaults…)`.
fn text_attrs(
    p: &P,
    align: Alignment,
    colors: [i32; 3],
    shadow: bool,
    wrap: bool,
) -> Result<TextAttrs, Error> {
    let (color, hover_color, disabled_color) = if p.0.has("color") {
        let c = p.color("color", colors[0])?;
        (c, c, c)
    } else {
        (
            p.color("textcolor", colors[0])?,
            p.color("texthovercolor", colors[1])?,
            p.color("textdisabledcolor", colors[2])?,
        )
    };
    Ok(TextAttrs {
        align: p.alignment("textalign", align),
        color,
        hover_color,
        disabled_color,
        shadow: p.boolean("shadow", shadow),
        wrap: p.boolean("wrap", wrap),
        scale: p.double("textscale", 1.0)?,
        linespace: p.int("linespace", 0)?,
        text: p.string(p.0.any_of("label", &["label", "text"])),
    })
}

fn image_ref(p: &P, source: &str, offset: &str, size: &str) -> Result<ImageRef, Error> {
    Ok(ImageRef {
        source: p.resource(source)?,
        offset: p.pair_or(offset, [0, 0])?,
        size: p.pair_or(size, [0, 0])?,
    })
}

/// `ButtonImage(params)`.
fn button_image(p: &P) -> Result<ButtonImageAttrs, Error> {
    let w = DEFAULT_TEXT_COLOR;
    let mut text = text_attrs(p, Alignment::Middle, [w, w, w], false, false)?;
    // `loadTextInfo`: the property cache returns what was read before; the hover and disabled
    // colors default to the text color.
    if !p.0.has("color") {
        text.hover_color = p.color("texthovercolor", text.color)?;
        text.disabled_color = p.color("textdisabledcolor", text.color)?;
    }
    Ok(ButtonImageAttrs {
        image: image_ref(p, "source", "imageoffset", "imagesize")?,
        highlight: image_ref(p, "highlight", "highlightoffset", "highlightsize")?,
        disabled: image_ref(p, "disabled", "disabledoffset", "disabledsize")?,
        text_offset: p.pair_or("textoffset", [0, 0])?,
        text_box: p.pair("textbox")?,
        text,
    })
}

/// `Button.construct`.
fn button(p: &P) -> Result<ButtonKind, Error> {
    if p.0.has("source") {
        Ok(ButtonKind::Image(button_image(p)?))
    } else {
        Ok(ButtonKind::Vanilla(text_attrs(
            p,
            Alignment::Middle,
            [0xE0E0E0, 0xFFFFA0, 0xA0A0A0],
            true,
            true,
        )?))
    }
}

fn list_attrs(p: &P) -> Result<ListAttrs, Error> {
    Ok(ListAttrs {
        padding: p.int("padding", 0)?,
        child_spacing: p.int("childspacing", 0)?,
        empty_color: p.color("emptycolor", DEFAULT_TEXT_COLOR)?,
        empty_scale: p.double("emptyscale", 1.0)?,
        empty_text: p.string("emptytext"),
        scrollbar_offset: p.pair_or("scrollbarOffset", [0, 0])?,
    })
}

/// The factory name for a tag (`Loader.createFromPaneParams`): `minecraft:<tag>`, or another
/// namespace's tag falling back to its path.
fn factory(tag: &str) -> Result<String, Error> {
    let rl = parsers::resource(tag)?;
    let (_, path) = rl.split_once(':').unwrap_or(("", &rl));
    Ok(path.to_owned())
}

/// Builds one pane (not the root window) and its children.
pub fn build(params: &PaneParams) -> Result<Element, Error> {
    build_inner(params, true)
}

/// One pane without its children (a `window` inside a window comes back as an empty view).
pub fn build_node(params: &PaneParams) -> Result<Element, Error> {
    build_inner(params, false)
}

fn build_inner(params: &PaneParams, recurse: bool) -> Result<Element, Error> {
    let p = P(params);
    if params.tag.eq_ignore_ascii_case("layout") {
        return Ok(Element {
            attrs: PaneAttrs::default(),
            kind: Kind::Layout {
                source: p.resource("source")?.filter(|s| !s.ends_with(':')),
            },
            children: Vec::new(),
        });
    }
    if params.tag == "window" {
        // A window inside a window: only its children count (`parent.parseChildren`).
        return Ok(Element {
            attrs: PaneAttrs::default(),
            kind: Kind::View { padding: 0 },
            children: if recurse {
                build_children(params)?
            } else {
                Vec::new()
            },
        });
    }
    let name = factory(&params.tag)?;
    let w = DEFAULT_TEXT_COLOR;
    let padding = || p.int("padding", 0);
    let kind = match name.as_str() {
        "view" => Kind::View {
            padding: padding()?,
        },
        "group" => Kind::Group {
            padding: padding()?,
            spacing: p.int("spacing", 0)?,
        },
        "scrollgroup" => Kind::ScrollGroup {
            padding: padding()?,
            child_spacing: p.int("childspacing", 0)?,
            scrollbar_offset: p.pair_or("scrollbarOffset", [0, 0])?,
        },
        "list" => Kind::List(list_attrs(&p)?),
        "text" | "label" => Kind::Text(text_attrs(
            &p,
            Alignment::MiddleLeft,
            [w, w, w],
            false,
            true,
        )?),
        "button" | "buttonimage" => Kind::Button(button(&p)?),
        "toggle" => Kind::Toggle {
            button: button_image(&p)?,
            options: p.string("options").unwrap_or_default(),
        },
        "checkbox" => Kind::CheckBox {
            button: button_image(&p)?,
            checkmark: p.resource("checkmark")?,
        },
        "input" => Kind::Input {
            max_length: p.int("maxlength", 32)?,
            color: p.color("color", 0xE0E0E0)?,
            color_disabled: p.color("colordisabled", 0x707070)?,
            shadow: p.boolean("shadow", true),
            text: p.string("textContent").unwrap_or_default(),
            tab: p.string("tab"),
            background: p.boolean("background", true),
            background_outer: p.color("backgroundOuter", 0xFFA0A0A0u32 as i32)?,
            background_inner: p.color("backgroundInner", 0xFF000000u32 as i32)?,
        },
        "image" => Kind::Image(image_ref(&p, "source", "imageoffset", "imagesize")?),
        "imagerepeat" => Kind::ImageRepeat {
            source: p.resource("source")?,
            texture_offset: p.pair_or("textureoffset", [0, 0])?,
            texture_size: p.pair_or("texturesize", [0, 0])?,
            repeat_offset: p.pair_or("repeatoffset", [0, 0])?,
            repeat_size: p.pair_or("repeatsize", [0, 0])?,
        },
        "box" => Kind::Box {
            padding: padding()?,
            line_width: p.int("linewidth", 1)?,
            color: p.color("color", 0xff000000u32 as i32)?,
        },
        "itemicon" => {
            let nbt = p.string("nbt");
            let properties = p.string("properties");
            Kind::ItemIcon {
                item: p.string("item"),
                render_decorations: p.boolean("renderItemDecorations", true),
                always_block_state_tooltip: nbt.is_some()
                    && p.boolean("alwaysAddBlockStateTooltip", false),
                properties: if nbt.is_some() { None } else { properties },
                nbt,
            }
        }
        "entityicon" => Kind::EntityIcon {
            entity: p.string("entity"),
            count: p.int("count", 1)?,
            yaw: p.double("yaw", 30.0)? as f32,
            pitch: p.double("pitch", -10.0)? as f32,
            head_yaw: p.double("head", 0.0)? as f32,
        },
        "switch" => Kind::Switch {
            padding: padding()?,
            default_view: p.string("default"),
            endless: p.boolean("endless", false),
        },
        "dropdown" => Kind::DropDown {
            padding: padding()?,
            drop_size: p.pair("dropDownSize")?,
            max_content_height: p.int("maxContentHeight", 0)?,
            button: button(&p)?,
            list: list_attrs(&p)?,
        },
        "overlay" => Kind::Overlay {
            padding: padding()?,
        },
        "gradient" => Kind::Gradient {
            text: text_attrs(&p, Alignment::MiddleLeft, [w, w, w], false, true)?,
            start: p.color("gradientstart", -1072689136)?,
            end: p.color("gradientend", -804253680)?,
        },
        "zoomdragview" => Kind::ZoomDrag {
            padding: padding()?,
            drag_factor: p.double("dragfactor", 1.0)?,
            drag_enabled: p.boolean("dragenabled", true),
            zoom_factor: p.double("zoomfactor", 1.1)?,
            zoom_enabled: p.boolean("zoomenabled", true),
            min_scale: p.double("minscale", 0.2)?,
            max_scale: p.double("maxscale", 2.0)?,
        },
        other => {
            return Ok(Element {
                attrs: PaneAttrs::default(),
                kind: Kind::Unknown(other.to_owned()),
                children: Vec::new(),
            });
        }
    };
    let attrs = pane_attrs(&p)?;
    // Panes that read only their first child (lists) still keep them all here.
    let children = match kind {
        Kind::Text(_)
        | Kind::Button(_)
        | Kind::Toggle { .. }
        | Kind::CheckBox { .. }
        | Kind::Input { .. }
        | Kind::Image(_)
        | Kind::ImageRepeat { .. }
        | Kind::ItemIcon { .. }
        | Kind::EntityIcon { .. }
        | Kind::Gradient { .. } => Vec::new(),
        _ if recurse => build_children(params)?,
        _ => Vec::new(),
    };
    Ok(Element {
        attrs,
        kind,
        children,
    })
}

fn build_children(params: &PaneParams) -> Result<Vec<Element>, Error> {
    params.children.iter().map(build).collect()
}

/// Builds a window file: the root `window` with its parameters and children. A root that isn't
/// a `window` is built as a pane.
pub fn build_window(params: &PaneParams) -> Result<Element, Error> {
    if params.tag != "window" {
        return build(params);
    }
    let p = P(params);
    let size = p.pair_or("size", [420, 240])?;
    Ok(Element {
        attrs: PaneAttrs {
            visible: true,
            enabled: true,
            ..Default::default()
        },
        kind: Kind::Window {
            inherit: p.resource("inherit")?.filter(|s| !s.ends_with(':')),
            size,
            lightbox: p.boolean("lightbox", false),
            pause: p.boolean("pause", false),
            render_type: p
                .0
                .get("type")
                .and_then(WindowRenderType::from_name)
                .unwrap_or_default(),
        },
        children: build_children(params)?,
    })
}

impl Element {
    /// All panes, depth first.
    pub fn walk(&self) -> Vec<&Element> {
        let mut out = vec![self];
        for c in &self.children {
            out.extend(c.walk());
        }
        out
    }

    /// `findPaneByID`: depth first, the pane itself first.
    pub fn find(&self, id: &str) -> Option<&Element> {
        self.walk().into_iter().find(|e| e.attrs.id == id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn window(xml: &str) -> Element {
        build_window(&PaneParams::parse(xml).unwrap()).unwrap()
    }

    #[test]
    fn window_and_text_defaults() {
        let w = window(
            r#"<window size="190" pause="true" type="FIXED"><text id="t" size="100% 11" pos="0 5" label="$(a.b)" color="red"/>
               <label id="l" text="x" textalign="MIDDLE" textcolor="blue"/></window>"#,
        );
        assert_eq!(
            w.kind,
            Kind::Window {
                inherit: None,
                size: [190, 190],
                lightbox: false,
                pause: true,
                render_type: WindowRenderType::Fixed
            }
        );
        let t = w.find("t").unwrap();
        assert_eq!(t.attrs.size.unwrap()[0].resolve(300), 300);
        let Kind::Text(ta) = &t.kind else { panic!() };
        assert_eq!(
            (ta.color, ta.hover_color),
            (0xFFFF0000u32 as i32, 0xFFFF0000u32 as i32)
        );
        assert!(ta.wrap && !ta.shadow);
        assert_eq!(ta.align, Alignment::MiddleLeft);
        assert_eq!(ta.text.as_deref(), Some("$(a.b)"));
        let Kind::Text(la) = &w.find("l").unwrap().kind else {
            panic!()
        };
        assert_eq!(la.text.as_deref(), Some("x"));
        assert_eq!(
            (la.color, la.hover_color),
            (0xFF0000FFu32 as i32, DEFAULT_TEXT_COLOR)
        );
        assert_eq!(la.align, Alignment::Middle);
    }

    #[test]
    fn buttons_lists_and_dropdowns() {
        let w = window(
            r#"<window>
                 <button id="v" label="ok"/>
                 <button id="i" source="minecolonies:textures/gui/b.png" textcolor="black" imagesize="10"/>
                 <list id="l" childspacing="2" emptytext="none"><box size="100% 20"/><text/></list>
                 <dropdown id="d" size="80 15" dropDownSize="80 100" maxContentHeight="50"><view/></dropdown>
                 <layout source="minecolonies:gui/part.xml"/>
                 <thing/>
               </window>"#,
        );
        let Kind::Button(ButtonKind::Vanilla(v)) = &w.find("v").unwrap().kind else {
            panic!()
        };
        assert!(v.shadow && v.wrap);
        assert_eq!(v.hover_color, 0xFFFFA0);
        let Kind::Button(ButtonKind::Image(b)) = &w.find("i").unwrap().kind else {
            panic!()
        };
        assert_eq!(b.text.hover_color, 0xFF000000u32 as i32);
        assert_eq!(b.image.size, [10, 10]);
        assert!(!b.text.wrap);
        let l = w.find("l").unwrap();
        assert_eq!(l.children.len(), 2);
        let Kind::DropDown {
            drop_size,
            max_content_height,
            button,
            ..
        } = &w.find("d").unwrap().kind
        else {
            panic!()
        };
        assert_eq!((*drop_size, *max_content_height), (Some([80, 100]), 50));
        assert!(matches!(button, ButtonKind::Vanilla(_)));
        assert_eq!(
            w.children[4].kind,
            Kind::Layout {
                source: Some("minecolonies:gui/part.xml".into())
            }
        );
        assert_eq!(w.children[5].kind, Kind::Unknown("thing".into()));
    }

    #[test]
    fn errors_like_java() {
        let bad = |xml: &str| build_window(&PaneParams::parse(xml).unwrap()).is_err();
        assert!(bad(r#"<window><box linewidth="x"/></window>"#));
        assert!(bad(r#"<window><image source="Bad:Path"/></window>"#));
        assert!(bad(r#"<window><view size=" 10 20"/></window>"#));
        assert!(bad(r#"<window><Text/></window>"#));
        assert!(!bad(r#"<window><view align="NOPE"/></window>"#));
    }
}
