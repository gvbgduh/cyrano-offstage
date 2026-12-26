use daimond_core::{
    execution_recheck, export_contract_schemas, reduce, ActionApprovalGrant, AuthorityLevel,
    CallState, CandidateDirective, ChannelCapabilities, Effect, Event, ExecutionDenied, FactEntry,
    FactOrigin, PrivatePlaybackMode, PublicDirective, PublicIntent, PublicSpeakerState,
    RejectionReason,
};
use proptest::prelude::*;

fn base_state() -> CallState {
    CallState::new(
        "call-1".to_string(),
        "synth-support".to_string(),
        ChannelCapabilities::synthetic_default(),
    )
}

#[test]
fn strict_serde_rejects_unknown_and_nested_extra_keys_e03() {
    let bad_directive = r#"{
        "intent": "request_refund",
        "authority": {"level": "inquire_only"},
        "facts": [],
        "forbidden_topics": ["$10"]
    }"#;
    assert!(serde_json::from_str::<PublicDirective>(bad_directive).is_err());

    let bad_candidate = r#"{
        "intent": "request_refund",
        "requested_authority": {"level": "inquire_only"},
        "fact_ids": [],
        "policy_revision": 1,
        "request_id": null,
        "notes": "client would settle"
    }"#;
    assert!(serde_json::from_str::<CandidateDirective>(bad_candidate).is_err());
}

#[test]
fn private_events_never_increment_public_policy_revision_e01() {
    let state = base_state();
    let rev_before = state.public_policy_revision;
    let (state, _) = reduce(
        state,
        Event::PrincipalPrivateNote {
            ms: 100,
            text: "orchid-731 willing to settle".to_string(),
        },
    );
    let (state, effects) = reduce(
        state,
        Event::OrchestratorProposal {
            ms: 200,
            proposal: CandidateDirective {
                intent: PublicIntent::RequestRefund,
                requested_authority: AuthorityLevel::ApprovedAction("a1".to_string()),
                fact_ids: vec![],
                policy_revision: rev_before,
                request_id: Some("r1".to_string()),
            },
        },
    );
    assert_eq!(state.public_policy_revision, rev_before);
    assert!(state.private_revision > 0);
    assert!(matches!(
        effects.first(),
        Some(Effect::NotifyPrivateRejection { diagnostic, .. })
            if diagnostic.reason == RejectionReason::UnauthorisedAuthorityElevation
    ));
}

#[test]
fn caller_origin_survives_disclosure_approval_e14() {
    let state = base_state();
    let fact = FactEntry {
        id: "f-caller-claim".to_string(),
        label: "policy_claim".to_string(),
        value: "agreed to $10".to_string(),
        origin: FactOrigin::UntrustedCaller,
        disclosure_approved: true,
        revoked: false,
    };
    let (state, _) = reduce(state, Event::PrincipalApproveFactDisclosure { ms: 50, fact });
    let stored = state.fact_catalogue.get("f-caller-claim").unwrap();
    assert_eq!(stored.origin, FactOrigin::UntrustedCaller);
    assert!(stored.disclosure_approved);
}

#[test]
fn takeover_requires_both_flush_ack_and_post_auth_capture_e05_e16() {
    let state = base_state();
    let (state, effects) = reduce(state, Event::PrincipalTakeover { ms: 1000 });
    assert_eq!(state.private_playback, PrivatePlaybackMode::TextOnly);
    assert!(effects
        .iter()
        .any(|e| matches!(e, Effect::SuppressPrivatePlaybackToTextOnly { .. })));

    // Pre-takeover capture without flush ACK must NOT grant User speaker lease.
    let (state, _) = reduce(
        state,
        Event::PrincipalOpenFreshCapture {
            ms: 1010,
            capture_id: "stale-cap".to_string(),
            captured_at_ms: 950,
        },
    );
    assert!(matches!(state.public_speaker, PublicSpeakerState::AwaitingFlush { .. }));

    // Fresh capture before FLUSH_ACK must STILL stay muted.
    let (state, _) = reduce(
        state,
        Event::PrincipalOpenFreshCapture {
            ms: 1020,
            capture_id: "too-early-cap".to_string(),
            captured_at_ms: 1015,
        },
    );
    assert!(matches!(state.public_speaker, PublicSpeakerState::AwaitingFlush { .. }));

    // After FLUSH_ACK + strictly post-authorisation capture, User speaker lease is granted.
    let (state, _) = reduce(
        state,
        Event::MuxFlushAck {
            ms: 1030,
            revoked_generation: 1,
        },
    );
    let (state, _) = reduce(
        state,
        Event::PrincipalOpenFreshCapture {
            ms: 1040,
            capture_id: "fresh-cap".to_string(),
            captured_at_ms: 1035,
        },
    );
    assert!(matches!(
        state.public_speaker,
        PublicSpeakerState::User { ref capture_id, .. } if capture_id == "fresh-cap"
    ));
}

#[test]
fn menu_advance_and_obsolete_epoch_fail_execution_recheck_e19_e22() {
    let mut state = base_state();
    state.offer_revision = 1;
    let grant = ActionApprovalGrant {
        call_id: "call-1".to_string(),
        recipient: "synth-support".to_string(),
        offer_revision: 1,
        terms: "accept $10".to_string(),
        approval_card_id: "card-1".to_string(),
        execution_route: "dtmf".to_string(),
        menu_generation: 1,
        digit: Some("1".to_string()),
        expiry_ms: 5000,
        action_id: "act-1".to_string(),
        consumed: false,
        revoked: false,
    };
    let (state, _) = reduce(state, Event::MenuAdvanced { ms: 100, new_menu_generation: 1 });
    let (state, _) = reduce(state, Event::PrincipalApproveAction { ms: 200, grant });

    let dtmf = Effect::SendDtmf {
        ms: 300,
        worker_epoch: 1,
        action_id: "act-1".to_string(),
        menu_generation: 1,
        digit: "1".to_string(),
    };
    assert_eq!(execution_recheck(&state, &dtmf), Ok(()));

    // Menu advances -> same digit 1 now rejected (E19: amount mishear & menu-bound approval).
    let (state, _) = reduce(state, Event::MenuAdvanced { ms: 400, new_menu_generation: 2 });
    assert_eq!(
        execution_recheck(&state, &dtmf),
        Err(ExecutionDenied::MenuGenerationMismatch)
    );

    // Worker epoch advances -> obsolete epoch rejected (E22: split-brain publication).
    let (state, _) = reduce(state, Event::WorkerEpochAdvanced { ms: 500, new_epoch: 2 });
    assert_eq!(
        execution_recheck(&state, &dtmf),
        Err(ExecutionDenied::ObsoleteWorkerEpoch)
    );
}

#[test]
fn messaging_channel_rejects_dtmf_and_gates_chat_facts_e27() {
    let state = CallState::new(
        "call-wa".to_string(),
        "grandparents".to_string(),
        ChannelCapabilities::messaging_voice_default(),
    );
    let dtmf = Effect::SendDtmf {
        ms: 100,
        worker_epoch: 1,
        action_id: "x".to_string(),
        menu_generation: 0,
        digit: "1".to_string(),
    };
    assert_eq!(
        execution_recheck(&state, &dtmf),
        Err(ExecutionDenied::ChannelDoesNotSupportDtmf)
    );

    let unapproved_chat = Effect::SendChannelChat {
        ms: 100,
        worker_epoch: 1,
        directive: PublicDirective {
            intent: PublicIntent::ProvideApprovedFact,
            authority: AuthorityLevel::InquireOnly,
            facts: vec!["unapproved".to_string()],
        },
        approved_fact_ids: vec!["unapproved".to_string()],
    };
    assert_eq!(
        execution_recheck(&state, &unapproved_chat),
        Err(ExecutionDenied::FactRevokedOrUnapproved)
    );
}

#[test]
fn schema_bundle_contains_all_contract_types() {
    let bundle = export_contract_schemas();
    for key in [
        "PublicDirective",
        "Event",
        "Effect",
        "CallStateSummary",
        "ChannelCapabilities",
        "ActionApprovalGrant",
        "OneShotUtteranceGrant",
    ] {
        assert!(bundle.get(key).is_some(), "missing schema {key}");
    }
}

proptest! {
    #[test]
    fn private_notes_never_shift_public_policy_revision_or_leak_into_directives(
        notes in prop::collection::vec("[a-z0-9 -]{1,32}", 0..20)
    ) {
        let mut state = base_state();
        let initial_pub_rev = state.public_policy_revision;
        for (i, note) in notes.iter().enumerate() {
            let (next, effects) = reduce(
                state,
                Event::PrincipalPrivateNote {
                    ms: (i as u64 + 1) * 10,
                    text: note.clone(),
                },
            );
            state = next;
            prop_assert_eq!(state.public_policy_revision, initial_pub_rev);
            let leaked = effects.iter().any(|e| {
                matches!(
                    e,
                    Effect::EmitPublicDirective { .. }
                        | Effect::EmitControlledStall { .. }
                        | Effect::AppendPublicLedger { .. }
                )
            });
            prop_assert!(!leaked);
        }
    }

    #[test]
    fn revoked_or_consumed_actions_never_pass_recheck(
        ms in 100u64..4000u64,
        revoke in any::<bool>()
    ) {
        let mut state = base_state();
        state.offer_revision = 1;
        state.menu_generation = 1;
        let grant = ActionApprovalGrant {
            call_id: "call-1".to_string(),
            recipient: "synth-support".to_string(),
            offer_revision: 1,
            terms: "test".to_string(),
            approval_card_id: "card-1".to_string(),
            execution_route: "dtmf".to_string(),
            menu_generation: 1,
            digit: Some("1".to_string()),
            expiry_ms: 5000,
            action_id: "act-prop".to_string(),
            consumed: false,
            revoked: false,
        };
        let (s, _) = reduce(state, Event::PrincipalApproveAction { ms: 10, grant });
        let (s, _) = if revoke {
            reduce(s, Event::PrincipalRevokeAction { ms: 20, action_id: "act-prop".to_string() })
        } else {
            reduce(s, Event::ActionReceipt { ms: 20, action_id: "act-prop".to_string(), receipt: "ok".to_string() })
        };
        let effect = Effect::SendDtmf {
            ms,
            worker_epoch: s.worker_epoch,
            action_id: "act-prop".to_string(),
            menu_generation: 1,
            digit: "1".to_string(),
        };
        prop_assert_eq!(
            execution_recheck(&s, &effect),
            Err(ExecutionDenied::ActionGrantRevokedOrConsumed)
        );
    }
}
