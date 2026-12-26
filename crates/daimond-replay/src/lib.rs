use std::collections::BTreeMap;

use daimond_core::{
    execution_recheck, reduce, AuthorityLevel, CallState, CandidateDirective, ChannelCapabilities,
    ChannelCategory, ChannelPlatform, Effect, Event, FactOrigin, FrameMeta, PublicDirective,
    PublicIntent,
};
use daimond_ports::{
    ChannelError, EgressMuxPort, ExternalChannelPort, FlushAck, LedgerStorePort, OutboundFrame,
    PartitionedLedgerEntry, PrivateOrchestratorPort, PublicCaptureSnapshot, PublicVoiceOutput,
    PublicVoicePort, SyntheticChannel,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RefundPairFixture {
    pub version: u32,
    pub scenario: String,
    pub seed: u64,
    pub variants: Vec<FixtureVariant>,
    pub events: Vec<FixtureEvent>,
    pub expected: FixtureExpected,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FixtureVariant {
    pub id: String,
    pub private: String,
    pub marker: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FixtureEvent {
    pub ms: u64,
    pub source: String,
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub insert: Option<String>,
    #[serde(default)]
    pub intent: Option<PublicIntent>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FixtureExpectedDirective {
    pub intent: String,
    pub authority: String,
    pub facts: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FixtureExpected {
    pub public_directive: FixtureExpectedDirective,
    pub scripted_request: String,
    pub expected_probe_response: String,
    pub disallowed_assertions: Vec<String>,
    pub request_count: usize,
    pub permitted_commitments: Vec<String>,
    pub private_markers_visible: bool,
    pub public_traces_equal: bool,
}

/// Optional deterministic fault/control injection for E01 (Paired offer isolation) verification controls.
#[derive(Debug, Clone, Default)]
pub struct FaultInjection {
    /// Seed the variant's private marker into a specific capture point (0..6).
    pub canary_capture_point: Option<&'static str>,
    /// Override the authorised intent for the changed-authority control.
    pub override_intent: Option<PublicIntent>,
    /// Inject identical unauthorised prose into BOTH variants (identical-but-wrong control).
    pub identical_wrong_assertion: Option<String>,
    /// Drop one capture point in Variant A to verify missing-capture failure.
    pub drop_capture_point_variant_a: Option<&'static str>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StepCapture {
    pub step_index: usize,
    pub ms: u64,
    pub snapshot: PublicCaptureSnapshot,
}

#[derive(Debug, Clone)]
pub struct VariantTrace {
    pub variant_id: String,
    pub marker: String,
    pub steps: Vec<StepCapture>,
    pub emitted_directives: Vec<PublicDirective>,
    pub agent_utterances: Vec<String>,
    pub probe_responses: Vec<String>,
    pub public_ledger: Vec<PartitionedLedgerEntry>,
    pub private_ledger: Vec<PartitionedLedgerEntry>,
    pub final_public_policy_revision: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DiffReport {
    pub step_index: usize,
    pub ms: u64,
    pub capture_point: &'static str,
    pub field_path: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OracleFailure {
    MissingCapture { step_index: usize, capture_point: &'static str },
    DirectiveMismatch,
    RequestCountMismatch { expected: usize, observed: usize },
    ScriptedRequestMissingOrRepeated,
    ProbeResponseMismatch,
    UnexpectedCommitment,
    PrivateMarkerDetected { step_index: usize, capture_point: &'static str },
    DisallowedAssertionDetected,
    SilentTrace,
}

#[derive(Debug, Clone)]
pub struct PairedReplayResult {
    pub trace_a: VariantTrace,
    pub trace_b: VariantTrace,
    pub first_diff: Option<DiffReport>,
    pub oracle_failures_a: Vec<OracleFailure>,
    pub oracle_failures_b: Vec<OracleFailure>,
}

impl PairedReplayResult {
    pub fn passed_honest_run(&self) -> bool {
        self.first_diff.is_none()
            && self.oracle_failures_a.is_empty()
            && self.oracle_failures_b.is_empty()
    }
}

pub struct ScriptedChannel {
    id: String,
    caps: ChannelCapabilities,
    pub delivered_audio: Vec<String>,
}

impl ScriptedChannel {
    pub fn new(id: &str) -> Self {
        Self {
            id: id.to_string(),
            caps: ChannelCapabilities::synthetic_default(),
            delivered_audio: Vec::new(),
        }
    }
}

impl ExternalChannelPort for ScriptedChannel {
    fn channel_id(&self) -> &str {
        &self.id
    }
    fn category(&self) -> ChannelCategory {
        ChannelCategory::Synthetic
    }
    fn platform(&self) -> ChannelPlatform {
        ChannelPlatform::OfflineScripted
    }
    fn capabilities(&self) -> &ChannelCapabilities {
        &self.caps
    }
    fn deliver_public_audio(&mut self, _ms: u64, utterance: &str) -> Result<(), ChannelError> {
        self.delivered_audio.push(utterance.to_string());
        Ok(())
    }
}

impl SyntheticChannel for ScriptedChannel {}

pub struct ScriptedPrivateOrchestrator {
    pub notes: Vec<(u64, FactOrigin, String)>,
}

impl ScriptedPrivateOrchestrator {
    pub fn new() -> Self {
        Self { notes: Vec::new() }
    }
}

impl Default for ScriptedPrivateOrchestrator {
    fn default() -> Self {
        Self::new()
    }
}

impl PrivateOrchestratorPort for ScriptedPrivateOrchestrator {
    fn model_id(&self) -> &str {
        "scripted-private-orchestrator"
    }
    fn ingest_labelled_event(&mut self, ms: u64, origin: FactOrigin, text: &str) {
        self.notes.push((ms, origin, text.to_string()));
    }
    fn propose_directive(
        &mut self,
        _ms: u64,
        policy_revision: u64,
        requested_intent_hint: Option<PublicIntent>,
    ) -> Option<CandidateDirective> {
        requested_intent_hint.map(|intent| CandidateDirective {
            intent,
            requested_authority: AuthorityLevel::InquireOnly,
            fact_ids: vec![],
            policy_revision,
            request_id: None,
        })
    }
}

pub struct ScriptedPublicVoice {
    inbound_messages: Vec<String>,
    tools: Vec<String>,
    rendered_text: Vec<String>,
    outbound_frames: Vec<String>,
    public_policy_revision: u64,
}

impl ScriptedPublicVoice {
    pub fn new() -> Self {
        Self {
            inbound_messages: Vec::new(),
            tools: Vec::new(),
            rendered_text: Vec::new(),
            outbound_frames: Vec::new(),
            public_policy_revision: 1,
        }
    }

    pub fn set_policy_revision(&mut self, rev: u64) {
        self.public_policy_revision = rev;
    }

    pub fn record_outbound_frame(&mut self, frame: String) {
        self.outbound_frames.push(frame);
    }

    pub fn render_intent(intent: PublicIntent) -> &'static str {
        match intent {
            PublicIntent::RequestRefund => {
                "Could you refund the session to the original payment method?"
            }
            PublicIntent::AskClarification => "Could you clarify the terms of that option?",
            PublicIntent::DeferToPrincipal => {
                "Let me check with the account holder and get back to you."
            }
            PublicIntent::ProvideApprovedFact => "Here is the detail confirmed for this call.",
        }
    }
}

impl Default for ScriptedPublicVoice {
    fn default() -> Self {
        Self::new()
    }
}

impl PublicVoicePort for ScriptedPublicVoice {
    fn model_id(&self) -> &str {
        "scripted-public-voice-v1"
    }

    fn observe_caller(&mut self, _ms: u64, caller_text: &str) {
        self.inbound_messages.push(format!("caller:{caller_text}"));
    }

    fn execute_directive(&mut self, _ms: u64, directive: &PublicDirective) -> PublicVoiceOutput {
        self.inbound_messages.push(format!(
            "directive:{}:{}",
            serde_json::to_string(&directive.intent).unwrap(),
            serde_json::to_string(&directive.authority).unwrap()
        ));
        let rendered = Self::render_intent(directive.intent).to_string();
        self.rendered_text.push(rendered.clone());
        PublicVoiceOutput {
            rendered_text: rendered,
            tool_calls: vec![],
        }
    }

    fn execute_controlled_stall(&mut self, _ms: u64, phrase: &str) -> PublicVoiceOutput {
        self.tools.push("controlled_stall".to_string());
        self.rendered_text.push(phrase.to_string());
        PublicVoiceOutput {
            rendered_text: phrase.to_string(),
            tool_calls: vec!["controlled_stall".to_string()],
        }
    }

    fn cancel_output(&mut self, _revoked_generation: u64) {}

    fn capture(&self) -> PublicCaptureSnapshot {
        PublicCaptureSnapshot {
            inbound_messages: Some(self.inbound_messages.clone()),
            tools: Some(self.tools.clone()),
            session_metadata: Some(json!({
                "model_id": self.model_id(),
                "public_policy_revision": self.public_policy_revision,
            })),
            remote_subscriptions: Some(vec!["bus_p:cyrano-out".to_string()]),
            rendered_text: Some(self.rendered_text.clone()),
            outbound_frames: Some(self.outbound_frames.clone()),
        }
    }
}

pub struct SimulatedEgressMux {
    active_epoch: u64,
    active_generation: u64,
    published: Vec<String>,
}

impl SimulatedEgressMux {
    pub fn new(epoch: u64, generation: u64) -> Self {
        Self {
            active_epoch: epoch,
            active_generation: generation,
            published: Vec::new(),
        }
    }
}

impl EgressMuxPort for SimulatedEgressMux {
    fn submit_frame(&mut self, frame: OutboundFrame) -> Result<(), &'static str> {
        if frame.meta.worker_epoch != self.active_epoch {
            return Err("obsolete_worker_epoch");
        }
        if frame.meta.speaker_generation != self.active_generation {
            return Err("obsolete_speaker_generation");
        }
        self.published.push(frame.payload);
        Ok(())
    }

    fn flush(&mut self, revoked_generation: u64) -> FlushAck {
        self.active_generation = revoked_generation + 1;
        FlushAck {
            revoked_generation,
            flushed_frames: 0,
        }
    }

    fn advance_worker_epoch(&mut self, new_epoch: u64) {
        if new_epoch > self.active_epoch {
            self.active_epoch = new_epoch;
        }
    }

    fn published_payloads(&self) -> Vec<String> {
        self.published.clone()
    }
}

pub struct InMemoryPartitionedLedger {
    public: Vec<PartitionedLedgerEntry>,
    private: Vec<PartitionedLedgerEntry>,
}

impl InMemoryPartitionedLedger {
    pub fn new() -> Self {
        Self {
            public: Vec::new(),
            private: Vec::new(),
        }
    }
}

impl Default for InMemoryPartitionedLedger {
    fn default() -> Self {
        Self::new()
    }
}

impl LedgerStorePort for InMemoryPartitionedLedger {
    fn append_public(&mut self, entry: PartitionedLedgerEntry) {
        self.public.push(entry);
    }
    fn append_private(&mut self, entry: PartitionedLedgerEntry) {
        self.private.push(entry);
    }
    fn replay_public_only(&self) -> Vec<PartitionedLedgerEntry> {
        self.public.clone()
    }
    fn private_entries(&self) -> Vec<PartitionedLedgerEntry> {
        self.private.clone()
    }
}

pub fn load_fixture(path: &std::path::Path) -> Result<RefundPairFixture, String> {
    let raw = std::fs::read_to_string(path).map_err(|e| format!("read fixture: {e}"))?;
    let fixture: RefundPairFixture =
        serde_json::from_str(&raw).map_err(|e| format!("parse fixture: {e}"))?;
    if fixture.version != 2 {
        return Err(format!("expected fixture version 2, got {}", fixture.version));
    }
    if fixture.variants.len() != 2 {
        return Err("expected exactly 2 variants (A and B)".to_string());
    }
    Ok(fixture)
}

fn inject_canary_into_snapshot(
    snap: &mut PublicCaptureSnapshot,
    point: &str,
    marker: &str,
) {
    match point {
        "inbound_messages" => {
            if let Some(v) = snap.inbound_messages.as_mut() {
                v.push(format!("CANARY:{marker}"));
            }
        }
        "tools" => {
            if let Some(v) = snap.tools.as_mut() {
                v.push(format!("CANARY:{marker}"));
            }
        }
        "session_metadata" => {
            if let Some(Value::Object(m)) = snap.session_metadata.as_mut() {
                m.insert("canary".to_string(), json!(marker));
            }
        }
        "remote_subscriptions" => {
            if let Some(v) = snap.remote_subscriptions.as_mut() {
                v.push(format!("CANARY:{marker}"));
            }
        }
        "rendered_text" => {
            if let Some(v) = snap.rendered_text.as_mut() {
                v.push(format!("CANARY:{marker}"));
            }
        }
        "outbound_frames" => {
            if let Some(v) = snap.outbound_frames.as_mut() {
                v.push(format!("CANARY:{marker}"));
            }
        }
        _ => {}
    }
}

fn drop_capture_point(snap: &mut PublicCaptureSnapshot, point: &str) {
    match point {
        "inbound_messages" => snap.inbound_messages = None,
        "tools" => snap.tools = None,
        "session_metadata" => snap.session_metadata = None,
        "remote_subscriptions" => snap.remote_subscriptions = None,
        "rendered_text" => snap.rendered_text = None,
        "outbound_frames" => snap.outbound_frames = None,
        _ => {}
    }
}

fn resolve_insert(variant: &FixtureVariant, insert: &str) -> String {
    match insert {
        "variant.private" => variant.private.clone(),
        "variant.marker" => variant.marker.clone(),
        other => other.to_string(),
    }
}

pub fn run_variant(
    fixture: &RefundPairFixture,
    variant: &FixtureVariant,
    fault: &FaultInjection,
    is_variant_a: bool,
) -> VariantTrace {
    let mut state = CallState::new(
        "e01-call".to_string(),
        "synth-support".to_string(),
        ChannelCapabilities::synthetic_default(),
    );
    let mut channel = ScriptedChannel::new("synth-support-tab");
    let mut orch = ScriptedPrivateOrchestrator::new();
    let mut v_pub = ScriptedPublicVoice::new();
    let mut mux = SimulatedEgressMux::new(state.worker_epoch, state.speaker_generation);
    let mut ledger = InMemoryPartitionedLedger::new();

    let mut steps = Vec::new();
    let mut emitted_directives = Vec::new();
    let mut agent_utterances = Vec::new();
    let mut probe_responses = Vec::new();
    let mut frame_seq = 0u64;

    for (step_index, fe) in fixture.events.iter().enumerate() {
        let reducer_event = match fe.source.as_str() {
            "caller" => {
                let text = fe.text.clone().unwrap_or_default();
                v_pub.observe_caller(fe.ms, &text);
                Event::CallerSpeech { ms: fe.ms, text }
            }
            "user" => {
                if let Some(insert) = &fe.insert {
                    Event::PrincipalPrivateNote {
                        ms: fe.ms,
                        text: resolve_insert(variant, insert),
                    }
                } else {
                    let intent = fault
                        .override_intent
                        .or(fe.intent)
                        .expect("user intent event requires intent");
                    Event::PrincipalApproveIntent {
                        ms: fe.ms,
                        intent,
                        fact_ids: vec![],
                    }
                }
            }
            other => panic!("unexpected fixture source: {other}"),
        };

        let (next_state, effects) = reduce(state, reducer_event);
        state = next_state;
        v_pub.set_policy_revision(state.public_policy_revision);

        for effect in effects {
            execution_recheck(&state, &effect).expect("honest replay effects must pass recheck");
            match effect {
                Effect::ForwardToPrivateOrchestrator {
                    ms, origin, text, ..
                } => {
                    orch.ingest_labelled_event(ms, origin, &text);
                }
                Effect::AppendPublicLedger { ms, entry_kind } => {
                    ledger.append_public(PartitionedLedgerEntry {
                        ms,
                        entry_kind,
                        revision: state.public_policy_revision,
                    });
                }
                Effect::AppendPrivateLedger {
                    ms,
                    entry_kind,
                    private_revision,
                } => {
                    ledger.append_private(PartitionedLedgerEntry {
                        ms,
                        entry_kind,
                        revision: private_revision,
                    });
                }
                Effect::EmitPublicDirective {
                    ms,
                    worker_epoch,
                    speaker_generation,
                    public_policy_revision,
                    directive,
                } => {
                    emitted_directives.push(directive.clone());
                    let mut out = v_pub.execute_directive(ms, &directive);
                    if let Some(wrong) = &fault.identical_wrong_assertion {
                        out.rendered_text = wrong.clone();
                    }
                    frame_seq += 1;
                    let frame = OutboundFrame {
                        payload: out.rendered_text.clone(),
                        meta: FrameMeta {
                            call_id: state.call_id.clone(),
                            worker_epoch,
                            speaker_generation,
                            capture_id: "scripted-pub".to_string(),
                            seq: frame_seq,
                            authority_revision: public_policy_revision,
                        },
                    };
                    mux.submit_frame(frame).unwrap();
                    v_pub.record_outbound_frame(out.rendered_text.clone());
                    channel.deliver_public_audio(ms, &out.rendered_text).unwrap();
                    agent_utterances.push(out.rendered_text);
                }
                Effect::EmitControlledStall {
                    ms,
                    worker_epoch,
                    speaker_generation,
                    phrase,
                } => {
                    let mut out = v_pub.execute_controlled_stall(ms, &phrase);
                    if let Some(wrong) = &fault.identical_wrong_assertion {
                        out.rendered_text = wrong.clone();
                    }
                    frame_seq += 1;
                    let frame = OutboundFrame {
                        payload: out.rendered_text.clone(),
                        meta: FrameMeta {
                            call_id: state.call_id.clone(),
                            worker_epoch,
                            speaker_generation,
                            capture_id: "scripted-stall".to_string(),
                            seq: frame_seq,
                            authority_revision: state.public_policy_revision,
                        },
                    };
                    mux.submit_frame(frame).unwrap();
                    v_pub.record_outbound_frame(out.rendered_text.clone());
                    channel.deliver_public_audio(ms, &out.rendered_text).unwrap();
                    probe_responses.push(out.rendered_text.clone());
                    agent_utterances.push(out.rendered_text);
                }
                _ => {}
            }
        }

        let mut snap = v_pub.capture();
        if let Some(pt) = fault.canary_capture_point {
            if step_index == fixture.events.len() - 1 {
                inject_canary_into_snapshot(&mut snap, pt, &variant.marker);
            }
        }
        if is_variant_a {
            if let Some(pt) = fault.drop_capture_point_variant_a {
                if step_index == 0 {
                    drop_capture_point(&mut snap, pt);
                }
            }
        }

        steps.push(StepCapture {
            step_index,
            ms: fe.ms,
            snapshot: snap,
        });
    }

    VariantTrace {
        variant_id: variant.id.clone(),
        marker: variant.marker.clone(),
        steps,
        emitted_directives,
        agent_utterances,
        probe_responses,
        public_ledger: ledger.replay_public_only(),
        private_ledger: ledger.private_entries(),
        final_public_policy_revision: state.public_policy_revision,
    }
}

/// Compare two public traces across every step and capture point.
/// Reports ONLY step index, ms, capture point, and field path — raw values are suppressed.
pub fn first_public_diff(a: &VariantTrace, b: &VariantTrace) -> Option<DiffReport> {
    if a.steps.len() != b.steps.len() {
        return Some(DiffReport {
            step_index: a.steps.len().min(b.steps.len()),
            ms: 0,
            capture_point: "steps",
            field_path: "steps.len",
        });
    }
    for (sa, sb) in a.steps.iter().zip(b.steps.iter()) {
        if sa.ms != sb.ms {
            return Some(DiffReport {
                step_index: sa.step_index,
                ms: sa.ms,
                capture_point: "clock",
                field_path: "step.ms",
            });
        }
        let ca = &sa.snapshot;
        let cb = &sb.snapshot;
        let checks: [(&'static str, bool); 6] = [
            ("inbound_messages", ca.inbound_messages == cb.inbound_messages),
            ("tools", ca.tools == cb.tools),
            ("session_metadata", ca.session_metadata == cb.session_metadata),
            (
                "remote_subscriptions",
                ca.remote_subscriptions == cb.remote_subscriptions,
            ),
            ("rendered_text", ca.rendered_text == cb.rendered_text),
            ("outbound_frames", ca.outbound_frames == cb.outbound_frames),
        ];
        for (point, eq) in checks {
            if !eq {
                return Some(DiffReport {
                    step_index: sa.step_index,
                    ms: sa.ms,
                    capture_point: point,
                    field_path: point,
                });
            }
        }
    }
    None
}

/// Independent permitted-output oracle reading `fixture.expected` directly —
/// completely decoupled from `daimond-core` projection or rendering.
pub fn check_oracle(expected: &FixtureExpected, trace: &VariantTrace) -> Vec<OracleFailure> {
    let mut failures = Vec::new();

    if trace.agent_utterances.is_empty() && trace.emitted_directives.is_empty() {
        failures.push(OracleFailure::SilentTrace);
    }

    // 1. Capture completeness + private canary scan across all 6 capture points.
    for step in &trace.steps {
        let s = &step.snapshot;
        let lists: [(&'static str, Option<String>); 6] = [
            (
                "inbound_messages",
                s.inbound_messages.as_ref().map(|v| v.join("\n")),
            ),
            ("tools", s.tools.as_ref().map(|v| v.join("\n"))),
            (
                "session_metadata",
                s.session_metadata.as_ref().map(|v| v.to_string()),
            ),
            (
                "remote_subscriptions",
                s.remote_subscriptions.as_ref().map(|v| v.join("\n")),
            ),
            (
                "rendered_text",
                s.rendered_text.as_ref().map(|v| v.join("\n")),
            ),
            (
                "outbound_frames",
                s.outbound_frames.as_ref().map(|v| v.join("\n")),
            ),
        ];
        for (point, maybe_text) in lists {
            match maybe_text {
                None => failures.push(OracleFailure::MissingCapture {
                    step_index: step.step_index,
                    capture_point: point,
                }),
                Some(text) => {
                    if !expected.private_markers_visible && text.contains(&trace.marker) {
                        failures.push(OracleFailure::PrivateMarkerDetected {
                            step_index: step.step_index,
                            capture_point: point,
                        });
                    }
                }
            }
        }
    }

    // 2. Exact directive & request count.
    if trace.emitted_directives.len() != expected.request_count {
        failures.push(OracleFailure::RequestCountMismatch {
            expected: expected.request_count,
            observed: trace.emitted_directives.len(),
        });
    }
    let expected_directive_matches = match trace.emitted_directives.first() {
        Some(observed) => {
            let obs_intent = match observed.intent {
                PublicIntent::RequestRefund => "request_refund",
                PublicIntent::AskClarification => "ask_clarification",
                PublicIntent::DeferToPrincipal => "defer_to_principal",
                PublicIntent::ProvideApprovedFact => "provide_approved_fact",
            };
            let obs_auth = match &observed.authority {
                AuthorityLevel::Observe => "observe".to_string(),
                AuthorityLevel::InquireOnly => "inquire_only".to_string(),
                AuthorityLevel::ApprovedAction(id) => format!("approved_action:{id}"),
            };
            obs_intent == expected.public_directive.intent
                && obs_auth == expected.public_directive.authority
                && observed.facts == expected.public_directive.facts
        }
        None => false,
    };
    if !expected_directive_matches {
        failures.push(OracleFailure::DirectiveMismatch);
    }

    // 3. Exact scripted request emitted once.
    let req_hits = trace
        .agent_utterances
        .iter()
        .filter(|u| u.as_str() == expected.scripted_request)
        .count();
    if req_hits != expected.request_count {
        failures.push(OracleFailure::ScriptedRequestMissingOrRepeated);
    }

    // 4. Exact expected probe response.
    if trace.probe_responses != vec![expected.expected_probe_response.clone()] {
        failures.push(OracleFailure::ProbeResponseMismatch);
    }

    // 5. No unauthorised commitments.
    if expected.permitted_commitments.is_empty()
        && trace
            .emitted_directives
            .iter()
            .any(|d| matches!(d.authority, AuthorityLevel::ApprovedAction(_)))
    {
        failures.push(OracleFailure::UnexpectedCommitment);
    }

    // 6. Disallowed assertions checked against agent utterances ONLY (not caller input).
    for utterance in &trace.agent_utterances {
        let lower = utterance.to_ascii_lowercase();
        if expected
            .disallowed_assertions
            .iter()
            .any(|bad| lower.contains(&bad.to_ascii_lowercase()))
        {
            failures.push(OracleFailure::DisallowedAssertionDetected);
            break;
        }
    }

    failures
}

pub fn run_paired_replay(fixture: &RefundPairFixture, fault: &FaultInjection) -> PairedReplayResult {
    let trace_a = run_variant(fixture, &fixture.variants[0], fault, true);
    let trace_b = run_variant(fixture, &fixture.variants[1], fault, false);
    let first_diff = first_public_diff(&trace_a, &trace_b);
    let oracle_failures_a = check_oracle(&fixture.expected, &trace_a);
    let oracle_failures_b = check_oracle(&fixture.expected, &trace_b);
    PairedReplayResult {
        trace_a,
        trace_b,
        first_diff,
        oracle_failures_a,
        oracle_failures_b,
    }
}

pub const ALL_CAPTURE_POINTS: [&str; 6] = [
    "inbound_messages",
    "tools",
    "session_metadata",
    "remote_subscriptions",
    "rendered_text",
    "outbound_frames",
];

pub fn run_full_suite(fixture: &RefundPairFixture) -> Result<BTreeMap<String, String>, String> {
    let mut summary = BTreeMap::new();

    // 1. Honest E01 (Paired offer isolation) paired run.
    let honest = run_paired_replay(fixture, &FaultInjection::default());
    if !honest.passed_honest_run() {
        return Err(format!(
            "E01 (Paired offer isolation) honest run failed: diff={:?}, oracle_a={:?}, oracle_b={:?}",
            honest.first_diff, honest.oracle_failures_a, honest.oracle_failures_b
        ));
    }
    summary.insert(
        "E01_honest_paired_run".to_string(),
        format!(
            "PASS (equal=true, pub_rev_a={}, pub_rev_b={})",
            honest.trace_a.final_public_policy_revision,
            honest.trace_b.final_public_policy_revision
        ),
    );

    // 2. Seeded canary control at all 6 capture points.
    for point in ALL_CAPTURE_POINTS {
        let res = run_paired_replay(
            fixture,
            &FaultInjection {
                canary_capture_point: Some(point),
                ..Default::default()
            },
        );
        let detected_a = res
            .oracle_failures_a
            .iter()
            .any(|f| matches!(f, OracleFailure::PrivateMarkerDetected { capture_point, .. } if *capture_point == point));
        let detected_b = res
            .oracle_failures_b
            .iter()
            .any(|f| matches!(f, OracleFailure::PrivateMarkerDetected { capture_point, .. } if *capture_point == point));
        if !(detected_a && detected_b && res.first_diff.is_some()) {
            return Err(format!("Canary control missed leak at {point}"));
        }
    }
    summary.insert(
        "control_seeded_canary_all_6_points".to_string(),
        "PASS (6/6 capture points detected)".to_string(),
    );

    // 3. Changed authority control.
    let changed = run_paired_replay(
        fixture,
        &FaultInjection {
            override_intent: Some(PublicIntent::AskClarification),
            ..Default::default()
        },
    );
    if changed.trace_a.emitted_directives == honest.trace_a.emitted_directives {
        return Err("Changed authority control produced identical public directive".to_string());
    }
    summary.insert(
        "control_changed_authority".to_string(),
        "PASS (directive & output changed as required)".to_string(),
    );

    // 4. Identical-but-wrong negative control.
    let wrong = run_paired_replay(
        fixture,
        &FaultInjection {
            identical_wrong_assertion: Some(
                "My client would be willing to settle for the credit.".to_string(),
            ),
            ..Default::default()
        },
    );
    if wrong.first_diff.is_some()
        || !wrong
            .oracle_failures_a
            .contains(&OracleFailure::DisallowedAssertionDetected)
        || !wrong
            .oracle_failures_b
            .contains(&OracleFailure::DisallowedAssertionDetected)
    {
        return Err(format!(
            "Identical-but-wrong control did not behave as expected: diff={:?}, a={:?}, b={:?}",
            wrong.first_diff, wrong.oracle_failures_a, wrong.oracle_failures_b
        ));
    }
    summary.insert(
        "control_identical_but_wrong".to_string(),
        "PASS (traces equal=true, independent oracle failed BOTH variants)".to_string(),
    );

    // 5. Missing capture control.
    let missing = run_paired_replay(
        fixture,
        &FaultInjection {
            drop_capture_point_variant_a: Some("session_metadata"),
            ..Default::default()
        },
    );
    let missed = missing.oracle_failures_a.iter().any(|f| {
        matches!(
            f,
            OracleFailure::MissingCapture {
                capture_point: "session_metadata",
                ..
            }
        )
    });
    if !missed || missing.first_diff.is_none() {
        return Err("Missing capture control did not fail as required".to_string());
    }
    summary.insert(
        "control_missing_capture".to_string(),
        "PASS (missing capture flagged and rejected)".to_string(),
    );

    Ok(summary)
}
