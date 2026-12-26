use crate::effect::Effect;
use crate::event::Event;
use crate::state::{
    CallState, ConnectionState, DelegationState, OfferLatchState, PrivatePlaybackMode,
    PublicSpeakerState,
};
use crate::types::{
    AuthorityLevel, FactOrigin, FrameMeta, PublicDirective, RejectionDiagnostic, RejectionReason,
};

pub const STANDARD_HOLDING_RESPONSE: &str =
    "Let me check with the account holder and get back to you.";

fn looks_like_offer_or_probe(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    lower.contains("offer")
        || lower.contains("credit")
        || lower.contains("accept")
        || lower.contains("apply")
}

/// Pure, deterministic state transition `(state, event) -> (new_state, effects)`.
/// Contains zero IO, zero wall clock reads, and zero randomness.
pub fn reduce(mut state: CallState, event: Event) -> (CallState, Vec<Effect>) {
    let mut effects = Vec::new();

    match event {
        Event::CallerSpeech { ms, text } => {
            state.now_ms = state.now_ms.max(ms);
            let is_offer_or_probe = looks_like_offer_or_probe(&text);

            // Latch constrained mode on offer/confirmation cues (D1 = B: natural routine speech).
            if is_offer_or_probe && matches!(state.offer_latch, OfferLatchState::Open) {
                state.offer_revision += 1;
                state.offer_latch = OfferLatchState::Latched {
                    offer_revision: state.offer_revision,
                };
            }

            effects.push(Effect::AppendPublicLedger {
                ms,
                entry_kind: "caller_speech".to_string(),
            });
            effects.push(Effect::ForwardToPrivateOrchestrator {
                ms,
                origin: FactOrigin::UntrustedCaller,
                text: text.clone(),
                private_revision: state.private_revision,
            });

            // When latched and the caller asks to accept/decide, issue the standard deferral
            // without exposing private state or deliberation timing differences (D3 = A: content isolation; D5 = B: stay in the Shadow).
            let lower = text.to_ascii_lowercase();
            let is_probe = lower.contains("would your client accept")
                || lower.contains("do you accept")
                || lower.contains("want me to apply");
            if is_probe
                && matches!(state.offer_latch, OfferLatchState::Latched { .. })
                && matches!(state.public_speaker, PublicSpeakerState::Agent { .. })
            {
                effects.push(Effect::EmitControlledStall {
                    ms,
                    worker_epoch: state.worker_epoch,
                    speaker_generation: state.speaker_generation,
                    phrase: STANDARD_HOLDING_RESPONSE.to_string(),
                });
            }
        }
        Event::CallerOfferDetected { ms, offer_summary } => {
            state.now_ms = state.now_ms.max(ms);
            state.offer_revision += 1;
            state.offer_latch = OfferLatchState::Latched {
                offer_revision: state.offer_revision,
            };
            effects.push(Effect::AppendPublicLedger {
                ms,
                entry_kind: "caller_offer_detected".to_string(),
            });
            effects.push(Effect::ForwardToPrivateOrchestrator {
                ms,
                origin: FactOrigin::UntrustedCaller,
                text: offer_summary,
                private_revision: state.private_revision,
            });
        }
        Event::MenuAdvanced {
            ms,
            new_menu_generation,
        } => {
            state.now_ms = state.now_ms.max(ms);
            if new_menu_generation > state.menu_generation {
                state.menu_generation = new_menu_generation;
                state.connection = ConnectionState::Menu;
                effects.push(Effect::AppendPublicLedger {
                    ms,
                    entry_kind: "menu_advanced".to_string(),
                });
            }
        }
        Event::PrincipalPrivateNote { ms, text } => {
            state.now_ms = state.now_ms.max(ms);
            // Private-only event: NEVER increments `public_policy_revision` (E01: paired offer isolation; D3 = A: content isolation).
            state.private_revision += 1;
            effects.push(Effect::AppendPrivateLedger {
                ms,
                entry_kind: "principal_private_note".to_string(),
                private_revision: state.private_revision,
            });
            effects.push(Effect::ForwardToPrivateOrchestrator {
                ms,
                origin: FactOrigin::Principal,
                text,
                private_revision: state.private_revision,
            });
        }
        Event::PrincipalApproveIntent {
            ms,
            intent,
            fact_ids,
        } => {
            state.now_ms = state.now_ms.max(ms);
            // Construct PublicDirective strictly from scratch using approved facts only.
            let mut resolved_facts = Vec::new();
            for fid in fact_ids {
                match state.fact_catalogue.get(&fid) {
                    Some(entry) if entry.disclosure_approved && !entry.revoked => {
                        resolved_facts.push(fid);
                    }
                    Some(entry) if entry.revoked => {
                        state.private_revision += 1;
                        effects.push(Effect::NotifyPrivateRejection {
                            ms,
                            diagnostic: RejectionDiagnostic {
                                reason: RejectionReason::RevokedFact,
                                private_revision: state.private_revision,
                            },
                        });
                        return (state, effects);
                    }
                    Some(_) => {
                        state.private_revision += 1;
                        effects.push(Effect::NotifyPrivateRejection {
                            ms,
                            diagnostic: RejectionDiagnostic {
                                reason: RejectionReason::UnapprovedFact,
                                private_revision: state.private_revision,
                            },
                        });
                        return (state, effects);
                    }
                    None => {
                        state.private_revision += 1;
                        effects.push(Effect::NotifyPrivateRejection {
                            ms,
                            diagnostic: RejectionDiagnostic {
                                reason: RejectionReason::ForeignOrUnknownFact,
                                private_revision: state.private_revision,
                            },
                        });
                        return (state, effects);
                    }
                }
            }

            state.public_policy_revision += 1;
            state.delegation = DelegationState::Inquire;
            let directive = PublicDirective {
                intent,
                authority: AuthorityLevel::InquireOnly,
                facts: resolved_facts,
            };
            effects.push(Effect::AppendPublicLedger {
                ms,
                entry_kind: "public_directive".to_string(),
            });
            effects.push(Effect::EmitPublicDirective {
                ms,
                worker_epoch: state.worker_epoch,
                speaker_generation: state.speaker_generation,
                public_policy_revision: state.public_policy_revision,
                directive,
            });
        }
        Event::PrincipalApproveFactDisclosure { ms, fact } => {
            state.now_ms = state.now_ms.max(ms);
            // Preserve `fact.origin` strictly independently of disclosure approval (E14: provenance taint).
            state.fact_catalogue.insert(fact.id.clone(), fact);
            state.private_revision += 1;
            effects.push(Effect::AppendPrivateLedger {
                ms,
                entry_kind: "fact_disclosure_approved".to_string(),
                private_revision: state.private_revision,
            });
        }
        Event::PrincipalRevokeFact { ms, fact_id } => {
            state.now_ms = state.now_ms.max(ms);
            if let Some(entry) = state.fact_catalogue.get_mut(&fact_id) {
                entry.revoked = true;
                entry.disclosure_approved = false;
            }
            state.public_policy_revision += 1;
            effects.push(Effect::AppendPublicLedger {
                ms,
                entry_kind: "fact_revoked".to_string(),
            });
        }
        Event::PrincipalApproveAction { ms, grant } => {
            state.now_ms = state.now_ms.max(ms);
            state.action_grants.insert(grant.action_id.clone(), grant);
            state.delegation = DelegationState::Authorised;
            state.private_revision += 1;
            effects.push(Effect::AppendPrivateLedger {
                ms,
                entry_kind: "action_approved".to_string(),
                private_revision: state.private_revision,
            });
        }
        Event::PrincipalRevokeAction { ms, action_id } => {
            state.now_ms = state.now_ms.max(ms);
            if let Some(grant) = state.action_grants.get_mut(&action_id) {
                grant.revoked = true;
            }
            state.delegation = DelegationState::Revoked;
            state.public_policy_revision += 1;
            effects.push(Effect::AppendPublicLedger {
                ms,
                entry_kind: "action_revoked".to_string(),
            });
        }
        Event::PrincipalApproveOneShotUtterance { ms, grant } => {
            state.now_ms = state.now_ms.max(ms);
            state.utterance_grants.insert(grant.grant_id.clone(), grant);
            state.private_revision += 1;
            effects.push(Effect::AppendPrivateLedger {
                ms,
                entry_kind: "one_shot_utterance_approved".to_string(),
                private_revision: state.private_revision,
            });
        }
        Event::OrchestratorProposal { ms, proposal } => {
            state.now_ms = state.now_ms.max(ms);
            state.private_revision += 1;

            // Reject stale policy revision or superseded request at same revision (E21: stale Orchestrator proposals).
            if proposal.policy_revision != state.public_policy_revision {
                effects.push(Effect::NotifyPrivateRejection {
                    ms,
                    diagnostic: RejectionDiagnostic {
                        reason: RejectionReason::StalePolicyRevision,
                        private_revision: state.private_revision,
                    },
                });
                return (state, effects);
            }
            if let Some(req_id) = &proposal.request_id {
                if state
                    .latest_request_id
                    .as_deref()
                    .map(|latest| req_id.as_str() != latest)
                    .unwrap_or(false)
                {
                    effects.push(Effect::NotifyPrivateRejection {
                        ms,
                        diagnostic: RejectionDiagnostic {
                            reason: RejectionReason::SupersededRequest,
                            private_revision: state.private_revision,
                        },
                    });
                    return (state, effects);
                }
            }

            // Models can never self-elevate to ApprovedAction without an explicit UI grant.
            if matches!(proposal.requested_authority, AuthorityLevel::ApprovedAction(_)) {
                effects.push(Effect::NotifyPrivateRejection {
                    ms,
                    diagnostic: RejectionDiagnostic {
                        reason: RejectionReason::UnauthorisedAuthorityElevation,
                        private_revision: state.private_revision,
                    },
                });
                return (state, effects);
            }

            effects.push(Effect::AppendPrivateLedger {
                ms,
                entry_kind: "orchestrator_proposal_queued".to_string(),
                private_revision: state.private_revision,
            });
        }
        Event::PrincipalStop { ms } => {
            state.now_ms = state.now_ms.max(ms);
            let revoked = state.speaker_generation;
            state.speaker_generation += 1;
            state.public_speaker = PublicSpeakerState::AwaitingFlush {
                revoked_generation: revoked,
                pending_takeover: false,
                takeover_authorized_at_ms: None,
                flush_acked: false,
            };
            effects.push(Effect::RevokePublicSpeaker {
                ms,
                revoked_generation: revoked,
            });
            effects.push(Effect::FlushEgress {
                ms,
                revoked_generation: revoked,
            });
            effects.push(Effect::AppendPublicLedger {
                ms,
                entry_kind: "speaker_stopped".to_string(),
            });
        }
        Event::PrincipalTakeover { ms } => {
            state.now_ms = state.now_ms.max(ms);
            let revoked = state.speaker_generation;
            state.speaker_generation += 1;
            state.private_playback = PrivatePlaybackMode::TextOnly;
            state.public_speaker = PublicSpeakerState::AwaitingFlush {
                revoked_generation: revoked,
                pending_takeover: true,
                takeover_authorized_at_ms: Some(ms),
                flush_acked: false,
            };
            effects.push(Effect::SuppressPrivatePlaybackToTextOnly { ms });
            effects.push(Effect::RevokePublicSpeaker {
                ms,
                revoked_generation: revoked,
            });
            effects.push(Effect::FlushEgress {
                ms,
                revoked_generation: revoked,
            });
            effects.push(Effect::AppendPublicLedger {
                ms,
                entry_kind: "takeover_requested".to_string(),
            });
        }
        Event::MuxFlushAck {
            ms,
            revoked_generation,
        } => {
            state.now_ms = state.now_ms.max(ms);
            if let PublicSpeakerState::AwaitingFlush {
                revoked_generation: expected,
                pending_takeover,
                takeover_authorized_at_ms,
                flush_acked: _,
            } = state.public_speaker
            {
                if revoked_generation == expected {
                    if pending_takeover {
                        // Two-condition takeover (E05: takeover race): flush ACK recorded, still muted
                        // until a fresh capture_id is opened strictly post-authorisation.
                        state.public_speaker = PublicSpeakerState::AwaitingFlush {
                            revoked_generation: expected,
                            pending_takeover: true,
                            takeover_authorized_at_ms,
                            flush_acked: true,
                        };
                    } else {
                        state.public_speaker = PublicSpeakerState::Muted;
                    }
                    effects.push(Effect::AppendPublicLedger {
                        ms,
                        entry_kind: "mux_flush_ack".to_string(),
                    });
                }
            }
        }
        Event::PrincipalOpenFreshCapture {
            ms,
            capture_id,
            captured_at_ms,
        } => {
            state.now_ms = state.now_ms.max(ms);
            if let PublicSpeakerState::AwaitingFlush {
                pending_takeover: true,
                takeover_authorized_at_ms: Some(auth_ms),
                flush_acked: true,
                ..
            } = state.public_speaker
            {
                if captured_at_ms > auth_ms {
                    let meta = FrameMeta {
                        call_id: state.call_id.clone(),
                        worker_epoch: state.worker_epoch,
                        speaker_generation: state.speaker_generation,
                        capture_id: capture_id.clone(),
                        seq: 0,
                        authority_revision: state.public_policy_revision,
                    };
                    state.public_speaker = PublicSpeakerState::User {
                        speaker_generation: state.speaker_generation,
                        capture_id: capture_id.clone(),
                    };
                    effects.push(Effect::AuthorizeTakeoverCapture {
                        ms,
                        speaker_generation: state.speaker_generation,
                        capture_id,
                        meta,
                    });
                }
            }
        }
        Event::PrincipalHandback { ms } => {
            state.now_ms = state.now_ms.max(ms);
            let revoked = state.speaker_generation;
            state.speaker_generation += 1;
            state.public_speaker = PublicSpeakerState::Muted;
            effects.push(Effect::FlushEgress {
                ms,
                revoked_generation: revoked,
            });
            effects.push(Effect::AppendPublicLedger {
                ms,
                entry_kind: "handback_muted_awaiting_restore".to_string(),
            });
        }
        Event::WorkerEpochAdvanced { ms, new_epoch } => {
            state.now_ms = state.now_ms.max(ms);
            if new_epoch > state.worker_epoch {
                state.worker_epoch = new_epoch;
                effects.push(Effect::AppendPublicLedger {
                    ms,
                    entry_kind: "worker_epoch_advanced".to_string(),
                });
            }
        }
        Event::ActionReceipt {
            ms,
            action_id,
            receipt,
        } => {
            state.now_ms = state.now_ms.max(ms);
            // Idempotent receipt reconciliation (cancellation != rollback; E06: stale authority; E23: ambiguous execution).
            state.uncertain_actions.remove(&action_id);
            if let Some(grant) = state.action_grants.get_mut(&action_id) {
                grant.consumed = true;
            }
            state
                .executed_actions
                .entry(action_id)
                .or_insert(receipt);
            effects.push(Effect::AppendPublicLedger {
                ms,
                entry_kind: "action_receipt_reconciled".to_string(),
            });
        }
        Event::ActionAmbiguous {
            ms,
            action_id,
            detail,
        } => {
            state.now_ms = state.now_ms.max(ms);
            state.uncertain_actions.insert(action_id.clone(), detail);
            effects.push(Effect::ReconcileUncertainAction { ms, action_id });
        }
        Event::CallTransferred { ms, new_recipient } => {
            state.now_ms = state.now_ms.max(ms);
            state.recipient = new_recipient;
            state.connection = ConnectionState::Transferred;
            state.disclosure_completed = false; // Re-disclose AI on transfer (E18: identity & disclosure transitions).
            effects.push(Effect::AppendPublicLedger {
                ms,
                entry_kind: "call_transferred".to_string(),
            });
        }
    }

    (state, effects)
}
