//! Journalled transfers between item or fluid storage slots. Amounts use the handler's native units.
use mod_api::{ResourceHandler, ServerHost, HostTransaction};
/// Ask a journalled storage how much it really accepts; abort the probe even on full success.
pub fn simulate_insert<R>(host: &mut dyn ServerHost, storage: &dyn ResourceHandler<R>, index: usize, resource: &R, amount: u32) -> u32 {
    let result: Result<(), u32> = host.transaction(|host, tx| Err(storage.insert(host, tx, index, resource, amount)));
    result.unwrap_err()
}
/// Move exactly the requested amount between distinct slots. A partial extraction or insertion aborts both writes.
pub fn move_exact<R>(host: &mut dyn ServerHost, from: (&dyn ResourceHandler<R>, usize), to: (&dyn ResourceHandler<R>, usize), resource: &R, amount: u32) -> bool {
    host.transaction(|host, tx| {
        if from.0.extract(host, tx, from.1, resource, amount) == amount && to.0.insert(host, tx, to.1, resource, amount) == amount { Ok(()) } else { Err(()) }
    }).is_ok()
}
