//! Founding covenant; Java's GetColonyInfoMessage and WindowTownHallColonyManage.
use mod_api::{PayloadCodec, PayloadId, Registrar, Tag, Text, ToClient};
use std::sync::atomic::{AtomicU8, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

const WINDOW: &str = "minecolonies:gui/townhall/windowcolonymanagement.xml";
const REQUEST: &str = "minecolonies:get_colony_info";
static OPEN: OnceLock<ToClient<OpenCovenant>> = OnceLock::new();
static DRAGON_BREATH: OnceLock<mod_api::ParticleKey> = OnceLock::new();
static PENDING: Mutex<Option<OpenCovenant>> = Mutex::new(None);
static CURRENT: Mutex<Option<OpenCovenant>> = Mutex::new(None);
static ACTION: AtomicU8 = AtomicU8::new(0);
static NEXT_CLICK: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Debug, PayloadCodec)]
struct GetColonyInfo {
    pos: i64,
}

#[derive(Clone, Debug, PayloadCodec)]
struct OpenCovenant {
    closest_name: String,
    closest_distance: i32,
    pos: i64,
}

fn pack([x, y, z]: [i32; 3]) -> i64 {
    ((i64::from(x) & 0x3ff_ffff) << 38)
        | ((i64::from(z) & 0x3ff_ffff) << 12)
        | (i64::from(y) & 0xfff)
}

fn unpack(p: i64) -> [i32; 3] {
    [
        (p >> 38) as i32,
        (p << 52 >> 52) as i32,
        (p << 26 >> 38) as i32,
    ]
}

fn closest(manager: &crate::colony_manager::ColonyManager, pos: [i32; 3]) -> Option<(String, i32)> {
    manager
        .colonies
        .iter()
        .filter_map(|colony| {
            let Some(Tag::Compound(center)) = colony.get(&"center".into()) else {
                return None;
            };
            let (Some(Tag::Int(x)), Some(Tag::Int(y)), Some(Tag::Int(z))) = (
                center.get(&"x".into()),
                center.get(&"y".into()),
                center.get(&"z".into()),
            ) else {
                return None;
            };
            let distance = [*x, *y, *z]
                .into_iter()
                .zip(pos)
                .map(|(a, b)| {
                    let delta = f64::from(a) - f64::from(b);
                    delta * delta
                })
                .sum::<f64>()
                .sqrt() as i32;
            let name = match colony.get(&"name".into()) {
                Some(Tag::String(name)) => name.to_string_lossy(),
                _ => String::new(),
            };
            let dx = i64::from(*x) - i64::from(pos[0]);
            let dz = i64::from(*z) - i64::from(pos[2]);
            Some((
                name,
                distance,
                i128::from(dx) * i128::from(dx) + i128::from(dz) * i128::from(dz),
            ))
        })
        .min_by_key(|(_, _, horizontal)| *horizontal)
        .map(|(name, distance, _)| (name, distance))
}

pub(crate) fn register(r: &mut dyn Registrar) {
    let _ = DRAGON_BREATH.set(r.particle_key("minecraft:dragon_breath"));
    let mut payloads = r.payload_handlers();
    let mut reg = payloads.registrar("1").optional();
    reg.play_to_server_typed::<GetColonyInfo>(PayloadId(REQUEST.into()), |message, cx| {
        let player = cx.player().map_err(|e| format!("{e:?}"))?;
        let result = {
            let host = cx.server_host().map_err(|e| format!("{e:?}"))?;
            let pos = unpack(message.pos);
            let Some(player_pos) = player.entity().position(host) else {
                return Ok(());
            };
            if !crate::colony_creation::in_range(player_pos.map(|n| n.floor() as i32), pos) {
                return Ok(());
            }
            let Some(level) = player.entity().level(host) else {
                return Ok(());
            };
            if level.dimension().id(host).as_deref() != Some(host.dimension()) {
                return Ok(());
            }
            let Some(state) = level.block_state(host, pos) else {
                return Ok(());
            };
            if !host
                .block_state_string(state)
                .is_some_and(|id| id.split('[').next() == Some("minecolonies:blockhuttownhall"))
            {
                return Ok(());
            }
            if crate::colony_manager::read_claim(
                host,
                [pos[0].div_euclid(16), pos[2].div_euclid(16)],
            )
            .map_err(|e| format!("{e:?}"))?
            .is_some()
            {
                let _ = player.tell(
                    host,
                    Text::translate("com.minecolonies.coremod.gui.nobuilding", vec![]),
                );
                return Ok(());
            }
            let manager = crate::colony_manager::read_level(host).map_err(|e| format!("{e:?}"))?;
            // TODO(Library): the existing player index cannot discover pre-existing
            // colonies in unloaded dimensions; see colony_manager.rs.
            if manager.has_owner(player.uuid())
                || crate::colony_manager::read_owner(host, player)
                    .map_err(|e| format!("{e:?}"))?
                    .is_some()
            {
                // TODO(Port): open Java's delete/abandon-colony window.
                let _ = player.tell(
                    host,
                    Text::translate("com.minecolonies.coremod.gui.colony.create.failed", vec![]),
                );
                return Ok(());
            }
            let nearest = closest(&manager, pos);
            if nearest
                .as_ref()
                .is_some_and(|(_, distance)| *distance < 128)
            {
                // TODO(Port): open WindowTownHallCantCreateColony with the
                // com.minecolonies.core.founding.tooclosetocolony component.
                if let Some((_, distance)) = &nearest {
                    let _ = player.tell(
                        host,
                        Text::translate(
                            "com.minecolonies.core.founding.tooclosetocolony",
                            vec![Text::literal((128 - *distance).max(100).to_string())],
                        ),
                    );
                }
                return Ok(());
            }
            // TODO(Port): Java loads and checks the full claim square before this window.
            // Check resident chunks now; creation rechecks all of them after loading.
            for chunk in crate::colony_creation::claim_chunks(pos, 4) {
                match crate::colony_manager::read_claim(host, chunk) {
                    Ok(Some(_)) => {
                        let _ = player.tell(
                            host,
                            Text::translate(
                                "com.minecolonies.coremod.gui.colony.create.failed",
                                vec![],
                            ),
                        );
                        return Ok(());
                    }
                    Ok(None) | Err(mod_api::AttachmentError::MissingHolder) => {}
                    Err(error) => return Err(format!("{error:?}")),
                }
            }
            // TODO(Port): read these bounds from MineColonies server configuration.
            if let Some(spawn) = level.respawn_data(host) {
                let distance = crate::colony_creation::spawn_distance(pos, spawn.pos);
                if distance > 30_000.0 {
                    // TODO(Port): show WindowTownHallCantCreateColony with config tooltip.
                    let _ = player.tell(
                        host,
                        Text::translate(
                            "com.minecolonies.core.founding.toofarfromspawn",
                            vec![Text::literal(((distance - 30_000.0) as i32).to_string())],
                        ),
                    );
                    return Ok(());
                }
            }
            let (closest_name, closest_distance) = nearest
                .map(|(name, distance)| (name, distance.saturating_sub(64)))
                .unwrap_or((String::new(), i32::MAX));
            OpenCovenant {
                closest_name,
                closest_distance,
                pos: message.pos,
            }
        };
        if let Some(token) = OPEN.get() {
            token.reply(cx, &result).map_err(|e| format!("{e:?}"))?;
        }
        Ok(())
    });
    let token = reg.play_to_client_typed::<OpenCovenant>(
        PayloadId("minecolonies:open_founding_covenant".into()),
        |message, _| {
            *PENDING.lock().map_err(|e| format!("{e}"))? = Some(message);
            Ok(())
        },
    );
    let _ = OPEN.set(token);
}

pub(crate) fn click(
    host: &dyn mod_api::ClientHost,
    event: &mod_api::RightClickBlockEvent<'_>,
) -> bool {
    let Some(player) = host.local_player() else {
        return false;
    };
    let Some(level) = player.entity().level(host) else {
        return false;
    };
    let Some(state) = level.block_state(host, event.click.pos) else {
        return false;
    };
    if !host
        .block_state_string(state)
        .is_some_and(|id| id.split('[').next() == Some("minecolonies:blockhuttownhall"))
    {
        return false;
    }
    let now = host.millis();
    if now < NEXT_CLICK.load(Ordering::Relaxed) {
        return true;
    }
    NEXT_CLICK.store(now.saturating_add(1000), Ordering::Relaxed);
    let Ok(bytes) = mod_api::encode_payload(
        &GetColonyInfo {
            pos: pack(event.click.pos),
        },
        32,
    ) else {
        return false;
    };
    let _ = host.queue_payload_to_server(&PayloadId(REQUEST.into()), mod_api::PayloadBytes(bytes));
    true
}

pub(crate) fn tick(host: &mut dyn mod_api::ClientHost) {
    if let Some(message) = PENDING.lock().ok().and_then(|mut p| p.take()) {
        let opened = blockui::open_xml_with_handler(host, WINDOW, |event| {
            if event.pane == "cancel" {
                ACTION.store(1, Ordering::Relaxed);
            }
            if event.pane == "create" {
                ACTION.store(2, Ordering::Relaxed);
            }
        })
        .is_ok();
        if opened {
            host.play_local_sound(&mod_api::SoundPlay::ui("minecraft:item.book.page_turn"), 0);
            let name = host
                .local_player()
                .and_then(|player| player.name(host))
                .unwrap_or_default();
            let default_name = host
                .text_string(&Text::translate(
                    "com.minecolonies.coremod.gui.townhall.defaultname",
                    vec![Text::literal(name)],
                ))
                .unwrap_or_default();
            blockui::set_text("colonyname", &default_name);
            let minutes = host
                .clock()
                .map_or(13, |clock| (clock.game_time / 20 / 60 / 100).max(13));
            blockui::set_text_component(
                "text1",
                Text::translate(
                    "com.minecolonies.core.settlementcovenant1",
                    vec![Text::literal(minutes.to_string())],
                ),
            );
            let covenant = if message.closest_distance < 1000 {
                let mut style = mod_api::text::TextStyle::default();
                style.color = Some("red".into());
                Text::translate(
                    "com.minecolonies.core.settlementcovenant3.hasclose",
                    vec![
                        Text::literal(message.closest_name.clone()).with_style(style.clone()),
                        Text::literal(message.closest_distance.to_string()).with_style(style),
                    ],
                )
            } else {
                Text::translate("com.minecolonies.core.settlementcovenant3.noclose", vec![])
            };
            blockui::set_text_component("text3", covenant);
            if let Ok(mut current) = CURRENT.lock() {
                *current = Some(message);
            }
        }
    }
    match ACTION.swap(0, Ordering::Relaxed) {
        1 => {
            blockui::close_xml(host);
            if let Ok(mut current) = CURRENT.lock() {
                *current = None;
            }
        }
        2 => {
            let current = CURRENT.lock().ok().and_then(|mut c| c.take());
            if let Some(current) = current {
                let pos = unpack(current.pos);
                if let Some(&particle) = DRAGON_BREATH.get() {
                    let mut random = minecolonies_data::rand::JavaRandom::new(host.millis() as i64);
                    let options = mod_api::ParticleOptions::simple(particle);
                    for _ in 0..5 {
                        let velocity = std::array::from_fn(|_| random.next_gaussian_java() * 0.02);
                        let mut next_float =
                            || f64::from(random.next_int_java(1 << 24)) / f64::from(1 << 24);
                        let at = [
                            f64::from(pos[0]) + next_float() * 1.2 - 0.6,
                            f64::from(pos[1]) + 1.0 + next_float() * 1.8,
                            f64::from(pos[2]) + next_float() * 1.2 - 0.6,
                        ];
                        let _ = host.add_particle(&options, at, velocity);
                    }
                }
                if let Some(player_pos) = host
                    .local_player()
                    .and_then(|player| player.entity().position(host))
                {
                    let sound = mod_api::SoundPlay::at(
                        "minecraft:block.campfire.crackle",
                        mod_api::SoundSource::Ambient,
                        player_pos.map(|n| n.floor()),
                    )
                    .with_volume(2.5)
                    .with_pitch(0.8);
                    host.play_local_sound(&sound, 0);
                }
                let path = host
                    .local_player()
                    .and_then(|player| player.entity().level(host))
                    .and_then(|level| host.block_entity(level, pos))
                    .and_then(|entity| entity.data(host))
                    .and_then(|tag| match tag.get(&"path".into()) {
                        Some(Tag::String(s)) => Some(s.to_string_lossy()),
                        _ => None,
                    })
                    .unwrap_or_default();
                // TODO(Port): Structurize has not yet exposed its selected client pack.
                let message = crate::colony_creation::CreateColonyMessage {
                    town_hall: current.pos,
                    claim: false,
                    colony_name: blockui::input_text("colonyname").unwrap_or_default(),
                    pack_name: "minecolonies".into(),
                    path_name: path,
                };
                if let Ok(bytes) = mod_api::encode_payload(&message, 32767) {
                    let _ = host.queue_payload_to_server(
                        &PayloadId("minecolonies:create_colony".into()),
                        mod_api::PayloadBytes(bytes),
                    );
                }
            }
            blockui::close_xml(host);
        }
        _ => {}
    }
}

pub(crate) fn clear() {
    if let Ok(mut pending) = PENDING.lock() {
        *pending = None;
    }
    if let Ok(mut current) = CURRENT.lock() {
        *current = None;
    }
    ACTION.store(0, Ordering::Relaxed);
    NEXT_CLICK.store(0, Ordering::Relaxed);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn position_wire_roundtrip() {
        for pos in [[0, 64, 0], [-2, -64, -3], [30_000_000, 319, -30_000_000]] {
            assert_eq!(unpack(pack(pos)), pos);
        }
    }

    #[test]
    fn selects_nearest_horizontally_but_reports_three_dimensional_distance() {
        fn colony(name: &str, pos: [i32; 3]) -> mod_api::Compound {
            let center: mod_api::Compound = [
                ("x".into(), Tag::Int(pos[0])),
                ("y".into(), Tag::Int(pos[1])),
                ("z".into(), Tag::Int(pos[2])),
            ]
            .into();
            [
                ("name".into(), Tag::String(name.into())),
                ("center".into(), Tag::Compound(center)),
            ]
            .into()
        }
        let manager = crate::colony_manager::ColonyManager {
            colonies: vec![colony("high", [0, 200, 0]), colony("near", [3, 0, 4])],
            ..Default::default()
        };
        assert_eq!(closest(&manager, [0, 0, 0]), Some(("high".into(), 200)));
        assert_eq!(
            closest(&crate::colony_manager::ColonyManager::default(), [0; 3]),
            None
        );
    }
}
