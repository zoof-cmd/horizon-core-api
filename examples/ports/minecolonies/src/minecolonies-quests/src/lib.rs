//! MineColonies quests: templates from datapack JSON and a colony's quest state.
//!
//! - [`template`]: `colony/quests/**.json` → [`QuestTemplate`] (triggers, objectives, dialogues, rewards).
//! - [`expr`]: `triggerOrder` expressions (a literal port of the Java parser) and the NBT matcher.
//! - [`manager`]: [`QuestManager`]: offering quests, dialogues, objective progress and rewards.
//!   The platform implements [`QuestColony`] and [`Inventory`] and applies [`QuestEvent`]s.

pub mod expr;
pub mod manager;
pub mod template;

pub use manager::{
    CitizenId, Conversation, Inventory, PlayerId, QuestColony, QuestEvent, QuestInstance,
    QuestManager, Reply,
};
pub use template::{
    Answer, Dialogue, Objective, ObjectiveKind, QuestRegistry, QuestTemplate, Reward, Text,
    Trigger, read_datapacks,
};
