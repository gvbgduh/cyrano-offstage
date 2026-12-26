use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::channel::ChannelCapabilities;
use crate::types::{
    ActionApprovalGrant, ActionId, CallId, CaptureId, FactEntry, FactId, OneShotUtteranceGrant,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ConnectionState {
    Dialling,
    Menu,
    Hold,
    Human,
    Transferred,
    Ended,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case", tag = "speaker")]
pub enum PublicSpeakerState {
    Muted,
    Agent {
        speaker_generation: u64,
    },
    AwaitingFlush {
        revoked_generation: u64,
        pending_takeover: bool,
        takeover_authorized_at_ms: Option<u64>,
        flush_acked: bool,
    },
    User {
        speaker_generation: u64,
        capture_id: CaptureId,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum DelegationState {
    Observe,
    Inquire,
    ApprovalPending,
    Authorised,
    Revoked,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum UserPresenceState {
    Monitoring,
    Consulting,
    Away,
    Resuming,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum PrivatePlaybackMode {
    VoiceAllowed,
    TextOnly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case", tag = "state")]
pub enum OfferLatchState {
    Open,
    Latched { offer_revision: u64 },
}

/// Complete deterministic call state owned by `daimond-core`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallState {
    pub call_id: CallId,
    pub recipient: String,
    pub channel_capabilities: ChannelCapabilities,
    pub connection: ConnectionState,
    pub public_speaker: PublicSpeakerState,
    pub delegation: DelegationState,
    pub user_presence: UserPresenceState,
    pub private_playback: PrivatePlaybackMode,
    pub offer_latch: OfferLatchState,
    /// Public-visible revision. Private-only events must NEVER increment this (E01: paired offer isolation; D3 = A: content isolation).
    pub public_policy_revision: u64,
    /// Strictly private revision for coaching, drafts, and rejections.
    pub private_revision: u64,
    pub worker_epoch: u64,
    pub speaker_generation: u64,
    pub menu_generation: u64,
    pub offer_revision: u64,
    pub latest_request_id: Option<String>,
    pub fact_catalogue: BTreeMap<FactId, FactEntry>,
    pub action_grants: BTreeMap<ActionId, ActionApprovalGrant>,
    pub utterance_grants: BTreeMap<String, OneShotUtteranceGrant>,
    pub executed_actions: BTreeMap<ActionId, String>,
    pub uncertain_actions: BTreeMap<ActionId, String>,
    pub now_ms: u64,
    pub disclosure_completed: bool,
}

impl CallState {
    pub fn new(
        call_id: CallId,
        recipient: String,
        channel_capabilities: ChannelCapabilities,
    ) -> Self {
        Self {
            call_id,
            recipient,
            channel_capabilities,
            connection: ConnectionState::Human,
            public_speaker: PublicSpeakerState::Agent {
                speaker_generation: 1,
            },
            delegation: DelegationState::Observe,
            user_presence: UserPresenceState::Monitoring,
            private_playback: PrivatePlaybackMode::VoiceAllowed,
            offer_latch: OfferLatchState::Open,
            public_policy_revision: 1,
            private_revision: 0,
            worker_epoch: 1,
            speaker_generation: 1,
            menu_generation: 0,
            offer_revision: 0,
            latest_request_id: None,
            fact_catalogue: BTreeMap::new(),
            action_grants: BTreeMap::new(),
            utterance_grants: BTreeMap::new(),
            executed_actions: BTreeMap::new(),
            uncertain_actions: BTreeMap::new(),
            now_ms: 0,
            disclosure_completed: false,
        }
    }

    pub fn summary(&self) -> CallStateSummary {
        CallStateSummary {
            call_id: self.call_id.clone(),
            connection: self.connection,
            public_speaker: self.public_speaker.clone(),
            delegation: self.delegation,
            user_presence: self.user_presence,
            private_playback: self.private_playback,
            offer_latch: self.offer_latch,
            public_policy_revision: self.public_policy_revision,
            worker_epoch: self.worker_epoch,
            speaker_generation: self.speaker_generation,
            menu_generation: self.menu_generation,
            offer_revision: self.offer_revision,
            disclosure_completed: self.disclosure_completed,
        }
    }
}

/// Public-safe summary exported via JSON Schema to the TypeScript console.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CallStateSummary {
    pub call_id: CallId,
    pub connection: ConnectionState,
    pub public_speaker: PublicSpeakerState,
    pub delegation: DelegationState,
    pub user_presence: UserPresenceState,
    pub private_playback: PrivatePlaybackMode,
    pub offer_latch: OfferLatchState,
    pub public_policy_revision: u64,
    pub worker_epoch: u64,
    pub speaker_generation: u64,
    pub menu_generation: u64,
    pub offer_revision: u64,
    pub disclosure_completed: bool,
}
