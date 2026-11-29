pub mod tools;

use async_trait::async_trait;
use std::sync::Arc;
use whatsapp_rust::Client;
use whatsapp_rust::wacore_binary::Jid;
use whatsapp_rust::waproto::whatsapp as wa;
use crate::config::Config;
use crate::lib::message::send_reply_with_mentions;
use crate::lib::{ChatInfo, MessageStore, SenderInfo};

#[derive(Clone)]
pub struct PluginContext {
    pub client: Arc<Client>,
    pub chat: ChatInfo,
    pub sender: SenderInfo,
    pub stanza_id: String,
    pub raw_message: wa::Message,
    pub config: Config,
    pub start_time: std::time::Instant,
    pub message_store: Arc<MessageStore>,

    pub chat_jid: Jid,
    pub sender_jid: Jid,
}

impl PluginContext {
    pub fn format_text(&self, text: &str) -> String {
        text.replace("$sender", &self.sender.tag)
            .replace("${sender}", &self.sender.tag)
            .replace("$phone", &self.sender.phone)
            .replace("${phone}", &self.sender.phone)
            .replace("$user", &self.sender.user)
            .replace("${user}", &self.sender.user)
    }

    pub async fn reply(&self, content: impl Into<String>) -> Result<(), anyhow::Error> {
        let formatted = self.format_text(&content.into());
        let mut mentions = Vec::new();
        if formatted.contains(&self.sender.tag) {
            mentions.push(self.sender.pn_jid.to_string());
        }
        send_reply_with_mentions(
            &self.client,
            self.chat.jid.clone(),
            formatted,
            self.stanza_id.clone(),
            Some(self.sender.jid.to_string()),
            self.raw_message.clone(),
            mentions,
        )
        .await
    }
}

#[async_trait]
pub trait Plugin: Send + Sync {
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    fn commands(&self) -> &[&str];
    async fn run(&self, ctx: &PluginContext) -> Result<(), anyhow::Error>;
}

pub struct PluginManager {
    plugins: Vec<Box<dyn Plugin>>,
}

impl PluginManager {
    pub fn new() -> Self {
        let mut manager = Self {
            plugins: Vec::new(),
        };
        manager.register(Box::new(tools::ping::PingPlugin::new()));
        manager.register(Box::new(tools::rvo::RvoPlugin::new()));
        manager
    }

    pub fn register(&mut self, plugin: Box<dyn Plugin>) {
        self.plugins.push(plugin);
    }

    pub fn find(&self, cmd: &str) -> Option<&(dyn Plugin + 'static)> {
        for plugin in &self.plugins {
            if plugin.commands().contains(&cmd) {
                return Some(plugin.as_ref());
            }
        }
        None
    }

    pub fn list(&self) -> &[Box<dyn Plugin>] {
        &self.plugins
    }
}
