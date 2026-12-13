//! Game-independent subset of a Brigadier command tree.
use std::sync::Arc;
use std::cell::RefCell;

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Integer(i32), Float(f64), Boolean(bool), Word(String), String(String),
    Greedy(String), Entity(String), Player(String), BlockPos([i32; 3]),
    Entities(Vec<u32>), Players(Vec<u128>), Custom(String, String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error { UnsupportedShape, InvalidArgument(String), NoMatch, Permission }

#[derive(Clone, Debug)]
pub enum ArgumentType {
    Integer(i32, i32), Float, Boolean, Word, String, Greedy, Entity, Player, BlockPos,
    Entities, Players, Custom(&'static str),
}

pub fn integer(min: i32, max: i32) -> ArgumentType { ArgumentType::Integer(min, max) }
pub fn float() -> ArgumentType { ArgumentType::Float }
pub fn boolean() -> ArgumentType { ArgumentType::Boolean }
pub fn word() -> ArgumentType { ArgumentType::Word }
pub fn string() -> ArgumentType { ArgumentType::String }
pub fn greedy() -> ArgumentType { ArgumentType::Greedy }
pub fn entity() -> ArgumentType { ArgumentType::Entity }
pub fn player() -> ArgumentType { ArgumentType::Player }
pub fn players() -> ArgumentType { ArgumentType::Players }
pub fn entities() -> ArgumentType { ArgumentType::Entities }
/// Fully qualified id of a type registered by the consumer's registrar.
pub fn custom(id: &'static str) -> ArgumentType { ArgumentType::Custom(id) }
pub fn block_pos() -> ArgumentType { ArgumentType::BlockPos }

impl ArgumentType {
    pub fn usage_kind(&self) -> &'static str {
        match self {
            Self::Integer(..) => "integer", Self::Float => "number", Self::Boolean => "boolean",
            Self::Word | Self::String => "word", Self::Greedy => "text",
            Self::Entity => "entity", Self::Player => "player", Self::BlockPos => "block_pos",
            Self::Entities => "entities", Self::Players => "players", Self::Custom(id) => id,
        }
    }
    pub fn parse(&self, input: &str) -> Result<Value, Error> {
        let invalid = || Error::InvalidArgument(input.into());
        match self {
            Self::Integer(min, max) => input.parse::<i32>().ok().filter(|n| min <= n && n <= max)
                .map(Value::Integer).ok_or_else(invalid),
            Self::Float => input.parse::<f64>().ok().filter(|n| n.is_finite()).map(Value::Float).ok_or_else(invalid),
            Self::Boolean => match input { "true" => Ok(Value::Boolean(true)), "false" => Ok(Value::Boolean(false)), _ => Err(invalid()) },
            Self::Word if !input.is_empty() && !input.chars().any(char::is_whitespace) => Ok(Value::Word(input.into())),
            Self::String if !input.is_empty() => Ok(Value::String(input.into())),
            Self::Greedy if !input.is_empty() => Ok(Value::Greedy(input.into())),
            // Entity and player selectors, and relative positions, require the server.
            _ => Err(invalid()),
        }
    }
    fn accepts(&self, value: &Value) -> bool {
        match (self, value) {
            (Self::Integer(min, max), Value::Integer(n)) => min <= n && n <= max,
            (Self::Float, Value::Float(n)) => n.is_finite(),
            (Self::Entities, Value::Entities(ids)) => !ids.is_empty(),
            (Self::Players, Value::Players(ids)) => !ids.is_empty(),
            (Self::Custom(id), Value::Custom(kind, _)) => *id == kind,
            (Self::Boolean, Value::Boolean(_)) | (Self::Word, Value::Word(_))
            | (Self::String, Value::String(_) | Value::Word(_)) | (Self::Greedy, Value::Greedy(_) | Value::Word(_))
            | (Self::Entity, Value::Entity(_)) | (Self::Player, Value::Player(_))
            | (Self::BlockPos, Value::BlockPos(_)) => true,
            _ => false,
        }
    }
}

#[derive(Default)]
pub struct Context { values: Vec<(String, Value)>, feedback: RefCell<Vec<String>> }
impl Context {
    pub fn get(&self, name: &str) -> Option<&Value> { self.values.iter().rev().find(|(n, _)| n == name).map(|(_, v)| v) }
    pub fn get_integer(&self, name: &str) -> Option<i32> { match self.get(name) { Some(Value::Integer(n)) => Some(*n), _ => None } }
    pub fn get_float(&self, name: &str) -> Option<f64> { match self.get(name) { Some(Value::Float(n)) => Some(*n), _ => None } }
    pub fn get_boolean(&self, name: &str) -> Option<bool> { match self.get(name) { Some(Value::Boolean(n)) => Some(*n), _ => None } }
    pub fn get_word(&self, name: &str) -> Option<&str> { match self.get(name) { Some(Value::Word(v)) => Some(v), _ => None } }
    pub fn get_string(&self, name: &str) -> Option<&str> { match self.get(name) { Some(Value::Word(v) | Value::String(v) | Value::Greedy(v) | Value::Custom(_, v)) => Some(v), _ => None } }
    pub fn get_player_uuid(&self, name: &str) -> Option<u128> { self.get_player(name)?.parse().ok() }
    pub fn get_entity_id(&self, name: &str) -> Option<u32> { self.get_entity(name)?.parse().ok() }
    pub fn get_players(&self, name: &str) -> Option<&[u128]> { match self.get(name)? { Value::Players(ids) => Some(ids), _ => None } }
    pub fn get_entities(&self, name: &str) -> Option<&[u32]> { match self.get(name)? { Value::Entities(ids) => Some(ids), _ => None } }
    pub fn get_entity(&self, name: &str) -> Option<&str> { match self.get(name) { Some(Value::Entity(v)) => Some(v), _ => None } }
    pub fn get_player(&self, name: &str) -> Option<&str> { match self.get(name) { Some(Value::Player(v)) => Some(v), _ => None } }
    pub fn get_block_pos(&self, name: &str) -> Option<[i32; 3]> { match self.get(name) { Some(Value::BlockPos(v)) => Some(*v), _ => None } }
    pub fn reply(&self, message: impl Into<String>) { self.feedback.borrow_mut().push(message.into()); }
}

enum Kind { Literal(String), Argument(String, ArgumentType) }
type Executor = dyn Fn(&Context) -> i32 + Send + Sync;
pub struct Node { kind: Kind, children: Vec<Node>, execute: Option<Arc<Executor>>, permission: u8 }
pub fn literal(name: &str) -> Node { Node::new(Kind::Literal(name.into())) }
pub fn argument(name: &str, kind: ArgumentType) -> Node { Node::new(Kind::Argument(name.into(), kind)) }
impl Node {
    fn new(kind: Kind) -> Self { Self { kind, children: Vec::new(), execute: None, permission: 0 } }
    pub fn then(mut self, node: Node) -> Self { self.children.push(node); self }
    pub fn executes(mut self, f: impl Fn(&Context) -> i32 + Send + Sync + 'static) -> Self { self.execute = Some(Arc::new(f)); self }
    pub fn requires(mut self, permission: u8) -> Self { self.permission = permission; self }
    pub fn usages(&self) -> Result<Vec<(String, u8)>, Error> {
        let mut result = Vec::new();
        self.collect(&mut Vec::new(), false, false, 0, &mut result)?;
        Ok(result)
    }
    fn collect(&self, path: &mut Vec<String>, seen_arg: bool, seen_greedy: bool, level: u8, out: &mut Vec<(String, u8)>) -> Result<(), Error> {
        if seen_greedy { return Err(Error::UnsupportedShape); }
        let (part, is_arg, is_greedy) = match &self.kind {
            Kind::Literal(s) if !seen_arg => (s.clone(), false, false),
            Kind::Literal(_) => return Err(Error::UnsupportedShape),
            Kind::Argument(n, t) => (format!("<{n}:{}>", t.usage_kind()), true, matches!(t, ArgumentType::Greedy)),
        };
        path.push(part);
        let level = level.max(self.permission);
        if self.execute.is_some() { out.push((path.join(" "), level)); }
        for child in &self.children { child.collect(path, seen_arg || is_arg, is_greedy, level, out)?; }
        path.pop();
        Ok(())
    }
    pub fn execute(&self, literals: &[&str], args: &[(&str, Value)], permission: u8) -> Result<i32, Error> {
        self.run(literals, args, permission, &mut Context::default())
    }
    pub fn execute_with_feedback(&self, literals: &[&str], args: &[(&str, Value)], permission: u8) -> Result<(i32, Vec<String>), Error> {
        let mut ctx = Context::default();
        let result = self.run(literals, args, permission, &mut ctx)?;
        Ok((result, ctx.feedback.into_inner()))
    }
    fn run(&self, literals: &[&str], args: &[(&str, Value)], permission: u8, ctx: &mut Context) -> Result<i32, Error> {
        let (literals, args) = match &self.kind {
            Kind::Literal(name) if literals.first() == Some(&name.as_str()) => (&literals[1..], args),
            Kind::Argument(name, kind) if literals.is_empty() && args.first().is_some_and(|(n, _)| *n == name) => {
                let v = &args[0].1;
                if !kind.accepts(v) { return Err(Error::InvalidArgument(name.clone())); }
                ctx.values.push((name.clone(), v.clone()));
                (literals, &args[1..])
            }
            _ => return Err(Error::NoMatch),
        };
        if permission < self.permission { return Err(Error::Permission); }
        if literals.is_empty() && args.is_empty() {
            if let Some(f) = &self.execute { return Ok(f(ctx)); }
        }
        for child in &self.children {
            let len = ctx.values.len();
            let result = child.run(literals, args, permission, ctx);
            ctx.values.truncate(len);
            if result != Err(Error::NoMatch) { return result; }
        }
        Err(Error::NoMatch)
    }
}
