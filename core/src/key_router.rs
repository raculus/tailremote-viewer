#[path = "key_router_win.rs"]
pub mod win;
#[path = "key_router_mac.rs"]
pub mod mac;

// Re-export the Windows router at module root for minimal churn.
pub use win::{Forward, KeyRouter, Modifiers, Outcome};
