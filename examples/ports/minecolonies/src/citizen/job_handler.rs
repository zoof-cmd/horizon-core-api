//! Model selection from Java `CitizenJobHandler.setModelDependingOnJob`.

/// A job supplies its own model; otherwise housing determines the adult model.
/// TODO(Port) group 5: connect the result to entity model data and, on job
/// change, create AI, initialize entity values and dispatch guard advancements.
pub(crate) fn model<'a>(child: bool, home_level: Option<i32>, job_model: Option<&'a str>) -> &'a str {
    if child { return "minecolonies:child"; }
    if let Some(model) = job_model { return model; }
    match home_level {
        Some(3) => "minecolonies:citizen",
        Some(4) => "minecolonies:noble",
        Some(5) => "minecolonies:aristocrat",
        _ => "minecolonies:settler",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn child_model_overrides_job_and_home() {
        assert_eq!(model(true, Some(5), Some("minecolonies:builder")), "minecolonies:child");
    }

    #[test]
    fn adults_use_job_model_or_home_level() {
        assert_eq!(model(false, Some(5), Some("minecolonies:builder")), "minecolonies:builder");
        assert_eq!(model(false, None, None), "minecolonies:settler");
        assert_eq!(model(false, Some(2), None), "minecolonies:settler");
        assert_eq!(model(false, Some(3), None), "minecolonies:citizen");
        assert_eq!(model(false, Some(4), None), "minecolonies:noble");
        assert_eq!(model(false, Some(5), None), "minecolonies:aristocrat");
        assert_eq!(model(false, Some(6), None), "minecolonies:settler");
    }
}
