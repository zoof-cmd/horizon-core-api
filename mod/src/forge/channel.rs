//! Legacy SimpleChannel over one required bidirectional SDK play declaration.
use super::PacketDistributor;
use crate::network::{
    self, ByteBufError, FriendlyByteBuf, PayloadId, StreamCodec, ToClient, ToServer,
};
use crate::pure::payload::Messages;
use mod_api::{ClientHost, IPayloadContext, PayloadAccepted, PlayerRef, Registrar, ServerHost};
use std::sync::Arc;

pub struct PlayerTarget;
impl PlayerTarget {
    pub fn with(self, player: PlayerRef) -> PlayerRef {
        player
    }
}
impl PacketDistributor {
    pub const PLAYER: PlayerTarget = PlayerTarget;
}

type Consumer<M> = Box<dyn Fn(M, &mut dyn IPayloadContext) -> Result<(), String> + Send + Sync>;
type Table = Messages<Consumer<Vec<u8>>>;
type Tokens = (ToServer<Vec<u8>>, ToClient<Vec<u8>>);
pub struct SimpleChannel {
    name: String,
    table: Arc<Table>,
    tokens: Option<Tokens>,
}
pub struct NetworkRegistry;
impl NetworkRegistry {
    /// SDK negotiation requires exact version equality. Predicates must accept
    /// that version locally; they cannot broaden the set of accepted peers.
    pub fn new_simple_channel(
        name: &str,
        version: &str,
        client: impl FnOnce(&str) -> bool,
        server: impl FnOnce(&str) -> bool,
    ) -> Result<SimpleChannel, String> {
        Ok(SimpleChannel {
            name: name.into(),
            table: Arc::new(Messages::new(version, client, server)?),
            tokens: None,
        })
    }
}
fn dispatch(table: &Table, frame: Vec<u8>, cx: &mut dyn IPayloadContext) -> Result<(), String> {
    let (handler, body) = table.route(frame)?;
    handler(body, cx)
}
impl SimpleChannel {
    pub fn message_builder<M: 'static>(&mut self, id: i32) -> MessageBuilder<'_, M> {
        MessageBuilder {
            channel: self,
            id,
            encoder: None,
            decoder: None,
            consumer: None,
        }
    }
    pub fn install(&mut self, r: &mut dyn Registrar) -> Result<(), String> {
        if self.tokens.is_some() {
            return Err("channel already installed".into());
        }
        let server = self.table.clone();
        let client = self.table.clone();
        self.tokens = Some(network::register(r, self.table.version(), |p| {
            p.play_bidirectional_typed(
                PayloadId(self.name.clone()),
                move |frame, cx| dispatch(&server, frame, cx),
                move |frame, cx| dispatch(&client, frame, cx),
            )
        }));
        Ok(())
    }
    pub fn send<M: 'static>(
        &self,
        host: &mut dyn ServerHost,
        player: PlayerRef,
        msg: &M,
    ) -> Result<PayloadAccepted, String> {
        let tokens = self.tokens.as_ref().ok_or("channel not installed")?;
        tokens
            .1
            .send(host, player, &self.table.encode(msg)?)
            .map_err(|e| format!("{e:?}"))
    }
    pub fn send_to_server<M: 'static>(
        &self,
        host: &mut dyn ClientHost,
        msg: &M,
    ) -> Result<PayloadAccepted, String> {
        let tokens = self.tokens.as_ref().ok_or("channel not installed")?;
        tokens
            .0
            .send(host, &self.table.encode(msg)?)
            .map_err(|e| format!("{e:?}"))
    }
}
pub struct MessageBuilder<'a, M> {
    channel: &'a mut SimpleChannel,
    id: i32,
    encoder: Option<fn(&mut FriendlyByteBuf, &M) -> Result<(), ByteBufError>>,
    decoder: Option<fn(&mut FriendlyByteBuf) -> Result<M, ByteBufError>>,
    consumer: Option<Consumer<M>>,
}
impl<M: 'static> MessageBuilder<'_, M> {
    pub fn encoder(mut self, f: fn(&mut FriendlyByteBuf, &M) -> Result<(), ByteBufError>) -> Self {
        self.encoder = Some(f);
        self
    }
    pub fn decoder(mut self, f: fn(&mut FriendlyByteBuf) -> Result<M, ByteBufError>) -> Self {
        self.decoder = Some(f);
        self
    }
    pub fn consumer_main_thread(
        mut self,
        f: impl Fn(M, &mut dyn IPayloadContext) -> Result<(), String> + Send + Sync + 'static,
    ) -> Self {
        self.consumer = Some(Box::new(f));
        self
    }
    pub fn add(self) -> Result<(), String> {
        if self.channel.tokens.is_some() {
            return Err("channel registration closed".into());
        }
        let codec = StreamCodec::new(
            self.encoder.ok_or("missing encoder")?,
            self.decoder.ok_or("missing decoder")?,
        );
        let handler = network::receiver(codec, self.consumer.ok_or("missing consumer")?);
        Arc::get_mut(&mut self.channel.table)
            .ok_or("channel registration closed")?
            .add(self.id, codec, Box::new(handler))
    }
}
