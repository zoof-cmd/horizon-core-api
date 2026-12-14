//! Client-side selection state for the Java build tool window.
use crate::build_tool::{
    BlueprintBounds, BlueprintBoundsRequest, BlueprintPage, BlueprintPageRequest,
    BuildToolPlacementMessage,
};
use mod_api::{ClientHost, Flow, HostSide, InteractionResult, PayloadId};
use std::sync::Mutex;

const WINDOW: &str = "structurize:gui/windowbuildtool.xml";
static STATE: Mutex<Option<State>> = Mutex::new(None);
static INCOMING: Mutex<Option<BlueprintPage>> = Mutex::new(None);
static ACTIONS: Mutex<Vec<String>> = Mutex::new(Vec::new());

#[derive(Clone)]
struct State {
    pos: [i32; 3],
    pack: String,
    folder: String,
    page: i32,
    pages: i32,
    entries: Vec<String>,
    selected: Option<String>,
    rotation: i32,
    mirrored: bool,
    bounds: Option<BlueprintBounds>,
    complete: bool,
}

pub(crate) fn receive_bounds(message: BlueprintBounds) -> Result<(), String> {
    let volume = i64::from(message.sx)
        .checked_mul(i64::from(message.sy))
        .and_then(|v| v.checked_mul(i64::from(message.sz)));
    if message.sx <= 0
        || message.sy <= 0
        || message.sz <= 0
        || volume.is_none_or(|v| v > 100_000)
        || message.ax < 0
        || message.ax >= message.sx
        || message.ay < 0
        || message.ay >= message.sy
        || message.az < 0
        || message.az >= message.sz
        || message.pack.len() > 256
        || message.path.len() > 2048
    {
        return Err("invalid blueprint bounds".into());
    }
    if let Some(state) = STATE.lock().map_err(|e| format!("{e}"))?.as_mut()
        && state.pack == message.pack
        && state.selected.as_deref() == Some(message.path.as_str())
    {
        state.bounds = Some(message);
    }
    Ok(())
}

fn request_bounds(host: &mut dyn ClientHost, pack: &str, path: &str) {
    if let Ok(bytes) = mod_api::encode_payload(
        &BlueprintBoundsRequest {
            pack: pack.into(),
            path: path.into(),
        },
        4096,
    ) {
        let _ = host.queue_payload_to_server(
            &PayloadId("structurize:build_tool_preview".into()),
            mod_api::PayloadBytes(bytes),
        );
    }
}

pub(crate) fn receive(message: BlueprintPage) -> Result<(), String> {
    if message.page < 0
        || message.pages < 1
        || message.page >= message.pages
        || message.pack.len() > 256
        || message.folder.len() > 2048
        || message.entries.len() > 3
        || message.entries.iter().any(|s| s.len() > 2048)
    {
        return Err("invalid build tool page".into());
    }
    *INCOMING.lock().map_err(|e| format!("{e}"))? = Some(message);
    Ok(())
}

fn request(host: &mut dyn ClientHost, pack: &str, folder: &str, page: i32) {
    if let Ok(bytes) = mod_api::encode_payload(
        &BlueprintPageRequest {
            pack: pack.into(),
            folder: folder.into(),
            page,
        },
        4096,
    ) {
        let _ = host.queue_payload_to_server(
            &PayloadId("structurize:build_tool_list".into()),
            mod_api::PayloadBytes(bytes),
        );
    }
}

fn open(host: &mut dyn ClientHost, pos: [i32; 3]) -> bool {
    if let Ok(mut incoming) = INCOMING.lock() {
        *incoming = None;
    }
    if let Ok(mut actions) = ACTIONS.lock() {
        actions.clear();
    }
    if blockui::open_xml_with_handler(host, WINDOW, |event| {
        if let Ok(mut actions) = ACTIONS.lock() {
            if actions.len() < 32 {
                actions.push(event.pane);
            }
        }
    })
    .is_err()
    {
        return false;
    }
    if let Ok(mut state) = STATE.lock() {
        *state = Some(State {
            pos,
            pack: String::new(),
            folder: String::new(),
            page: 0,
            pages: 1,
            entries: Vec::new(),
            selected: None,
            rotation: 0,
            mirrored: false,
            bounds: None,
            complete: false,
        });
    }
    for id in ["choice1", "choice2", "choice3"] {
        blockui::set_visible(id, false);
    }
    let creative = host.local_player().and_then(|p| p.is_creative(host)) == Some(true);
    blockui::set_visible("placementMode", creative);
    blockui::set_visible("settings", false);
    request(host, "", "", 0);
    true
}

fn is_tool(host: &dyn mod_api::Host, item: mod_api::ItemKey) -> bool {
    mod_api::Identifier::parse("structurize:sceptergold")
        .ok()
        .and_then(|id| host.item_key(&id))
        == Some(item)
}

pub(crate) fn click_block(
    host: HostSide<'_>,
    event: &mut mod_api::RightClickBlockEvent<'_>,
) -> Flow {
    let HostSide::Client(host) = host else {
        return Flow::Continue;
    };
    let Some(stack) = event.click.stack else {
        return Flow::Continue;
    };
    if !is_tool(host, stack.item()) {
        return Flow::Continue;
    }
    let Some(pos) = event
        .click
        .pos
        .into_iter()
        .zip(event.click.hit.face)
        .map(|(p, d)| p.checked_add(d))
        .collect::<Option<Vec<_>>>()
        .and_then(|v| <[i32; 3]>::try_from(v).ok())
    else {
        return Flow::Continue;
    };
    if open(host, pos) {
        *event.cancellation_result = InteractionResult::Success;
        Flow::Cancel
    } else {
        Flow::Continue
    }
}

pub(crate) fn click_air(host: HostSide<'_>, event: &mut mod_api::RightClickItemEvent<'_>) -> Flow {
    let HostSide::Client(host) = host else {
        return Flow::Continue;
    };
    if is_tool(host, event.click.stack.item()) && open(host, event.click.pos) {
        *event.cancellation_result = InteractionResult::Success;
        Flow::Cancel
    } else {
        Flow::Continue
    }
}

fn packed([x, y, z]: [i32; 3]) -> Option<i64> {
    if !(-33_554_432..=33_554_431).contains(&x)
        || !(-33_554_432..=33_554_431).contains(&z)
        || !(-2048..=2047).contains(&y)
    {
        return None;
    }
    Some(
        ((i64::from(x) & 0x3ff_ffff) << 38)
            | ((i64::from(z) & 0x3ff_ffff) << 12)
            | (i64::from(y) & 0xfff),
    )
}

fn horizontal_move(yaw: f32, action: &str) -> Option<[i32; 3]> {
    if !yaw.is_finite() {
        return None;
    }
    let direction = ((yaw / 90.0 + 0.5).floor() as i32).rem_euclid(4);
    let [x, z] = [[0, 1], [-1, 0], [0, -1], [1, 0]][direction as usize];
    let [dx, dz] = match action {
        "up" => [x, z],
        "down" => [-x, -z],
        "left" => [z, -x],
        "right" => [-z, x],
        _ => return None,
    };
    Some([dx, 0, dz])
}

fn redraw(state: &State) {
    // TODO(Library) build_tool_client::redraw: render the transformed blueprint
    // as world geometry; the current status line is not a block-model preview.
    for (index, id) in ["choice1", "choice2", "choice3"].iter().enumerate() {
        let value = state.entries.get(index);
        blockui::set_visible(id, value.is_some());
        if let Some(value) = value {
            blockui::set_text(id, value);
        }
    }
    let chosen = state.selected.as_deref().unwrap_or("—");
    blockui::set_text(
        "tree",
        &format!(
            "{}:{}  [{}/{}]  {}  {:?} R{}{}",
            state.pack,
            state.folder,
            state.page + 1,
            state.pages,
            chosen,
            state.pos,
            state.rotation,
            if state.mirrored { " M" } else { "" }
        ),
    );
}

pub(crate) fn tick(host: &mut dyn ClientHost) {
    let incoming = INCOMING.lock().ok().and_then(|mut p| p.take());
    let actions = ACTIONS
        .lock()
        .map(|mut a| std::mem::take(&mut *a))
        .unwrap_or_default();
    let Ok(mut guard) = STATE.lock() else {
        return;
    };
    let Some(state) = guard.as_mut() else {
        return;
    };
    if blockui::active_xml().as_deref() != Some(WINDOW) {
        *guard = None;
        return;
    }
    if let Some(page) = incoming
        && page.pack == state.pack
        && page.folder == state.folder
        && page.page == state.page
    {
        state.pages = page.pages;
        state.entries = page.entries;
        redraw(state);
    }
    for action in actions {
        match action.as_str() {
            "cancel" => {
                blockui::close_xml(host);
                *guard = None;
                return;
            }
            "switch" => {
                state.pack.clear();
                state.folder.clear();
                state.selected = None;
                state.bounds = None;
                state.page = 0;
                state.pages = 1;
                state.entries.clear();
                request(host, "", "", 0);
            }
            "previousPage" if state.page > 0 => {
                state.page -= 1;
                state.entries.clear();
                request(host, &state.pack, &state.folder, state.page);
            }
            "nextPage" if state.page + 1 < state.pages => {
                state.page += 1;
                state.entries.clear();
                request(host, &state.pack, &state.folder, state.page);
            }
            "folderUp" if !state.folder.is_empty() => {
                let parent = state
                    .folder
                    .trim_end_matches('/')
                    .rsplit_once('/')
                    .map_or(String::new(), |(parent, _)| format!("{parent}/"));
                state.folder = parent;
                state.page = 0;
                state.pages = 1;
                state.entries.clear();
                state.selected = None;
                state.bounds = None;
                request(host, &state.pack, &state.folder, 0);
            }
            "rotateLeft" => state.rotation = (state.rotation + 3) % 4,
            "rotateRight" => state.rotation = (state.rotation + 1) % 4,
            "mirror" => state.mirrored = !state.mirrored,
            "placementMode" => {
                state.complete = !state.complete;
                blockui::set_text(
                    "placementMode",
                    if state.complete { "Complete" } else { "Pretty" },
                );
            }
            "plus" => state.pos[1] = state.pos[1].saturating_add(1),
            "minus" => state.pos[1] = state.pos[1].saturating_sub(1),
            "up" | "down" | "left" | "right" => {
                if let Some(delta) = host
                    .local_player()
                    .and_then(|p| p.entity().rotation(host))
                    .and_then(|rotation| horizontal_move(rotation[0], &action))
                {
                    for (coordinate, delta) in state.pos.iter_mut().zip(delta) {
                        *coordinate = coordinate.saturating_add(delta);
                    }
                }
            }
            "choice1" | "choice2" | "choice3" => {
                let index = action.as_bytes()[6] as usize - b'1' as usize;
                if let Some(entry) = state.entries.get(index).cloned() {
                    if state.pack.is_empty() {
                        state.pack = entry;
                        state.folder.clear();
                        state.page = 0;
                        state.pages = 1;
                        state.entries.clear();
                        request(host, &state.pack, &state.folder, 0);
                    } else if entry.ends_with('/') {
                        state.folder.push_str(&entry);
                        state.page = 0;
                        state.pages = 1;
                        state.entries.clear();
                        state.selected = None;
                        state.bounds = None;
                        request(host, &state.pack, &state.folder, 0);
                    } else {
                        state.bounds = None;
                        let path = format!("{}{entry}", state.folder);
                        state.selected = Some(path.clone());
                        request_bounds(host, &state.pack, &path);
                    }
                }
            }
            "confirm" => {
                if let Some(path) = state.selected.clone() {
                    let Some(position) = packed(state.pos) else {
                        blockui::set_text("tree", "Position cannot be encoded");
                        continue;
                    };
                    let creative =
                        host.local_player().and_then(|p| p.is_creative(host)) == Some(true);
                    let message = BuildToolPlacementMessage {
                        kind: if creative {
                            if state.complete { 0 } else { 1 }
                        } else {
                            2
                        },
                        handler_id: "minecolonies".into(),
                        pack: state.pack.clone(),
                        path,
                        position,
                        rotation: state.rotation,
                        mirror: if state.mirrored { 2 } else { 0 },
                    };
                    if let Ok(bytes) = mod_api::encode_payload(&message, 4096) {
                        let _ = host.queue_payload_to_server(
                            &PayloadId("structurize:build_tool_placement".into()),
                            mod_api::PayloadBytes(bytes),
                        );
                    }
                    blockui::close_xml(host);
                    *guard = None;
                    return;
                }
            }
            _ => {}
        }
        redraw(state);
    }
}

fn preview_offsets(
    b: &BlueprintBounds,
    rotation: i32,
    mirrored: bool,
) -> Option<([i32; 3], [i32; 3])> {
    let rotation = match rotation {
        0 => structurize_blueprint::Rotation::None,
        1 => structurize_blueprint::Rotation::Clockwise90,
        2 => structurize_blueprint::Rotation::Clockwise180,
        3 => structurize_blueprint::Rotation::CounterClockwise90,
        _ => return None,
    };
    let rm = structurize_blueprint::RotationMirror::new(rotation, mirrored);
    let anchor = rm.apply_to_pos(structurize_blueprint::Pos::new(b.ax, b.ay, b.az));
    let mut min = [i32::MAX; 3];
    let mut max = [i32::MIN; 3];
    for x in [0, b.sx - 1] {
        for y in [0, b.sy - 1] {
            for z in [0, b.sz - 1] {
                let p = rm.apply_to_pos(structurize_blueprint::Pos::new(x, y, z));
                for (i, d) in [p.x - anchor.x, p.y - anchor.y, p.z - anchor.z]
                    .into_iter()
                    .enumerate()
                {
                    min[i] = min[i].min(d);
                    max[i] = max[i].max(d + 1);
                }
            }
        }
    }
    Some((min, max))
}

pub(crate) fn draw_preview(event: &mut mod_api::SubmitCustomGeometryEvent<'_>) {
    let Ok(guard) = STATE.lock() else {
        return;
    };
    let Some(state) = guard.as_ref() else {
        return;
    };
    let Some(b) = &state.bounds else {
        return;
    };
    let Some((min, max)) = preview_offsets(b, state.rotation, state.mirrored) else {
        return;
    };
    let point = |bits: usize| -> [f64; 3] {
        std::array::from_fn(|i| {
            f64::from(state.pos[i]) + f64::from(if bits & (1 << i) == 0 { min[i] } else { max[i] })
        })
    };
    let mut lines = Vec::with_capacity(12);
    for start in 0..8 {
        for axis in 0..3 {
            if start & (1 << axis) == 0 {
                lines.push(mod_api::WorldLine::new(
                    point(start),
                    point(start | (1 << axis)),
                    0xffffffff,
                    2.0,
                    mod_api::WorldDepth::ThroughWalls,
                ));
            }
        }
    }
    let _ = event.draw.lines(&lines);
    // TODO(Library) build_tool_client::draw_preview: render the individual
    // blueprint block models, including translucent blocks and block entities.
}

pub(crate) fn clear() {
    if let Ok(mut state) = STATE.lock() {
        *state = None;
    }
    if let Ok(mut incoming) = INCOMING.lock() {
        *incoming = None;
    }
    if let Ok(mut actions) = ACTIONS.lock() {
        actions.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packed_position_roundtrips_signed_coordinates() {
        for pos in [[0, 64, 0], [-30_000_000, -64, 30_000_000], [17, 319, -22]] {
            let msg = BuildToolPlacementMessage {
                kind: 2,
                handler_id: "minecolonies".into(),
                pack: "p".into(),
                path: "a.blueprint".into(),
                position: packed(pos).unwrap(),
                rotation: 0,
                mirror: 0,
            };
            assert_eq!(msg.pos(), pos);
        }
        assert!(packed([33_554_432, 0, 0]).is_none());
        assert!(packed([0, 2048, 0]).is_none());
    }

    #[test]
    fn movement_matches_player_horizontal_facing() {
        assert_eq!(horizontal_move(0.0, "up"), Some([0, 0, 1]));
        assert_eq!(horizontal_move(0.0, "left"), Some([1, 0, 0]));
        assert_eq!(horizontal_move(90.0, "right"), Some([0, 0, -1]));
        assert_eq!(horizontal_move(180.0, "down"), Some([0, 0, 1]));
        assert_eq!(horizontal_move(f32::NAN, "up"), None);
    }

    #[test]
    fn catalogue_rejects_invalid_page_and_oversized_entries() {
        let page = |entries, page, pages| BlueprintPage {
            pack: "Oak".into(),
            folder: String::new(),
            page,
            pages,
            entries,
        };
        assert!(receive(page(Vec::new(), -1, 1)).is_err());
        assert!(receive(page(Vec::new(), 2, 2)).is_err());
        assert!(receive(page(vec!["x".repeat(2049)], 0, 1)).is_err());
        assert!(receive(page(vec!["x".into(); 4], 0, 1)).is_err());
        assert!(
            receive_bounds(BlueprintBounds {
                pack: "p".into(),
                path: "a".into(),
                sx: i32::MAX,
                sy: i32::MAX,
                sz: i32::MAX,
                ax: 0,
                ay: 0,
                az: 0
            })
            .is_err()
        );
    }

    #[test]
    fn rotated_preview_matches_blueprint_placement_bounds() {
        use structurize_blueprint::{Blueprint, Pos, Rotation, RotationMirror};
        let bounds = BlueprintBounds {
            pack: "p".into(),
            path: "a.blueprint".into(),
            sx: 3,
            sy: 2,
            sz: 5,
            ax: 1,
            ay: 0,
            az: 3,
        };
        for (rotation, java) in [
            (0, Rotation::None),
            (1, Rotation::Clockwise90),
            (2, Rotation::Clockwise180),
            (3, Rotation::CounterClockwise90),
        ] {
            for mirrored in [false, true] {
                let mut bp = Blueprint::new(3, 2, 5);
                bp.stored_primary_offset = Some(Pos::new(1, 0, 3));
                bp.set_rotation_mirror(RotationMirror::new(java, mirrored));
                let (x, y, z) = bp.size();
                let p = bp.primary_offset();
                assert_eq!(
                    preview_offsets(&bounds, rotation, mirrored),
                    Some((
                        [-p.x, -p.y, -p.z],
                        [i32::from(x) - p.x, i32::from(y) - p.y, i32::from(z) - p.z]
                    ))
                );
            }
        }
    }

    #[test]
    fn build_tool_window_contains_live_selection_controls() {
        use blockui::blockui::{PaneParams, Resources, layout_window};
        use std::collections::BTreeMap;
        let guis: BTreeMap<String, PaneParams> = [
            (
                WINDOW.into(),
                PaneParams::parse(include_str!(
                    "../assets/structurize/gui/windowbuildtool.xml"
                ))
                .unwrap(),
            ),
            (
                "structurize:gui/layoutmanipulation.xml".into(),
                PaneParams::parse(include_str!(
                    "../assets/structurize/gui/layoutmanipulation.xml"
                ))
                .unwrap(),
            ),
        ]
        .into();
        let layout = layout_window(
            WINDOW,
            &Resources {
                guis: &guis,
                texture_size: &|_| None,
            },
        )
        .unwrap();
        for id in [
            "choice1",
            "choice2",
            "choice3",
            "previousPage",
            "nextPage",
            "folderUp",
            "placementMode",
            "confirm",
            "cancel",
            "rotateLeft",
            "rotateRight",
            "mirror",
        ] {
            assert!(layout.find(id).is_some(), "missing live control {id}");
        }
    }
}
