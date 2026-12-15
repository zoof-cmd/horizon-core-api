//! The laid-out pane tree: sizes and positions as BlockUI computes them while it builds a window
//! (`Loader.createFromPaneParams`, `Pane.putInside`, `View.adjustChild`/`setSize` and their
//! overrides in groups, scrolling views, switch views, drop-down lists and zoom views).
//!
//! The order of the calls is Java's, including its quirks: a scrolling group places its own
//! container and scrollbar with the group rule while it is being set up, a drop-down list builds
//! its button and list from its own attributes, and a pane's `pos` in percent is taken of the
//! parent's position.

use std::collections::BTreeMap;

use crate::elements::{ButtonKind, Element, Kind, build_node};
use crate::parsers::Alignment;
use crate::{Error, PaneParams};

pub type NodeId = usize;

const SCROLLBAR_WIDTH: i32 = 8;
const DEFAULT_BUTTON_WIDTH: i32 = 200;
const DEFAULT_BUTTON_HEIGHT: i32 = 20;
const TEXTURE_INNER_U_OFFSET: i32 = 2;
const TEXTURE_INNER_V_OFFSET: i32 = 2;
const TEXTURE_INNER_U_WIDTH: i32 = 196;
const TEXTURE_INNER_V_HEIGHT: i32 = 15;
pub const DEFAULT_WINDOW_WIDTH: i32 = 420;
pub const DEFAULT_WINDOW_HEIGHT: i32 = 240;

/// The Java class a node behaves as.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    Window,
    View,
    Group,
    ScrollingGroup,
    ScrollingList,
    ScrollingContainer,
    ScrollingListContainer,
    Scrollbar,
    Text,
    Gradient,
    ButtonImage,
    ButtonVanilla,
    /// Inputs, images, icons: plain panes.
    Pane,
    Image,
    Switch,
    DropDown,
    Overlay,
    ZoomDrag,
}

impl Class {
    fn is_view(self) -> bool {
        !matches!(
            self,
            Class::Scrollbar
                | Class::Text
                | Class::Gradient
                | Class::ButtonImage
                | Class::ButtonVanilla
                | Class::Pane
                | Class::Image
        )
    }
}

/// A text element's text box (`textOffsetX/Y`, `textWidth/Height`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TextBox {
    pub offset: [i32; 2],
    pub size: [i32; 2],
}

/// One pane.
#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub class: Class,
    /// The XML element's attributes (`None` for panes the views make themselves).
    pub element: Option<Element>,
    pub id: String,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub align: Alignment,
    pub padding: i32,
    pub visible: bool,
    pub enabled: bool,
    pub parent: Option<NodeId>,
    pub children: Vec<NodeId>,
    pub text_box: Option<TextBox>,
    /// Scrolling containers and zoom views: the content size (`contentWidth`, `contentHeight`).
    pub content: [i32; 2],
    /// Scrolling views: their container and scrollbar.
    pub container: Option<NodeId>,
    pub scrollbar: Option<NodeId>,
    /// Scrollbars: `scrollbarOffset`.
    pub scroll_offset: [i32; 2],
    /// Groups: `spacing`; scrolling groups and lists: `childspacing`.
    pub spacing: i32,
    /// Lists: `maxHeight` and the row template.
    pub max_height: i32,
    pub template: Option<PaneParams>,
    /// Drop-down lists: the button and the overlay holding the list (shown when opened).
    pub button: Option<NodeId>,
    pub overlay: Option<NodeId>,
    pub list: Option<NodeId>,
    /// Switch views: the shown child; drop-downs: their size (`dropDownSize`).
    pub current: Option<NodeId>,
    pub drop_size: [i32; 2],
}

impl Node {
    fn new(class: Class) -> Self {
        Self {
            class,
            element: None,
            id: String::new(),
            x: 0,
            y: 0,
            width: 0,
            height: 0,
            align: Alignment::TopLeft,
            padding: 0,
            visible: true,
            enabled: true,
            parent: None,
            children: Vec::new(),
            text_box: None,
            content: [0, 0],
            container: None,
            scrollbar: None,
            scroll_offset: [0, 0],
            spacing: 0,
            max_height: 0,
            template: None,
            button: None,
            overlay: None,
            list: None,
            current: None,
            drop_size: [0, 0],
        }
    }

    pub fn interior_width(&self) -> i32 {
        self.width - self.padding * 2
    }

    pub fn interior_height(&self) -> i32 {
        self.height - self.padding * 2
    }
}

/// A laid-out window.
#[derive(Debug, Clone, PartialEq)]
pub struct Layout {
    pub nodes: Vec<Node>,
    pub root: NodeId,
    /// Window parameters (`loadParams`).
    pub lightbox: bool,
    pub pause: bool,
    pub render_type: crate::elements::WindowRenderType,
}

/// Looks things up while laying out.
pub struct Resources<'a> {
    /// All window files by key (`ns:gui/…xml`), for `layout` and `inherit`.
    pub guis: &'a BTreeMap<String, PaneParams>,
    /// Texture sizes, to check image regions like Java does; `None` skips the check.
    pub texture_size: &'a dyn Fn(&str) -> Option<[i32; 2]>,
}

struct Builder<'a> {
    nodes: Vec<Node>,
    res: &'a Resources<'a>,
    lightbox: bool,
    pause: bool,
    render_type: crate::elements::WindowRenderType,
    depth: usize,
}

/// Lays out a window file (`new BOWindow(resource)`).
pub fn layout_window(key: &str, res: &Resources) -> Result<Layout, Error> {
    let params = res
        .guis
        .get(key)
        .ok_or_else(|| Error::Value(format!("gui {key} not found")))?;
    let mut b = Builder {
        nodes: Vec::new(),
        res,
        lightbox: false,
        pause: false,
        render_type: Default::default(),
        depth: 0,
    };
    let mut w = Node::new(Class::Window);
    w.width = DEFAULT_WINDOW_WIDTH;
    w.height = DEFAULT_WINDOW_HEIGHT;
    let root = b.push(w);
    b.create_from_params(params, root)?;
    Ok(Layout {
        nodes: b.nodes,
        root,
        lightbox: b.lightbox,
        pause: b.pause,
        render_type: b.render_type,
    })
}

impl Builder<'_> {
    fn push(&mut self, n: Node) -> NodeId {
        self.nodes.push(n);
        self.nodes.len() - 1
    }

    fn include(&mut self, key: &str, parent: NodeId) -> Result<(), Error> {
        self.depth += 1;
        if self.depth > 32 {
            return Err(Error::Value(format!("{key}: layouts include each other")));
        }
        let params = self
            .res
            .guis
            .get(key)
            .ok_or_else(|| Error::Value(format!("gui {key} not found")))?;
        let r = self.create_from_params(params, parent);
        self.depth -= 1;
        r
    }

    /// `Loader.createFromPaneParams(params, parent)`.
    fn create_from_params(&mut self, params: &PaneParams, parent: NodeId) -> Result<(), Error> {
        if params.tag.eq_ignore_ascii_case("layout") {
            if let Some(v) = params.get("source") {
                let r = crate::parsers::resource(v)?;
                if !r.ends_with(':') {
                    self.include(&r, parent)?;
                }
            }
            return Ok(());
        }
        if params.tag == "window" {
            if self.nodes[parent].class == Class::Window {
                self.load_window_params(params, parent)?;
            }
            return self.parse_children(parent, params);
        }
        let element = build_node(params)?;
        let class = match &element.kind {
            Kind::Unknown(_) => return Ok(()),
            k => class_of(k),
        };
        let id = self.construct(class, element, params, parent)?;
        self.put_inside(id, parent)?;
        self.parse_children(id, params)
    }

    /// `BOWindow.loadParams`.
    fn load_window_params(&mut self, params: &PaneParams, w: NodeId) -> Result<(), Error> {
        if let Some(v) = params.get("inherit") {
            let r = crate::parsers::resource(v)?;
            if !r.ends_with(':') {
                self.include(&r, w)?;
            }
        }
        let Element { kind, .. } = crate::elements::build_window(&PaneParams {
            children: Vec::new(),
            ..params.clone()
        })?;
        if let Kind::Window {
            size,
            lightbox,
            pause,
            render_type,
            ..
        } = kind
        {
            if params.has("size") {
                self.nodes[w].width = size[0];
                self.nodes[w].height = size[1];
            }
            if params.has("lightbox") {
                self.lightbox = lightbox;
            }
            if params.has("pause") {
                self.pause = pause;
            }
            if params.has("type") {
                self.render_type = render_type;
            }
        }
        Ok(())
    }

    /// The pane's constructor (`Pane(params)` and the subclass), resolving sizes against
    /// `params_view` (the parent the params were created for).
    fn construct(
        &mut self,
        class: Class,
        element: Element,
        params: &PaneParams,
        params_view: NodeId,
    ) -> Result<NodeId, Error> {
        let pv = &self.nodes[params_view];
        let (pw, ph, px, py, pwidth, pheight) = (
            pv.interior_width(),
            pv.interior_height(),
            pv.x,
            pv.y,
            pv.width,
            pv.height,
        );
        let mut n = Node::new(class);
        let a = &element.attrs;
        n.id = a.id.clone();
        if let Some([w, h]) = a.size {
            n.width = w.resolve(pw);
            n.height = h.resolve(ph);
        }
        if let Some([x, y]) = a.pos {
            n.x = x.resolve(px);
            n.y = y.resolve(py);
        }
        n.align = a.align;
        n.visible = a.visible;
        n.enabled = a.enabled;
        if class.is_view() && class != Class::Window {
            if n.width == 0 {
                n.width = pwidth - n.x;
            }
            if n.height == 0 {
                n.height = pheight - n.y;
            }
        }
        match &element.kind {
            Kind::View { padding }
            | Kind::Group { padding, .. }
            | Kind::ScrollGroup { padding, .. }
            | Kind::Box { padding, .. }
            | Kind::Switch { padding, .. }
            | Kind::DropDown { padding, .. }
            | Kind::Overlay { padding }
            | Kind::ZoomDrag { padding, .. } => n.padding = *padding,
            Kind::List(l) => n.padding = l.padding,
            _ => {}
        }
        if let Kind::Group { spacing, .. } = element.kind {
            n.spacing = spacing;
        }
        // `AbstractTextElement`'s field initializers run after `Pane(params)`.
        if matches!(
            class,
            Class::Text | Class::Gradient | Class::ButtonImage | Class::ButtonVanilla
        ) {
            n.text_box = Some(TextBox {
                offset: [0, 0],
                size: [n.width, n.height],
            });
        }
        let kind = element.kind.clone();
        n.element = Some(element);
        let id = self.push(n);
        match &kind {
            Kind::ScrollGroup {
                child_spacing,
                scrollbar_offset,
                ..
            } => {
                self.scrolling_setup(id, *scrollbar_offset)?;
                // The field initializer runs after `ScrollingView` set up the container.
                self.nodes[id].spacing = *child_spacing;
            }
            Kind::List(l) => {
                self.scrolling_setup(id, l.scrollbar_offset)?;
                self.nodes[id].spacing = l.child_spacing;
                self.nodes[id].max_height = self.nodes[id].height;
            }
            Kind::Button(ButtonKind::Vanilla(_)) => {
                let n = &mut self.nodes[id];
                if n.width == 0 {
                    n.width = DEFAULT_BUTTON_WIDTH;
                }
                if n.height == 0 {
                    n.height = DEFAULT_BUTTON_HEIGHT;
                }
                self.recalc_vanilla_text_box(id);
            }
            Kind::Button(ButtonKind::Image(b))
            | Kind::Toggle { button: b, .. }
            | Kind::CheckBox { button: b, .. } => {
                let tb = self.nodes[id].text_box.as_mut().expect("text pane");
                tb.offset = b.text_offset;
                if let Some(s) = b.text_box {
                    tb.size = s;
                }
            }
            Kind::Image(img) => {
                if let Some(src) = &img.source {
                    self.check_blit(id, src, img.offset, img.size)?;
                }
            }
            Kind::DropDown {
                drop_size,
                max_content_height,
                ..
            } => {
                let (w, h) = (self.nodes[id].width, self.nodes[id].height);
                self.nodes[id].drop_size = drop_size.unwrap_or([w, h]);
                // `Button.construct(params)` and `new ScrollingList(params)` read the drop-down's
                // own attributes, for the drop-down's parent.
                let be = build_node(&PaneParams {
                    tag: "button".into(),
                    ..params.clone()
                })?;
                let bclass = class_of(&be.kind);
                let button = self.construct(bclass, be, params, params_view)?;
                self.set_position(button, 0, 0);
                self.put_inside(button, id)?;
                let mut overlay = Node::new(Class::Overlay);
                overlay.visible = false;
                let overlay = self.push(overlay);
                let le = build_node(&PaneParams {
                    tag: "list".into(),
                    ..params.clone()
                })?;
                let list = self.construct(Class::ScrollingList, le, params, params_view)?;
                if *max_content_height != 0 {
                    self.nodes[list].max_height = *max_content_height;
                }
                let [dw, dh] = self.nodes[id].drop_size;
                self.set_size(list, dw, dh)?;
                self.put_inside(list, overlay)?;
                self.parse_children(list, params)?;
                let n = &mut self.nodes[id];
                n.button = Some(button);
                n.overlay = Some(overlay);
                n.list = Some(list);
            }
            _ => {}
        }
        Ok(id)
    }

    /// `ScrollingView.setup`.
    fn scrolling_setup(&mut self, view: NodeId, offset: [i32; 2]) -> Result<(), Error> {
        let class = if self.nodes[view].class == Class::ScrollingList {
            Class::ScrollingListContainer
        } else {
            Class::ScrollingContainer
        };
        let (iw, ih) = (
            self.nodes[view].interior_width(),
            self.nodes[view].interior_height(),
        );
        let container = self.push(Node::new(class));
        self.nodes[view].container = Some(container);
        self.set_position(container, 0, 0);
        self.set_size(container, iw - SCROLLBAR_WIDTH, ih)?;
        self.put_inside(container, view)?;
        let mut sb = Node::new(Class::Scrollbar);
        sb.scroll_offset = offset;
        let sb = self.push(sb);
        self.nodes[view].scrollbar = Some(sb);
        let (iw, ih) = (
            self.nodes[view].interior_width(),
            self.nodes[view].interior_height(),
        );
        self.set_position(sb, iw - SCROLLBAR_WIDTH, 0);
        self.set_size(sb, SCROLLBAR_WIDTH, ih)?;
        self.put_inside(sb, view)
    }

    fn set_position(&mut self, id: NodeId, x: i32, y: i32) {
        self.nodes[id].x = x;
        self.nodes[id].y = y;
    }

    /// `Pane.putInside`.
    fn put_inside(&mut self, child: NodeId, parent: NodeId) -> Result<(), Error> {
        if let Some(old) = self.nodes[child].parent {
            self.nodes[old].children.retain(|c| *c != child);
        }
        self.nodes[child].parent = Some(parent);
        self.add_child(parent, child)?;
        let (w, h) = (self.nodes[child].width, self.nodes[child].height);
        self.set_size(child, w, h)
    }

    /// `View.addChild` and `postAddChild`, with the overrides.
    fn add_child(&mut self, parent: NodeId, child: NodeId) -> Result<(), Error> {
        self.nodes[parent].children.push(child);
        if self.nodes[parent].class == Class::Switch {
            // `SwitchView.addChild` runs `super.addChild` (and so the adjustment) first.
            self.adjust_child(parent, child)?;
            self.nodes[child].parent = Some(parent);
            if self.nodes[parent].children.len() == 1 {
                self.nodes[parent].current = Some(child);
                self.nodes[child].visible = true;
            } else {
                self.nodes[child].visible = false;
            }
            return Ok(());
        }
        self.adjust_child(parent, child)?;
        self.nodes[child].parent = Some(parent);
        if self.nodes[parent].class == Class::ZoomDrag {
            self.compute_content(parent);
        }
        Ok(())
    }

    /// `adjustChild` of the parent's class.
    fn adjust_child(&mut self, parent: NodeId, child: NodeId) -> Result<(), Error> {
        let p = &self.nodes[parent];
        let (iw, ih) = (p.interior_width(), p.interior_height());
        let c = &self.nodes[child];
        let (mut cx, mut cy, mut cw, mut ch, align) = (c.x, c.y, c.width, c.height, c.align);
        match p.class {
            Class::Group => {
                cy = p.spacing;
                if cw < 0 {
                    cw = iw;
                } else if align.is_right_aligned() {
                    cx = (iw - cw) - cx;
                } else if align.is_horizontal_centered() {
                    cx += (iw - cw) / 2;
                }
                for &o in &p.children {
                    if o == child {
                        break;
                    }
                    cy = self.nodes[o].y + self.nodes[o].height + p.spacing;
                }
                self.set_size(child, cw, ch)?;
                self.set_position(child, cx, cy);
                return Ok(());
            }
            Class::ScrollingGroup => {
                let mut y = 0;
                let n = p.children.len();
                if n >= 2 {
                    let last = &self.nodes[p.children[n - 2]];
                    y = last.y + last.height + p.spacing;
                }
                self.set_position(child, 0, y);
                return Ok(());
            }
            Class::Switch if (cw == 0 || ch == 0) => {
                let (w, h) = (p.width - cx, p.height - cy);
                self.set_size(child, w, h)?;
                let c = &self.nodes[child];
                (cw, ch) = (c.width, c.height);
            }
            _ => {}
        }
        if cw < 0 {
            cw = 0.max(iw + cw);
        }
        if align.is_right_aligned() {
            cx = (iw - cw) - cx;
        } else if align.is_horizontal_centered() {
            cx += (iw - cw) / 2;
        }
        if ch < 0 {
            ch = 0.max(ih + ch);
        }
        if align.is_bottom_aligned() {
            cy = (ih - ch) - cy;
        } else if align.is_vertical_centered() {
            cy += (ih - ch) / 2;
        }
        self.set_size(child, cw, ch)?;
        self.set_position(child, cx, cy);
        Ok(())
    }

    /// `setSize` of the pane's class.
    fn set_size(&mut self, id: NodeId, w: i32, h: i32) -> Result<(), Error> {
        let class = self.nodes[id].class;
        match class {
            Class::ScrollingListContainer => {
                self.nodes[id].width = w;
                self.nodes[id].height = h;
            }
            Class::Text | Class::Gradient => {
                let n = &mut self.nodes[id];
                n.width = w;
                n.height = h;
                n.text_box.get_or_insert_default().size = [w, h];
            }
            Class::ButtonImage => {
                let n = &mut self.nodes[id];
                let tb = n.text_box.unwrap_or_default();
                let scale =
                    |t: i32, new: i32, old: i32| (t.wrapping_mul(new) as f64 / old as f64) as i32;
                let nw = scale(tb.size[0], w, n.width);
                let nh = scale(tb.size[1], h, n.height);
                n.width = w;
                n.height = h;
                n.text_box.get_or_insert_default().size = [nw, nh];
            }
            Class::ButtonVanilla => {
                self.nodes[id].width = w;
                self.nodes[id].height = h;
                self.recalc_vanilla_text_box(id);
            }
            Class::Image => {
                self.nodes[id].width = w;
                self.nodes[id].height = h;
                if let Some(Kind::Image(img)) =
                    self.nodes[id].element.as_ref().map(|e| e.kind.clone())
                    && let Some(src) = &img.source
                {
                    self.check_blit(id, src, img.offset, img.size)?;
                }
            }
            Class::Scrollbar | Class::Pane => {
                self.nodes[id].width = w;
                self.nodes[id].height = h;
            }
            _ => {
                self.view_set_size(id, w, h);
                if matches!(class, Class::ScrollingGroup | Class::ScrollingList) {
                    let n = &self.nodes[id];
                    let (iw, ih) = (n.interior_width(), n.interior_height());
                    let (container, sb) = (n.container, n.scrollbar);
                    if let (Some(c), Some(sb)) = (container, sb) {
                        let off = self.nodes[sb].scroll_offset[0];
                        let extra = if off > SCROLLBAR_WIDTH {
                            SCROLLBAR_WIDTH
                        } else {
                            off
                        };
                        self.set_size(c, iw - SCROLLBAR_WIDTH + extra, ih)?;
                        self.set_position(sb, iw - SCROLLBAR_WIDTH, 0);
                        self.set_size(sb, SCROLLBAR_WIDTH, ih)?;
                    }
                }
            }
        }
        Ok(())
    }

    /// `View.setSize`: a zero size takes what's left of the nearest sized ancestor.
    fn view_set_size(&mut self, id: NodeId, w: i32, h: i32) {
        self.nodes[id].width = w;
        self.nodes[id].height = h;
        let Some(mut p) = self.nodes[id].parent else {
            return;
        };
        let x = self.nodes[id].x;
        let y = self.nodes[id].y;
        if self.nodes[id].width == 0 {
            while self.nodes[p].width == 0
                && let Some(pp) = self.nodes[p].parent
            {
                p = pp;
            }
            self.nodes[id].width = 0.max(self.nodes[p].width - x);
        }
        if self.nodes[id].height == 0 {
            while self.nodes[p].height == 0
                && let Some(pp) = self.nodes[p].parent
            {
                p = pp;
            }
            self.nodes[id].height = 0.max(self.nodes[p].height - y);
        }
    }

    /// `ButtonVanilla.recalcTextBox`.
    fn recalc_vanilla_text_box(&mut self, id: NodeId) {
        let n = &mut self.nodes[id];
        n.text_box = Some(TextBox {
            offset: [TEXTURE_INNER_U_OFFSET, TEXTURE_INNER_V_OFFSET],
            size: [
                n.width - (DEFAULT_BUTTON_WIDTH - TEXTURE_INNER_U_WIDTH),
                n.height - (DEFAULT_BUTTON_HEIGHT - TEXTURE_INNER_V_HEIGHT),
            ],
        });
    }

    /// `Image.checkBlitSize`: the region must fit the texture.
    fn check_blit(
        &self,
        id: NodeId,
        src: &str,
        [u, v]: [i32; 2],
        [uw, vh]: [i32; 2],
    ) -> Result<(), Error> {
        let Some([mw, mh]) = (self.res.texture_size)(src) else {
            return Ok(());
        };
        let pane = &self.nodes[id].id;
        if u + (if uw == 0 { mw } else { uw }) > mw {
            return Err(Error::Value(format!(
                "invalid blit width for image {pane} ({src})"
            )));
        }
        if v + (if vh == 0 { mh } else { vh }) > mh {
            return Err(Error::Value(format!(
                "invalid blit height for image {pane} ({src})"
            )));
        }
        Ok(())
    }

    /// `ScrollingContainer.computeContentHeight` / `ZoomDragView.computeContentSize`.
    fn compute_content(&mut self, id: NodeId) {
        let (mut w, mut h) = (0, 0);
        for &c in &self.nodes[id].children {
            let c = &self.nodes[c];
            h = h.max(c.y + c.height);
            w = w.max(c.x + c.width);
        }
        self.nodes[id].content = [w, h];
    }

    /// `parseChildren` of the pane's class.
    fn parse_children(&mut self, id: NodeId, params: &PaneParams) -> Result<(), Error> {
        match self.nodes[id].class {
            Class::ScrollingGroup => {
                let container = self.nodes[id].container.expect("set up");
                self.parse_children(container, params)?;
                let spacing = self.nodes[id].spacing;
                let kids = self.nodes[container].children.clone();
                for i in 1..kids.len() {
                    let last = &self.nodes[kids[i - 1]];
                    let y = last.y + last.height + spacing;
                    self.set_position(kids[i], 0, y);
                }
                self.compute_content(container);
            }
            Class::ScrollingList => {
                if let Some(first) = params.children.first() {
                    self.nodes[id].template = Some(first.clone());
                }
            }
            Class::DropDown
            | Class::Scrollbar
            | Class::Text
            | Class::Gradient
            | Class::ButtonImage
            | Class::ButtonVanilla
            | Class::Pane
            | Class::Image
            | Class::ScrollingListContainer => {}
            class => {
                for c in &params.children {
                    self.create_from_params(c, id)?;
                }
                match class {
                    Class::ScrollingContainer | Class::ZoomDrag => self.compute_content(id),
                    Class::Switch => {
                        if let Some(def) = params.get("default") {
                            let found = self.nodes[id]
                                .children
                                .iter()
                                .copied()
                                .find(|&c| self.nodes[c].id == def);
                            if let Some(f) = found {
                                if let Some(cur) = self.nodes[id].current {
                                    self.nodes[cur].visible = false;
                                }
                                self.nodes[id].current = Some(f);
                                self.nodes[f].visible = true;
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        Ok(())
    }
}

/// The class `Loader` makes for an element.
fn class_of(kind: &Kind) -> Class {
    match kind {
        Kind::Window { .. } => Class::Window,
        Kind::Layout { .. } | Kind::Unknown(_) | Kind::View { .. } | Kind::Box { .. } => {
            Class::View
        }
        Kind::Group { .. } => Class::Group,
        Kind::ScrollGroup { .. } => Class::ScrollingGroup,
        Kind::List(_) => Class::ScrollingList,
        Kind::Text(_) => Class::Text,
        Kind::Gradient { .. } => Class::Gradient,
        Kind::Button(ButtonKind::Vanilla(_)) => Class::ButtonVanilla,
        Kind::Button(ButtonKind::Image(_)) | Kind::Toggle { .. } | Kind::CheckBox { .. } => {
            Class::ButtonImage
        }
        Kind::Image(_) => Class::Image,
        Kind::Input { .. }
        | Kind::ImageRepeat { .. }
        | Kind::ItemIcon { .. }
        | Kind::EntityIcon { .. } => Class::Pane,
        Kind::Switch { .. } => Class::Switch,
        Kind::DropDown { .. } => Class::DropDown,
        Kind::Overlay { .. } => Class::Overlay,
        Kind::ZoomDrag { .. } => Class::ZoomDrag,
    }
}

impl Layout {
    /// Refresh the rows of a scrolling list using its first XML child as a template.
    /// Existing rows are reused so callers can retain per-row state.
    pub fn refresh_list(
        &mut self,
        list: NodeId,
        count: usize,
        resources: &Resources<'_>,
    ) -> Result<Vec<NodeId>, Error> {
        let node = self.nodes.get(list).ok_or_else(|| Error::Value("invalid list".into()))?;
        if node.class != Class::ScrollingList {
            return Err(Error::Value("pane is not a scrolling list".into()));
        }
        let template = node.template.clone().ok_or_else(|| Error::Value("list has no row template".into()))?;
        let container = node.container.ok_or_else(|| Error::Value("list has no container".into()))?;
        let spacing = node.spacing;
        let mut b = Builder {
            nodes: self.nodes.clone(),
            res: resources,
            lightbox: self.lightbox,
            pause: self.pause,
            render_type: self.render_type,
            depth: 0,
        };
        while b.nodes[container].children.len() < count {
            let before = b.nodes[container].children.len();
            b.create_from_params(&template, container)?;
            if b.nodes[container].children.len() == before {
                return Err(Error::Value("list row template did not create a pane".into()));
            }
        }
        let rows = b.nodes[container].children.clone();
        let mut y = 0i32;
        for (index, &row) in rows.iter().enumerate() {
            b.nodes[row].visible = index < count;
            if index < count {
                b.set_position(row, 0, y);
                y = y.saturating_add(b.nodes[row].height).saturating_add(spacing);
            }
        }
        b.nodes[container].content[1] = if count == 0 { 0 } else { y.saturating_sub(spacing) };
        self.nodes = b.nodes;
        Ok(rows.into_iter().take(count).collect())
    }

    /// `findPaneByID`: depth first from the window, children in order (drop-down overlays aren't
    /// in the window until opened).
    pub fn find(&self, id: &str) -> Option<NodeId> {
        fn go(l: &Layout, n: NodeId, id: &str) -> Option<NodeId> {
            if l.nodes[n].id == id {
                return Some(n);
            }
            l.nodes[n].children.iter().find_map(|&c| go(l, c, id))
        }
        go(self, self.root, id)
    }

    /// Change the visibility of the first pane matching `id`.
    /// Children retain their own visibility when their parent is hidden.
    pub fn set_visible(&mut self, id: &str, visible: bool) -> bool {
        let Some(node) = self.find(id) else { return false };
        self.nodes[node].visible = visible;
        true
    }

    /// A child of a hidden pane is not visible even if its own flag remains set.
    pub fn is_visible(&self, id: NodeId) -> bool {
        let mut current = Some(id);
        while let Some(index) = current {
            let node = &self.nodes[index];
            if !node.visible {
                return false;
            }
            current = node.parent;
        }
        true
    }

    /// Where the pane is drawn, relative to the window: the parents' positions and paddings
    /// (scrolled to the top).
    pub fn window_pos(&self, id: NodeId) -> [i32; 2] {
        let mut x = self.nodes[id].x;
        let mut y = self.nodes[id].y;
        let mut cur = self.nodes[id].parent;
        while let Some(p) = cur {
            let n = &self.nodes[p];
            if p != self.root {
                x += n.x;
                y += n.y;
            }
            x += n.padding;
            y += n.padding;
            cur = n.parent;
        }
        [x, y]
    }

    pub fn size(&self) -> [i32; 2] {
        [self.nodes[self.root].width, self.nodes[self.root].height]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_refresh_creates_and_reuses_template_rows() {
        let guis = BTreeMap::from([(
            "test:list".to_owned(),
            PaneParams::parse(r#"<window><list id="resources" size="200 80" childspacing="2"><box size="100% 20"><text id="name"/></box></list></window>"#).unwrap(),
        )]);
        let res = Resources { guis: &guis, texture_size: &|_| None };
        let mut layout = layout_window("test:list", &res).unwrap();
        let list = layout.find("resources").unwrap();
        let rows = layout.refresh_list(list, 3, &res).unwrap();
        assert_eq!(rows.len(), 3);
        assert_eq!(layout.nodes[rows[1]].y, 22);
        assert_eq!(layout.nodes[layout.nodes[list].container.unwrap()].content[1], 64);
        let size = layout.nodes.len();
        layout.refresh_list(list, 1, &res).unwrap();
        assert!(!layout.nodes[rows[2]].visible);
        assert_eq!(layout.refresh_list(list, 3, &res).unwrap(), rows);
        assert_eq!(layout.nodes.len(), size);
    }

    fn lay(files: &[(&str, &str)]) -> Layout {
        let guis: BTreeMap<String, PaneParams> = files
            .iter()
            .map(|(k, x)| (k.to_string(), PaneParams::parse(x).unwrap()))
            .collect();
        let res = Resources {
            guis: &guis,
            texture_size: &|_| Some([256, 256]),
        };
        layout_window(files[0].0, &res).unwrap()
    }

    fn rect(l: &Layout, id: &str) -> [i32; 4] {
        let n = &l.nodes[l.find(id).unwrap()];
        [n.x, n.y, n.width, n.height]
    }

    #[test]
    fn visibility_can_be_changed_by_pane_id() {
        let mut l = lay(&[("a:gui/w.xml", r#"<window><view id="group"><text id="label"/></view></window>"#)]);
        assert!(l.set_visible("group", false));
        assert!(!l.nodes[l.find("group").unwrap()].visible);
        assert!(!l.is_visible(l.find("label").unwrap()));
        assert!(l.set_visible("group", true));
        assert!(l.is_visible(l.find("label").unwrap()));
        assert!(!l.set_visible("missing", false));
    }

    #[test]
    fn views_alignment_and_fill() {
        let l = lay(&[(
            "a:gui/w.xml",
            r#"<window size="200 100" pause="true">
                 <view id="v" pos="10 10" padding="5">
                   <box id="b" size="50% 20" align="BOTTOM_RIGHT" pos="2 3"/>
                   <text id="t" size="40 10" align="MIDDLE"/>
                   <view id="fill" pos="4 0" size="0 -10"/>
                 </view>
                 <button id="btn" label="x"/>
               </window>"#,
        )]);
        assert_eq!(l.size(), [200, 100]);
        assert!(l.pause);
        // A view without a size fills the rest of its parent.
        assert_eq!(rect(&l, "v"), [10, 10, 190, 90]);
        // 50% of the interior (180), aligned to the bottom right.
        assert_eq!(rect(&l, "b"), [180 - 90 - 2, 80 - 20 - 3, 90, 20]);
        assert_eq!(rect(&l, "t"), [70, 35, 40, 10]);
        // A negative height is taken off the interior; zero width fills from x.
        assert_eq!(rect(&l, "fill"), [4, 0, 186, 70]);
        assert_eq!(rect(&l, "btn"), [0, 0, 200, 20]);
        let n = &l.nodes[l.find("btn").unwrap()];
        assert_eq!(
            n.text_box.unwrap(),
            TextBox {
                offset: [2, 2],
                size: [196, 15]
            }
        );
        assert_eq!(
            l.window_pos(l.find("b").unwrap()),
            [10 + 5 + 88, 10 + 5 + 57]
        );
    }

    #[test]
    fn groups_switches_and_layouts() {
        let l = lay(&[
            (
                "a:gui/w.xml",
                r#"<window>
                     <scrollgroup id="sg" size="100 50" childspacing="2">
                       <view id="r1" size="100% 10"/>
                       <view id="r2" size="100% 12"/>
                       <layout source="a:gui/part.xml"/>
                     </scrollgroup>
                     <switch id="sw" size="80 40" default="p2">
                       <view id="p1"/>
                       <view id="p2" pos="5 5"/>
                     </switch>
                   </window>"#,
            ),
            (
                "a:gui/part.xml",
                r#"<window><text id="r3" size="20 8"/></window>"#,
            ),
        ]);
        // Rows of a scrolling group are stacked.
        assert_eq!(rect(&l, "r1"), [0, 0, 92, 10]);
        assert_eq!(rect(&l, "r2"), [0, 12, 92, 12]);
        assert_eq!(rect(&l, "r3"), [0, 26, 20, 8]);
        let sg = &l.nodes[l.find("sg").unwrap()];
        let c = &l.nodes[sg.container.unwrap()];
        assert_eq!((c.width, c.height, c.content[1]), (92, 50, 34));
        let sb = &l.nodes[sg.scrollbar.unwrap()];
        assert_eq!([sb.x, sb.y, sb.width, sb.height], [92, 0, 8, 50]);
        // Switch views: pages fill the view, only the default one shows.
        assert_eq!(rect(&l, "p2"), [5, 5, 75, 35]);
        assert!(!l.nodes[l.find("p1").unwrap()].visible);
        assert!(l.nodes[l.find("p2").unwrap()].visible);
    }

    #[test]
    fn lists_and_dropdowns() {
        let l = lay(&[(
            "a:gui/w.xml",
            r#"<window size="300 200">
                 <list id="l" pos="0 20" size="150 100"><box id="row" size="100% 20"/></list>
                 <dropdown id="d" pos="10 0" size="80 16" dropDownSize="80 100" maxContentHeight="60"><text size="70 10"/></dropdown>
               </window>"#,
        )]);
        let list = &l.nodes[l.find("l").unwrap()];
        assert_eq!(list.max_height, 100);
        assert_eq!(list.template.as_ref().unwrap().get("id"), Some("row"));
        assert!(l.find("row").is_none());
        let d = &l.nodes[l.find("d").unwrap()];
        assert_eq!([d.x, d.y, d.width, d.height], [10, 0, 80, 16]);
        let b = &l.nodes[d.button.unwrap()];
        assert_eq!(b.class, Class::ButtonVanilla);
        assert_eq!([b.x, b.y, b.width, b.height], [0, 0, 80, 16]);
        let dl = &l.nodes[d.list.unwrap()];
        assert_eq!((dl.width, dl.height, dl.max_height), (80, 100, 60));
        assert!(!l.nodes[d.overlay.unwrap()].visible);
    }

    #[test]
    fn image_regions_are_checked() {
        let guis: BTreeMap<String, PaneParams> = [(
            "a:gui/w.xml".to_string(),
            PaneParams::parse(r#"<window><image source="a:t.png" imageoffset="200 0" imagesize="100 10"/></window>"#)
                .unwrap(),
        )]
        .into();
        let res = Resources {
            guis: &guis,
            texture_size: &|_| Some([256, 256]),
        };
        assert!(layout_window("a:gui/w.xml", &res).is_err());
        let res = Resources {
            guis: &guis,
            texture_size: &|_| None,
        };
        assert!(layout_window("a:gui/w.xml", &res).is_ok());
    }
}
