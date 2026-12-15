//! Hold My Items: visible first-person arms for Horizon.
//!
//! Draws the player's own arm (real skin, wide or slim) under every first-person hand, with
//! the position, tilt, size and swing strength set on this mod's page in Options > Mods.
//! Purely visual: it only listens to `render_hand` and never touches gameplay.
//!
//! Built from the documented recipe in docs/modding/src/how-to/client/model-drawing.md
//! ("Drawing the player's arms with a held item"). Numbers marked TUNE are starting guesses
//! for the arm's resting pose: adjust them in game with the sliders, then bake the result in.
use mod_api::prelude::*;
use mod_api::{
    ClientHost, Flow, Hand, Hooks, ItemKey, ModelPart, RegistrationContext, Registrar,
    RenderHandEvent, SettingSpec,
};
use std::sync::OnceLock;

const MOD_ID: &str = "hold_my_items";

#[derive(Default)]
struct HoldMyItems {
    /// `[wide, slim]` player models, baked once (baking a vanilla layer is slow).
    layers: OnceLock<[ModelPart; 2]>,
    /// `minecraft:filled_map`: a held map already gets vanilla's two arms, so we leave it be.
    map: OnceLock<ItemKey>,
}

/// Registers one slider setting. A refused spec only loses that slider, never the mod.
fn slider(r: &mut dyn Registrar, key: &str, min: f64, max: f64, step: f64, default: f64) {
    let label = format!("{MOD_ID}.setting.{key}");
    let _ = r.register_setting(SettingSpec::range(key, label, min, max, step, default));
}

fn toggle(r: &mut dyn Registrar, key: &str, default: bool) {
    let label = format!("{MOD_ID}.setting.{key}");
    let _ = r.register_setting(SettingSpec::toggle(key, label, default));
}

#[mod_api::horizon_mod]
impl Hooks for HoldMyItems {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        let _ = self.map.set(r.item_key("minecraft:filled_map"));
        toggle(r, "enabled", true);
        toggle(r, "off_hand", true);
        // Position, in blocks, relative to the resting pose. Positive x moves the arm outwards.
        slider(r, "offset_x", -0.5, 0.5, 0.01, 0.0);
        slider(r, "offset_y", -0.5, 0.5, 0.01, 0.0);
        slider(r, "offset_z", -0.5, 0.5, 0.01, 0.0);
        // Tilt, in degrees.
        slider(r, "pitch", -45.0, 45.0, 1.0, 0.0);
        slider(r, "yaw", -45.0, 45.0, 1.0, 0.0);
        slider(r, "roll", -45.0, 45.0, 1.0, 0.0);
        slider(r, "scale", 0.5, 1.5, 0.05, 1.0);
        // 0 turns the extra movement off; 1 is the default; 2 doubles it.
        slider(r, "sway", 0.0, 2.0, 0.1, 1.0);
    }

    fn render_hand(&self, host: &dyn ClientHost, event: &mut RenderHandEvent<'_, '_>) -> Flow {
        if host.setting_bool("enabled") == Some(false) {
            return Flow::Continue;
        }
        let hand = event.render.hand;
        let stack = event.render.stack;
        let empty = stack.is_none();

        // An empty off hand is only drawn if the player wants both arms.
        if empty && hand == Hand::Off && host.setting_bool("off_hand") == Some(false) {
            return Flow::Continue;
        }
        // A held map keeps vanilla's own two arms.
        if let Some(stack) = stack
            && let Some(map) = self.map.get()
            && stack.item() == *map
        {
            return Flow::Continue;
        }
        let Some((sprite, slim)) = host.local_player_arm_skin() else {
            return Flow::Continue;
        };
        let layers = self.layers.get_or_init(|| {
            let wide = host.bake_layer("minecraft:player#main");
            let slim = host.bake_layer("minecraft:player_slim#main");
            [
                wide.expect("wide player layer"),
                slim.expect("slim player layer"),
            ]
        });
        let model = &layers[usize::from(slim)];

        // The main hand is the right arm, unless the player set the main hand to left.
        let main_left = host.gui_options().main_hand_left;
        let right = (hand == Hand::Main) != main_left;
        let (arm_name, sleeve_name) = if right {
            ("right_arm", "right_sleeve")
        } else {
            ("left_arm", "left_sleeve")
        };
        let f: f32 = if right { 1.0 } else { -1.0 };

        let read = |key: &str, default: f64| host.setting_f64(key).unwrap_or(default) as f32;
        let (ox, oy, oz) = (
            read("offset_x", 0.0),
            read("offset_y", 0.0),
            read("offset_z", 0.0),
        );
        let (pitch, yaw, roll) = (read("pitch", 0.0), read("yaw", 0.0), read("roll", 0.0));
        let scale = read("scale", 1.0);
        let sway = read("sway", 1.0);

        // Vanilla's swing and equip motion (`player_arm_pose`), scaled by the sway setting, so
        // the arm punches, mines and swaps items together with what it holds.
        let pi = std::f32::consts::PI;
        let a = event.render.swing;
        let root = a.sqrt();
        let swing_x = -0.3 * (root * pi).sin() * sway;
        let swing_y = 0.4 * (root * 2.0 * pi).sin() * sway;
        let swing_z = -0.4 * (a * pi).sin() * sway;
        let swing_yaw = (root * pi).sin() * 70.0 * sway;
        let swing_roll = (a * a * pi).sin() * -20.0 * sway;
        // `equip` is the lowering displacement: 0 raised, up to 1 lowered.
        let equip_y = event.render.equip * -0.6;
        // Looking down raises the arm a little, looking up lowers it (view-driven sway).
        let look = event.render.interpolated_pitch * -0.1 * sway;

        let draw = &mut *event.draw;
        draw.push();
        // TUNE: resting pose, in blocks in hand space (+x right, +y up, -z into the screen).
        draw.translate([
            f * (0.46 + ox + swing_x),
            -0.50 + oy + swing_y + equip_y,
            0.05 + oz + swing_z,
        ]);
        draw.rotate_about(
            [0.0, 1.0, 0.0],
            f * (10.0 + swing_yaw) + yaw * f,
            [0.0; 3],
        );
        draw.rotate_about([1.0, 0.0, 0.0], 15.0 + pitch + look, [0.0; 3]);
        draw.rotate_about([0.0, 0.0, 1.0], f * swing_roll + roll * f, [0.0; 3]);
        // The arm model is +y down along the arm; turn that axis to point into the screen.
        draw.rotate_about([1.0, 0.0, 0.0], 90.0, [0.0; 3]);
        draw.scale([scale, -scale, -scale]);

        for name in [arm_name, sleeve_name] {
            if let Some(part) = model.get_child(name) {
                // The part sits at its shoulder in the player model; draw it at our own origin.
                let mut part = part.clone();
                part.x = 0.0;
                part.y = 0.0;
                part.z = 0.0;
                part.x_rot = 0.0;
                part.y_rot = 0.0;
                part.z_rot = 0.0;
                draw.model_part(&part, sprite, 0xFFFFFF);
            }
        }
        draw.pop();

        // An empty hand has nothing else to show: replace vanilla's own arm with ours.
        // A held item keeps vanilla's item drawing, now in our hand.
        if empty { Flow::Cancel } else { Flow::Continue }
    }
                                  }
