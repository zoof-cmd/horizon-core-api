//! Citizen names: name styles from `citizennames/*.json` (`CitizenNameListener`, `CitizenNameFile`)
//! and name generation (`CitizenData.generateName`).

use std::collections::BTreeMap;

use serde_json::Value;

use crate::rand::Rand;

/// `CitizenNameFile.NameOrder`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NameOrder {
    /// Surname first, no middle initial.
    Eastern,
    Western,
}

/// `CitizenNameFile`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NameStyle {
    /// 3: first name, middle initial, surname; 2: first name and surname; otherwise first name only.
    pub parts: u32,
    pub order: NameOrder,
    pub male: Vec<String>,
    pub female: Vec<String>,
    pub surnames: Vec<String>,
}

/// `Constants.LETTERS_IN_THE_ALPHABET`.
const LETTERS: u32 = 26;
/// Attempts before accepting a duplicate name (Java retries forever).
const MAX_TRIES: usize = 1000;

impl NameStyle {
    pub fn parse(json: &Value) -> Result<Self, String> {
        let list = |k: &str| -> Result<Vec<String>, String> {
            json.get(k)
                .and_then(Value::as_array)
                .ok_or(format!("missing '{k}'"))?
                .iter()
                .map(|v| {
                    v.as_str()
                        .map(str::to_owned)
                        .ok_or(format!("'{k}' has a non-string entry"))
                })
                .collect()
        };
        Ok(Self {
            parts: json
                .get("parts")
                .and_then(Value::as_u64)
                .ok_or("missing 'parts'")? as u32,
            order: match json.get("order").and_then(Value::as_str) {
                Some("EASTERN") => NameOrder::Eastern,
                Some("WESTERN") => NameOrder::Western,
                o => return Err(format!("bad 'order': {o:?}")),
            },
            male: list("male_firstname")?,
            female: list("female_firstname")?,
            surnames: list("surnames")?,
        })
    }

    fn format(&self, first: &str, middle: &str, last: &str) -> String {
        match (self.order, self.parts) {
            (NameOrder::Eastern, _) => format!("{last} {first}"),
            (NameOrder::Western, 3) => format!("{first} {middle}. {last}"),
            (NameOrder::Western, 2) => format!("{first} {last}"),
            _ => first.to_owned(),
        }
    }

    fn first_name(&self, rand: &mut dyn Rand, female: bool) -> String {
        pick(rand, if female { &self.female } else { &self.male })
    }

    /// `generateName(rand, female, colony, nameFile)`: a name not in `taken`.
    pub fn generate(
        &self,
        rand: &mut dyn Rand,
        female: bool,
        taken: &dyn Fn(&str) -> bool,
    ) -> String {
        let mut name = String::new();
        for _ in 0..MAX_TRIES {
            let first = self.first_name(rand, female);
            let middle = char::from(b'A' + rand.next_int(LETTERS) as u8).to_string();
            let last = pick(rand, &self.surnames);
            name = self.format(&first, &middle, &last);
            if !taken(&name) {
                break;
            }
        }
        name
    }

    /// `generateName(rand, firstParentName, secondParentName, nameFile)`: a child's name. The
    /// surname (and for 3-part styles the middle initial) comes from the parents; empty parent
    /// names are replaced by random ones.
    pub fn generate_child(
        &self,
        rand: &mut dyn Rand,
        female: bool,
        parent_a: &str,
        parent_b: &str,
        taken: &dyn Fn(&str) -> bool,
    ) -> String {
        let eastern = self.order == NameOrder::Eastern;
        let mut name = String::new();
        for _ in 0..MAX_TRIES {
            let a = if parent_a.is_empty() {
                let f = rand.next_bool();
                self.generate(rand, f, &|_| false)
            } else {
                parent_a.to_owned()
            };
            let b = if parent_b.is_empty() {
                let f = rand.next_bool();
                self.generate(rand, f, &|_| false)
            } else {
                parent_b.to_owned()
            };
            let sa: Vec<&str> = a.split(' ').collect();
            let sb: Vec<&str> = b.split(' ').collect();
            if sa.len() <= 1 || sb.len() <= 1 {
                // Java recurses with that parent's name blanked; a one-part style never ends there.
                if self.parts < 2 && !eastern {
                    return self.generate(rand, female, taken);
                }
                let (pa, pb) = if sa.len() <= 1 {
                    ("", parent_b)
                } else {
                    (parent_a, "")
                };
                return self.generate_child(rand, female, pa, pb, taken);
            }
            let surname_of = |split: &[&str], full: &str| -> String {
                if eastern {
                    split[0].to_owned()
                } else {
                    // `name.replace(firstName, "").trim()`: removes every occurrence, as Java does.
                    full.replace(split[0], "").trim().to_owned()
                }
            };
            let last_word =
                |split: &[&str]| split[if eastern { 0 } else { split.len() - 1 }].to_owned();
            let (middle, last) = if rand.next_bool() {
                if self.parts == 3 {
                    (
                        last_word(&sa)
                            .chars()
                            .next()
                            .map(String::from)
                            .unwrap_or_default(),
                        last_word(&sb),
                    )
                } else {
                    (String::new(), surname_of(&sb, &b))
                }
            } else if self.parts == 3 {
                (
                    last_word(&sb)
                        .chars()
                        .next()
                        .map(String::from)
                        .unwrap_or_default(),
                    last_word(&sa),
                )
            } else {
                (String::new(), surname_of(&sa, &a))
            };
            let first = self.first_name(rand, female);
            name = self.format(&first, &middle, &last);
            if !taken(&name) {
                break;
            }
        }
        name
    }
}

fn pick(rand: &mut dyn Rand, list: &[String]) -> String {
    if list.is_empty() {
        return String::new();
    }
    list[rand.next_int(list.len() as u32) as usize].clone()
}

/// All name styles by file name (`nameFileMap`), e.g. `default`, `japanese`.
#[derive(Debug, Clone, Default)]
pub struct NameStyles {
    pub styles: BTreeMap<String, NameStyle>,
    pub errors: Vec<(String, String)>,
}

impl NameStyles {
    /// From `datapack::read(.., "citizennames")`. Keys are the path without namespace, as in Java.
    pub fn from_json(files: &BTreeMap<String, Value>) -> Self {
        let mut s = Self::default();
        for (id, v) in files {
            let path = id.split_once(':').map_or(id.as_str(), |x| x.1).to_owned();
            match NameStyle::parse(v) {
                Ok(n) => {
                    s.styles.insert(path, n);
                }
                Err(e) => s.errors.push((id.clone(), e)),
            }
        }
        s
    }

    /// `Colony.getCitizenNameFile`: the colony's style, or `default`.
    pub fn get(&self, style: &str) -> Option<&NameStyle> {
        self.styles
            .get(style)
            .or_else(|| self.styles.get("default"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rand::JavaRandom;
    use serde_json::json;

    fn style(parts: u32, order: &str) -> NameStyle {
        NameStyle::parse(&json!({"parts": parts, "order": order,
            "male_firstname": ["Adam", "Bob"], "female_firstname": ["Cleo", "Dana"], "surnames": ["Smith", "Stone"]}))
        .unwrap()
    }

    /// Expected strings come from running the Java `generateName` code under `java.util.Random(77)`.
    #[test]
    fn matches_java() {
        let cases = [
            (
                3,
                "WESTERN",
                "Adam B. Smith",
                "Cleo D. Stone",
                "Cleo A. Stone|Bob J. Stone|Dana B. Smith|Carl N. Brook|Bob S. Stone|Eve S. Stone|Adam S. Smith|Carl B. Stone",
            ),
            (
                2,
                "WESTERN",
                "Adam Smith",
                "Cleo Stone",
                "Cleo Stone|Bob Stone|Dana Smith|Carl Brook|Bob Stone|Eve Stone|Adam Smith|Carl Stone",
            ),
            (
                2,
                "EASTERN",
                "Smith Adam",
                "Stone Cleo",
                "Stone Cleo|Stone Bob|Smith Dana|Brook Carl|Stone Bob|Stone Eve|Smith Adam|Stone Carl",
            ),
        ];
        for (parts, order, pa, pb, want) in cases {
            let s = NameStyle::parse(&json!({"parts": parts, "order": order,
                "male_firstname": ["Adam", "Bob", "Carl"], "female_firstname": ["Cleo", "Dana", "Eve"],
                "surnames": ["Smith", "Stone", "Brook", "Hill"]}))
            .unwrap();
            let mut r = JavaRandom::new(77);
            let free = |_: &str| false;
            let mut got = Vec::new();
            for i in 0..4 {
                got.push(s.generate(&mut r, i % 2 == 0, &free));
            }
            for i in 0..3 {
                got.push(s.generate_child(&mut r, i == 1, pa, pb, &free));
            }
            got.push(s.generate_child(&mut r, false, "", pb, &free));
            assert_eq!(got.join("|"), want, "{parts} {order}");
        }
    }

    #[test]
    fn formats() {
        let mut r = JavaRandom::new(1);
        let w3 = style(3, "WESTERN").generate(&mut r, true, &|_| false);
        let p: Vec<&str> = w3.split(' ').collect();
        assert_eq!(p.len(), 3);
        assert!(p[1].len() == 2 && p[1].ends_with('.'));
        let e = style(2, "EASTERN").generate(&mut r, false, &|_| false);
        assert!(e.starts_with("Smith ") || e.starts_with("Stone "), "{e}");
    }

    #[test]
    fn avoids_taken_names() {
        let s = style(2, "WESTERN");
        let mut r = JavaRandom::new(5);
        let n = s.generate(&mut r, false, &|n| n != "Bob Stone");
        assert_eq!(n, "Bob Stone");
    }

    #[test]
    fn child_takes_parent_surname() {
        let s = style(2, "WESTERN");
        let mut r = JavaRandom::new(9);
        for _ in 0..20 {
            let c = s.generate_child(&mut r, true, "Adam Smith", "Cleo Stone", &|_| false);
            assert!(c.ends_with(" Smith") || c.ends_with(" Stone"), "{c}");
        }
        let s3 = style(3, "WESTERN");
        let c = s3.generate_child(&mut r, false, "Adam B. Smith", "Cleo D. Stone", &|_| false);
        assert!(c.ends_with(". Smith") || c.ends_with(". Stone"), "{c}");
        let e = style(2, "EASTERN");
        let c = e.generate_child(&mut r, false, "Smith Adam", "Stone Cleo", &|_| false);
        assert!(c.starts_with("Smith ") || c.starts_with("Stone "), "{c}");
    }
}
