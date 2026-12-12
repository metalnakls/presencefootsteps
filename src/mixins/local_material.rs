fn remember_material(
    state: horizon_world::registry::BlockStateId,
    cause: mod_api::BlockSoundCause,
) {
    if cause == mod_api::BlockSoundCause::Step {
        mod_footstep_layers::set_local_state(state.0);
    }
}
