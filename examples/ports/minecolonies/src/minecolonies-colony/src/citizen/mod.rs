//! The citizen model (`CitizenData` and its handlers).

pub mod data;
pub mod happiness;
pub mod needs;
pub mod skills;

pub use data::{CitizenData, JobStatus, NewCitizen};
pub use happiness::{HappinessContext, HappinessHandler, Modifier, ModifierKind, Supplier};
pub use skills::{Home, Skill, SkillData, Skills, xp_for_next_level};
