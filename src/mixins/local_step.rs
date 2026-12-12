fn footstep_layers_local_step(game: &mut Game<'_>, volume: f32, pitch: f32) {
    use mod_footstep_layers as m;
    let (Some(state), Some(player)) = (m::take_local_state(), game.player.as_ref()) else {
        return;
    };
    if !m::pack_loaded() {
        return;
    }
    let at = [player.position.x, player.position.y, player.position.z];
    let state = horizon_world::registry::BlockStateId(state);
    let block = &game.res.facts().get(state).name;
    for layer in m::local_layers(block, game.world.weather.raining) {
        game.audio
            .play_on(mod_api::SoundSource::Players.index(), &layer.event, Some(at), volume * layer.gain, pitch);
    }
}
