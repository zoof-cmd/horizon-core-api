//! Register rules on the owning mod's registrar; keep its typed key for level reads.
use mod_api::{BoolGameRuleKey, IntGameRuleKey, GameRuleError, ServerHost, LevelRef, Registrar};

pub struct Category<'a>(pub &'a str);
pub struct BooleanValue(bool);
pub struct IntegerValue(i32, i32, i32);
impl BooleanValue {
    pub const fn create(default: bool) -> Self { Self(default) }
}
impl IntegerValue {
    pub const fn create(default: i32) -> Self { Self(default, i32::MIN, i32::MAX) }
    pub const fn bounded(default: i32, min: i32, max: i32) -> Self { Self(default, min, max) }
}
pub struct GameRuleFactory;
impl GameRuleFactory {
    pub const fn create_boolean_rule(default: bool) -> BooleanValue { BooleanValue::create(default) }
    pub const fn create_int_rule(default: i32) -> IntegerValue { IntegerValue::create(default) }
}

pub trait Declaration {
    type Key;
    fn install(self, r: &mut dyn Registrar, name: &str, category: &str) -> Result<Self::Key, GameRuleError>;
}
impl Declaration for BooleanValue {
    type Key = BoolGameRuleKey;
    fn install(self, r: &mut dyn Registrar, name: &str, category: &str) -> Result<Self::Key, GameRuleError> {
        r.game_rule_bool(name, category, self.0)
    }
}
impl Declaration for IntegerValue {
    type Key = IntGameRuleKey;
    fn install(self, r: &mut dyn Registrar, name: &str, category: &str) -> Result<Self::Key, GameRuleError> {
        r.game_rule_int(name, category, self.0, self.1, self.2)
    }
}
pub struct GameRules;
impl GameRules {
    pub fn register<D: Declaration>(r: &mut dyn Registrar, name: &str, category: Category<'_>, value: D)
        -> Result<D::Key, GameRuleError> {
        value.install(r, name, category.0)
    }
}
pub trait LevelRules {
    fn get_game_rules(self, host: &dyn ServerHost) -> Rules<'_>;
}
impl LevelRules for LevelRef {
    fn get_game_rules(self, host: &dyn ServerHost) -> Rules<'_> { Rules(host, self) }
}
pub struct Rules<'a>(&'a dyn ServerHost, LevelRef);
impl Rules<'_> {
    pub fn get_boolean(&self, key: BoolGameRuleKey) -> Option<bool> { self.0.level_game_rule_bool(self.1, key) }
    pub fn get_int(&self, key: IntGameRuleKey) -> Option<i32> { self.0.level_game_rule_int(self.1, key) }
}
