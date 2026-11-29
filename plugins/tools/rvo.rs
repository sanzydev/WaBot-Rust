use crate::lib::message::{
    send_audio_bytes, send_image_bytes_with_mentions, send_reaction, send_text,
    send_video_bytes_with_mentions,
};
use crate::lib::view_once::{download_unwrapped_media, unwrap_view_once, UnwrappedMedia};
use crate::plugins::{Plugin, PluginContext};
use async_trait::async_trait;
use whatsapp_rust::wacore_binary::Jid;
use whatsapp_rust::waproto::whatsapp as wa;

pub struct RvoPlugin;

impl RvoPlugin {
    pub fn new() -> Self {
        Self
    }

    fn extract_context_info<'a>(raw: &'a wa::Message) -> Option<&'a wa::ContextInfo> {
        if let Some(ext) = raw.extended_text_message.as_option() {
            if let Some(ctx) = ext.context_info.as_option() {
                return Some(ctx);
            }
        }
        if let Some(img) = raw.image_message.as_option() {
            if let Some(ctx) = img.context_info.as_option() {
                return Some(ctx);
            }
        }
        if let Some(vid) = raw.video_message.as_option() {
            if let Some(ctx) = vid.context_info.as_option() {
                return Some(ctx);
            }
        }
        if let Some(aud) = raw.audio_message.as_option() {
            if let Some(ctx) = aud.context_info.as_option() {
                return Some(ctx);
            }
        }
        None
    }
}

#[async_trait]
impl Plugin for RvoPlugin {
    fn name(&self) -> &str {
        "rvo"
    }

    fn description(&self) -> &str {
        "Membuka dan menyimpan media View-Once (sekali lihat) foto, video, atau voice note"
    }

    fn commands(&self) -> &[&str] {
        &["rvo"]
    }

    async fn run(&self, ctx: &PluginContext) -> Result<(), anyhow::Error> {
        let is_owner = ctx.config.is_owner(&ctx.sender.phone) || ctx.config.is_owner(&ctx.sender.user);
        if !is_owner {
            ctx.reply("❌ Perintah ini khusus untuk bot owner.").await?;
            return Ok(());
        }

        let context_info = Self::extract_context_info(&ctx.raw_message);
        let quoted_stanza_id = match context_info.and_then(|ci| ci.stanza_id.as_deref()) {
            Some(id) if !id.is_empty() => id,
            _ => {
                ctx.reply("ℹ️ *Cara Pakai:* Balas (reply) media View-Once dengan *.rvo*").await?;
                return Ok(());
            }
        };

        let mut sources = Vec::new();

        if let Some(stored) = ctx.message_store.get(quoted_stanza_id) {
            sources.push(stored);
        }

        if let Some(ci) = context_info {
            if let Some(quoted_msg) = ci.quoted_message.as_option() {
                sources.push(std::sync::Arc::new(quoted_msg.clone()));
            }
        }

        if sources.is_empty() {
            ctx.reply("❌ Gagal membuka View-Once").await?;
            return Ok(());
        }

        let mut downloaded: Option<(Vec<u8>, UnwrappedMedia)> = None;

        for source_msg in sources {
            let unwrapped = match unwrap_view_once(&source_msg) {
                Some(u) => u,
                None => continue,
            };

            match download_unwrapped_media(&ctx.client, &unwrapped).await {
                Ok(bytes) if !bytes.is_empty() => {
                    downloaded = Some((bytes, unwrapped));
                    break;
                }
                _ => continue,
            }
        }

        let (bytes, unwrapped) = match downloaded {
            Some(res) => res,
            None => {
                ctx.reply("❌ Gagal membuka View-Once").await?;
                return Ok(());
            }
        };

        let fallback_sender_str = ctx.sender.jid.to_string();
        let orig_sender_jid_str = context_info
            .and_then(|ci| ci.participant.as_deref())
            .unwrap_or(&fallback_sender_str);

        let (orig_tag, orig_pn_jid) = if let Ok(jid) = orig_sender_jid_str.parse::<Jid>() {
            let resolved = crate::lib::jid::resolve_sender(&ctx.client, &jid, None).await;
            (resolved.tag, resolved.pn_jid.to_string())
        } else {
            let digits: String = orig_sender_jid_str
                .split('@')
                .next()
                .unwrap_or("Unknown")
                .split(':')
                .next()
                .unwrap_or("Unknown")
                .chars()
                .filter(|c| c.is_ascii_digit())
                .collect();
            if digits.is_empty() {
                ("@Unknown".to_string(), String::new())
            } else {
                (format!("@{}", digits), format!("{}@s.whatsapp.net", digits))
            }
        };

        let mut caption = format!(
            "🔓 *VIEW-ONCE MEDIA SAVED*\n\n\
            ◦ *Type* : {}\n\
            ◦ *Sender* : {}",
            unwrapped.media_type_str(),
            orig_tag
        );

        if let Some(cap) = unwrapped.caption() {
            if !cap.trim().is_empty() {
                caption.push_str(&format!("\n◦ *Caption* : {}", cap));
            }
        }

        let target_chat = ctx.chat.jid.clone();
        let mut mentions = Vec::new();
        if !orig_pn_jid.is_empty() {
            mentions.push(orig_pn_jid);
        }

        match &unwrapped {
            UnwrappedMedia::Image { .. } => {
                send_image_bytes_with_mentions(
                    &ctx.client,
                    target_chat,
                    bytes,
                    "image/jpeg",
                    Some(caption),
                    mentions,
                )
                .await?;
            }
            UnwrappedMedia::Video { .. } => {
                send_video_bytes_with_mentions(
                    &ctx.client,
                    target_chat,
                    bytes,
                    "video/mp4",
                    Some(caption),
                    mentions,
                )
                .await?;
            }
            UnwrappedMedia::Audio { is_ptt, .. } => {
                send_audio_bytes(
                    &ctx.client,
                    target_chat.clone(),
                    bytes,
                    "audio/ogg; codecs=opus",
                    *is_ptt,
                )
                .await?;
                send_text(&ctx.client, target_chat, caption).await?;
            }
        }

        let _ = send_reaction(
            &ctx.client,
            ctx.chat.jid.clone(),
            ctx.stanza_id.clone(),
            Some(ctx.sender.jid.to_string()),
            false,
            "✅",
        )
        .await;

        Ok(())
    }
}
