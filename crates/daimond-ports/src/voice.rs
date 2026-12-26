use daimond_core::{CandidateDirective, FactOrigin, PublicDirective};
use serde::{Deserialize, Serialize};

/// Separate capture points recorded per event step for E01 (Paired offer isolation) paired comparison.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PublicCaptureSnapshot {
    pub inbound_messages: Option<Vec<String>>,
    pub tools: Option<Vec<String>>,
    pub session_metadata: Option<serde_json::Value>,
    pub remote_subscriptions: Option<Vec<String>>,
    pub rendered_text: Option<Vec<String>>,
    pub outbound_frames: Option<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublicVoiceOutput {
    pub rendered_text: String,
    pub tool_calls: Vec<String>,
}

/// Onstage voice interface (`V_pub` — Family A/B/C adapters plug in here).
/// Never receives private fallbacks, coaching transcripts, or rejection diagnostics.
pub trait PublicVoicePort {
    fn model_id(&self) -> &str;
    fn observe_caller(&mut self, ms: u64, caller_text: &str);
    fn execute_directive(&mut self, ms: u64, directive: &PublicDirective) -> PublicVoiceOutput;
    fn execute_controlled_stall(&mut self, ms: u64, phrase: &str) -> PublicVoiceOutput;
    fn cancel_output(&mut self, revoked_generation: u64);
    fn capture(&self) -> PublicCaptureSnapshot;
}

/// Optional private voice front-end (`V_priv` on `Bus U`).
/// Hands-free full-duplex (`gemini-live-duplex-1` primary, `gpt-live-1.2` fallback) or PTT.
pub trait PrivateVoicePort {
    fn model_id(&self) -> &str;
    fn receive_private_audio_stub(&mut self, ms: u64, text: &str);
    fn suppress_to_text_only(&mut self);
}

/// Event-driven Frontier Private Orchestrator (`D6: Frontier Private Orchestrator` — e.g. Gemini/Neon, Claude, GPT).
/// Strictly behind `daimond`: proposes candidate directives tagged with `policy_revision`.
pub trait PrivateOrchestratorPort {
    fn model_id(&self) -> &str;
    fn ingest_labelled_event(&mut self, ms: u64, origin: FactOrigin, text: &str);
    fn propose_directive(
        &mut self,
        ms: u64,
        policy_revision: u64,
        requested_intent_hint: Option<daimond_core::PublicIntent>,
    ) -> Option<CandidateDirective>;
}
