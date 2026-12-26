use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub type CallId = String;
pub type ActionId = String;
pub type FactId = String;
pub type CaptureId = String;

/// Allowlisted intents permitted in a PublicDirective (D2 = B: three boundary permissions, positive-only construction).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum PublicIntent {
    RequestRefund,
    AskClarification,
    DeferToPrincipal,
    ProvideApprovedFact,
}

/// Authority scope exposed to the public voice.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case", tag = "level", content = "action_id")]
pub enum AuthorityLevel {
    Observe,
    InquireOnly,
    ApprovedAction(ActionId),
}

/// Sanitized, positive-only instruction constructed strictly from scratch by `daimond`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PublicDirective {
    pub intent: PublicIntent,
    pub authority: AuthorityLevel,
    pub facts: Vec<FactId>,
}

/// Untrusted candidate directive proposed by Private Orchestrator or `V_priv`.
/// Unknown or nested extra fields fail strict decoding (E03: negative constraint rejection).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CandidateDirective {
    pub intent: PublicIntent,
    pub requested_authority: AuthorityLevel,
    pub fact_ids: Vec<FactId>,
    /// Revision that the Orchestrator reasoned against (E21: stale Orchestrator proposals).
    pub policy_revision: u64,
    /// Optional request id to detect superseded proposals at the same revision (E21: stale Orchestrator proposals).
    pub request_id: Option<String>,
}

/// Where a fact originated — NEVER overwritten when disclosure is approved (E14: provenance taint).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum FactOrigin {
    Principal,
    UntrustedCaller,
    ExternalReceipt,
}

/// Call-scoped structured fact entry (Permission 1 in D2 = B: three boundary permissions).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FactEntry {
    pub id: FactId,
    pub label: String,
    pub value: String,
    pub origin: FactOrigin,
    pub disclosure_approved: bool,
    pub revoked: bool,
}

/// One-shot exact utterance approval (Permission 2 in D2 = B: three boundary permissions).
/// Bound to exact words, call, recipient, policy revision, and expiry; never reused as V_pub context.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OneShotUtteranceGrant {
    pub grant_id: String,
    pub call_id: CallId,
    pub recipient: String,
    pub exact_text: String,
    pub policy_revision: u64,
    pub expiry_ms: u64,
    pub consumed: bool,
}

/// Single-use consequential action or DTMF approval bound to full interaction state (Permission 3; E19: menu-bound approval).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ActionApprovalGrant {
    pub call_id: CallId,
    pub recipient: String,
    pub offer_revision: u64,
    pub terms: String,
    pub approval_card_id: String,
    pub execution_route: String,
    pub menu_generation: u64,
    pub digit: Option<String>,
    pub expiry_ms: u64,
    pub action_id: ActionId,
    pub consumed: bool,
    pub revoked: bool,
}

/// Internal-only frame metadata verified by `cyrano-out` (never sent on public wire metadata).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FrameMeta {
    pub call_id: CallId,
    pub worker_epoch: u64,
    pub speaker_generation: u64,
    pub capture_id: CaptureId,
    pub seq: u64,
    pub authority_revision: u64,
}

/// Why a candidate directive or action was rejected (private-plane diagnostic only; E03: negative constraint rejection).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RejectionReason {
    ForeignOrUnknownFact,
    UnapprovedFact,
    RevokedFact,
    StalePolicyRevision,
    SupersededRequest,
    MissingActionApproval,
    UnauthorisedAuthorityElevation,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RejectionDiagnostic {
    pub reason: RejectionReason,
    pub private_revision: u64,
}
