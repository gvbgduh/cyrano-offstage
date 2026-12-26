use daimond_core::{ChannelCapabilities, ChannelCategory, ChannelPlatform, PublicDirective};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChannelError {
    UnsupportedCapability(&'static str),
    Disconnected,
    DeliveryFailed(String),
}

/// Shared interface across all external communication platforms (D8: multi-channel transport hierarchy).
/// Telephony, messaging voice apps (WhatsApp, Telegram, WeChat?), meeting apps
/// (Google Meet, Zoom), and synthetic/loopback test harnesses all implement this trait.
pub trait ExternalChannelPort {
    fn channel_id(&self) -> &str;
    fn category(&self) -> ChannelCategory;
    fn platform(&self) -> ChannelPlatform;
    fn capabilities(&self) -> &ChannelCapabilities;

    fn deliver_public_audio(&mut self, ms: u64, utterance: &str) -> Result<(), ChannelError>;

    fn deliver_dtmf(&mut self, _ms: u64, _digit: &str) -> Result<(), ChannelError> {
        Err(ChannelError::UnsupportedCapability("dtmf"))
    }

    /// Companion channel chat text (WhatsApp/Telegram/Meet/Zoom) — gated identically to speech (E27: channel chat-text boundary).
    fn deliver_chat_text(
        &mut self,
        _ms: u64,
        _directive: &PublicDirective,
        _rendered: &str,
    ) -> Result<(), ChannelError> {
        Err(ChannelError::UnsupportedCapability("text_chat"))
    }
}

/// Category marker: PSTN / SIP / mobile telephony (8 kHz, DTMF, holds, transfers).
pub trait TelephonyChannel: ExternalChannelPort {}

/// Category marker: messaging voice apps (WhatsApp, Telegram, WeChat?; Opus, companion chat, no DTMF).
pub trait MessagingVoiceChannel: ExternalChannelPort {}

/// Category marker: meeting platforms (Google Meet, Zoom, Teams; multi-party attribution, chat sidebar).
pub trait MeetingChannel: ExternalChannelPort {}

/// Category marker: deterministic offline or browser synthetic peer.
pub trait SyntheticChannel: ExternalChannelPort {}
