use std::collections::BTreeMap;
use std::time::{Duration, Instant};

#[derive(Clone, Debug, PartialEq)]
pub struct TeleportLocation {
    pub dimension: String,
    pub pos: [f64; 3],
    pub rotation: [f32; 2],
}

pub fn valid_name(name: &str) -> bool {
    (1..=32).contains(&name.encode_utf16().count()) &&
        !name.chars().any(|c| c.is_control() || matches!(c, '/' | '\\' | '.' | '%'))
}

#[derive(Clone, Debug)]
pub struct TpaRequest {
    pub sender: u128,
    pub target: u128,
    pub here: bool,
    pub sent: Instant,
}

#[derive(Default)]
pub struct TeleportHelper {
    pending: BTreeMap<(u128, bool), TpaRequest>,
    cooldown: BTreeMap<u128, Instant>,
    pub last: BTreeMap<u128, TeleportLocation>,
}
impl TeleportHelper {
    pub fn request(&mut self, sender: u128, target: u128, here: bool, now: Instant) -> Result<(), u64> {
        if let Some(t) = self.cooldown.get(&sender) {
            let elapsed = now.duration_since(*t).as_secs();
            if elapsed < 5 { return Err(5 - elapsed); }
        }
        self.pending.insert((target, here), TpaRequest { sender, target, here, sent: now });
        self.cooldown.insert(sender, now);
        Ok(())
    }
    pub fn take(&mut self, target: u128) -> Option<TpaRequest> {
        self.pending.remove(&(target, false)).or_else(|| self.pending.remove(&(target, true)))
    }
    pub fn expire(&mut self, now: Instant, timeout: Duration) -> Vec<TpaRequest> {
        let mut expired = Vec::new();
        self.pending.retain(|_, r| {
            if now.duration_since(r.sent) <= timeout { return true; }
            expired.push(r.clone());
            false
        });
        expired
    }
    pub fn disconnect(&mut self, id: u128) {
        self.pending.retain(|_, r| r.sender != id && r.target != id);
        self.cooldown.remove(&id);
    }
}
