//! Game-independent construction of a stripped block state.
pub fn stripped_state(source: &str, destination: &str) -> String {
    let axis = source.split_once('[').and_then(|(_, properties)| {
        properties.trim_end_matches(']').split(',').find_map(|p| p.strip_prefix("axis="))
    });
    match axis {
        Some(axis) => format!("{destination}[axis={axis}]"),
        None => destination.to_owned(),
    }
}
