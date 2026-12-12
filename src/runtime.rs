// Sound selection and the game-thread handoff for a local step's exact block state.
use std::{
    cell::Cell,
    collections::{HashMap, HashSet},
    fs::File,
    path::Path,
    sync::OnceLock,
};

use serde_json::Value;
use zip::ZipArchive;

thread_local! { static LOCAL_STATE: Cell<Option<u32>> = const { Cell::new(None) }; }
static MATERIALS: OnceLock<Result<Materials, String>> = OnceLock::new();

struct Materials {
    blocks: HashMap<String, Vec<String>>,
    acoustic: HashMap<String, Vec<String>>,
}

/// Read the user's private audio resource pack. Neither its sounds nor its
/// mapping data are embedded in this native source bundle.
pub fn load_pack(instance_dir: &Path) -> Result<(), &str> {
    MATERIALS
        .get_or_init(|| {
            Materials::read(&instance_dir.join("resourcepacks/Presence Footsteps Local Assets.zip"))
        })
        .as_ref()
        .map(|_| ())
        .map_err(|_| "local footsteps pack unavailable")
}

impl Materials {
    fn read(path: &Path) -> Result<Self, String> {
        let file = File::open(path).map_err(|e| e.to_string())?;
        let mut pack = ZipArchive::new(file).map_err(|e| e.to_string())?;
        let blocks: Value = {
            let mut file = pack
                .by_name("assets/presencefootsteps/config/blockmap.json")
                .map_err(|e| e.to_string())?;
            serde_json::from_reader(&mut file).map_err(|e| e.to_string())?
        };
        let mut block_map: HashMap<String, Vec<String>> = HashMap::new();
        for (block, materials) in blocks.as_object().ok_or("invalid blockmap")? {
            if !block.starts_with("minecraft:") || block.contains(['[', '.']) {
                continue;
            }
            let Some(materials) = materials.as_str() else {
                continue;
            };
            block_map.insert(
                block.clone(),
                materials.split(',').map(str::to_owned).collect(),
            );
        }
        let mut acoustic = HashMap::new();
        let categories: HashSet<String> = block_map
            .values()
            .flat_map(|list| list.iter().cloned())
            .collect();
        for category in categories {
            let name = format!("assets/presencefootsteps/config/acoustics/{category}.json");
            let Ok(mut file) = pack.by_name(&name) else {
                continue;
            };
            let Ok(data) = serde_json::from_reader::<_, Value>(&mut file) else {
                continue;
            };
            let mut events = Vec::new();
            if let Some(walk) = data.get("walk").or_else(|| data.get("wander")) {
                collect_events(walk, &mut events);
            }
            events.truncate(2);
            if !events.is_empty() {
                acoustic.insert(category, events);
            }
        }
        Ok(Self {
            blocks: block_map,
            acoustic,
        })
    }
}

fn collect_events(value: &Value, events: &mut Vec<String>) {
    match value {
        Value::Array(list) => {
            for value in list {
                collect_events(value, events);
            }
        }
        Value::Object(fields) => {
            if let Some(name) = fields.get("name").and_then(Value::as_str) {
                if name.starts_with("pf_presence.") {
                    events.push(format!("presencefootsteps:{name}"));
                } else if name.starts_with("minecraft:") {
                    events.push(name.to_owned());
                }
            }
            if let Some(inner) = fields.get("acoustic") {
                collect_events(inner, events);
            }
        }
        _ => {}
    }
}

pub fn set_local_state(state: u32) {
    LOCAL_STATE.set(Some(state));
}

pub fn take_local_state() -> Option<u32> {
    LOCAL_STATE.take()
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layer {
    pub event: &'static str,
    pub gain: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct OwnedLayer {
    pub event: String,
    pub gain: f32,
}

/// The installed Java mod's sound pack is an external, local resource pack.
/// This mapping is written independently from Horizon's sound categories.
pub fn layers(event: &str, raining: bool) -> [Option<Layer>; 2] {
    let event = event.strip_prefix("minecraft:").unwrap_or(event);
    let sound = match event {
        "block.grass.step" | "block.wet_grass.step" | "block.moss.step" => {
            "presencefootsteps:pf_presence.grass.grass_walk"
        }
        "block.dirt.step" | "block.rooted_dirt.step" => {
            "presencefootsteps:pf_presence.dirt.dirt_walk"
        }
        "block.gravel.step" => "presencefootsteps:pf_presence.gravel.gravel_walk",
        "block.stone.step" | "block.deepslate.step" | "block.basalt.step" => {
            "presencefootsteps:pf_presence.stone.stone_walk"
        }
        "block.wood.step" | "block.bamboo_wood.step" | "block.cherry_wood.step" => {
            "presencefootsteps:pf_presence.wood.wood_walk"
        }
        "block.sand.step" => "presencefootsteps:pf_presence.sand.sand_walk",
        "block.snow.step" | "block.powder_snow.step" => {
            "presencefootsteps:pf_presence.snow.snow_walk"
        }
        "block.mud.step" => "presencefootsteps:pf_presence.mud.mud_walk",
        "block.wool.step" | "block.carpet.step" => "presencefootsteps:pf_presence.rug.rug_walk",
        "block.concrete.step" => "presencefootsteps:pf_presence.concrete.concrete_walk",
        "block.copper.step" | "block.anvil.step" | "block.metal.step" => {
            "presencefootsteps:pf_presence.metalbar.metalbar_walk"
        }
        "block.azalea_leaves.step" | "block.cherry_leaves.step" => {
            "presencefootsteps:pf_presence.leaves.leaves_through"
        }
        _ => return [None, None],
    };
    // 70% global volume, as in the user's existing config. The original
    // vanilla step remains (exclusive=false). Rain adds the configured 50%
    // wet layer to grass/foliage; foliage itself stays at 100% of global.
    let normal = Some(Layer {
        event: sound,
        gain: 0.7,
    });
    let wet = if raining
        && matches!(
            event,
            "block.grass.step"
                | "block.wet_grass.step"
                | "block.moss.step"
                | "block.azalea_leaves.step"
                | "block.cherry_leaves.step"
        ) {
        Some(Layer {
            event: "presencefootsteps:pf_presence.water.water_through",
            gain: 0.35,
        })
    } else {
        None
    };
    [normal, wet]
}

/// The exact block of the local player's step; remote steps fall back to
/// the registered vanilla step event in `layers`.
pub fn local_layers(block: &str, raining: bool) -> Vec<OwnedLayer> {
    if let Some(Ok(materials)) = MATERIALS.get()
        && let Some(categories) = materials.blocks.get(block)
    {
        let mut layers = Vec::new();
        for category in categories {
            if let Some(events) = materials.acoustic.get(category) {
                for event in events {
                    layers.push(OwnedLayer {
                        event: event.clone(),
                        gain: 0.7,
                    });
                    if layers.len() >= 4 {
                        break;
                    }
                }
            }
            if layers.len() >= 4 {
                break;
            }
        }
        if raining && (block.contains("grass") || block.contains("leaves")) {
            layers.push(OwnedLayer {
                event: "presencefootsteps:pf_presence.water.water_through".into(),
                gain: 0.35,
            });
        }
        return layers;
    }
    let event = if block.contains("leaves") {
        "block.azalea_leaves.step"
    } else if block.ends_with("_planks") || block.contains("piston_head") {
        "block.wood.step"
    } else if block.ends_with(":grass_block") || block.ends_with(":dirt_path") {
        "block.grass.step"
    } else if block.ends_with(":magma_block") {
        "block.stone.step"
    } else {
        return Vec::new();
    };
    layers(event, raining)
        .into_iter()
        .flatten()
        .map(|layer| OwnedLayer {
            event: layer.event.into(),
            gain: layer.gain,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn foliage_and_wet_layers_follow_weather() {
        assert_eq!(
            layers("minecraft:block.azalea_leaves.step", false)[0]
                .unwrap()
                .event,
            "presencefootsteps:pf_presence.leaves.leaves_through"
        );
        assert_eq!(layers("minecraft:block.grass.step", false)[1], None);
        assert_eq!(
            layers("minecraft:block.grass.step", true)[1].unwrap().gain,
            0.35
        );
        assert_eq!(layers("minecraft:block.stone.step", true)[1], None);
        assert_eq!(
            local_layers("minecraft:oak_planks", false)[0].event,
            "presencefootsteps:pf_presence.wood.wood_walk"
        );
    }

    #[test]
    fn the_local_material_is_consumed_once() {
        set_local_state(42);
        assert_eq!(take_local_state(), Some(42));
        assert_eq!(take_local_state(), None);
    }

    #[test]
    fn acoustic_event_names_read_from_local_data() {
        let data: Value = serde_json::from_str(r#"[{"name":"pf_presence.stone.stone_walk"},{"acoustic":{"name":"minecraft:block.amethyst_block.hit"}}]"#).unwrap();
        let mut events = Vec::new();
        collect_events(&data, &mut events);
        assert_eq!(
            events,
            [
                "presencefootsteps:pf_presence.stone.stone_walk",
                "minecraft:block.amethyst_block.hit"
            ]
        );
    }
}
