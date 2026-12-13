use crate::teleport_helper::{TeleportLocation, valid_name};
use horizon_core_api::pure::bedrock::json::{parse, Value};
use std::{collections::BTreeMap, fs, path::{Path, PathBuf}};

pub type Places = BTreeMap<(Option<u128>, String), TeleportLocation>;
pub struct TeleportDataManager {
    pub places: Places,
    pub max_homes: usize,
    pub timeout: u64,
    pub messages: BTreeMap<String, String>,
    dir: PathBuf,
}

fn object(source: &str) -> Result<BTreeMap<String, Value>, String> {
    match parse(source).map_err(|e| e.to_string())? {
        Value::Object(fields) => Ok(fields.into_iter().collect()),
        _ => Err("expected JSON object".into()),
    }
}
fn read(path: &Path, fallback: &str) -> Result<String, String> {
    match fs::read_to_string(path) {
        Ok(s) => Ok(s),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(fallback.into()),
        Err(e) => Err(e.to_string()),
    }
}

impl TeleportDataManager {
    pub fn load(dir: PathBuf) -> Result<Self, String> {
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let config = dir.join("config.json");
        if !config.exists() {
            fs::write(&config, r#"{"maxHomes":5,"language":"zh_cn","tpaTimeoutSeconds":30}"#)
                .map_err(|e| e.to_string())?;
        }
        let settings = object(&fs::read_to_string(config).map_err(|e| e.to_string())?)?;
        let number = |key, default| match settings.get(key) {
            None => Ok(default),
            Some(Value::Number(n)) if n.fract() == 0. && (0.0..=i32::MAX as f64).contains(n) => Ok(*n as u64),
            _ => Err(format!("invalid {key}")),
        };
        let lang = match settings.get("language") {
            Some(Value::String(s)) if s == "en_us" => include_str!("../assets/neoteleport/lang/en_us.json"),
            _ => include_str!("../assets/neoteleport/lang/zh_cn.json"),
        };
        let messages = object(lang)?.into_iter().filter_map(|(key, value)| {
            if let Value::String(text) = value { Some((key, text)) } else { None }
        }).collect();
        let places = decode(&read(&dir.join("locations.tsv"), "")?).ok_or("bad locations file")?;
        Ok(Self { dir, places, messages, max_homes: number("maxHomes", 5)? as usize,
            timeout: number("tpaTimeoutSeconds", 30)? })
    }
    pub fn text(&self, key: &str, arg: &str) -> String {
        let Some(msg) = self.messages.get(&format!("neoteleport.command.{key}")) else { return key.into() };
        if msg.contains("%s") { msg.replacen("%s", arg, 1) } else { msg.replacen("%d", arg, 1) }
    }
    pub fn edit(&mut self, owner: Option<u128>, name: &str, new: Option<TeleportLocation>) -> Result<(), String> {
        let mut places = self.places.clone();
        let key = (owner, name.to_owned());
        if !valid_name(name) { return Err(self.text("invalid_name", "")); }
        let kind = if owner.is_some() { "home" } else { "warp" };
        if let Some(location) = new {
            if places.contains_key(&key) { return Err(self.text(&format!("{kind}.already_exists"), name)); }
            if owner.is_some() && places.keys().filter(|(id, _)| *id == owner).count() >= self.max_homes {
                return Err(self.text("home.limit_reached", &self.max_homes.to_string()));
            }
            places.insert(key, location);
        } else if places.remove(&key).is_none() {
            return Err(self.text(&format!("{kind}.not_found"), name));
        }
        let temp = self.dir.join("locations.tmp");
        fs::write(&temp, encode(&places)).and_then(|_| fs::rename(temp, self.dir.join("locations.tsv")))
            .map_err(|_| self.text("error", ""))?;
        self.places = places;
        Ok(())
    }
}

// Names cannot contain controls. No player-provided value becomes a path.
pub fn encode(places: &Places) -> String {
    let mut out = String::new();
    for ((owner, name), loc) in places {
        let who = owner.map(|id| id.to_string()).unwrap_or_default();
        let [x,y,z] = loc.pos;
        let [yaw,pitch] = loc.rotation;
        out.push_str(&format!("{who}\t{name}\t{}\t{x}\t{y}\t{z}\t{yaw}\t{pitch}\n", loc.dimension));
    }
    out
}
pub fn decode(source: &str) -> Option<Places> {
    let mut places = Places::new();
    for line in source.lines() {
        let mut f = line.split('\t');
        let owner = match f.next()? { "" => None, id => Some(id.parse().ok()?) };
        let name = f.next()?;
        let dimension = f.next()?.to_owned();
        let [x,y,z,a,b] = std::array::from_fn(|_| f.next().and_then(|v| v.parse::<f64>().ok()));
        let loc = TeleportLocation { dimension, pos: [x?,y?,z?], rotation: [a? as f32,b? as f32] };
        if !valid_name(name) || loc.dimension.is_empty() || f.next().is_some()
            || !loc.pos.iter().all(|x| x.is_finite()) || !loc.rotation.iter().all(|x| x.is_finite())
            || places.insert((owner, name.to_owned()), loc).is_some() { return None; }
    }
    Some(places)
}
