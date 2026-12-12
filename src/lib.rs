use mod_api::Hooks;

mod runtime;

pub use runtime::{layers, load_pack, local_layers, set_local_state, take_local_state};

#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {}
