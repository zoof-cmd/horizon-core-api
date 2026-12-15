//! Action — social action types with face expressions and durations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum Action {
    None = 0,
    Intro = 1,
    Wave = 2,
    Nod = 3,
    Bow = 4,
    Joy = 5,
    Dance = 6,
    Tag = 7,
    Seek = 8,
    Surprise = 9,
    Shy = 10,
    Laugh = 11,
    Goodbye = 12,
    Talk = 13,
    Curious = 14,
}

impl Action {
    /// Face expression ID for the action.
    pub fn face(self) -> i32 {
        match self {
            Action::Intro | Action::Shy => 8,
            Action::Seek => 3,
            Action::Surprise => 6,
            Action::Dance => 9,
            Action::Curious => 15,
            _ => 9,
        }
    }

    /// Duration in ticks.
    pub fn ticks(self) -> i32 {
        match self {
            Action::None => 0,
            Action::Intro => 80,
            Action::Wave => 55,
            Action::Nod => 40,
            Action::Bow => 50,
            Action::Joy => 60,
            Action::Dance => 180,
            Action::Tag => 160,
            Action::Seek => 160,
            Action::Surprise => 40,
            Action::Shy => 60,
            Action::Laugh => 65,
            Action::Goodbye => 60,
            Action::Talk => 70,
            Action::Curious => 60,
        }
    }

    /// Convert from raw ID.
    pub fn of(id: i32) -> Self {
        match id {
            0 => Action::None,
            1 => Action::Intro,
            2 => Action::Wave,
            3 => Action::Nod,
            4 => Action::Bow,
            5 => Action::Joy,
            6 => Action::Dance,
            7 => Action::Tag,
            8 => Action::Seek,
            9 => Action::Surprise,
            10 => Action::Shy,
            11 => Action::Laugh,
            12 => Action::Goodbye,
            13 => Action::Talk,
            14 => Action::Curious,
            _ => Action::None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Action;

    #[test]
    fn original_face_ids_and_durations() {
        assert_eq!(Action::Tag.face(), 9);
        assert_eq!(Action::Surprise.face(), 6);
        assert_eq!(Action::Intro.face(), 8);
        assert_eq!(Action::Seek.face(), 3);
        assert_eq!(Action::Curious.face(), 15);
        assert_eq!(Action::Dance.ticks(), 180);
    }
}

impl Default for Action {
    fn default() -> Self {
        Action::None
    }
}
