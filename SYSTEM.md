# Footstep playback

At startup and reload, Horizon's client reload listener reads the selected
`presencefootsteps:config` JSON files. The apply callback replaces the material
map. No audio or mapping files are copied into this repository.

The movement emission calls `own_sound_type` before `play_client_player_sound`.
The two local mixins pass the exact block state once, on the same thread.
The remote mixin reads `play_client_level_sound` and keeps the original sound
source and entity attachment. Both paths use the game's audio output and
leave vanilla footsteps intact.

Run `cargo test --lib --locked` with the pinned SDK at `.horizon/sdk/api`.
Build the native set to check the three game-side helpers. Compare walking
on grass in rain, stone and wood with and without the selected audio pack.

## In-game settings

Options → Mods controls the extra layer volume and wet percentage. Compare grass in rain before and after restart with a local sound pack. Vanilla footsteps stay unchanged.
