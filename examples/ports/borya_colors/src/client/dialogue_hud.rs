//! Show at most two nearby companions' tracked bubble text.
use crate::companions::companion::{CompanionExt, companion_data};
use horizon_core_api::fabric::HudRenderCallback;
use mod_api::{ClientHost, Tag};

pub fn register() {
    HudRenderCallback::EVENT.register(render);
}

fn render(host: &dyn ClientHost, event: &mut mod_api::GuiRenderPostEvent<'_>) {
    if event.gui_hidden {
        return;
    }
    let Some(player) = host.local_player() else {
        return;
    };
    let Some(level) = player.entity().level(host) else {
        return;
    };
    let Some(origin) = player.entity().position(host) else {
        return;
    };
    let Some(entities) =
        level.entities_in(host, origin.map(|v| v - 24.0), origin.map(|v| v + 24.0))
    else {
        return;
    };
    let mut lines = Vec::new();
    for entity in entities {
        if entity.buddy_owner(host).is_none() {
            continue;
        }
        let Some(pos) = entity.position(host) else {
            continue;
        };
        let distance = (0..3).map(|i| (pos[i] - origin[i]).powi(2)).sum::<f64>();
        if distance > 576.0 {
            continue;
        }
        let Some(data) = companion_data(host, entity) else {
            continue;
        };
        let Some(Tag::Compound(tracked)) = data.get(&"tracked".into()) else {
            continue;
        };
        let Some(Tag::Compound(says)) = tracked.get(&"SAYS".into()) else {
            continue;
        };
        let Some(Tag::String(text)) = says.get(&"т".into()) else {
            continue;
        };
        let text = text.to_string_lossy();
        if text.is_empty() {
            continue;
        }
        let text = super::original_captions::caption(host, &text);
        lines.push((
            distance,
            format!("{}: {text}", entity.name(host).unwrap_or_default()),
        ));
    }
    lines.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut rows = Vec::new();
    for (_, line) in lines.into_iter().take(2) {
        let mut row = String::new();
        for word in line.split_whitespace() {
            let candidate = if row.is_empty() {
                word.to_owned()
            } else {
                format!("{row} {word}")
            };
            if !row.is_empty() && event.batch.text_width(&candidate) > 220.0 {
                rows.push(std::mem::take(&mut row));
                row.push_str(word);
            } else {
                row = candidate;
            }
        }
        if !row.is_empty() {
            rows.push(row);
        }
    }
    let [width, height] = event.batch.size();
    // TODO(Fork): ChatHudAccessor visible messages/line height and the base
    // mod's overlay timers are unavailable; this fixed baseline can overlap chat.
    let bottom = height - 57.0;
    let count = rows.len();
    for (index, row) in rows.iter().enumerate() {
        let w = event.batch.text_width(row);
        let x = (width - w) / 2.0;
        let y = bottom - ((count - 1 - index) as f32 * 11.0);
        event
            .batch
            .fill([x - 3.0, y - 2.0, w + 6.0, 11.0], 0x8000_0000);
        event.batch.text(row, [x, y], 0xffff_ffff, true);
    }
}
