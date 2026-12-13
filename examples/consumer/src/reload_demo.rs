use horizon_core_api::pure::bedrock::json::{self, Value};
use horizon_core_api::resources::SERVER_RELOAD_LISTENERS;
use mod_api::{FileToIdConverter, Identifier, ReloadApply, ReloadResourceError, ServerHost, ServerReloadContext, ServerReloadListener, Text};
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

static GREETING: Mutex<Option<String>> = Mutex::new(None);
static REVISION: AtomicU64 = AtomicU64::new(0);
static REPORTED: AtomicU64 = AtomicU64::new(0);
static JOIN_PENDING: AtomicBool = AtomicBool::new(false);

struct Greeting;
impl ServerReloadListener for Greeting {
    fn prepare(&self, context: &ServerReloadContext) -> Result<Box<dyn ReloadApply>, ReloadResourceError> {
        let id = Identifier::parse("hca_consumer:greeting").expect("valid resource id");
        let fail = |message: String| ReloadResourceError::from((id.clone(), message));
        let bytes = context.read(&id).ok_or_else(|| fail("missing greeting".into()))?;
        let text = std::str::from_utf8(bytes).map_err(|e| fail(e.to_string()))?;
        let Value::Object(fields) = json::parse(text).map_err(|e| fail(e.to_string()))? else {
            return Err(fail("expected a JSON object".into()));
        };
        let greeting = fields.into_iter().find_map(|(key, value)| match (key.as_str(), value) {
            ("greeting", Value::String(value)) => Some(value),
            _ => None,
        }).ok_or_else(|| fail("missing string greeting".into()))?;
        Ok(<dyn ReloadApply>::new(move || {
            *GREETING.lock().unwrap_or_else(|e| e.into_inner()) = Some(greeting);
            REVISION.fetch_add(1, Ordering::Release);
        }))
    }
}

pub fn register() {
    SERVER_RELOAD_LISTENERS.register(|_, event| {
        event.listeners.add_listener(
            Identifier::parse("hca_consumer:greeting").expect("valid listener id"),
            FileToIdConverter::json("hca").expect("valid resource directory"),
            Arc::new(Greeting),
        ).expect("unique reload listener");
    });
}

pub fn join() { JOIN_PENDING.store(true, Ordering::Release); }

pub fn tick(host: &mut dyn ServerHost) {
    let revision = REVISION.load(Ordering::Acquire);
    if revision == 0 || host.players().server_players().is_empty() { return; }
    if revision == REPORTED.load(Ordering::Acquire) && !JOIN_PENDING.swap(false, Ordering::AcqRel) { return; }
    JOIN_PENDING.store(false, Ordering::Release);
    if let Some(greeting) = GREETING.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
        let _ = host.messages().broadcast(Text::literal(format!("hca_consumer: reload={revision} greeting={greeting}")));
        REPORTED.store(revision, Ordering::Release);
    }
}
