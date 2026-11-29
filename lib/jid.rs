use std::sync::Arc;
use whatsapp_rust::Client;
use whatsapp_rust::wacore_binary::{Jid, JidExt};

#[derive(Clone, Debug)]
pub struct SenderInfo {
    pub jid: Jid,
    pub pn_jid: Jid,
    pub lid_jid: Option<Jid>,
    pub phone: String,
    pub user: String,
    pub tag: String,
    pub is_lid: bool,
}

#[derive(Clone, Debug)]
pub struct ChatInfo {
    pub jid: Jid,
    pub is_group: bool,
    pub is_lid: bool,
    pub id: String,
}

pub fn extract_phone(jid: &Jid) -> String {
    let raw = jid.user.as_str();
    let digits: String = raw.chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        raw.to_string()
    } else {
        digits
    }
}

pub fn extract_mentions(text: &str) -> Vec<String> {
    let mut mentions = Vec::new();
    for word in text.split_whitespace() {
        let cleaned = word.trim_matches(|c: char| !c.is_alphanumeric() && c != '@');
        if let Some(digits) = cleaned.strip_prefix('@') {
            if digits.len() >= 7 && digits.len() <= 16 && digits.chars().all(|c| c.is_ascii_digit()) {
                let jid_str = format!("{}@s.whatsapp.net", digits);
                if !mentions.contains(&jid_str) {
                    mentions.push(jid_str);
                }
            }
        }
    }
    mentions
}

pub async fn resolve_sender(
    client: &Arc<Client>,
    sender: &Jid,
    sender_alt: Option<&Jid>,
) -> SenderInfo {
    let is_lid = sender.is_lid();

    let (pn_jid, lid_jid) = if !is_lid {
        let pn = sender.to_non_ad();
        let lid = if let Some(alt) = sender_alt {
            if alt.is_lid() {
                Some(alt.to_non_ad())
            } else {
                None
            }
        } else if let Ok(Some(entry)) = client.get_lid_pn_entry(&pn).await {
            Some(Jid::lid(entry.lid.as_ref()))
        } else {
            None
        };
        (pn, lid)
    } else {
        let lid = Some(sender.to_non_ad());
        let pn = if let Some(alt) = sender_alt {
            if !alt.is_lid() {
                alt.to_non_ad()
            } else {
                resolve_lid_to_pn(client, sender).await
            }
        } else {
            resolve_lid_to_pn(client, sender).await
        };
        (pn, lid)
    };

    let phone = extract_phone(&pn_jid);
    let user = sender.user.to_string();
    let tag = format!("@{}", phone);

    SenderInfo {
        jid: sender.clone(),
        pn_jid,
        lid_jid,
        phone,
        user,
        tag,
        is_lid,
    }
}

async fn resolve_lid_to_pn(client: &Arc<Client>, lid_jid: &Jid) -> Jid {
    if let Ok(Some(entry)) = client.get_lid_pn_entry(lid_jid).await {
        return Jid::pn(entry.phone_number.as_ref());
    }

    if let Ok(user_info_map) = client.contacts().get_user_info(&[lid_jid.clone()]).await {
        if let Some(info) = user_info_map.get(lid_jid) {
            if let Some(pn) = &info.pn_jid {
                return pn.to_non_ad();
            }
        }
    }

    lid_jid.to_non_ad()
}

pub fn resolve_chat(chat: &Jid) -> ChatInfo {
    ChatInfo {
        jid: chat.clone(),
        is_group: chat.is_group(),
        is_lid: chat.is_lid(),
        id: chat.to_string(),
    }
}

pub async fn resolve_to_pn(client: &Arc<Client>, jid: &Jid) -> Jid {
    if !jid.is_lid() {
        return jid.to_non_ad();
    }
    resolve_lid_to_pn(client, jid).await
}

pub async fn get_phone_number(client: &Arc<Client>, jid: &Jid) -> String {
    let resolved = resolve_to_pn(client, jid).await;
    extract_phone(&resolved)
}

pub async fn format_jid_display(client: &Arc<Client>, jid: &Jid) -> String {
    let resolved = resolve_to_pn(client, jid).await;
    resolved.to_string()
}
