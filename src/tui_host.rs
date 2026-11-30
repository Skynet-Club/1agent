use std::env;

use crate::tui_session::valid_session_id;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostKind {
    Standalone,
    Master,
    Worker,
}

impl HostKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Standalone => "standalone",
            Self::Master => "master",
            Self::Worker => "worker",
        }
    }

    pub fn label_zh(self) -> &'static str {
        match self {
            Self::Standalone => "独立 1A",
            Self::Master => "总控",
            Self::Worker => "执行单元",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostBinding {
    kind: HostKind,
    agent_id: Option<String>,
    session_id: Option<String>,
    master_conversation_id: Option<String>,
}

impl HostBinding {
    pub fn standalone() -> Self {
        Self {
            kind: HostKind::Standalone,
            agent_id: None,
            session_id: None,
            master_conversation_id: None,
        }
    }

    pub fn from_env() -> Self {
        let role = env::var("ONEAGENT_HOST_ROLE").ok();
        let agent_id = env::var("ONEAGENT_AGENT_ID").ok();
        let session_id = env::var("ONEAGENT_SESSION_ID").ok();
        let conversation_id = env::var("ONEAGENT_MASTER_CONVERSATION_ID").ok();
        match (role.as_deref(), agent_id) {
            (Some("master"), Some(agent_id)) if !agent_id.trim().is_empty() => {
                let session_id = session_id.filter(|value| valid_session_id(value));
                Self {
                    kind: HostKind::Master,
                    agent_id: Some(agent_id.clone()),
                    session_id,
                    master_conversation_id: conversation_id.or(Some(agent_id)),
                }
            }
            (Some("worker"), Some(agent_id)) if !agent_id.trim().is_empty() => Self {
                kind: HostKind::Worker,
                agent_id: Some(agent_id),
                session_id: session_id.filter(|value| valid_session_id(value)),
                master_conversation_id: None,
            },
            _ => Self::standalone(),
        }
    }

    pub fn kind(&self) -> HostKind {
        self.kind
    }

    pub fn agent_id(&self) -> Option<&str> {
        self.agent_id.as_deref()
    }

    pub fn session_id(&self) -> Option<&str> {
        self.session_id.as_deref()
    }

    pub fn master_conversation_id(&self) -> Option<&str> {
        self.master_conversation_id.as_deref()
    }

    pub fn is_master(&self) -> bool {
        self.kind == HostKind::Master
    }

    pub fn host_context(role: &str, agent_id: &str, _runtime: &str, session_id: &str) -> Self {
        Self::host_context_with_conversation(role, agent_id, agent_id, _runtime, session_id)
    }

    pub fn host_context_with_conversation(
        role: &str,
        agent_id: &str,
        master_conversation_id: &str,
        _runtime: &str,
        session_id: &str,
    ) -> Self {
        match role {
            "master" => Self {
                kind: HostKind::Master,
                agent_id: Some(agent_id.into()),
                session_id: Some(session_id.into()),
                master_conversation_id: Some(master_conversation_id.into()),
            },
            "worker" => Self {
                kind: HostKind::Worker,
                agent_id: Some(agent_id.into()),
                session_id: Some(session_id.into()),
                master_conversation_id: None,
            },
            _ => Self::standalone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_environment_is_standalone() {
        assert_eq!(HostBinding::standalone().kind(), HostKind::Standalone);
    }

    #[test]
    fn master_context_binds_master() {
        let binding = HostBinding::host_context(
            "master",
            "main-coordinator",
            "1agent",
            "term-1790000000000-1234-1",
        );
        assert_eq!(binding.kind(), HostKind::Master);
        assert!(binding.is_master());
    }

    #[test]
    fn worker_context_binds_worker() {
        let binding = HostBinding::host_context(
            "worker",
            "release-verifier",
            "1agent",
            "term-1790000000000-1234-2",
        );
        assert_eq!(binding.kind(), HostKind::Worker);
        assert!(!binding.is_master());
    }

    #[test]
    fn master_context_supports_distinct_conversation_ids() {
        let binding = HostBinding::host_context_with_conversation(
            "master",
            "master-2",
            "conversation-goal-2",
            "1agent",
            "term-1790000000000-1234-2",
        );
        assert_eq!(binding.kind(), HostKind::Master);
        assert_eq!(
            binding.master_conversation_id(),
            Some("conversation-goal-2")
        );
    }
}
