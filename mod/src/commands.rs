//! Registration and execution of the SDK's flat command usages.
pub use crate::pure::command::{argument, block_pos, boolean, entity, float, greedy, integer, literal, player, string, word, ArgumentType, Context, Error, Node, Value};
use crate::pure::event::Event;
pub use crate::pure::command::{custom, entities, players};
pub use mod_api::{ChoiceArgument, CommandArgumentType, CommandSuggestion};
use std::sync::{Arc, Mutex};

#[derive(Default)]
pub struct Dispatcher { nodes: Vec<Node> }
impl Dispatcher {
    pub fn get_dispatcher(&mut self) -> &mut Self { self }
    pub fn register(&mut self, node: Node) -> Result<(), Error> {
        node.usages()?;
        self.nodes.push(node);
        Ok(())
    }
}
pub struct RegistryAccess;
#[derive(Clone, Copy)]
pub enum Environment { Server }
pub type Registration = dyn Fn(&mut Dispatcher, &RegistryAccess, Environment) + Send + Sync;
pub static REGISTRATION: Event<Registration> = Event::new();
impl Event<Registration> {
    pub fn register(&self, f: impl Fn(&mut Dispatcher, &RegistryAccess, Environment) + Send + Sync + 'static) {
        self.register_arc(Arc::new(f));
    }
}
static TREES: Mutex<Vec<Arc<Node>>> = Mutex::new(Vec::new());
type ServerCommand = dyn Fn(&mut dyn mod_api::ServerHost, &[&str], &[(&str, Value)]) -> String + Send + Sync;
static SERVER: Mutex<Vec<(&'static str, Arc<ServerCommand>)>> = Mutex::new(Vec::new());
/// Attach a host-aware executor to a registered command root. It runs only after
/// the normal tree has accepted the arguments and permission level.
pub fn server_executor(root: &'static str,
    execute: impl Fn(&mut dyn mod_api::ServerHost, &[&str], &[(&str, Value)]) -> String + Send + Sync + 'static) {
    SERVER.lock().unwrap_or_else(|e| e.into_inner()).push((root, Arc::new(execute)));
}

pub(crate) fn register(event: &mut mod_api::RegisterCommandsEvent<'_>) {
    let mut dispatcher = Dispatcher::default();
    for listener in REGISTRATION.listeners() { listener(&mut dispatcher, &RegistryAccess, Environment::Server); }
    crate::forge::NeoForge::EVENT_BUS.post::<crate::forge::event::RegisterCommandsEvent>(&mut dispatcher);
    for tree in &dispatcher.nodes {
        if let Ok(usages) = tree.usages() {
            for (usage, level) in usages { event.commands.push(mod_api::Command::op(&usage, level)); }
        }
    }
    *TREES.lock().unwrap_or_else(|e| e.into_inner()) = dispatcher.nodes.into_iter().map(Arc::new).collect();
}

pub(crate) fn run(host: &mut dyn mod_api::ServerHost, event: &mut mod_api::RunModCommandEvent<'_>) -> mod_api::Flow {
    let invocation = event.command;
    let literals: Vec<_> = invocation.literals.iter().map(String::as_str).collect();
    let args: Option<Vec<_>> = invocation.arguments.iter().map(|arg| {
        let value = match &arg.value {
            mod_api::CommandArgumentValue::Integer(v) => Value::Integer(*v),
            mod_api::CommandArgumentValue::Number(v) => Value::Float(*v),
            mod_api::CommandArgumentValue::Boolean(v) => Value::Boolean(*v),
            mod_api::CommandArgumentValue::String(v) => Value::Word(v.clone()),
            mod_api::CommandArgumentValue::BlockPos(v) => Value::BlockPos(*v),
            mod_api::CommandArgumentValue::Player(p) => Value::Player(p.uuid().to_string()),
            mod_api::CommandArgumentValue::Entity(e) => Value::Entity(e.id().to_string()),
            mod_api::CommandArgumentValue::Players(ps) => Value::Players(ps.iter().map(|p| p.uuid()).collect()),
            mod_api::CommandArgumentValue::Entities(es) => Value::Entities(es.iter().map(|e| e.id()).collect()),
            mod_api::CommandArgumentValue::Custom { kind, value, .. } => Value::Custom(kind.clone(), value.clone()),
            _ => return None,
        };
        Some((arg.name.as_str(), value))
    }).collect();
    let Some(args) = args else { return mod_api::Flow::Continue; };
    let trees = TREES.lock().unwrap_or_else(|e| e.into_inner()).clone();
    for tree in trees.iter() {
        match tree.execute_with_feedback(&literals, &args, event.source.permission().level()) {
            Ok((_, lines)) => {
                let executor = SERVER.lock().unwrap_or_else(|e| e.into_inner()).iter()
                    .find(|(root, _)| literals.first() == Some(root)).map(|(_, f)| f.clone());
                if let Some(execute) = executor {
                    let feedback = execute(host, &literals, &args);
                    let _ = host.commands().feedback(mod_api::Text::literal(feedback));
                }
                for line in lines { let _ = host.commands().feedback(mod_api::Text::literal(line)); }
                return mod_api::Flow::Cancel;
            }
            Err(Error::NoMatch) => {}
            Err(_) => return mod_api::Flow::Cancel,
        }
    }
    mod_api::Flow::Continue
}
