//! SDK content declarations for standing/wall and hanging sign pairs.
pub use crate::pure::wood::{SignPlan, WoodBlockKind};

/// Copy a vanilla wooden block's behavior. This does not register a
/// `BlockSetType`; register the declaration in the consumer's `blocks` hook.
pub fn wood_block(id: &str, kind: WoodBlockKind) -> mod_api::Block {
    mod_api::Block::new(id, kind.template())
}

/// Construct SDK declarations for a sign pair. Submit them from the consumer's
/// own `blocks` hook; the SDK validates ownership and cross-references.
pub fn sign_blocks(plan: &SignPlan) -> [mod_api::Block; 2] {
    let (standing_template, wall_template) = plan.templates();
    let mut standing = mod_api::Block::new(&plan.standing_id, standing_template);
    standing.wood_type = Some(plan.wood_type.clone());
    standing.wall_block = Some(plan.wall_id.clone());
    let mut wall = mod_api::Block::new(&plan.wall_id, wall_template).with_item(false);
    wall.wood_type = Some(plan.wood_type.clone());
    [standing, wall]
}
