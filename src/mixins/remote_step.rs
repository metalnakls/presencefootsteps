fn footstep_layers_remote_step(game: &mut Game<'_>, sound: &LevelSound<'_>, seed: i64) {
    use mod_footstep_layers as m;
    let layers = m::layers(sound.name, game.world.weather.raining);
    if layers[0].is_none() {
        return;
    }
    if m::load_pack(&game.instance_dir()).is_err() {
        return;
    }
    let entity = if let Some(id) = sound.emitter {
        let Some(state) = game.remote_sound_entity_state(id as i32) else {
            return;
        };
        let entity =
            horizon_client::sound_engine::SoundEntity::new(id, state.position, state.silent);
        entity.update(state);
        Some(entity)
    } else {
        None
    };
    for (index, layer) in layers.into_iter().flatten().enumerate() {
        let layer_seed = seed.wrapping_add(index as i64 + 1);
        let volume = sound.volume * layer.gain;
        if let Some(entity) = &entity {
            game.audio.play_entity_seeded(
                layer.event,
                sound.source.index(),
                volume,
                sound.pitch,
                layer_seed,
                entity.clone(),
            );
        } else {
            game.audio.play_on_seeded(
                sound.source.index(),
                layer.event,
                Some(sound.at),
                volume,
                sound.pitch,
                layer_seed,
            );
        }
    }
}
