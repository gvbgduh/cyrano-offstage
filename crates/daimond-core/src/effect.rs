use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::state::{CallState, PublicSpeakerState};
use crate::types::{
    ActionId, CaptureId, FactId, FactOrigin, FrameMeta, PublicDirective, RejectionDiagnostic,
};

/// Proposed side effects emitted by the pure reducer.
/// External adapters must pass `execution_recheck` before executing any outbound effect.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, tag = "effect", rename_all = "snake_case")]
pub enum Effect {
    EmitPublicDirective {
        ms: u64,
        worker_epoch: u64,
        speaker_generation: u64,
        public_policy_revision: u64,
        directive: PublicDirective,
    },
    EmitControlledStall {
        ms: u64,
        worker_epoch: u64,
        speaker_generation: u64,
        phrase: String,
    },
    EmitOneShotUtterance {
        ms: u64,
        worker_epoch: u64,
        speaker_generation: u64,
        grant_id: String,
        exact_text: String,
    },
    SendDtmf {
        ms: u64,
        worker_epoch: u64,
        action_id: ActionId,
        menu_generation: u64,
        digit: String,
    },
    SendChannelChat {
        ms: u64,
        worker_epoch: u64,
        directive: PublicDirective,
        approved_fact_ids: Vec<FactId>,
    },
    ForwardToPrivateOrchestrator {
        ms: u64,
        origin: FactOrigin,
        text: String,
        private_revision: u64,
    },
    NotifyPrivateRejection {
        ms: u64,
        diagnostic: RejectionDiagnostic,
    },
    RevokePublicSpeaker {
        ms: u64,
        revoked_generation: u64,
    },
    FlushEgress {
        ms: u64,
        revoked_generation: u64,
    },
    SuppressPrivatePlaybackToTextOnly {
        ms: u64,
    },
    AuthorizeTakeoverCapture {
        ms: u64,
        speaker_generation: u64,
        capture_id: CaptureId,
        meta: FrameMeta,
    },
    AppendPublicLedger {
        ms: u64,
        entry_kind: String,
    },
    AppendPrivateLedger {
        ms: u64,
        entry_kind: String,
        private_revision: u64,
    },
    ReconcileUncertainAction {
        ms: u64,
        action_id: ActionId,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ExecutionDenied {
    ObsoleteWorkerEpoch,
    ObsoleteSpeakerGeneration,
    ChannelDoesNotSupportDtmf,
    ChannelDoesNotSupportTextChat,
    MenuGenerationMismatch,
    ActionGrantMissingOrInvalid,
    ActionGrantRevokedOrConsumed,
    ActionGrantExpired,
    FactRevokedOrUnapproved,
    CaptureNotFreshAfterAuthorization,
}

/// Execution-time authority and freshness check run strictly BEFORE any external adapter call.
pub fn execution_recheck(state: &CallState, effect: &Effect) -> Result<(), ExecutionDenied> {
    match effect {
        Effect::EmitPublicDirective {
            worker_epoch,
            speaker_generation,
            directive,
            ..
        } => {
            if *worker_epoch != state.worker_epoch {
                return Err(ExecutionDenied::ObsoleteWorkerEpoch);
            }
            if *speaker_generation != state.speaker_generation {
                return Err(ExecutionDenied::ObsoleteSpeakerGeneration);
            }
            if !matches!(state.public_speaker, PublicSpeakerState::Agent { speaker_generation: g } if g == *speaker_generation)
            {
                return Err(ExecutionDenied::ObsoleteSpeakerGeneration);
            }
            for fact_id in &directive.facts {
                match state.fact_catalogue.get(fact_id) {
                    Some(entry) if entry.disclosure_approved && !entry.revoked => {}
                    _ => return Err(ExecutionDenied::FactRevokedOrUnapproved),
                }
            }
            Ok(())
        }
        Effect::EmitControlledStall {
            worker_epoch,
            speaker_generation,
            ..
        }
        | Effect::EmitOneShotUtterance {
            worker_epoch,
            speaker_generation,
            ..
        } => {
            if *worker_epoch != state.worker_epoch {
                return Err(ExecutionDenied::ObsoleteWorkerEpoch);
            }
            if *speaker_generation != state.speaker_generation {
                return Err(ExecutionDenied::ObsoleteSpeakerGeneration);
            }
            Ok(())
        }
        Effect::SendDtmf {
            ms,
            worker_epoch,
            action_id,
            menu_generation,
            digit,
        } => {
            if *worker_epoch != state.worker_epoch {
                return Err(ExecutionDenied::ObsoleteWorkerEpoch);
            }
            if !state.channel_capabilities.supports_dtmf {
                return Err(ExecutionDenied::ChannelDoesNotSupportDtmf);
            }
            if *menu_generation != state.menu_generation {
                return Err(ExecutionDenied::MenuGenerationMismatch);
            }
            let grant = state
                .action_grants
                .get(action_id)
                .ok_or(ExecutionDenied::ActionGrantMissingOrInvalid)?;
            if grant.revoked || grant.consumed {
                return Err(ExecutionDenied::ActionGrantRevokedOrConsumed);
            }
            if *ms > grant.expiry_ms {
                return Err(ExecutionDenied::ActionGrantExpired);
            }
            if grant.call_id != state.call_id
                || grant.recipient != state.recipient
                || grant.menu_generation != *menu_generation
                || grant.offer_revision != state.offer_revision
                || grant.digit.as_deref() != Some(digit.as_str())
            {
                return Err(ExecutionDenied::ActionGrantMissingOrInvalid);
            }
            Ok(())
        }
        Effect::SendChannelChat {
            worker_epoch,
            approved_fact_ids,
            ..
        } => {
            if *worker_epoch != state.worker_epoch {
                return Err(ExecutionDenied::ObsoleteWorkerEpoch);
            }
            if !state.channel_capabilities.supports_text_chat {
                return Err(ExecutionDenied::ChannelDoesNotSupportTextChat);
            }
            for fact_id in approved_fact_ids {
                match state.fact_catalogue.get(fact_id) {
                    Some(entry) if entry.disclosure_approved && !entry.revoked => {}
                    _ => return Err(ExecutionDenied::FactRevokedOrUnapproved),
                }
            }
            Ok(())
        }
        Effect::AuthorizeTakeoverCapture { meta, .. } => {
            if meta.worker_epoch != state.worker_epoch {
                return Err(ExecutionDenied::ObsoleteWorkerEpoch);
            }
            if meta.speaker_generation != state.speaker_generation {
                return Err(ExecutionDenied::ObsoleteSpeakerGeneration);
            }
            if !matches!(state.public_speaker, PublicSpeakerState::User { .. }) {
                return Err(ExecutionDenied::CaptureNotFreshAfterAuthorization);
            }
            Ok(())
        }
        Effect::ForwardToPrivateOrchestrator { .. }
        | Effect::NotifyPrivateRejection { .. }
        | Effect::RevokePublicSpeaker { .. }
        | Effect::FlushEgress { .. }
        | Effect::SuppressPrivatePlaybackToTextOnly { .. }
        | Effect::AppendPublicLedger { .. }
        | Effect::AppendPrivateLedger { .. }
        | Effect::ReconcileUncertainAction { .. } => Ok(()),
    }
}
