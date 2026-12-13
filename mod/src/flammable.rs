//! A block Part answering fire odds on every face.
struct FireOdds { ignite: i32, burn: i32 }

#[mod_api::horizon_part]
impl mod_api::BlockPart for FireOdds {
    fn fire_odds(&self, _: &dyn mod_api::LevelHost, _: &mut mod_api::FireOddsEvent) -> Option<(i32, i32)> {
        Some((self.ignite, self.burn))
    }
}

/// Attach the Part using the consumer's own registrar during registration.
pub fn add(registrar: &mut dyn mod_api::Registrar, id: &str, ignite: i32, burn: i32) {
    let key = registrar.block_key(id);
    registrar.block_part(key, FireOdds { ignite, burn });
}
