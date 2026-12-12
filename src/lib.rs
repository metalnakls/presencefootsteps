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
    fn client_tick_post(&self, host: &mut dyn mod_api::ClientHost, _: &mut mod_api::ClientTickPostEvent) {
        if !LOADED.load(std::sync::atomic::Ordering::Relaxed) {
            read_settings(host);
        }
    }

    fn setting_changed(&self, host: &mut dyn mod_api::ClientHost, _: &mut mod_api::SettingChangedEvent<'_>) {
        read_settings(host);
    }

    fn register(&self, r: &mut dyn mod_api::Registrar, _: &mod_api::RegistrationContext) {
        r.register_setting(mod_api::SettingSpec::range("volume", "footstep_layers.setting.volume", 0.0, 100.0, 1.0, 70.0)).expect("volume");
        r.register_setting(mod_api::SettingSpec::range("wet", "footstep_layers.setting.wet", 0.0, 100.0, 1.0, 50.0)).expect("wet");
    }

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

static LOADED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn read_settings(host: &dyn mod_api::ClientHost) {
    use std::sync::atomic::Ordering::Relaxed;
    let Some(volume) = host.setting_f64("volume") else { return };
    runtime::VOLUME.store(volume.round() as u32, Relaxed);
    runtime::WET.store(host.setting_f64("wet").unwrap_or(50.).round() as u32, Relaxed);
    LOADED.store(true, Relaxed);
}
