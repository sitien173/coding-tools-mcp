use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use serde::Serialize;

use crate::util::time::unix_now_secs;

/// Host/transport selections expire after 30 minutes without an RPC.
/// In-flight requests are leased and never evicted by the maintenance sweep.
const SESSION_TTL_SECONDS: u64 = 30 * 60;
const MAX_SESSIONS: usize = 512;

fn is_scope_expired(scope: &GatewaySessionScope, now: u64) -> bool {
    scope.in_flight_requests == 0
        && (scope.last_seen_at == 0 || now.saturating_sub(scope.last_seen_at) > SESSION_TTL_SECONDS)
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GatewaySessionScope {
    pub active_workspace_id: Option<String>,
    pub last_seen_at: u64,
    #[serde(skip)]
    pub in_flight_requests: u32,
}

#[derive(Debug, Default)]
pub struct GatewaySessionStore {
    sessions: Mutex<HashMap<String, GatewaySessionScope>>,
    maintenance: Mutex<SessionMaintenanceStats>,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionMaintenanceStats {
    pub last_sweep_at: u64,
    pub reclaimed_sessions: u64,
}

/// A transport request keeps its session alive until the response is sent,
/// even when a long-running tool exceeds the idle timeout.
pub struct ActiveSessionLease {
    store: Arc<GatewaySessionStore>,
    session_id: String,
}

impl Drop for ActiveSessionLease {
    fn drop(&mut self) {
        let mut sessions = self
            .store
            .sessions
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        if let Some(scope) = sessions.get_mut(&self.session_id) {
            scope.in_flight_requests = scope.in_flight_requests.saturating_sub(1);
            scope.last_seen_at = unix_now_secs();
        }
    }
}

impl GatewaySessionStore {
    fn ensure_session_capacity(sessions: &mut HashMap<String, GatewaySessionScope>, now: u64) {
        if sessions.len() < MAX_SESSIONS {
            return;
        }
        Self::prune_expired(sessions, now);
        while sessions.len() >= MAX_SESSIONS {
            let Some(oldest_idle) = sessions
                .iter()
                .filter(|(_, scope)| scope.in_flight_requests == 0)
                .min_by_key(|(_, scope)| scope.last_seen_at)
                .map(|(id, _)| id.clone())
            else {
                break;
            };
            sessions.remove(&oldest_idle);
        }
    }

    fn get_live_mut<'a>(
        sessions: &'a mut HashMap<String, GatewaySessionScope>,
        session_id: &str,
        now: u64,
    ) -> Option<&'a mut GatewaySessionScope> {
        let expired = sessions
            .get(session_id)
            .is_some_and(|scope| is_scope_expired(scope, now));
        if expired {
            sessions.remove(session_id);
            return None;
        }
        sessions.get_mut(session_id)
    }

    pub fn begin_request(self: &Arc<Self>, session_id: &str) -> Option<ActiveSessionLease> {
        let now = unix_now_secs();
        let mut sessions = self.sessions.lock().unwrap_or_else(|e| e.into_inner());
        let scope = Self::get_live_mut(&mut sessions, session_id, now)?;
        scope.in_flight_requests = scope.in_flight_requests.saturating_add(1);
        scope.last_seen_at = now;
        Some(ActiveSessionLease {
            store: Arc::clone(self),
            session_id: session_id.to_owned(),
        })
    }

    /// Called periodically; unlike lazy pruning this frees inactive sessions
    /// even if no new requests arrive. Never touches external commands/tunnels.
    pub fn maintenance_sweep(&self) -> usize {
        let now = unix_now_secs();
        let mut sessions = self.sessions.lock().unwrap_or_else(|e| e.into_inner());
        let before = sessions.len();
        Self::prune_expired(&mut sessions, now);
        let removed_sessions = before - sessions.len();
        if sessions.capacity() > 64 && sessions.len() * 4 < sessions.capacity() {
            sessions.shrink_to_fit();
        }
        drop(sessions);
        let mut totals = self.maintenance.lock().unwrap_or_else(|e| e.into_inner());
        totals.last_sweep_at = now;
        totals.reclaimed_sessions += removed_sessions as u64;
        removed_sessions
    }

    pub fn maintenance_stats(&self) -> SessionMaintenanceStats {
        self.maintenance
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    fn prune_expired(sessions: &mut HashMap<String, GatewaySessionScope>, now: u64) {
        sessions.retain(|_, scope| !is_scope_expired(scope, now));
    }

    /// Register an opaque host-provided session key (for example ChatGPT's
    /// request metadata) so state can survive clients that do not preserve
    /// the MCP transport session header between tool calls.
    pub fn ensure_host_session(&self, session_id: &str) {
        let mut sessions = self
            .sessions
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let now = unix_now_secs();
        if let Some(scope) = Self::get_live_mut(&mut sessions, session_id, now) {
            scope.last_seen_at = now;
            return;
        }
        Self::ensure_session_capacity(&mut sessions, now);
        sessions.insert(
            session_id.to_string(),
            GatewaySessionScope {
                active_workspace_id: None,
                last_seen_at: now,
                in_flight_requests: 0,
            },
        );
    }

    /// Issue an opaque server-owned session identifier.
    pub fn issue(&self) -> String {
        let mut sessions = self
            .sessions
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let now = unix_now_secs();
        Self::ensure_session_capacity(&mut sessions, now);
        loop {
            let session_id = uuid::Uuid::new_v4().to_string();
            if sessions.contains_key(&session_id) {
                continue;
            }
            sessions.insert(
                session_id.clone(),
                GatewaySessionScope {
                    active_workspace_id: None,
                    last_seen_at: now,
                    in_flight_requests: 0,
                },
            );
            return session_id;
        }
    }

    pub fn contains(&self, session_id: &str) -> bool {
        let mut sessions = self
            .sessions
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        Self::get_live_mut(&mut sessions, session_id, unix_now_secs()).is_some()
    }

    pub fn touch_existing(&self, session_id: &str) -> bool {
        let mut sessions = self
            .sessions
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let now = unix_now_secs();
        let Some(scope) = Self::get_live_mut(&mut sessions, session_id, now) else {
            return false;
        };
        scope.last_seen_at = now;
        true
    }

    pub fn current(&self, session_id: &str) -> GatewaySessionScope {
        let mut sessions = self
            .sessions
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        Self::get_live_mut(&mut sessions, session_id, unix_now_secs())
            .cloned()
            .unwrap_or_default()
    }

    pub fn select(&self, session_id: &str, workspace_id: String) -> bool {
        let mut sessions = self
            .sessions
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let now = unix_now_secs();
        let Some(scope) = Self::get_live_mut(&mut sessions, session_id, now) else {
            return false;
        };
        scope.active_workspace_id = Some(workspace_id);
        scope.last_seen_at = now;
        true
    }

    pub fn clear_selection(&self, session_id: &str) {
        let mut sessions = self
            .sessions
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(scope) = sessions.get_mut(session_id) {
            scope.active_workspace_id = None;
            scope.last_seen_at = unix_now_secs();
        }
    }

    pub fn clear_workspace(&self, workspace_id: &str) {
        let mut sessions = self
            .sessions
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        for scope in sessions.values_mut() {
            if scope.active_workspace_id.as_deref() == Some(workspace_id) {
                scope.active_workspace_id = None;
            }
        }
    }

    pub fn active_session_count(&self) -> usize {
        let mut sessions = self
            .sessions
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        Self::prune_expired(&mut sessions, unix_now_secs());
        sessions.len()
    }

    pub fn snapshots(&self) -> Vec<(String, GatewaySessionScope)> {
        let mut sessions = self
            .sessions
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        Self::prune_expired(&mut sessions, unix_now_secs());
        let mut rows = sessions
            .iter()
            .map(|(id, scope)| (id.clone(), scope.clone()))
            .collect::<Vec<_>>();
        rows.sort_by_key(|row| std::cmp::Reverse(row.1.last_seen_at));
        rows
    }

    #[cfg(test)]
    pub(crate) fn register_for_test(&self, session_id: &str) {
        let mut sessions = self
            .sessions
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        sessions
            .entry(session_id.to_string())
            .or_insert_with(|| GatewaySessionScope {
                active_workspace_id: None,
                last_seen_at: unix_now_secs(),
                in_flight_requests: 0,
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idle_session_is_reclaimed_but_active_rpc_is_preserved() {
        let store = Arc::new(GatewaySessionStore::default());
        let idle = store.issue();
        let active = store.issue();
        let lease = store.begin_request(&active).expect("valid active session");
        {
            let mut sessions = store.sessions.lock().unwrap();
            for scope in sessions.values_mut() {
                scope.last_seen_at = unix_now_secs() - SESSION_TTL_SECONDS - 10;
            }
        }
        let removed = store.maintenance_sweep();
        assert_eq!(removed, 1);
        assert!(!store.contains(&idle));
        assert!(store.contains(&active), "request lease prevents expiration");
        drop(lease);
        {
            let mut sessions = store.sessions.lock().unwrap();
            sessions.get_mut(&active).unwrap().last_seen_at =
                unix_now_secs() - SESSION_TTL_SECONDS - 10;
        }
        let removed = store.maintenance_sweep();
        assert_eq!(removed, 1);
        assert!(!store.contains(&active));
        let stats = store.maintenance_stats();
        assert_eq!(stats.reclaimed_sessions, 2);
        assert!(stats.last_sweep_at > 0);
    }

    #[test]
    fn session_store_enforces_capacity_cap_without_evicting_in_flight_leases() {
        let store = Arc::new(GatewaySessionStore::default());
        let active = store.issue();
        let _lease = store.begin_request(&active).expect("lease");
        for i in 0..(MAX_SESSIONS + 16) {
            store.ensure_host_session(&format!("host-{i}"));
        }
        assert!(store.active_session_count() <= MAX_SESSIONS);
        assert!(
            store.contains(&active),
            "leased session must survive eviction"
        );
    }
}
