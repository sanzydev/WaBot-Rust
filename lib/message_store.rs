use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, RwLock};
use whatsapp_rust::waproto::whatsapp as wa;

#[derive(Clone)]
pub struct MessageStore {
    inner: Arc<RwLock<MessageStoreInner>>,
    capacity: usize,
}

struct MessageStoreInner {
    map: HashMap<String, Arc<wa::Message>>,
    order: VecDeque<String>,
}

impl MessageStore {
    pub fn new(capacity: usize) -> Self {
        Self {
            inner: Arc::new(RwLock::new(MessageStoreInner {
                map: HashMap::new(),
                order: VecDeque::new(),
            })),
            capacity,
        }
    }

    pub fn insert(&self, id: String, message: Arc<wa::Message>) {
        if let Ok(mut inner) = self.inner.write() {
            if inner.map.contains_key(&id) {
                inner.map.insert(id, message);
                return;
            }

            if inner.order.len() >= self.capacity {
                if let Some(oldest) = inner.order.pop_front() {
                    inner.map.remove(&oldest);
                }
            }

            inner.order.push_back(id.clone());
            inner.map.insert(id, message);
        }
    }

    pub fn get(&self, id: &str) -> Option<Arc<wa::Message>> {
        if let Ok(inner) = self.inner.read() {
            inner.map.get(id).cloned()
        } else {
            None
        }
    }
}
