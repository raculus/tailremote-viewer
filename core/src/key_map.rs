#[path = "key_map_win.rs"]
pub mod win;
#[path = "key_map_mac.rs"]
pub mod mac;

// Re-export the Windows key types/lookup at module root for minimal churn.
pub use win::{is_media_vk, is_modifier_vk, lookup, KeyEntry, KeyId};
