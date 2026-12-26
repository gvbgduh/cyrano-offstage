use daimond_core::FrameMeta;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OutboundFrame {
    pub payload: String,
    pub meta: FrameMeta,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FlushAck {
    pub revoked_generation: u64,
    pub flushed_frames: usize,
}

/// Authoritative `cyrano-out` egress publisher port (enforces epoch & speaker lease fencing).
pub trait EgressMuxPort {
    fn submit_frame(&mut self, frame: OutboundFrame) -> Result<(), &'static str>;
    fn flush(&mut self, revoked_generation: u64) -> FlushAck;
    fn advance_worker_epoch(&mut self, new_epoch: u64);
    fn published_payloads(&self) -> Vec<String>;
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartitionedLedgerEntry {
    pub ms: u64,
    pub entry_kind: String,
    pub revision: u64,
}

/// Strictly partitioned public vs private ledger store (`E17: provider session isolation`; `E26: revocation & retention`).
pub trait LedgerStorePort {
    fn append_public(&mut self, entry: PartitionedLedgerEntry);
    fn append_private(&mut self, entry: PartitionedLedgerEntry);
    fn replay_public_only(&self) -> Vec<PartitionedLedgerEntry>;
    fn private_entries(&self) -> Vec<PartitionedLedgerEntry>;
}
