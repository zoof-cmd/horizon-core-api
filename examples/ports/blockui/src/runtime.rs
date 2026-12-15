//! Client runtime for XML windows. Parsing and layout stay in the vendored `blockui` crate;
//! this module only loads pack resources, draws the basic controls and routes their clicks.

use std::collections::BTreeMap;
use std::fmt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock, RwLock};

use blockui::elements::{ButtonKind, ImageRef, Kind, TextAttrs, WindowRenderType};
use blockui::layout::{Layout, NodeId};
use blockui::{PaneParams, Resources, layout_window, parsers};
use mod_api::client::widgets::{TextField, WidgetId, Widgets};
use mod_api::{
    ClientHost, ClientTickPreEvent, DrawContext, Flow, Identifier, InputKeyEvent, KeyAction,
    PackType, ScreenCharTypedPreEvent, ScreenKeyPressedPreEvent, ScreenMouseButtonPressedPreEvent,
    ScreenMouseButtonReleasedPreEvent, ScreenMouseDraggedPreEvent, ScreenRenderPostEvent, Text,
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
    let mut active = write_active();
    let Some(rt) = active.as_mut() else {
        return false;
    };
    if !rt.layout.set_visible(id, visible) {
        return false;
    }
    for (&node, &widget) in &rt.fields {
        if let Some(field) = rt.widgets.text_field_mut(widget) {
            field.active = rt.layout.is_visible(node) && rt.layout.nodes[node].enabled;
        }
    }
    true
}

/// Replaces a text pane's displayed text with a literal value.
pub fn set_text(id: &str, value: &str) -> bool {
    {
        let mut active = write_active();
        let Some(rt) = active.as_mut() else {
            return false;
        };
        let Some(node) = rt.layout.find(id) else {
            return false;
        };
        if let Some(&widget) = rt.fields.get(&node) {
            if let Some(field) = rt.widgets.text_field_mut(widget) {
                field.set_value(value);
                return true;
            }
        }
    }
    set_text_component(id, Text::literal(value))
}

/// Replaces a text pane's displayed text with a translated or styled component.
pub fn set_text_component(id: &str, value: Text) -> bool {
    let mut active = write_active();
    let Some(rt) = active.as_mut() else {
        return false;
    };
    let Some(mut node) = rt.layout.find(id) else {
        return false;
    };
    if matches!(rt.layout.nodes[node].element.as_ref().map(|e| &e.kind), Some(Kind::DropDown { .. })) {
        let Some(button) = rt.layout.nodes[node].button else { return false };
        node = button;
    }
    if rt.fields.contains_key(&node) {
        // Input fields contain plain strings; resolving a component needs a client host.
        return false;
    }
    if !matches!(
        rt.layout.nodes[node].element.as_ref().map(|e| &e.kind),
        Some(Kind::Text(_) | Kind::Button(_))
    ) {
        return false;
    }
    rt.text_overrides.insert(node, value);
    true
}

/// Replace a dropdown's choices and select one. A dropdown emits its own pane id
/// when the user selects an entry; query it with `dropdown_selected`.
pub fn set_dropdown_options(id: &str, options: Vec<String>, selected: usize) -> bool {
    let mut active = write_active();
    let Some(rt) = active.as_mut() else { return false };
    let Some(node) = rt.layout.find(id) else { return false };
    let Some(button) = rt.layout.nodes[node].button else { return false };
    if !matches!(rt.layout.nodes[node].element.as_ref().map(|e| &e.kind), Some(Kind::DropDown { .. }))
        || options.is_empty() || selected >= options.len() {
        return false;
    }
    rt.text_overrides.insert(button, Text::literal(options[selected].clone()));
    rt.dropdowns.insert(node, DropdownState { options, selected, page: selected / 8, open: false });
    true
}

pub fn dropdown_selected(id: &str) -> Option<usize> {
    let active = read_active();
    let rt = active.as_ref()?;
    let node = rt.layout.find(id)?;
    Some(rt.dropdowns.get(&node)?.selected)
}

/// Refresh a scrolling list from row-local text values keyed by pane id.
#[derive(Default)]
pub struct ListRow {
    pub text: BTreeMap<String, Text>,
    pub items: BTreeMap<String, String>,
}

pub trait ListDataProvider {
    fn element_count(&self) -> usize;
    fn update_element(&self, index: usize, row: &mut ListRow);
}

pub fn set_list_data_provider(id: &str, provider: &dyn ListDataProvider) -> bool {
    let count = provider.element_count();
    if count > 4096 { return false; }
    let rows = (0..count).map(|index| {
        let mut row = ListRow::default();
        provider.update_element(index, &mut row);
        row
    }).collect();
    set_list_rows(id, rows)
}

pub fn set_list_rows(id: &str, rows: Vec<ListRow>) -> bool {
    if rows.len() > 4096 { return false; }
    let mut active = write_active();
    let Some(rt) = active.as_mut() else { return false };
    let Some(list) = rt.layout.find(id) else { return false };
    let resources = Resources { guis: &rt.guis, texture_size: &|_| None };
    let Ok(panes) = rt.layout.refresh_list(list, rows.len(), &resources) else { return false };
    if let Some(container) = rt.layout.nodes[list].container {
        rt.layout.nodes[container].y = 0;
    }
    for (pane, values) in panes.into_iter().zip(rows) {
        let mut pending = vec![pane];
        while let Some(node) = pending.pop() {
            pending.extend(rt.layout.nodes[node].children.iter().copied());
            rt.text_overrides.remove(&node);
            rt.item_overrides.remove(&node);
        }
        for (name, text) in values.text {
            if let Some(node) = find_in_row(&rt.layout, pane, &name) {
                if matches!(rt.layout.nodes[node].element.as_ref().map(|e| &e.kind), Some(Kind::Text(_) | Kind::Button(_))) {
                    rt.text_overrides.insert(node, text);
                }
            }
        }
        for (name, item) in values.items {
            if let Some(node) = find_in_row(&rt.layout, pane, &name) {
                rt.item_overrides.insert(node, item);
            }
        }
    }
    true
}

fn find_in_row(layout: &Layout, node: NodeId, name: &str) -> Option<NodeId> {
    if layout.nodes[node].id == name { return Some(node); }
    layout.nodes[node].children.iter().find_map(|&child| find_in_row(layout, child, name))
}

/// Returns the current value of an input pane.
pub fn input_text(id: &str) -> Option<String> {
    let active = read_active();
    let rt = active.as_ref()?;
    let node = rt.layout.find(id)?;
    let field = rt.widgets.text_field(*rt.fields.get(&node)?)?;
    Some(field.value().to_owned())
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
    let runtime = Runtime::new(host, key, layout, guis, handler);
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
    guis: BTreeMap<String, PaneParams>,
    textures: BTreeMap<String, [i32; 2]>,
    text_overrides: BTreeMap<NodeId, Text>,
    item_overrides: BTreeMap<NodeId, String>,
    dropdowns: BTreeMap<NodeId, DropdownState>,
    widgets: Widgets,
    fields: BTreeMap<NodeId, WidgetId>,
    handler: Option<Arc<dyn Fn(ClickEvent) + Send + Sync>>,
    origin: [f32; 2],
    scale: f32,
}

struct DropdownState {
    options: Vec<String>,
    selected: usize,
    page: usize,
    open: bool,
}

impl Runtime {
    fn new(
        host: &dyn ClientHost,
        key: &str,
        layout: Layout,
        guis: BTreeMap<String, PaneParams>,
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
        let (widgets, fields) = input_widgets(&layout);
        Self {
            key: key.into(),
            layout,
            guis,
            textures,
            text_overrides: BTreeMap::new(),
            item_overrides: BTreeMap::new(),
            dropdowns: BTreeMap::new(),
            widgets,
            fields,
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
        for (&id, dropdown) in &self.dropdowns {
            if !dropdown.open || !self.layout.is_visible(id) { continue; }
            let rect = self.rect(id);
            let row_height = rect[3].max(15.0 * self.scale);
            let start = dropdown.page * 8;
            for (row, option) in dropdown.options.iter().skip(start).take(8).enumerate() {
                let row_rect = [rect[0], rect[1] + row_height * (row + 1) as f32, rect[2], row_height];
                let _ = draw.widget_button(row_rect, &Text::literal(option.clone()), true, contains(row_rect, mouse));
            }
            if dropdown.options.len() > 8 {
                let count = (dropdown.options.len() - start).min(8);
                let row_rect = [rect[0], rect[1] + row_height * (count + 1) as f32, rect[2], row_height];
                let _ = draw.widget_button(row_rect, &Text::literal("◀ / ▶"), true, contains(row_rect, mouse));
            }
        }
        for (&id, &widget) in &self.fields {
            let visible = self.layout.is_visible(id);
            let rect = if visible {
                self.rect(id)
            } else {
                [-10000.0, -10000.0, 0.0, 0.0]
            };
            if let Some(field) = self.widgets.text_field_mut(widget) {
                field.rect = rect;
                field.active = visible && self.layout.nodes[id].enabled;
            }
        }
        let _ = self.widgets.draw(draw, host, mouse);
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
                Kind::ItemIcon { .. } => {
                    if let Some(key) = self.item_overrides.get(&id)
                        .and_then(|name| Identifier::parse(name).ok())
                        .and_then(|item| host.item_key(&item)) {
                        draw.item(key, [rect[0], rect[1]], rect[2].min(rect[3]));
                    }
                }
                Kind::Button(ButtonKind::Vanilla(attrs)) => {
                    let label = self.text_overrides.get(&id).cloned().unwrap_or_else(|| {
                        let label = attrs.text.as_deref().unwrap_or_default();
                        Text::literal(parsers::raw_text(label, &|key| host.translate(key)))
                    });
                    let _ = draw.widget_button(rect, &label, node.enabled, hovered);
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
        let clip = node.class == blockui::layout::Class::ScrollingList && draw.push_clip(rect).is_ok();
        for child in &node.children {
            self.render_node(host, draw, *child, mouse);
        }
        if clip {
            let _ = draw.pop_clip();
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
        if let Some(value) = self.text_overrides.get(&id) {
            self.component_text(host, draw, id, attrs, hovered, value);
            return;
        }
        let Some(value) = attrs.text.as_deref() else {
            return;
        };
        let raw = parsers::multiline(value, &|key| host.translate(key));
        self.component_text(
            host,
            draw,
            id,
            attrs,
            hovered,
            &Text::literal(raw.join("\n")),
        );
    }

    fn component_text(
        &self,
        host: &dyn ClientHost,
        draw: &mut dyn DrawContext,
        id: NodeId,
        attrs: &TextAttrs,
        hovered: bool,
        value: &Text,
    ) {
        use mod_api::client::hud_layout::PoseOp;
        let node = &self.layout.nodes[id];
        let box_ = node.text_box.unwrap_or_default();
        let rect = self.rect(id);
        let scale = self.scale * attrs.scale as f32;
        if !scale.is_finite() || scale <= 0.0 {
            return;
        }
        let width = (box_.size[0] as f32 * self.scale / scale).max(1.0);
        let max_width = if attrs.wrap { width as i32 } else { i32::MAX };
        let Ok(lines) = host.text_split(value, max_width) else {
            return;
        };
        let line_height = 9.0 * scale;
        let spacing = attrs.linespace as f32 * scale;
        let height =
            lines.len() as f32 * line_height + lines.len().saturating_sub(1) as f32 * spacing;
        let available_height = box_.size[1] as f32 * self.scale;
        let mut y = rect[1]
            + box_.offset[1] as f32 * self.scale
            + if attrs.align.is_bottom_aligned() {
                available_height - height
            } else if attrs.align.is_vertical_centered() {
                (available_height - height) / 2.0
            } else {
                0.0
            };
        let left = rect[0] + box_.offset[0] as f32 * self.scale;
        let available_width = box_.size[0] as f32 * self.scale;
        let color = argb(if !node.enabled {
            attrs.disabled_color
        } else if hovered {
            attrs.hover_color
        } else {
            attrs.color
        });
        for line in lines {
            let width = host.text_width(&line).unwrap_or(0) as f32 * scale;
            let x = left
                + if attrs.align.is_right_aligned() {
                    available_width - width
                } else if attrs.align.is_horizontal_centered() {
                    (available_width - width) / 2.0
                } else {
                    0.0
                };
            let _ = draw.gui_paint(&[
                mod_api::GuiDraw::Push(vec![PoseOp::Translate(x, y), PoseOp::Scale(scale, scale)]),
                mod_api::GuiDraw::Text {
                    text: line,
                    x: 0,
                    y: 0,
                    color,
                    shadow: attrs.shadow,
                },
                mod_api::GuiDraw::Pop,
            ]);
            y += line_height + spacing;
        }
    }

    fn click(&mut self, mouse: [f32; 2], button: i32) -> Option<ClickEvent> {
        if button != 0 {
            return None;
        }
        let open = self.dropdowns.iter().find_map(|(&id, state)| state.open.then_some(id));
        if let Some(id) = open {
            let rect = self.rect(id);
            let h = rect[3].max(15.0 * self.scale);
            let state = self.dropdowns.get_mut(&id)?;
            let start = state.page * 8;
            let count = (state.options.len() - start).min(8);
            for row in 0..count {
                if contains([rect[0], rect[1] + h * (row + 1) as f32, rect[2], h], mouse) {
                    state.selected = start + row;
                    state.open = false;
                    let button_node = self.layout.nodes[id].button?;
                    self.text_overrides.insert(button_node, Text::literal(state.options[state.selected].clone()));
                    return Some(ClickEvent { window: self.key.clone(), pane: self.layout.nodes[id].id.clone(), button });
                }
            }
            let nav = [rect[0], rect[1] + h * (count + 1) as f32, rect[2], h];
            if state.options.len() > 8 && contains(nav, mouse) {
                let pages = (state.options.len() + 7) / 8;
                state.page = if mouse[0] < rect[0] + rect[2] / 2.0 {
                    (state.page + pages - 1) % pages
                } else { (state.page + 1) % pages };
                return Some(ClickEvent { window: self.key.clone(), pane: String::new(), button });
            }
            state.open = false;
            return Some(ClickEvent { window: self.key.clone(), pane: String::new(), button });
        }
        for (&id, state) in &self.dropdowns {
            if self.layout.is_visible(id) && self.layout.nodes[id].enabled && contains(self.rect(id), mouse) {
                let _ = state;
                self.dropdowns.get_mut(&id)?.open = true;
                return Some(ClickEvent { window: self.key.clone(), pane: String::new(), button });
            }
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

    fn scroll_list(&mut self, mouse: [f32; 2], amount: f64) -> bool {
        if !amount.is_finite() || amount == 0.0 { return false; }
        let Some(list) = self.layout.nodes.iter().enumerate().rev().find_map(|(id, node)| {
            (node.class == blockui::layout::Class::ScrollingList && self.layout.is_visible(id) && contains(self.rect(id), mouse)).then_some(id)
        }) else { return false };
        let Some(container) = self.layout.nodes[list].container else { return false };
        let max = (self.layout.nodes[container].content[1] - self.layout.nodes[list].interior_height()).max(0);
        let offset = -self.layout.nodes[container].y;
        let next = (offset as f64 - amount * 20.0).round().clamp(0.0, max as f64) as i32;
        self.layout.nodes[container].y = -next;
        true
    }
}

fn input_widgets(layout: &Layout) -> (Widgets, BTreeMap<NodeId, WidgetId>) {
    let mut widgets = Widgets::new();
    let mut fields = BTreeMap::new();
    for (id, node) in layout.nodes.iter().enumerate() {
        if let Some(Kind::Input {
            max_length,
            color,
            text,
            background,
            ..
        }) = node.element.as_ref().map(|element| &element.kind)
        {
            let mut field = TextField::new([0.0; 4], (*max_length).max(0) as usize);
            field.bordered = *background;
            field.text_color = argb(*color);
            field.set_value(text);
            fields.insert(id, widgets.add_text_field(field));
        }
    }
    (widgets, fields)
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
    let handled = write_active().as_mut().is_some_and(|runtime| {
        runtime
            .widgets
            .mouse_pressed(host, event.screen.mouse, event.button, event.modifiers)
            .handled()
    });
    if handled {
        return Flow::Cancel;
    }
    let clicked = write_active()
        .as_mut()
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

pub(crate) fn mouse_released(
    host: &dyn ClientHost,
    event: &mut ScreenMouseButtonReleasedPreEvent<'_>,
) -> Flow {
    widget_input(host, |widgets| {
        widgets.mouse_released(event.button).handled()
    })
}

pub(crate) fn mouse_dragged(
    host: &dyn ClientHost,
    event: &mut ScreenMouseDraggedPreEvent<'_>,
) -> Flow {
    widget_input(host, |widgets| {
        widgets
            .mouse_dragged(host, event.screen.mouse, event.button)
            .handled()
    })
}

pub(crate) fn mouse_scrolled(host: &dyn ClientHost, event: &mut mod_api::ScreenMouseScrolledPreEvent<'_>) -> Flow {
    if host.mod_screen() != Some(MOD_ID) { return Flow::Continue; }
    if write_active().as_mut().is_some_and(|rt| rt.scroll_list(event.screen.mouse, event.scroll[1])) {
        Flow::Cancel
    } else {
        Flow::Continue
    }
}

pub(crate) fn key_pressed(host: &dyn ClientHost, event: &mut ScreenKeyPressedPreEvent<'_>) -> Flow {
    if host.mod_screen() != Some(MOD_ID) {
        return Flow::Continue;
    }
    let mut active = write_active();
    let Some(rt) = active.as_mut() else {
        return Flow::Continue;
    };
    if event.key == "key.keyboard.tab" {
        if let Some(focused) = rt.widgets.focused() {
            if let Some((&node, _)) = rt.fields.iter().find(|(_, widget)| **widget == focused) {
                let next = match rt.layout.nodes[node].element.as_ref().map(|e| &e.kind) {
                    Some(Kind::Input { tab, .. }) => tab.as_deref(),
                    _ => None,
                };
                if let Some(next) = next
                    .and_then(|id| rt.layout.find(id))
                    .and_then(|id| rt.fields.get(&id).copied())
                {
                    rt.widgets.set_focus(host, Some(next));
                    if rt.widgets.focused() == Some(next)
                        && let Some(field) = rt.widgets.text_field_mut(next)
                    {
                        field.edit.move_cursor_to_end(false);
                    }
                }
                return Flow::Cancel;
            }
        }
        // BlockUI's TextField consumes Tab but does not automatically select the first field.
        return Flow::Continue;
    }
    if let Some(id) = rt.widgets.focused()
        && let Some(field) = rt.widgets.text_field_mut(id)
        && field.active
    {
        let shift = event.modifiers & 1 != 0;
        let control = event.modifiers & 2 != 0;
        if control && event.key == "key.keyboard.a" {
            let end = field.edit.value.chars().count();
            field.edit.set_cursor(end, false);
            field.edit.set_cursor(0, true);
            return Flow::Cancel;
        }
        if !shift && !control && matches!(event.key, "key.keyboard.left" | "key.keyboard.right") {
            let a = field.edit.cursor;
            let b = field.edit.highlight;
            let position = if event.key == "key.keyboard.left" {
                a.min(b).saturating_sub(1)
            } else {
                a.max(b).saturating_add(1)
            };
            field.edit.set_cursor(position, false);
            return Flow::Cancel;
        }
    }
    if rt
        .widgets
        .key_pressed(host, event.key, event.modifiers)
        .handled()
    {
        Flow::Cancel
    } else {
        Flow::Continue
    }
}

pub(crate) fn char_typed(host: &dyn ClientHost, event: &mut ScreenCharTypedPreEvent<'_>) -> Flow {
    widget_input(host, |widgets| widgets.char_typed(host, event.c).handled())
}

fn widget_input(host: &dyn ClientHost, input: impl FnOnce(&mut Widgets) -> bool) -> Flow {
    if host.mod_screen() != Some(MOD_ID) {
        return Flow::Continue;
    }
    if write_active()
        .as_mut()
        .is_some_and(|rt| input(&mut rt.widgets))
    {
        Flow::Cancel
    } else {
        Flow::Continue
    }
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
    fn xml_input_initializes_the_editable_field_and_length_limit() {
        let xml = r#"<window><input id="name" maxlength="3" textContent="hello"/></window>"#;
        let guis = BTreeMap::from([("test:gui/w.xml".to_owned(), PaneParams::parse(xml).unwrap())]);
        let resources = Resources {
            guis: &guis,
            texture_size: &|_| None,
        };
        let layout = layout_window("test:gui/w.xml", &resources).unwrap();
        let (mut widgets, fields) = input_widgets(&layout);
        let field = widgets
            .text_field_mut(fields[&layout.find("name").unwrap()])
            .unwrap();
        field.set_value("abcd");
        assert_eq!(field.value(), "abc");
    }

    #[test]
    fn text_and_visibility_can_be_changed_by_id() {
        let xml = r#"<window><text id="label"/><input id="name" maxlength="3"/></window>"#;
        let guis = BTreeMap::from([("test:gui/w.xml".to_owned(), PaneParams::parse(xml).unwrap())]);
        let resources = Resources {
            guis: &guis,
            texture_size: &|_| None,
        };
        let layout = layout_window("test:gui/w.xml", &resources).unwrap();
        let (widgets, fields) = input_widgets(&layout);
        *write_active() = Some(Runtime {
            key: "test:gui/w.xml".into(),
            layout,
            guis: BTreeMap::new(),
            textures: BTreeMap::new(),
            text_overrides: BTreeMap::new(),
            item_overrides: BTreeMap::new(),
            dropdowns: BTreeMap::new(),
            widgets,
            fields,
            handler: None,
            origin: [0.0; 2],
            scale: 1.0,
        });
        assert!(set_text("label", "$(literal)"));
        assert!(set_text("name", "abcd"));
        assert_eq!(input_text("name").as_deref(), Some("abc"));
        assert!(set_visible("label", false));
        assert!(!set_text("missing", "x"));
        let active = read_active();
        let rt = active.as_ref().unwrap();
        let node = rt.layout.find("label").unwrap();
        assert_eq!(rt.text_overrides[&node], Text::literal("$(literal)"));
        assert!(!rt.layout.is_visible(node));
        drop(active);
        *write_active() = None;
    }

    #[test]
    fn dropdown_click_selects_a_real_option() {
        let xml = r#"<window><dropdown id="worker" size="120 15" pos="0 0"><view/></dropdown></window>"#;
        let guis = BTreeMap::from([("test:gui/w.xml".to_owned(), PaneParams::parse(xml).unwrap())]);
        let resources = Resources { guis: &guis, texture_size: &|_| None };
        let layout = layout_window("test:gui/w.xml", &resources).unwrap();
        let (widgets, fields) = input_widgets(&layout);
        let mut rt = Runtime {
            key: "test:gui/w.xml".into(), layout, guis: BTreeMap::new(), textures: BTreeMap::new(),
            text_overrides: BTreeMap::new(), item_overrides: BTreeMap::new(), dropdowns: BTreeMap::new(),
            widgets, fields, handler: None, origin: [0.0; 2], scale: 1.0,
        };
        let id = rt.layout.find("worker").unwrap();
        rt.dropdowns.insert(id, DropdownState {
            options: vec!["Automatic".into(), "Ada".into()], selected: 0, page: 0, open: false,
        });
        let rect = rt.rect(id);
        assert!(rt.click([rect[0] + 1.0, rect[1] + 1.0], 0).is_some());
        let event = rt.click([rect[0] + 1.0, rect[1] + rect[3] * 2.0 + 1.0], 0).unwrap();
        assert_eq!(event.pane, "worker");
        assert_eq!(rt.dropdowns[&id].selected, 1);
        assert!(!rt.dropdowns[&id].open);
    }

    #[test]
    fn list_rows_have_independent_named_text_panes() {
        let xml = r#"<window><list id="resources" size="100 80"><box size="100% 20"><text id="name"/></box></list></window>"#;
        let guis = BTreeMap::from([("test:gui/w.xml".to_owned(), PaneParams::parse(xml).unwrap())]);
        let resources = Resources { guis: &guis, texture_size: &|_| None };
        let mut layout = layout_window("test:gui/w.xml", &resources).unwrap();
        let list = layout.find("resources").unwrap();
        let rows = layout.refresh_list(list, 2, &resources).unwrap();
        let a = find_in_row(&layout, rows[0], "name").unwrap();
        let b = find_in_row(&layout, rows[1], "name").unwrap();
        assert_ne!(a, b);
        assert_eq!(layout.nodes[a].id, "name");
        assert_eq!(layout.nodes[b].id, "name");
    }

    #[test]
    fn list_scrolling_is_clamped_to_content() {
        let xml = r#"<window><list id="resources" size="100 40"><box size="100% 20"><text id="name"/></box></list></window>"#;
        let guis = BTreeMap::from([("test:gui/w.xml".to_owned(), PaneParams::parse(xml).unwrap())]);
        let resources = Resources { guis: &guis, texture_size: &|_| None };
        let mut layout = layout_window("test:gui/w.xml", &resources).unwrap();
        let list = layout.find("resources").unwrap();
        layout.refresh_list(list, 5, &resources).unwrap();
        let container = layout.nodes[list].container.unwrap();
        let (widgets, fields) = input_widgets(&layout);
        let mut rt = Runtime {
            key: "test:gui/w.xml".into(), layout, guis, textures: BTreeMap::new(),
            text_overrides: BTreeMap::new(), item_overrides: BTreeMap::new(), dropdowns: BTreeMap::new(),
            widgets, fields, handler: None, origin: [0.0; 2], scale: 1.0,
        };
        let rect = rt.rect(list);
        assert!(rt.scroll_list([rect[0] + 1.0, rect[1] + 1.0], -100.0));
        assert_eq!(rt.layout.nodes[container].y, -60);
        assert!(rt.scroll_list([rect[0] + 1.0, rect[1] + 1.0], 100.0));
        assert_eq!(rt.layout.nodes[container].y, 0);
    }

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
