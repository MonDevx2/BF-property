use crate::dto::chat::ChatWsEvent;
use crate::utils::jwt::generate_opaque_token;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::sync::{mpsc, RwLock};
use uuid::Uuid;

const TICKET_TTL: Duration = Duration::from_secs(30);
const MAX_TICKETS: usize = 10_000;
const MAX_CONNECTIONS_PER_USER: usize = 5;

pub type WsSender = mpsc::UnboundedSender<String>;
pub type WsReceiver = mpsc::UnboundedReceiver<String>;
type TicketMap = HashMap<String, (Uuid, Instant)>;
type UserConnections = Vec<(Uuid, WsSender)>;
type ConnectionMap = HashMap<Uuid, UserConnections>;

#[derive(Clone, Default)]
pub struct ChatHub {
    tickets: Arc<Mutex<TicketMap>>,
    connections: Arc<RwLock<ConnectionMap>>,
}

impl ChatHub {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn issue_ticket(&self, user_id: Uuid) -> (String, u64) {
        let ticket = generate_opaque_token();
        let now = Instant::now();
        let mut map = match self.tickets.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        if map.len() >= 1_000 {
            map.retain(|_, (_, exp)| *exp > now);
        }
        if map.len() >= MAX_TICKETS {
            if let Some(k) = map.keys().next().cloned() {
                map.remove(&k);
            }
        }
        map.insert(ticket.clone(), (user_id, now + TICKET_TTL));
        (ticket, TICKET_TTL.as_secs())
    }

    pub fn consume_ticket(&self, ticket: &str) -> Option<Uuid> {
        let trimmed = ticket.trim();
        if trimmed.is_empty() {
            return None;
        }
        let now = Instant::now();
        let mut map = match self.tickets.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        let (user_id, expires_at) = map.remove(trimmed)?;
        if expires_at > now {
            Some(user_id)
        } else {
            None
        }
    }

    pub async fn register(&self, user_id: Uuid) -> (Uuid, WsReceiver, bool) {
        let conn_id = Uuid::new_v4();
        let (tx, rx) = mpsc::unbounded_channel();
        let mut map = self.connections.write().await;
        let entry = map.entry(user_id).or_default();
        let was_offline = entry.is_empty();
        if entry.len() >= MAX_CONNECTIONS_PER_USER {
            entry.remove(0);
        }
        entry.push((conn_id, tx));
        (conn_id, rx, was_offline)
    }

    /// Removes a connection and returns `true` if the user is now completely offline.
    pub async fn unregister(&self, user_id: Uuid, conn_id: Uuid) -> bool {
        let mut map = self.connections.write().await;
        if let Some(list) = map.get_mut(&user_id) {
            list.retain(|(id, _)| *id != conn_id);
            if list.is_empty() {
                map.remove(&user_id);
                return true;
            }
            return false;
        }
        true
    }

    /// Closes every connection of someone who may no longer listen
    pub async fn disconnect(&self, user_id: Uuid) {
        self.connections.write().await.remove(&user_id);
    }

    pub async fn is_online(&self, user_id: Uuid) -> bool {
        let map = self.connections.read().await;
        map.get(&user_id).map(|l| !l.is_empty()).unwrap_or(false)
    }

    pub async fn send_to_user(&self, user_id: Uuid, event: &ChatWsEvent) {
        let Ok(payload) = serde_json::to_string(event) else {
            return;
        };
        let senders: Vec<WsSender> = {
            let map = self.connections.read().await;
            map.get(&user_id)
                .map(|list| list.iter().map(|(_, tx)| tx.clone()).collect())
                .unwrap_or_default()
        };
        for tx in senders {
            let _ = tx.send(payload.clone());
        }
    }

    pub async fn broadcast_to_users(&self, user_ids: &[Uuid], event: &ChatWsEvent) {
        let Ok(payload) = serde_json::to_string(event) else {
            return;
        };
        let mut targets: Vec<WsSender> = Vec::new();
        {
            let map = self.connections.read().await;
            for &uid in user_ids {
                if let Some(list) = map.get(&uid) {
                    for (_, tx) in list {
                        targets.push(tx.clone());
                    }
                }
            }
        }
        for tx in targets {
            let _ = tx.send(payload.clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tickets_are_single_use_and_expire() {
        let hub = ChatHub::new();
        let uid = Uuid::new_v4();
        let (ticket, ttl) = hub.issue_ticket(uid);
        assert_eq!(ttl, 30);
        assert_eq!(hub.consume_ticket(&ticket), Some(uid));
        assert_eq!(hub.consume_ticket(&ticket), None);

        // Expired ticket
        {
            let mut map = hub.tickets.lock().unwrap();
            map.insert(
                "expired-tok".into(),
                (uid, Instant::now() - Duration::from_secs(1)),
            );
        }
        assert_eq!(hub.consume_ticket("expired-tok"), None);
    }

    #[tokio::test]
    async fn tracks_presence_and_multi_socket_fanout() {
        let hub = ChatHub::new();
        let uid = Uuid::new_v4();
        assert!(!hub.is_online(uid).await);

        let (c1, mut r1, became_online_1) = hub.register(uid).await;
        assert!(became_online_1);
        assert!(hub.is_online(uid).await);

        let (c2, mut r2, became_online_2) = hub.register(uid).await;
        assert!(!became_online_2);

        hub.send_to_user(uid, &ChatWsEvent::Pong).await;
        assert!(r1.try_recv().is_ok());
        assert!(r2.try_recv().is_ok());

        assert!(!hub.unregister(uid, c1).await);
        assert!(hub.is_online(uid).await);
        assert!(hub.unregister(uid, c2).await);
        assert!(!hub.is_online(uid).await);
    }
}
