use schemars::schema_for;
use serde_json::{json, Value};

use crate::channel::ChannelCapabilities;
use crate::effect::Effect;
use crate::event::Event;
use crate::state::CallStateSummary;
use crate::types::{ActionApprovalGrant, OneShotUtteranceGrant, PublicDirective};

/// Export strict JSON Schemas consumed by the M2 (Browser demonstration) TypeScript Principal Console.
pub fn export_contract_schemas() -> Value {
    json!({
        "PublicDirective": schema_for!(PublicDirective),
        "Event": schema_for!(Event),
        "Effect": schema_for!(Effect),
        "CallStateSummary": schema_for!(CallStateSummary),
        "ChannelCapabilities": schema_for!(ChannelCapabilities),
        "ActionApprovalGrant": schema_for!(ActionApprovalGrant),
        "OneShotUtteranceGrant": schema_for!(OneShotUtteranceGrant),
    })
}
