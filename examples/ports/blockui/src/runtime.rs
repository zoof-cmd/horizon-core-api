//! Client runtime for XML windows. Parsing and layout stay in the vendored `blockui` crate;
//! this module only loads pack resources, draws the basic controls and routes their clicks.

use std::collections::BTreeMap;
use std::fmt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock, RwLock};

use blockui::elements::{ButtonKind, ImageRef, Kind, TextAttrs, WindowRenderType};
use blockui::layout::{Layout, NodeId};
use blockui::{PaneParams, Resources, layout_window, parsers};
use mod_api::{
    ClientHost, ClientTickPreEvent, DrawContext, Flow, Identifier, InputKeyEvent, KeyAction,
    PackType, ScreenMouseButtonPressedPreEvent, ScreenRenderPostEvent, Text,
};

const MOD_ID: &str = "blockui";
const DEV_WINDOW: &str = "blockui:gui/dev_window.xml";
static DEV_CLOSE: AtomicBool = AtomicBool::new(false);
static ACTIVE: LazyLock<RwLock<Option<Runtime>>> = LazyLock::new(|| RwLock::new(None));

/// A basic button click in an XML window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClickEvent {
    pub window: String,
    pub pane: String,
    /// GLFW button index; the basic runtime currently emits only left-clicks (0).
    pub button: i32,
}

/// Failure to load or open an XML window.
#[derive(Debug)]
pub enum WindowError {
    Resource(String),
    Missing(String),
    Utf8(String),
    Parse(String),
    Layout(String),
    OpenRejected,
}

impl fmt::Display for WindowError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Resource(e) => write!(f, "invalid resource: {e}"),
            Self::Missing(id) => write!(f, "resource not found: {id}"),
            Self::Utf8(e) => write!(f, "XML is not UTF-8: {e}"),
            Self::Parse(e) => write!(f, "XML parse failed: {e}"),
            Self::Layout(e) => write!(f, "window layout failed: {e}"),
            Self::OpenRejected => f.write_str("Horizon rejected the mod screen"),
        }
    }
}
impl std::error::Error for WindowError {}

/// Opens an XML window without a click callback. Use [`open_xml_with_handler`] to handle buttons.
pub fn open_xml(host: &mut dyn ClientHost, key: &str) -> Result<bool, WindowError> {
    open(host, key, None)
}

/// Opens an XML window and calls `handler` for enabled `button`/`buttonimage` panes.
/// The callback runs outside the window lock, so it may register another callback or close it.
pub fn open_xml_with_handler(
    host: &mut dyn ClientHost,
    key: &str,
    handler: impl Fn(ClickEvent) + Send + Sync + 'static,
) -> Result<bool, WindowError> {
    open(host, key, Some(Arc::new(handler)))
}

/// Closes BlockUI's active mod screen, if any.
pub fn close_xml(host: &mut dyn ClientHost) {
    host.mod_screen_close(MOD_ID);
    *write_active() = None;
}

/// The resource id of the active XML window, or `None` after it closes.
pub fn active_xml() -> Option<String> {
    read_active().as_ref().map(|rt| rt.key.clone())
}

/// Shows or hides the first pane with this id in the active window.
/// Returns false if there is no active window or no matching pane.
pub fn set_visible(id: &str, visible: bool) -> bool {
    write_active().as_mut().is_some_and(|rt| rt.layout.set_visible(id, visible))
}

fn open(
    host: &mut dyn ClientHost,
    key: &str,
    handler: Option<Arc<dyn Fn(ClickEvent) + Send + Sync>>,
) -> Result<bool, WindowError> {
    let mut guis = BTreeMap::new();
    load_gui(host, key, &mut guis, 0)?;
    let size = |source: &str| texture_size(host, source);
    let layout = layout_window(
        key,
        &Resources {
            guis: &guis,
            texture_size: &size,
        },
    )
    .map_err(|e| WindowError::Layout(e.to_string()))?;
    let runtime = Runtime::new(host, key, layout, handler);
    if !host.mod_screen_open(MOD_ID) {
        return Err(WindowError::OpenRejected);
    }
    *write_active() = Some(runtime);
    Ok(true)
}

fn load_gui(
    host: &dyn ClientHost,
    key: &str,
    guis: &mut BTreeMap<String, PaneParams>,
    depth: usize,
) -> Result<(), WindowError> {
    if guis.contains_key(key) {
        return Ok(());
    }
    if depth >= 32 {
        return Err(WindowError::Layout(format!(
            "{key}: layouts include each other"
        )));
    }
    let id = Identifier::parse(key).map_err(|e| WindowError::Resource(e.to_string()))?;
    let bytes = host
        .resource(PackType::ClientResources, &id)
        .ok_or_else(|| WindowError::Missing(key.into()))?;
    let xml = std::str::from_utf8(&bytes).map_err(|e| WindowError::Utf8(e.to_string()))?;
    let params = PaneParams::parse(xml).map_err(|e| WindowError::Parse(e.to_string()))?;
    let mut includes = Vec::new();
    collect_includes(&params, &mut includes)?;
    guis.insert(key.into(), params);
    for include in includes {
        load_gui(host, &include, guis, depth + 1)?;
    }
    Ok(())
}

fn collect_includes(params: &PaneParams, out: &mut Vec<String>) -> Result<(), WindowError> {
    let include = match params.tag.as_str() {
        "window" => params.get("inherit"),
        tag if tag.eq_ignore_ascii_case("layout") => params.get("source"),
        _ => None,
    };
    if let Some(value) = include {
        let key = parsers::resource(value).map_err(|e| WindowError::Resource(e.to_string()))?;
        if !key.ends_with(':') && !out.contains(&key) {
            out.push(key);
        }
    }
    for child in &params.children {
        collect_includes(child, out)?;
    }
    Ok(())
}

fn texture_size(host: &dyn ClientHost, source: &str) -> Option<[i32; 2]> {
    let id = Identifier::parse(source).ok()?;
    let bytes = host.resource(PackType::ClientResources, &id)?;
    if bytes.len() < 24 || &bytes[1..4] != b"PNG" {
        return None;
    }
    let be = |at| -> Option<i32> { Some(i32::from_be_bytes(bytes[at..at + 4].try_into().ok()?)) };
    Some([be(16)?, be(20)?])
}

struct Runtime {
    key: String,
    layout: Layout,
    textures: BTreeMap<String, [i32; 2]>,
    handler: Option<Arc<dyn Fn(ClickEvent) + Send + Sync>>,
    origin: [f32; 2],
    scale: f32,
}

impl Runtime {
    fn new(
        host: &dyn ClientHost,
        key: &str,
        layout: Layout,
        handler: Option<Arc<dyn Fn(ClickEvent) + Send + Sync>>,
    ) -> Self {
        let mut textures = BTreeMap::new();
        for node in &layout.nodes {
            let Some(element) = &node.element else {
                continue;
            };
            let mut refs: Vec<&ImageRef> = Vec::new();
            match &element.kind {
                Kind::Image(image) => refs.push(image),
                Kind::Button(ButtonKind::Image(button)) => {
                    refs.extend([&button.image, &button.highlight, &button.disabled]);
                }
                _ => {}
            }
            for image in refs {
                if let Some(source) = &image.source {
                    textures
                        .entry(source.clone())
                        .or_insert_with(|| texture_size(host, source).unwrap_or([0, 0]));
                }
            }
        }
        Self {
            key: key.into(),
            layout,
            textures,
            handler,
            origin: [0.0; 2],
            scale: 1.0,
        }
    }

    fn render(&mut self, host: &dyn ClientHost, draw: &mut dyn DrawContext, mouse: [f32; 2]) {
        let [screen_w, screen_h] = draw.size();
        if self.layout.lightbox {
            draw.fill_gradient([0.0, 0.0, screen_w, screen_h], 0xC010_1010, 0xD010_1010);
        }
        self.scale = render_scale(
            self.layout.render_type,
            [screen_w, screen_h],
            self.layout.size(),
        );
        let [w, h] = self.layout.size();
        self.origin = [
            ((screen_w.max(320.0) - w as f32 * self.scale) / 2.0).floor(),
            ((screen_h.max(240.0) - h as f32 * self.scale) / 2.0).floor(),
        ];
        let root = self.layout.root;
        self.render_node(host, draw, root, mouse);
    }

    fn render_node(
        &self,
        host: &dyn ClientHost,
        draw: &mut dyn DrawContext,
        id: NodeId,
        mouse: [f32; 2],
    ) {
        let node = &self.layout.nodes[id];
        if !node.visible {
            return;
        }
        let rect = self.rect(id);
        let hovered = node.enabled && contains(rect, mouse);
        if let Some(element) = &node.element {
            match &element.kind {
                Kind::Box {
                    line_width, color, ..
                } => self.border(draw, rect, *line_width, *color as u32),
                Kind::Text(attrs) => self.text(host, draw, id, attrs, hovered),
                Kind::Image(image) => self.image(draw, image, rect, None),
                Kind::Button(ButtonKind::Vanilla(attrs)) => {
                    let label = attrs.text.as_deref().unwrap_or_default();
                    let label = parsers::raw_text(label, &|key| host.translate(key));
                    let _ = draw.widget_button(rect, &Text::literal(label), node.enabled, hovered);
                }
                Kind::Button(ButtonKind::Image(button)) => {
                    let image = if !node.enabled && button.disabled.source.is_some() {
                        &button.disabled
                    } else if hovered && button.highlight.source.is_some() {
                        &button.highlight
                    } else {
                        &button.image
                    };
                    let tint = (!node.enabled).then_some(0xFF80_8080);
                    self.image(draw, image, rect, tint);
                    self.text(host, draw, id, &button.text, hovered);
                }
                _ => {}
            }
        }
        for child in &node.children {
            self.render_node(host, draw, *child, mouse);
        }
    }

    fn rect(&self, id: NodeId) -> [f32; 4] {
        let node = &self.layout.nodes[id];
        let [x, y] = self.layout.window_pos(id);
        [
            self.origin[0] + x as f32 * self.scale,
            self.origin[1] + y as f32 * self.scale,
            node.width as f32 * self.scale,
            node.height as f32 * self.scale,
        ]
    }

    fn border(&self, draw: &mut dyn DrawContext, [x, y, w, h]: [f32; 4], line: i32, color: u32) {
        let line = (line.max(0) as f32) * self.scale;
        draw.fill([x, y, w, line], color);
        draw.fill([x, y + h - line, w, line], color);
        draw.fill([x, y + line, line, (h - 2.0 * line).max(0.0)], color);
        draw.fill(
            [x + w - line, y + line, line, (h - 2.0 * line).max(0.0)],
            color,
        );
    }

    fn image(
        &self,
        draw: &mut dyn DrawContext,
        image: &ImageRef,
        dst: [f32; 4],
        tint: Option<u32>,
    ) {
        let Some(source) = &image.source else { return };
        let Some(name) = sprite_name(source) else {
            return;
        };
        let [mw, mh] = self.textures.get(source).copied().unwrap_or([0, 0]);
        let sw = if image.size[0] == 0 {
            mw
        } else {
            image.size[0]
        };
        let sh = if image.size[1] == 0 {
            mh
        } else {
            image.size[1]
        };
        if sw > 0 && sh > 0 {
            let _ = draw.sprite(
                &name,
                [
                    image.offset[0] as f32,
                    image.offset[1] as f32,
                    sw as f32,
                    sh as f32,
                ],
                dst,
                tint,
            );
        }
    }

    fn text(
        &self,
        host: &dyn ClientHost,
        draw: &mut dyn DrawContext,
        id: NodeId,
        attrs: &TextAttrs,
        hovered: bool,
    ) {
        let node = &self.layout.nodes[id];
        let Some(value) = attrs.text.as_deref() else {
            return;
        };
        let text_box = node.text_box.unwrap_or_default();
        let rect = self.rect(id);
        let at = [
            rect[0] + text_box.offset[0] as f32 * self.scale,
            rect[1] + text_box.offset[1] as f32 * self.scale,
        ];
        let max_width = (text_box.size[0].max(0) as f32 * self.scale).max(1.0);
        let raw = parsers::multiline(value, &|key| host.translate(key));
        let lines = if attrs.wrap {
            raw.iter()
                .flat_map(|line| wrap_line(draw, line, max_width))
                .collect::<Vec<_>>()
        } else {
            raw
        };
        if lines.is_empty() {
            return;
        }
        let line_height = 9.0 * self.scale;
        let spacing = attrs.linespace as f32 * self.scale;
        let height = lines.len() as f32 * line_height + (lines.len() - 1) as f32 * spacing;
        let max_height = text_box.size[1] as f32 * self.scale;
        let mut y = at[1]
            + if attrs.align.is_bottom_aligned() {
                max_height - height
            } else if attrs.align.is_vertical_centered() {
                (max_height - height) / 2.0
            } else {
                0.0
            };
        let color = argb(if !node.enabled {
            attrs.disabled_color
        } else if hovered {
            attrs.hover_color
        } else {
            attrs.color
        });
        for line in lines {
            let width = draw.text_width(&line) * self.scale;
            let x = at[0]
                + if attrs.align.is_right_aligned() {
                    max_width - width
                } else if attrs.align.is_horizontal_centered() {
                    (max_width - width) / 2.0
                } else {
                    0.0
                };
            // TODO(Port): per-glyph textScale; DrawContext currently exposes translation, not scaling.
            draw.text(&line, [x, y], color, attrs.shadow);
            y += line_height + spacing;
        }
    }

    fn click(&self, mouse: [f32; 2], button: i32) -> Option<ClickEvent> {
        if button != 0 {
            return None;
        }
        for (id, node) in self.layout.nodes.iter().enumerate().rev() {
            if !self.layout.is_visible(id) || !node.enabled {
                continue;
            }
            if matches!(
                node.element.as_ref().map(|e| &e.kind),
                Some(Kind::Button(_))
            ) && contains(self.rect(id), mouse)
            {
                return Some(ClickEvent {
                    window: self.key.clone(),
                    pane: node.id.clone(),
                    button,
                });
            }
        }
        None
    }
}

fn render_scale(kind: WindowRenderType, screen: [f32; 2], window: [i32; 2]) -> f32 {
    let full = (screen[0] / window[0].max(1) as f32).min(screen[1] / window[1].max(1) as f32);
    let vanilla = (screen[0].max(320.0) / window[0].max(1) as f32)
        .min(screen[1].max(240.0) / window[1].max(1) as f32);
    match kind {
        WindowRenderType::Vanilla | WindowRenderType::Fixed => 1.0,
        WindowRenderType::Fullscreen => full,
        WindowRenderType::FullscreenVanilla => vanilla,
        WindowRenderType::FixedVanilla => vanilla.min(1.0),
        WindowRenderType::Oversized => {
            if full < 1.0 {
                full
            } else {
                full.floor()
            }
        }
        WindowRenderType::OversizedVanilla => {
            if vanilla < 1.0 {
                vanilla
            } else {
                vanilla.floor()
            }
        }
    }
    .max(f32::EPSILON)
}

fn sprite_name(source: &str) -> Option<String> {
    let (namespace, path) = source.split_once(':')?;
    let path = path.strip_prefix("textures/").unwrap_or(path);
    let path = path.strip_suffix(".png").unwrap_or(path);
    (!path.is_empty()).then(|| format!("{namespace}:{path}"))
}

fn wrap_line(draw: &dyn DrawContext, line: &str, width: f32) -> Vec<String> {
    if line.is_empty() || draw.text_width(line) <= width {
        return vec![line.into()];
    }
    let mut lines = Vec::new();
    let mut current = String::new();
    for word in line.split_whitespace() {
        let candidate = if current.is_empty() {
            word.into()
        } else {
            format!("{current} {word}")
        };
        if !current.is_empty() && draw.text_width(&candidate) > width {
            lines.push(current);
            current = word.into();
        } else {
            current = candidate;
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines
}

fn argb(color: i32) -> u32 {
    let color = color as u32;
    if color & 0xFF00_0000 == 0 {
        color | 0xFF00_0000
    } else {
        color
    }
}

fn contains([x, y, w, h]: [f32; 4], [px, py]: [f32; 2]) -> bool {
    px >= x && py >= y && px < x + w && py < y + h
}

fn read_active() -> std::sync::RwLockReadGuard<'static, Option<Runtime>> {
    ACTIVE.read().unwrap_or_else(|e| e.into_inner())
}
fn write_active() -> std::sync::RwLockWriteGuard<'static, Option<Runtime>> {
    ACTIVE.write().unwrap_or_else(|e| e.into_inner())
}

pub(crate) fn render(host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
    if host.mod_screen() != Some(MOD_ID) {
        return;
    }
    if let Some(runtime) = write_active().as_mut() {
        runtime.render(host, &mut *event.draw, event.screen.mouse);
    }
}

pub(crate) fn click(
    host: &dyn ClientHost,
    event: &mut ScreenMouseButtonPressedPreEvent<'_>,
) -> Flow {
    if host.mod_screen() != Some(MOD_ID) {
        return Flow::Continue;
    }
    let clicked = write_active()
        .as_ref()
        .and_then(|runtime| runtime.click(event.screen.mouse, event.button));
    let Some(clicked) = clicked else {
        return Flow::Continue;
    };
    let handler = read_active().as_ref().and_then(|rt| rt.handler.clone());
    if let Some(handler) = handler {
        handler(clicked);
    }
    Flow::Cancel
}

pub(crate) fn tick(host: &mut dyn ClientHost, _: &mut ClientTickPreEvent) {
    if DEV_CLOSE.swap(false, Ordering::Relaxed) {
        close_xml(host);
    } else if host.mod_screen() != Some(MOD_ID) {
        *write_active() = None;
    }
}

/// DEVELOPMENT ONLY: F8 opens the packaged smoke window; it is not a consumer API.
pub(crate) fn dev_input(host: &mut dyn ClientHost, event: &mut InputKeyEvent<'_>) {
    if event.action != KeyAction::Press || event.key != "key.keyboard.f8" || !host.playing() {
        return;
    }
    let _ = open_xml_with_handler(host, DEV_WINDOW, |event| {
        if event.pane == "close" {
            DEV_CLOSE.store(true, Ordering::Relaxed);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn java_texture_ids_become_gui_sprites() {
        assert_eq!(
            sprite_name("blockui:textures/gui/button.png").as_deref(),
            Some("blockui:gui/button")
        );
        assert_eq!(
            sprite_name("minecraft:textures/gui/icons.png").as_deref(),
            Some("minecraft:gui/icons")
        );
        assert_eq!(sprite_name("bad"), None);
    }

    #[test]
    fn window_scaling_covers_basic_modes() {
        assert_eq!(
            render_scale(WindowRenderType::Fixed, [800.0, 600.0], [400, 300]),
            1.0
        );
        assert_eq!(
            render_scale(WindowRenderType::Fullscreen, [800.0, 600.0], [400, 300]),
            2.0
        );
        assert_eq!(
            render_scale(WindowRenderType::FixedVanilla, [200.0, 200.0], [400, 300]),
            0.8
        );
        assert_eq!(
            render_scale(WindowRenderType::Oversized, [1000.0, 800.0], [400, 300]),
            2.0
        );
    }
}
