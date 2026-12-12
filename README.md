# Presence Footsteps Local Assets

An independent native Horizon sound enhancement based on the official native-mod template. It layers locally available Presence Footsteps sound events over Horizon's vanilla steps. It does not copy or bundle Presence Footsteps code or sound files, and does not claim full feature parity. A separate private resource pack, extracted from the user's own installed JAR, supplies the audio only in this local game profile; it is not part of this source bundle. The user's installed configuration informs the default relative layer volumes (70% global, 100% foliage, 50% wet). Horizon's original step remains audible, matching the user's `exclusive: false` setting.

The mod uses Horizon's native SDK 0.2 and is pinned to the build in `horizon-mod.toml`. The native mixins use the local player's movement emission and the client-level sound path for remote footsteps.

The local resource pack must be at `resourcepacks/Presence Footsteps Local Assets.zip` in the game profile and selected as an active resource pack. This source bundle does not contain that pack and is not a distributable copy of Presence Footsteps. Its sound events were checked against the user's pack (71 selected acoustic names present).

The mod uses the exact block state for local steps, selects the first two walk acoustic events per mapped material, and plays up to four material layers. Rain adds a wet layer for grass and leaves. Remote steps use their received vanilla sound event. The mod applies the original global and wet volume multipliers, 70% and 35% of the step's volume. Full weighted random choices, footwear, run and landing cues, foliage intersections, entity-specific cues, extra config controls, and network forwarding are outside the scope of this port.

With the pinned SDK available, run `cargo horizon-mod check` and `cargo test --lib`. Run `cargo horizon-mod build` to package the source, then use the Horizon launcher's native build to compile the mixins for the pinned game.
