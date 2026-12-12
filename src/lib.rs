use mod_api::{
    AddClientReloadListenersEvent, ClientHost, ClientReloadContext, ClientReloadListener,
    FileToIdConverter, Hooks, Identifier, ReloadApply, ReloadResourceError,
};
use std::sync::Arc;

mod runtime;

pub use runtime::{layers, local_layers, pack_loaded, set_local_state, take_local_state};

struct FootstepAssets;

impl ClientReloadListener for FootstepAssets {
    fn prepare(
        &self,
        context: &ClientReloadContext,
    ) -> Result<Box<dyn ReloadApply>, ReloadResourceError> {
        // A missing or malformed optional pack leaves the original footsteps intact.
        let next = runtime::Materials::read(|path| {
            let id = Identifier::parse(&format!("presencefootsteps:{path}")).ok()?;
            serde_json::from_slice(context.read(&id)?).ok()
        });
        Ok(<dyn ReloadApply>::new(move || runtime::publish(next)))
    }
}

#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn add_client_reload_listeners(
        &self,
        _: &dyn ClientHost,
        event: &mut AddClientReloadListenersEvent<'_>,
    ) {
        event.listeners.add_listener(
            Identifier::parse("footstep_layers:materials").unwrap(),
            FileToIdConverter::json("config").unwrap(),
            Arc::new(FootstepAssets),
        ).unwrap();
    }
}
