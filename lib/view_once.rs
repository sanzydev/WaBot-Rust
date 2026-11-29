use std::sync::Arc;
use whatsapp_rust::Client;
use whatsapp_rust::waproto::whatsapp as wa;

#[derive(Clone, Debug)]
pub enum UnwrappedMedia {
    Image {
        media: wa::message::ImageMessage,
        caption: Option<String>,
        is_view_once: bool,
    },
    Video {
        media: wa::message::VideoMessage,
        caption: Option<String>,
        is_view_once: bool,
    },
    Audio {
        media: wa::message::AudioMessage,
        is_ptt: bool,
        is_view_once: bool,
    },
}

impl UnwrappedMedia {
    pub fn media_type_str(&self) -> &'static str {
        match self {
            UnwrappedMedia::Image { .. } => "IMAGE",
            UnwrappedMedia::Video { .. } => "VIDEO",
            UnwrappedMedia::Audio { .. } => "AUDIO",
        }
    }

    pub fn is_view_once(&self) -> bool {
        match self {
            UnwrappedMedia::Image { is_view_once, .. } => *is_view_once,
            UnwrappedMedia::Video { is_view_once, .. } => *is_view_once,
            UnwrappedMedia::Audio { is_view_once, .. } => *is_view_once,
        }
    }

    pub fn caption(&self) -> Option<&str> {
        match self {
            UnwrappedMedia::Image { caption, .. } => caption.as_deref(),
            UnwrappedMedia::Video { caption, .. } => caption.as_deref(),
            UnwrappedMedia::Audio { .. } => None,
        }
    }
}

pub fn unwrap_view_once(raw: &wa::Message) -> Option<UnwrappedMedia> {
    let mut cur: &wa::Message = raw;
    let mut is_view_once = false;

    for _ in 0..6 {
        if let Some(vo) = cur.view_once_message.as_option() {
            if let Some(inner) = vo.message.as_option() {
                is_view_once = true;
                cur = inner;
                continue;
            }
        }
        if let Some(vo2) = cur.view_once_message_v2.as_option() {
            if let Some(inner) = vo2.message.as_option() {
                is_view_once = true;
                cur = inner;
                continue;
            }
        }
        if let Some(vo2ext) = cur.view_once_message_v2_extension.as_option() {
            if let Some(inner) = vo2ext.message.as_option() {
                is_view_once = true;
                cur = inner;
                continue;
            }
        }
        if let Some(eph) = cur.ephemeral_message.as_option() {
            if let Some(inner) = eph.message.as_option() {
                cur = inner;
                continue;
            }
        }
        if let Some(doc_cap) = cur.document_with_caption_message.as_option() {
            if let Some(inner) = doc_cap.message.as_option() {
                cur = inner;
                continue;
            }
        }
        if let Some(edited) = cur.edited_message.as_option() {
            if let Some(inner) = edited.message.as_option() {
                cur = inner;
                continue;
            }
        }
        break;
    }

    if let Some(img) = cur.image_message.as_option() {
        let vo = is_view_once || img.view_once.unwrap_or(false);
        return Some(UnwrappedMedia::Image {
            media: img.clone(),
            caption: img.caption.clone(),
            is_view_once: vo,
        });
    }

    if let Some(vid) = cur.video_message.as_option() {
        let vo = is_view_once || vid.view_once.unwrap_or(false);
        return Some(UnwrappedMedia::Video {
            media: vid.clone(),
            caption: vid.caption.clone(),
            is_view_once: vo,
        });
    }

    if let Some(aud) = cur.audio_message.as_option() {
        let vo = is_view_once || aud.view_once.unwrap_or(false);
        return Some(UnwrappedMedia::Audio {
            media: aud.clone(),
            is_ptt: aud.ptt.unwrap_or(false),
            is_view_once: vo,
        });
    }

    None
}

pub async fn download_unwrapped_media(
    client: &Arc<Client>,
    unwrapped: &UnwrappedMedia,
) -> Result<Vec<u8>, anyhow::Error> {
    match unwrapped {
        UnwrappedMedia::Image { media, .. } => {
            let bytes = client.download(media, Default::default()).await?;
            Ok(bytes)
        }
        UnwrappedMedia::Video { media, .. } => {
            let bytes = client.download(media, Default::default()).await?;
            Ok(bytes)
        }
        UnwrappedMedia::Audio { media, .. } => {
            let bytes = client.download(media, Default::default()).await?;
            Ok(bytes)
        }
    }
}
