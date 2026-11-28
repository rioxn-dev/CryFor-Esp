// block-esp | Rust | horizon-mod-sdk | iOS aarch64
// ESP for: spawners, chests, barrels, shulkers — no distance cap, renders to y=-64

use horizon_mod_sdk::prelude::*;
use horizon_mod_sdk::render::{DrawContext, Color4, Rect2, Anchor};
use horizon_mod_sdk::math::{Vec3, Mat4};
use horizon_mod_sdk::world::BlockEntityKind;

horizon_mod_sdk::declare_mod!(BlockEsp);

pub struct BlockEsp;

impl Mod for BlockEsp {
    fn hooks(&self) -> Hooks {
        Hooks {
            render: Some(Box::new(BlockEspRenderer)),
            ..Hooks::default()
        }
    }
}

fn classify(kind: BlockEntityKind) -> Option<(&'static str, Color4)> {
    match kind {
        BlockEntityKind::MobSpawner    => Some(("SPAWNER",   Color4::new(1.0, 0.2, 0.2, 1.0))), // red
        BlockEntityKind::Chest         => Some(("CHEST",     Color4::new(1.0, 0.8, 0.0, 1.0))), // gold
        BlockEntityKind::TrappedChest  => Some(("TRAP",      Color4::new(1.0, 0.4, 0.0, 1.0))), // orange
        BlockEntityKind::EnderChest    => Some(("ENDER",     Color4::new(0.6, 0.0, 1.0, 1.0))), // purple
        BlockEntityKind::Barrel        => Some(("BARREL",    Color4::new(0.6, 0.4, 0.1, 1.0))), // brown
        BlockEntityKind::ShulkerBox    => Some(("SHULKER",   Color4::new(0.0, 1.0, 0.2, 1.0))), // green
        BlockEntityKind::Furnace       => Some(("FURNACE",   Color4::new(0.5, 0.5, 0.5, 1.0))), // grey
        BlockEntityKind::BlastFurnace  => Some(("BLAST",     Color4::new(0.5, 0.5, 0.5, 1.0))),
        BlockEntityKind::Smoker        => Some(("SMOKER",    Color4::new(0.5, 0.5, 0.5, 1.0))),
        BlockEntityKind::Hopper        => Some(("HOPPER",    Color4::new(0.4, 0.4, 0.4, 1.0))),
        BlockEntityKind::Dispenser     => Some(("DISPENSER", Color4::new(0.5, 0.5, 0.2, 1.0))),
        BlockEntityKind::Dropper       => Some(("DROPPER",   Color4::new(0.5, 0.5, 0.2, 1.0))),
        _                              => None,
    }
}

pub struct BlockEspRenderer;

impl RenderHooks for BlockEspRenderer {
    fn world_drawn(&self, ctx: &mut DrawContext, host: &Host) {
        let Some(world)  = host.client_world()       else { return };
        let Some(player) = world.local_player(host)  else { return };

        let camera   = ctx.camera();
        let vp       = camera.view_proj_matrix();
        let (sw, sh) = ctx.screen_size();
        let ppos     = player.position(host);

        for be in world.block_entities(host) {
            let Some((label, color)) = classify(be.kind()) else { continue };

            let bp  = be.block_pos(host);
            let pos = Vec3::new(
                bp.x as f64 + 0.5,
                bp.y as f64 + 0.5,
                bp.z as f64 + 0.5,
            );

            // reject anything below world bottom, no other distance cap
            if bp.y < -64 { continue; }

            let dx   = pos.x - ppos.x;
            let dy   = pos.y - ppos.y;
            let dz   = pos.z - ppos.z;
            let dist = (dx*dx + dy*dy + dz*dz).sqrt();

            let min = Vec3::new(pos.x - 0.5, pos.y - 0.5, pos.z - 0.5);
            let max = Vec3::new(pos.x + 0.5, pos.y + 0.5, pos.z + 0.5);

            let corners = [
                Vec3::new(min.x, min.y, min.z),
                Vec3::new(max.x, min.y, min.z),
                Vec3::new(min.x, max.y, min.z),
                Vec3::new(max.x, max.y, min.z),
                Vec3::new(min.x, min.y, max.z),
                Vec3::new(max.x, min.y, max.z),
                Vec3::new(min.x, max.y, max.z),
                Vec3::new(max.x, max.y, max.z),
            ];

            let mut sx_min  = f32::MAX;
            let mut sy_min  = f32::MAX;
            let mut sx_max  = f32::MIN;
            let mut sy_max  = f32::MIN;
            let mut visible = false;

            for &c in &corners {
                if let Some((sx, sy)) = world_to_screen(c, &vp, sw, sh) {
                    visible = true;
                    sx_min = sx_min.min(sx);
                    sy_min = sy_min.min(sy);
                    sx_max = sx_max.max(sx);
                    sy_max = sy_max.max(sy);
                }
            }

            if !visible { continue; }

            // outline box
            ctx.draw_rect_outline(
                Rect2 { x: sx_min, y: sy_min, w: sx_max - sx_min, h: sy_max - sy_min },
                1.5,
                color,
            );

            // faint fill
            ctx.draw_rect_filled(
                Rect2 { x: sx_min, y: sy_min, w: sx_max - sx_min, h: sy_max - sy_min },
                color.with_alpha(0.08),
            );

            // label + distance tag
            let tag = format!("{} {:.0}m", label, dist);
            if let Some((tx, ty)) = world_to_screen(
                Vec3::new(pos.x, pos.y + 0.7, pos.z), &vp, sw, sh
            ) {
                let tw = tag.len() as f32 * 5.5;
                ctx.draw_rect_filled(
                    Rect2 { x: tx - tw * 0.5 - 2.0, y: ty - 11.0, w: tw + 4.0, h: 12.0 },
                    Color4::new(0.0, 0.0, 0.0, 0.55),
                );
                ctx.draw_text(&tag, tx, ty, 10.0, color, Anchor::BottomCenter);
            }
        }
    }
}

fn world_to_screen(world: Vec3, vp: &Mat4, sw: f32, sh: f32) -> Option<(f32, f32)> {
    let clip = vp.project(world);
    if clip.w <= 0.0 { return None; }
    let sx = ( clip.x / clip.w + 1.0) * 0.5 * sw;
    let sy = (-clip.y / clip.w + 1.0) * 0.5 * sh;
    Some((sx, sy))
}
