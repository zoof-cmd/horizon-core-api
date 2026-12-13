//! Owner and id must travel together when addressing a registered key mapping.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyIdentity {
    pub owner: String,
    pub id: String,
}

impl KeyIdentity {
    pub fn new(owner: &str, id: &str) -> Self {
        Self { owner: owner.to_owned(), id: id.to_owned() }
    }
}
