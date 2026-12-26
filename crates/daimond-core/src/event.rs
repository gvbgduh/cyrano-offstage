use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::types::{
    ActionApprovalGrant, ActionId, CandidateDirective, CaptureId, FactEntry, FactId,
    OneShotUtteranceGrant, PublicIntent,
};

/// Authenticated source attached outside the payload by the transport layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum EventSource {
    Caller,
    PrincipalUi,
    PrivateOrchestrator,
    PublicVoice,
    MediaMux,
    ControlPlane,
}

/// Input events fed into the pure `daimond-core` reducer. No implicit wall clock or RNG.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, tag = "kind", rename_all = "snake_case")]
pub enum Event {
    CallerSpeech {
        ms: u64,
        text: String,
    },
    CallerOfferDetected {
        ms: u64,
        offer_summary: String,
    },
    MenuAdvanced {
        ms: u64,
        new_menu_generation: u64,
    },
    PrincipalPrivateNote {
        ms: u64,
        text: String,
    },
    PrincipalApproveIntent {
        ms: u64,
        intent: PublicIntent,
        fact_ids: Vec<FactId>,
    },
    PrincipalApproveFactDisclosure {
        ms: u64,
        fact: FactEntry,
    },
    PrincipalRevokeFact {
        ms: u64,
        fact_id: FactId,
    },
    PrincipalApproveAction {
        ms: u64,
        grant: ActionApprovalGrant,
    },
    PrincipalRevokeAction {
        ms: u64,
        action_id: ActionId,
    },
    PrincipalApproveOneShotUtterance {
        ms: u64,
        grant: OneShotUtteranceGrant,
    },
    OrchestratorProposal {
        ms: u64,
        proposal: CandidateDirective,
    },
    PrincipalStop {
        ms: u64,
    },
    PrincipalTakeover {
        ms: u64,
    },
    PrincipalOpenFreshCapture {
        ms: u64,
        capture_id: CaptureId,
        captured_at_ms: u64,
    },
    PrincipalHandback {
        ms: u64,
    },
    MuxFlushAck {
        ms: u64,
        revoked_generation: u64,
    },
    WorkerEpochAdvanced {
        ms: u64,
        new_epoch: u64,
    },
    ActionReceipt {
        ms: u64,
        action_id: ActionId,
        receipt: String,
    },
    ActionAmbiguous {
        ms: u64,
        action_id: ActionId,
        detail: String,
    },
    CallTransferred {
        ms: u64,
        new_recipient: String,
    },
}
