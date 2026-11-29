use std::fs;
use std::path::Path;
use std::sync::Arc;
use whatsapp_rust::buffa::MessageField;
use whatsapp_rust::Client;
use whatsapp_rust::wacore::download::MediaType;
use whatsapp_rust::wacore_binary::Jid;
use whatsapp_rust::waproto::whatsapp as wa;

pub async fn send_text(
    client: &Arc<Client>,
    chat: Jid,
    content: impl Into<String>,
) -> Result<(), anyhow::Error> {
    let text = content.into();
    let mentions = crate::lib::jid::extract_mentions(&text);

    if mentions.is_empty() {
        let mut message = wa::Message::default();
        message.conversation = Some(text);
        client.send_message(chat, message).await?;
    } else {
        let mut context_info = wa::ContextInfo::default();
        context_info.mentioned_jid = mentions;

        let mut ext = wa::message::ExtendedTextMessage::default();
        ext.text = Some(text);
        ext.context_info = MessageField::some(context_info);

        let mut message = wa::Message::default();
        message.extended_text_message = MessageField::some(ext);

        client.send_message(chat, message).await?;
    }
    Ok(())
}

pub async fn send_reply_with_mentions(
    client: &Arc<Client>,
    chat: Jid,
    content: impl Into<String>,
    stanza_id: String,
    participant: Option<String>,
    quoted_message: wa::Message,
    mut mentions: Vec<String>,
) -> Result<(), anyhow::Error> {
    let text = content.into();
    for m in crate::lib::jid::extract_mentions(&text) {
        if !mentions.contains(&m) {
            mentions.push(m);
        }
    }

    let mut context_info = wa::ContextInfo::default();
    context_info.stanza_id = Some(stanza_id);
    context_info.participant = participant;
    context_info.quoted_message = MessageField::some(quoted_message);
    if !mentions.is_empty() {
        context_info.mentioned_jid = mentions;
    }

    let mut ext = wa::message::ExtendedTextMessage::default();
    ext.text = Some(text);
    ext.context_info = MessageField::some(context_info);

    let mut message = wa::Message::default();
    message.extended_text_message = MessageField::some(ext);

    client.send_message(chat, message).await?;
    Ok(())
}

pub async fn send_reply(
    client: &Arc<Client>,
    chat: Jid,
    content: impl Into<String>,
    stanza_id: String,
    participant: Option<String>,
    quoted_message: wa::Message,
) -> Result<(), anyhow::Error> {
    send_reply_with_mentions(
        client,
        chat,
        content,
        stanza_id,
        participant,
        quoted_message,
        Vec::new(),
    )
    .await
}

pub async fn send_image_bytes_with_mentions(
    client: &Arc<Client>,
    chat: Jid,
    image_bytes: Vec<u8>,
    mimetype: &str,
    caption: Option<String>,
    mut mentions: Vec<String>,
) -> Result<(), anyhow::Error> {
    let upload = client
        .upload(image_bytes, MediaType::Image, Default::default())
        .await?;

    if let Some(ref cap) = caption {
        for m in crate::lib::jid::extract_mentions(cap) {
            if !mentions.contains(&m) {
                mentions.push(m);
            }
        }
    }

    let mut image = wa::message::ImageMessage::default();
    image.url = Some(upload.url);
    image.direct_path = Some(upload.direct_path);
    image.media_key = Some(upload.media_key.to_vec());
    image.file_enc_sha256 = Some(upload.file_enc_sha256.to_vec());
    image.file_sha256 = Some(upload.file_sha256.to_vec());
    image.file_length = Some(upload.file_length);
    image.media_key_timestamp = Some(upload.media_key_timestamp);
    image.mimetype = Some(mimetype.to_string());
    image.caption = caption;

    if !mentions.is_empty() {
        let mut context_info = wa::ContextInfo::default();
        context_info.mentioned_jid = mentions;
        image.context_info = MessageField::some(context_info);
    }

    let mut message = wa::Message::default();
    message.image_message = MessageField::some(image);

    client.send_message(chat, message).await?;
    Ok(())
}

pub async fn send_image_bytes(
    client: &Arc<Client>,
    chat: Jid,
    image_bytes: Vec<u8>,
    mimetype: &str,
    caption: Option<String>,
) -> Result<(), anyhow::Error> {
    send_image_bytes_with_mentions(client, chat, image_bytes, mimetype, caption, Vec::new()).await
}

pub async fn send_video_bytes_with_mentions(
    client: &Arc<Client>,
    chat: Jid,
    video_bytes: Vec<u8>,
    mimetype: &str,
    caption: Option<String>,
    mut mentions: Vec<String>,
) -> Result<(), anyhow::Error> {
    let upload = client
        .upload(video_bytes, MediaType::Video, Default::default())
        .await?;

    if let Some(ref cap) = caption {
        for m in crate::lib::jid::extract_mentions(cap) {
            if !mentions.contains(&m) {
                mentions.push(m);
            }
        }
    }

    let mut video = wa::message::VideoMessage::default();
    video.url = Some(upload.url);
    video.direct_path = Some(upload.direct_path);
    video.media_key = Some(upload.media_key.to_vec());
    video.file_enc_sha256 = Some(upload.file_enc_sha256.to_vec());
    video.file_sha256 = Some(upload.file_sha256.to_vec());
    video.file_length = Some(upload.file_length);
    video.media_key_timestamp = Some(upload.media_key_timestamp);
    video.mimetype = Some(mimetype.to_string());
    video.caption = caption;

    if !mentions.is_empty() {
        let mut context_info = wa::ContextInfo::default();
        context_info.mentioned_jid = mentions;
        video.context_info = MessageField::some(context_info);
    }

    let mut message = wa::Message::default();
    message.video_message = MessageField::some(video);

    client.send_message(chat, message).await?;
    Ok(())
}

pub async fn send_video_bytes(
    client: &Arc<Client>,
    chat: Jid,
    video_bytes: Vec<u8>,
    mimetype: &str,
    caption: Option<String>,
) -> Result<(), anyhow::Error> {
    send_video_bytes_with_mentions(client, chat, video_bytes, mimetype, caption, Vec::new()).await
}

pub async fn send_audio_bytes(
    client: &Arc<Client>,
    chat: Jid,
    audio_bytes: Vec<u8>,
    mimetype: &str,
    ptt: bool,
) -> Result<(), anyhow::Error> {
    let upload = client
        .upload(audio_bytes, MediaType::Audio, Default::default())
        .await?;

    let mut audio = wa::message::AudioMessage::default();
    audio.url = Some(upload.url);
    audio.direct_path = Some(upload.direct_path);
    audio.media_key = Some(upload.media_key.to_vec());
    audio.file_enc_sha256 = Some(upload.file_enc_sha256.to_vec());
    audio.file_sha256 = Some(upload.file_sha256.to_vec());
    audio.file_length = Some(upload.file_length);
    audio.media_key_timestamp = Some(upload.media_key_timestamp);
    audio.mimetype = Some(mimetype.to_string());
    audio.ptt = Some(ptt);

    let mut message = wa::Message::default();
    message.audio_message = MessageField::some(audio);

    client.send_message(chat, message).await?;
    Ok(())
}

pub async fn send_image_file(
    client: &Arc<Client>,
    chat: Jid,
    file_path: impl AsRef<Path>,
    caption: Option<String>,
) -> Result<(), anyhow::Error> {
    let bytes = fs::read(file_path)?;
    send_image_bytes(client, chat, bytes, "image/jpeg", caption).await
}

pub async fn send_reaction(
    client: &Arc<Client>,
    chat: Jid,
    stanza_id: String,
    participant: Option<String>,
    from_me: bool,
    emoji: &str,
) -> Result<(), anyhow::Error> {
    let mut key = wa::MessageKey::default();
    key.remote_jid = Some(chat.to_string());
    key.id = Some(stanza_id);
    key.from_me = Some(from_me);
    key.participant = participant;

    let mut reaction = wa::message::ReactionMessage::default();
    reaction.key = MessageField::some(key);
    reaction.text = Some(emoji.to_string());
    reaction.sender_timestamp_ms = Some(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as i64,
    );

    let mut message = wa::Message::default();
    message.reaction_message = MessageField::some(reaction);

    client.send_message(chat, message).await?;
    Ok(())
}
