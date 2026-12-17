pub mod fake;
pub mod real;

pub use open_web_codex_profile_host::ProfileHostError;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::PathBuf;
use thiserror::Error;
use uuid::Uuid;

/// Errors from the Codex adapter layer.
#[derive(Debug, Error)]
pub enum AdapterError {
    #[error("Codex runtime unreachable: {0}")]
    Unreachable(String),

    #[error("RPC error: {0}")]
    Rpc(String),

    #[error("Method not implemented: {0}")]
    NotImplemented(String),

    #[error("Required Runtime capabilities unavailable: {0}")]
    CapabilityUnavailable(String),

    #[error("Profile Host error: {0}")]
    ProfileHost(#[from] open_web_codex_profile_host::ProfileHostError),

    #[error("Internal error: {0}")]
    Internal(String),
}

/// JSON-RPC error code the official app-server uses when it is overloaded.
pub const APP_SERVER_OVERLOADED_ERROR_CODE: i64 = -32001;

/// Typed failure class of an adapter call. Callers use it to choose a stable
/// platform error without inspecting Runtime message text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuntimeFailureClass {
    /// The app-server answered the request with a JSON-RPC error.
    Rejected,
    /// The app-server could not be reached, was restarting, busy or too slow.
    Unavailable,
    /// The running app-server lacks a capability the operation requires.
    Unsupported,
    /// The app-server response, or the requested binding, violated the typed
    /// adapter contract.
    ContractViolation,
    /// The platform could not prepare or issue the request.
    Platform,
}

impl RuntimeFailureClass {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Rejected => "rejected",
            Self::Unavailable => "unavailable",
            Self::Unsupported => "unsupported",
            Self::ContractViolation => "contract_violation",
            Self::Platform => "platform",
        }
    }
}

impl AdapterError {
    /// Typed failure class derived from the error variant and, for Runtime
    /// rejections, the official JSON-RPC error code.
    pub fn class(&self) -> RuntimeFailureClass {
        use open_web_codex_profile_host::ProfileHostError as Host;
        match self {
            Self::Unreachable(_) => RuntimeFailureClass::Unavailable,
            Self::Rpc(_) => RuntimeFailureClass::ContractViolation,
            Self::CapabilityUnavailable(_) => RuntimeFailureClass::Unsupported,
            Self::NotImplemented(_) | Self::Internal(_) => RuntimeFailureClass::Platform,
            Self::ProfileHost(error) => match error {
                Host::Rpc {
                    code: Some(APP_SERVER_OVERLOADED_ERROR_CODE),
                    ..
                } => RuntimeFailureClass::Unavailable,
                Host::Rpc { .. } => RuntimeFailureClass::Rejected,
                Host::AlreadyRunning { .. }
                | Host::Spawn(_)
                | Host::TransportClosed
                | Host::StaleRuntimeRequest
                | Host::RuntimeBusy
                | Host::RequestTimeout { .. } => RuntimeFailureClass::Unavailable,
                Host::InvalidResponse { .. } | Host::InvalidInitialize(_) => {
                    RuntimeFailureClass::ContractViolation
                }
                Host::InvalidConfig(_)
                | Host::ProfileIo(_)
                | Host::StartupFiles(_)
                | Host::Encode(_) => RuntimeFailureClass::Platform,
            },
        }
    }

    /// Official JSON-RPC error code when the app-server rejected the request.
    pub fn rpc_code(&self) -> Option<i64> {
        match self {
            Self::ProfileHost(open_web_codex_profile_host::ProfileHostError::Rpc {
                code, ..
            }) => *code,
            _ => None,
        }
    }
}

/// Health status returned by the adapter.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthStatus {
    pub ok: bool,
    pub name: String,
}

/// Events emitted by the adapter for durable platform projection.
#[derive(Debug, Clone)]
pub struct AdapterEvent {
    pub data: Vec<u8>,
}

/// Server-authorized workspace context for typed Runtime calls. The root is an
/// internal Runner path and must never be constructed from a browser payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthorizedWorkspace {
    pub id: String,
    pub root: PathBuf,
}

/// Bounded Runtime-owned identity metadata attached to internal event frames.
///
/// This is consumed by the Platform event projection to associate an event
/// with the authoritative child Thread before projecting durable provenance.
/// It is never exposed as a browser DTO or sent back through the Runtime API.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RuntimeThreadIdentity {
    pub thread_id: String,
    pub parent_thread_id: String,
    pub source_kind: String,
    pub agent_path: Option<String>,
    pub agent_nickname: Option<String>,
    pub agent_role: Option<String>,
}

/// Internal event-envelope result for Runtime child identity hydration.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum RuntimeThreadIdentitySidecar {
    Resolved(RuntimeThreadIdentity),
    Unavailable { thread_id: String },
}

/// Internal channel only. Runtime payloads must pass approval and projection
/// boundaries before anything can be sent to a browser.
pub struct RuntimeEvent {
    pub runtime_instance_id: Uuid,
    pub workspace_id: Option<Uuid>,
    pub message: Value,
    pub thread_identity: Option<RuntimeThreadIdentitySidecar>,
}

/// Stable result of starting a Codex Thread in an authorized workspace.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartedThread {
    pub thread_id: String,
}

/// Browser-login handoff returned by the official app-server. The platform
/// exposes only the opaque login id and the URL the browser must open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartedProfileLogin {
    pub login_id: String,
    pub auth_url: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CanceledProfileLogin {
    pub canceled: bool,
    pub status: String,
}

/// Typed, platform-safe projection of the official login completion event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileLoginStatus {
    pub completed: bool,
    pub success: Option<bool>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct TurnOptions {
    pub model: Option<String>,
    pub model_provider: Option<String>,
    pub effort: Option<String>,
    pub service_tier: Option<String>,
    pub access_mode: Option<String>,
    pub images: Vec<String>,
    pub collaboration_mode: Option<Value>,
    /// Server-resolved package persisted by the owning Task. This is never
    /// accepted as a Runtime path or arbitrary configuration value.
    pub copilot_package_id: Option<String>,
}

#[derive(Debug, Clone)]
pub enum ProfileQuery {
    Account,
    RateLimits,
    CollaborationModes,
    Apps {
        cursor: Option<String>,
        limit: Option<u32>,
        thread_id: Option<String>,
    },
    McpServers {
        cursor: Option<String>,
        limit: Option<u32>,
        thread_id: Option<String>,
    },
    ExperimentalFeatures {
        cursor: Option<String>,
        limit: Option<u32>,
        thread_id: Option<String>,
    },
    Skills {
        workspace: AuthorizedWorkspace,
        force_reload: bool,
    },
    Config,
}

#[derive(Debug, Clone)]
pub enum ProfileMutation {
    SetExperimentalFeature {
        name: String,
        enabled: bool,
    },
    SetAgentCore {
        multi_agent_enabled: bool,
        max_threads: u32,
        max_depth: u32,
    },
    SetAgentDefinition {
        original_name: Option<String>,
        name: String,
        description: Option<String>,
        config_file: String,
    },
    RemoveAgentDefinition {
        name: String,
    },
}

#[derive(Debug, Clone)]
pub enum ReviewTarget {
    UncommittedChanges,
    BaseBranch { branch: String },
    Commit { sha: String, title: Option<String> },
    Custom { instructions: String },
}

/// Mode for the Codex adapter.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AdapterMode {
    /// Use a real (or proxied) Codex runtime.
    Real,
    /// Use an in-memory fake that simulates responses.
    Fake,
}

impl std::fmt::Display for AdapterMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Real => write!(f, "real"),
            Self::Fake => write!(f, "fake"),
        }
    }
}

/// Abstract interface to the Codex runtime.
///
/// Platform server routes call through this trait instead of talking
/// directly to an app-server transport or the Codex process.
#[async_trait]
pub trait CodexAdapter: Send + Sync {
    /// Quick health probe.
    async fn health(&self) -> Result<HealthStatus, AdapterError>;

    /// Unique identity of the currently running app-server process. Runtime
    /// Server Request ids are valid only inside this instance.
    async fn runtime_instance_id(&self) -> Uuid;

    /// Start a Thread in a server-owned, authorization-checked workspace.
    async fn start_thread(
        &self,
        workspace: &AuthorizedWorkspace,
        copilot_package_id: Option<&str>,
    ) -> Result<StartedThread, AdapterError>;

    async fn fork_thread(
        &self,
        source_workspace: &AuthorizedWorkspace,
        target_workspace: &AuthorizedWorkspace,
        copilot_package_id: Option<&str>,
        thread_id: &str,
    ) -> Result<StartedThread, AdapterError>;

    /// Read the authoritative persisted Thread from Codex. Every operation
    /// that can cold-resume a Thread receives the immutable package selection
    /// from its authorized Task, including read-only history operations.
    /// Package configuration is resolved internally, never from browser paths.
    async fn read_thread(
        &self,
        workspace: &AuthorizedWorkspace,
        copilot_package_id: Option<&str>,
        thread_id: &str,
    ) -> Result<Value, AdapterError>;

    /// Read all persisted Turns with full items from Codex pagination.
    async fn list_thread_turns(
        &self,
        workspace: &AuthorizedWorkspace,
        copilot_package_id: Option<&str>,
        thread_id: &str,
    ) -> Result<Vec<Value>, AdapterError>;

    /// Read an MCP Resource through the official app-server API after the
    /// platform has authorized the owning Thread and hidden the source URI
    /// from the browser.
    async fn read_mcp_resource(
        &self,
        workspace: &AuthorizedWorkspace,
        copilot_package_id: Option<&str>,
        thread_id: &str,
        server: &str,
        uri: &str,
    ) -> Result<Value, AdapterError>;

    /// Start a user turn in the authorized workspace bound to the Thread.
    async fn send_user_message(
        &self,
        workspace: &AuthorizedWorkspace,
        thread_id: &str,
        text: &str,
        options: &TurnOptions,
    ) -> Result<Value, AdapterError>;

    /// Interrupt the active Turn identified by the durable platform
    /// projection. The caller must authorize both the Thread and workspace.
    async fn interrupt_turn(
        &self,
        workspace: &AuthorizedWorkspace,
        copilot_package_id: Option<&str>,
        thread_id: &str,
        turn_id: &str,
    ) -> Result<(), AdapterError>;

    /// Steer the active Turn while preserving the Run and Thread.
    async fn steer_turn(
        &self,
        workspace: &AuthorizedWorkspace,
        copilot_package_id: Option<&str>,
        thread_id: &str,
        turn_id: &str,
        text: &str,
        images: &[String],
    ) -> Result<Value, AdapterError>;

    /// Internal response path for app-server initiated requests. Public routes
    /// must resolve a platform-owned durable request before calling this.
    async fn respond_to_server_request(
        &self,
        runtime_instance_id: Uuid,
        request_id: Value,
        result: Value,
    ) -> Result<(), AdapterError>;

    /// Read a fixed, typed Profile capability. The enum owns the app-server
    /// method selection so browser input can never choose a raw method.
    async fn query_profile(&self, query: ProfileQuery) -> Result<Value, AdapterError>;

    /// Apply a fixed Profile mutation selected by the platform. Browser input
    /// never supplies an app-server method or raw configuration key path.
    async fn mutate_profile(&self, mutation: ProfileMutation) -> Result<Value, AdapterError>;

    /// Start the official ChatGPT browser login flow for this Profile.
    async fn start_profile_login(&self) -> Result<StartedProfileLogin, AdapterError>;

    /// Cancel the active browser login for this Profile, if any.
    async fn cancel_profile_login(&self) -> Result<CanceledProfileLogin, AdapterError>;

    /// Read the completion state captured from the official app-server event.
    async fn profile_login_status(
        &self,
        login_id: &str,
    ) -> Result<ProfileLoginStatus, AdapterError>;

    /// Release a bound, process-local Thread without applying a queued restart.
    /// Returns false for absent or materialized Threads. Never archives history.
    async fn abandon_unmaterialized_thread(
        &self,
        workspace: &AuthorizedWorkspace,
        thread_id: &str,
    ) -> Result<bool, AdapterError>;

    /// Archive a stored Thread. Archiving does not resume the Thread, so it
    /// does not depend on the Task's Copilot package still being configured.
    async fn archive_thread(
        &self,
        workspace: &AuthorizedWorkspace,
        thread_id: &str,
    ) -> Result<(), AdapterError>;

    async fn set_thread_name(
        &self,
        workspace: &AuthorizedWorkspace,
        copilot_package_id: Option<&str>,
        thread_id: &str,
        name: &str,
    ) -> Result<(), AdapterError>;

    async fn compact_thread(
        &self,
        workspace: &AuthorizedWorkspace,
        copilot_package_id: Option<&str>,
        thread_id: &str,
    ) -> Result<Value, AdapterError>;

    async fn start_review(
        &self,
        workspace: &AuthorizedWorkspace,
        copilot_package_id: Option<&str>,
        thread_id: &str,
        target: ReviewTarget,
    ) -> Result<Value, AdapterError>;

    /// Subscribe to the internal app-server event stream. The implementor sends
    /// events through `sender` and returns when the subscription ends.
    async fn subscribe_events(
        &self,
        sender: tokio::sync::mpsc::UnboundedSender<RuntimeEvent>,
    ) -> Result<(), AdapterError>;
}

#[cfg(test)]
mod tests {
    use super::{AdapterError, RuntimeFailureClass};
    use open_web_codex_profile_host::ProfileHostError;

    #[tokio::test]
    async fn subscription_preserves_instance_and_workspace_and_stops_on_disconnect() {
        use super::{fake::FakeCodexAdapter, AuthorizedWorkspace, CodexAdapter};
        let adapter = FakeCodexAdapter::new();
        let id = uuid::Uuid::now_v7();
        let workspace = AuthorizedWorkspace {
            id: id.to_string(),
            root: std::env::temp_dir(),
        };
        let started = adapter.start_thread(&workspace, None).await.unwrap();
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let receive = async {
            while let Some(event) = rx.recv().await {
                let event: super::RuntimeEvent = event;
                if event.message["method"] == "thread/started" {
                    assert_eq!(
                        event.runtime_instance_id,
                        adapter.runtime_instance_id().await
                    );
                    assert_eq!(event.workspace_id, Some(id));
                    assert_eq!(event.message["params"]["threadId"], started.thread_id);
                    assert!(event.thread_identity.is_none());
                    drop(rx);
                    return;
                }
            }
            panic!("stream closed before Thread start");
        };
        tokio::time::timeout(std::time::Duration::from_secs(3), async {
            let (result, ()) = tokio::join!(adapter.subscribe_events(tx), receive);
            result.unwrap();
        })
        .await
        .expect("subscription did not terminate");
    }

    fn rejected(code: Option<i64>) -> AdapterError {
        AdapterError::ProfileHost(ProfileHostError::Rpc {
            method: "thread/archive".to_string(),
            code,
            message: "no rollout found for thread id t-1".to_string(),
        })
    }

    #[test]
    fn classifies_runtime_rejections_by_json_rpc_code() {
        assert_eq!(
            rejected(Some(-32600)).class(),
            RuntimeFailureClass::Rejected
        );
        assert_eq!(rejected(Some(-32600)).rpc_code(), Some(-32600));
        assert_eq!(
            rejected(Some(-32603)).class(),
            RuntimeFailureClass::Rejected
        );
        assert_eq!(rejected(None).class(), RuntimeFailureClass::Rejected);
        assert_eq!(
            rejected(Some(-32001)).class(),
            RuntimeFailureClass::Unavailable
        );
    }

    #[test]
    fn classifies_every_adapter_error_kind() {
        let io = || std::io::Error::other("io");
        let cases = [
            (
                AdapterError::Unreachable("down".into()),
                RuntimeFailureClass::Unavailable,
            ),
            (
                AdapterError::Rpc("omitted id".into()),
                RuntimeFailureClass::ContractViolation,
            ),
            (
                AdapterError::CapabilityUnavailable("thread/archive".into()),
                RuntimeFailureClass::Unsupported,
            ),
            (
                AdapterError::NotImplemented("x".into()),
                RuntimeFailureClass::Platform,
            ),
            (
                AdapterError::Internal("x".into()),
                RuntimeFailureClass::Platform,
            ),
            (
                ProfileHostError::TransportClosed.into(),
                RuntimeFailureClass::Unavailable,
            ),
            (
                ProfileHostError::RuntimeBusy.into(),
                RuntimeFailureClass::Unavailable,
            ),
            (
                ProfileHostError::StaleRuntimeRequest.into(),
                RuntimeFailureClass::Unavailable,
            ),
            (
                ProfileHostError::RequestTimeout {
                    method: "thread/read".into(),
                }
                .into(),
                RuntimeFailureClass::Unavailable,
            ),
            (
                ProfileHostError::AlreadyRunning {
                    profile_id: "p".into(),
                }
                .into(),
                RuntimeFailureClass::Unavailable,
            ),
            (
                ProfileHostError::Spawn(io()).into(),
                RuntimeFailureClass::Unavailable,
            ),
            (
                ProfileHostError::InvalidResponse {
                    method: "thread/read".into(),
                    message: "empty".into(),
                }
                .into(),
                RuntimeFailureClass::ContractViolation,
            ),
            (
                ProfileHostError::InvalidInitialize("x".into()).into(),
                RuntimeFailureClass::ContractViolation,
            ),
            (
                ProfileHostError::InvalidConfig("x".into()).into(),
                RuntimeFailureClass::Platform,
            ),
            (
                ProfileHostError::ProfileIo(io()).into(),
                RuntimeFailureClass::Platform,
            ),
            (
                ProfileHostError::Encode("x".into()).into(),
                RuntimeFailureClass::Platform,
            ),
        ];
        for (error, expected) in cases {
            assert_eq!(error.class(), expected, "{error}");
            assert_eq!(error.rpc_code(), None, "{error}");
        }
    }
}
