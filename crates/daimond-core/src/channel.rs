use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// High-level external communication category (D8: multi-channel transport hierarchy).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ChannelCategory {
    Telephony,
    MessagingVoice,
    Meeting,
    Synthetic,
}

/// Specific transport or application platform (D8: multi-channel transport hierarchy).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ChannelPlatform {
    SipTrunk,
    MobilePhone,
    WhatsApp,
    Telegram,
    WeChat,
    GoogleMeet,
    Zoom,
    BrowserTab,
    OfflineScripted,
    LocalAudioLoopback,
}

/// Explicit capabilities declared by each external channel adapter.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ChannelCapabilities {
    pub audio_duplex: bool,
    pub supports_dtmf: bool,
    pub supports_text_chat: bool,
    pub supports_video: bool,
    pub supports_multi_party: bool,
    pub requires_disclosure_on_join: bool,
}

impl ChannelCapabilities {
    pub fn telephony_default() -> Self {
        Self {
            audio_duplex: true,
            supports_dtmf: true,
            supports_text_chat: false,
            supports_video: false,
            supports_multi_party: false,
            requires_disclosure_on_join: true,
        }
    }

    pub fn messaging_voice_default() -> Self {
        Self {
            audio_duplex: true,
            supports_dtmf: false,
            supports_text_chat: true,
            supports_video: false,
            supports_multi_party: true,
            requires_disclosure_on_join: true,
        }
    }

    pub fn meeting_default() -> Self {
        Self {
            audio_duplex: true,
            supports_dtmf: false,
            supports_text_chat: true,
            supports_video: true,
            supports_multi_party: true,
            requires_disclosure_on_join: true,
        }
    }

    pub fn synthetic_default() -> Self {
        Self {
            audio_duplex: true,
            supports_dtmf: true,
            supports_text_chat: true,
            supports_video: false,
            supports_multi_party: false,
            requires_disclosure_on_join: false,
        }
    }
}
