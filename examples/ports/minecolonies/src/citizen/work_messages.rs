//! Server side of `HireFireMessage` for worker modules.
use mod_api::{PayloadCodec, PayloadId, Registrar, Tag};

#[derive(PayloadCodec)]
struct HireFire {
    dimension: String,
    colony_id: i32,
    building: i64,
    hire: bool,
    citizen_id: i32,
    module_id: i32,
}

pub(crate) fn register(r: &mut dyn Registrar) {
    let mut payloads = r.payload_handlers();
    let mut reg = payloads.registrar("1").optional();
    reg.play_to_server_typed::<HireFire>(PayloadId("minecolonies:hire_fire".into()), |msg, cx| {
        let player = cx.player().map_err(|e| format!("{e:?}"))?;
        let host = cx.server_host().map_err(|e| format!("{e:?}"))?;
        if msg.dimension != host.dimension()
            || player.dimension(host).map(|d| d.to_string()).as_deref() != Some(msg.dimension.as_str())
            || msg.citizen_id <= 0 { return Ok(()); }
        let at = crate::build_request::unpack(msg.building);
        let Some(p) = player.entity().position(host) else { return Ok(()) };
        if p.iter().any(|v| !v.is_finite())
            || p.into_iter().zip(at).map(|(a, b)| {
                let d = i128::from(a.floor() as i32) - i128::from(b);
                d * d
            }).sum::<i128>() > 25 { return Ok(()); }
        if crate::colony_manager::read_claim(host, [at[0].div_euclid(16), at[2].div_euclid(16)])
            .map_err(|e| format!("{e:?}"))? != Some(msg.colony_id) { return Ok(()); }
        let mut manager = crate::colony_manager::read_level(host).map_err(|e| format!("{e:?}"))?;
        let Some(colony) = manager.colonies.iter_mut()
            .find(|c| matches!(c.get(&"id".into()), Some(Tag::Int(id)) if *id == msg.colony_id)) else { return Ok(()) };
        let perms = crate::permissions::read(colony).map_err(|_| "invalid permissions")?;
        if !crate::permissions::allowed(&perms, player.uuid(),
            minecolonies_colony::permissions::Action::ManageHuts, false) { return Ok(()); }
        let Some(level) = player.entity().level(host) else { return Ok(()) };
        let changed = level.with_random(host, |random| {
            super::work::apply_message(colony, at, msg.module_id, msg.citizen_id, msg.hire, random)
        }).flatten();
        if changed == Some(true) {
            crate::colony_manager::write_level(host, manager).map_err(|e| format!("{e:?}"))?;
        }
        Ok(())
    });
}
