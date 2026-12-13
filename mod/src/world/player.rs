use mod_api::*;

pub struct Player<'a> {
    host: &'a mut dyn ServerHost,
    player: PlayerRef,
}
pub type ServerPlayer<'a> = Player<'a>;

impl<'a> Player<'a> {
    pub fn new(host: &'a mut dyn ServerHost, player: PlayerRef) -> Self { Self { host, player } }
    attachment_methods!(|this: &Self| Holder::Player(this.player.uuid()));
    pub fn send_system_message(&mut self, text: Text) -> Result<bool, TextFormError> {
        self.player.tell(self.host, text)
    }
    pub fn display_client_message(&mut self, text: Text, actionbar: bool) -> Result<bool, TextFormError> {
        if actionbar { self.player.action_bar(self.host, text) } else { self.send_system_message(text) }
    }
    /// Snapshot with slot numbers, not a live inventory.
    pub fn get_inventory(&self) -> Option<Vec<(u32, ItemStack)>> {
        self.player.inventory_slots(self.host)
    }
    /// Outer None means the player or slot is unavailable; inner None is an empty slot.
    pub fn get_item(&self, slot: u32) -> Option<Option<ItemStack>> {
        if slot > 42 { return None; }
        Some(self.get_inventory()?.into_iter().find_map(|(at, stack)| (at == slot).then_some(stack)))
    }
    /// Count all matching item identities across the SDK inventory snapshot.
    pub fn count(&self, item: ItemKey) -> Option<u64> {
        Some(crate::pure::inventory_count::total(self.get_inventory()?.into_iter()
            .filter_map(|(_, stack)| (stack.item() == item).then_some(stack.count()))))
    }
    /// Remove at most `count` from one slot. No stack is returned if the SDK write fails.
    pub fn remove_item(&mut self, slot: u32, count: u32) -> Option<Result<Option<ItemStack>, PlayerDataRefusal>> {
        let Some(stack) = self.get_item(slot)? else { return Some(Ok(None)) };
        let split = stack.split(count);
        if split.taken.is_none() { return Some(Ok(None)); }
        let result = match split.remainder {
            Some(remaining) => self.player.update_inventory_slot(self.host, slot, remaining),
            None => self.player.set_inventory_slot(self.host, slot, None),
        };
        Some(result.map(|()| split.taken))
    }
    /// Uses /give semantics: overflow drops for this player.
    pub fn add_item(&mut self, stack: ItemStack) -> Result<(), PlayerDataRefusal> {
        self.player.give_stack(self.host, stack)
    }
    /// Some(stack) is the refused toss: restore it to the caller's inventory.
    pub fn drop(&mut self, stack: ItemStack, thrown_by_player: bool) -> Result<Option<ItemStack>, StackWriteError> {
        self.player.drop_stack(self.host, stack, thrown_by_player)
    }
    pub fn give_experience_points(&mut self, points: u32) -> bool {
        self.player.give_experience_points(self.host, points)
    }
    pub fn give_experience_levels(&mut self, levels: i32) -> bool {
        self.player.give_levels(self.host, levels)
    }
    pub fn get_main_hand_item(&self) -> Option<ItemStack> { self.get_item_in_hand(Hand::Main) }
    pub fn get_item_in_hand(&self, hand: Hand) -> Option<ItemStack> {
        self.host.living(self.player.entity())?.hand_item(self.host, hand)
    }
    pub fn is_creative(&self) -> Option<bool> { self.player.is_creative(self.host) }
    pub fn is_spectator(&self) -> Option<bool> { self.player.is_spectator(self.host) }
    pub fn teleport_to(&mut self, pos: Vec3) -> bool {
        self.player.entity().teleport_to(self.host, super::xyz(pos), None)
    }
    pub fn get_cooldowns(&mut self) -> ItemCooldowns<'_> {
        ItemCooldowns { host: self.host, player: self.player }
    }
}

pub struct ItemCooldowns<'a> {
    host: &'a mut dyn ServerHost,
    player: PlayerRef,
}
impl ItemCooldowns<'_> {
    pub fn add_cooldown(&mut self, stack: &ItemStack, ticks: i32) -> bool {
        let group = self.host.item_cooldown_group(stack);
        self.player.set_item_cooldown(self.host, &group, ticks)
    }
}
