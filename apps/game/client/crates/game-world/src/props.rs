use bevy::ecs::relationship::RelatedSpawnerCommands;
use bevy::prelude::*;

use crate::WorldAssets;

pub type Spawner<'a> = RelatedSpawnerCommands<'a, ChildOf>;

pub fn spawn_prop(parent: &mut Spawner<'_>, assets: &WorldAssets, kind: &str, variant: u32) {
    match kind {
        "well" => spawn_well(parent, assets),
        "gate" => spawn_gate(parent, assets),
        "stall" => spawn_stall(parent, assets, variant),
        "pillar" => spawn_pillar(parent, assets),
        "lantern" => spawn_lantern(parent, assets),
        "banner" => spawn_banner(parent, assets),
        "tree" => spawn_tree(parent, assets, variant),
        "rock" => spawn_rock(parent, assets, variant),
        "bush" => spawn_bush(parent, assets, variant),
        _ => {}
    }
}

fn part(
    parent: &mut Spawner<'_>,
    mesh: &Handle<Mesh>,
    material: &Handle<StandardMaterial>,
    transform: Transform,
) {
    parent.spawn((
        Mesh3d(mesh.clone()),
        MeshMaterial3d(material.clone()),
        transform,
    ));
}

fn spawn_well(parent: &mut Spawner<'_>, assets: &WorldAssets) {
    part(
        parent,
        &assets.cylinder,
        &assets.stone,
        Transform::from_xyz(0.0, 0.45, 0.0).with_scale(Vec3::new(4.2, 0.9, 4.2)),
    );
    part(
        parent,
        &assets.cylinder,
        &assets.stone_dark,
        Transform::from_xyz(0.0, 0.93, 0.0).with_scale(Vec3::new(4.5, 0.14, 4.5)),
    );
    part(
        parent,
        &assets.cylinder,
        &assets.water_glow,
        Transform::from_xyz(0.0, 0.98, 0.0).with_scale(Vec3::new(3.1, 0.06, 3.1)),
    );
    for (x, z) in [(-1.45, -1.45), (1.45, -1.45), (-1.45, 1.45), (1.45, 1.45)] {
        part(
            parent,
            &assets.cube,
            &assets.wood_dark,
            Transform::from_xyz(x, 2.15, z).with_scale(Vec3::new(0.22, 2.6, 0.22)),
        );
    }
    part(
        parent,
        &assets.cube,
        &assets.roof_gold,
        Transform::from_xyz(0.0, 3.55, -0.78)
            .with_rotation(Quat::from_rotation_x(0.62))
            .with_scale(Vec3::new(4.0, 0.14, 2.0)),
    );
    part(
        parent,
        &assets.cube,
        &assets.roof_jade,
        Transform::from_xyz(0.0, 3.55, 0.78)
            .with_rotation(Quat::from_rotation_x(-0.62))
            .with_scale(Vec3::new(4.0, 0.14, 2.0)),
    );
    part(
        parent,
        &assets.sphere,
        &assets.gold,
        Transform::from_xyz(0.0, 4.55, 0.0).with_scale(Vec3::splat(0.36)),
    );
    part(
        parent,
        &assets.cube,
        &assets.wood_dark,
        Transform::from_xyz(0.0, 2.85, 0.0).with_scale(Vec3::new(0.16, 0.16, 3.8)),
    );
}

fn spawn_gate(parent: &mut Spawner<'_>, assets: &WorldAssets) {
    for side in [-4.8f32, 4.8] {
        part(
            parent,
            &assets.cube,
            &assets.stone,
            Transform::from_xyz(side, 3.0, 0.0).with_scale(Vec3::new(2.1, 6.0, 2.4)),
        );
        part(
            parent,
            &assets.cube,
            &assets.stone_dark,
            Transform::from_xyz(side, 0.35, 0.0).with_scale(Vec3::new(2.7, 0.7, 3.0)),
        );
        part(
            parent,
            &assets.cube,
            &assets.stone_light,
            Transform::from_xyz(side, 6.15, 0.0).with_scale(Vec3::new(2.55, 0.35, 2.85)),
        );
        for z in [-1.0f32, 1.0] {
            part(
                parent,
                &assets.cube,
                &assets.gold,
                Transform::from_xyz(side, 6.6, z).with_scale(Vec3::new(0.7, 0.75, 0.45)),
            );
        }
        part(
            parent,
            &assets.sphere,
            &assets.glow,
            Transform::from_xyz(side, 5.2, 1.32).with_scale(Vec3::splat(0.38)),
        );
    }
    part(
        parent,
        &assets.cube,
        &assets.stone_light,
        Transform::from_xyz(0.0, 6.35, 0.0).with_scale(Vec3::new(8.4, 0.65, 1.6)),
    );
    part(
        parent,
        &assets.cube,
        &assets.roof_gold,
        Transform::from_xyz(0.0, 6.82, 0.0).with_scale(Vec3::new(7.4, 0.18, 1.9)),
    );
    // Hanging banners in the passage.
    for side in [-2.35f32, 2.35] {
        part(
            parent,
            &assets.cube,
            &assets.cloth_jade,
            Transform::from_xyz(side, 4.65, 0.55).with_scale(Vec3::new(1.25, 2.7, 0.07)),
        );
        part(
            parent,
            &assets.cube,
            &assets.gold,
            Transform::from_xyz(side, 5.72, 0.6).with_scale(Vec3::new(1.25, 0.16, 0.08)),
        );
        part(
            parent,
            &assets.sphere,
            &assets.gold,
            Transform::from_xyz(side, 3.35, 0.62).with_scale(Vec3::splat(0.3)),
        );
    }
}

fn spawn_stall(parent: &mut Spawner<'_>, assets: &WorldAssets, variant: u32) {
    part(
        parent,
        &assets.cube,
        &assets.wood,
        Transform::from_xyz(0.0, 0.55, 0.0).with_scale(Vec3::new(3.7, 1.1, 1.7)),
    );
    part(
        parent,
        &assets.cube,
        &assets.wood_dark,
        Transform::from_xyz(0.0, 1.15, 0.0).with_scale(Vec3::new(4.0, 0.14, 2.0)),
    );
    for (x, z) in [(-1.7, -0.75), (1.7, -0.75), (-1.7, 0.75), (1.7, 0.75)] {
        part(
            parent,
            &assets.cube,
            &assets.wood_dark,
            Transform::from_xyz(x, 1.85, z).with_scale(Vec3::new(0.16, 2.5, 0.16)),
        );
    }
    // Striped awning: alternating jade and parchment strips, gently sloped.
    let stripes = 5;
    for i in 0..stripes {
        let x = -1.6 + i as f32 * 0.8;
        let material = if i % 2 == 0 {
            &assets.cloth_jade
        } else {
            &assets.cloth_parchment
        };
        part(
            parent,
            &assets.cube,
            material,
            Transform::from_xyz(x, 3.0, 0.0)
                .with_rotation(Quat::from_rotation_x(-0.18))
                .with_scale(Vec3::new(0.78, 0.09, 2.35)),
        );
    }
    // Goods on the counter.
    let colors = [
        &assets.gold,
        &assets.crimson,
        &assets.crystal,
        &assets.blossom,
    ];
    for i in 0..4 {
        let x = -1.25 + i as f32 * 0.82;
        part(
            parent,
            &assets.sphere,
            colors[(i + variant as usize) % colors.len()],
            Transform::from_xyz(x, 1.42, 0.15).with_scale(Vec3::splat(0.24)),
        );
    }
    part(
        parent,
        &assets.cube,
        &assets.wood_dark,
        Transform::from_xyz(0.0, 1.42, -0.35).with_scale(Vec3::new(2.4, 0.35, 0.65)),
    );
}

fn spawn_pillar(parent: &mut Spawner<'_>, assets: &WorldAssets) {
    part(
        parent,
        &assets.cube,
        &assets.stone_dark,
        Transform::from_xyz(0.0, 0.18, 0.0).with_scale(Vec3::new(1.35, 0.36, 1.35)),
    );
    part(
        parent,
        &assets.cylinder,
        &assets.stone_light,
        Transform::from_xyz(0.0, 1.65, 0.0).with_scale(Vec3::new(0.9, 2.6, 0.9)),
    );
    part(
        parent,
        &assets.cylinder,
        &assets.gold,
        Transform::from_xyz(0.0, 2.95, 0.0).with_scale(Vec3::new(1.05, 0.14, 1.05)),
    );
    part(
        parent,
        &assets.cube,
        &assets.stone,
        Transform::from_xyz(0.0, 3.2, 0.0).with_scale(Vec3::new(1.25, 0.26, 1.25)),
    );
    part(
        parent,
        &assets.cone,
        &assets.crystal,
        Transform::from_xyz(0.0, 3.95, 0.0).with_scale(Vec3::new(0.62, 0.95, 0.62)),
    );
}

fn spawn_lantern(parent: &mut Spawner<'_>, assets: &WorldAssets) {
    part(
        parent,
        &assets.cylinder,
        &assets.wood_dark,
        Transform::from_xyz(0.0, 1.2, 0.0).with_scale(Vec3::new(0.14, 2.4, 0.14)),
    );
    part(
        parent,
        &assets.cube,
        &assets.wood_dark,
        Transform::from_xyz(0.24, 2.35, 0.0).with_scale(Vec3::new(0.62, 0.08, 0.08)),
    );
    part(
        parent,
        &assets.sphere,
        &assets.glow,
        Transform::from_xyz(0.5, 2.05, 0.0).with_scale(Vec3::new(0.25, 0.34, 0.25)),
    );
    part(
        parent,
        &assets.cube,
        &assets.gold,
        Transform::from_xyz(0.5, 2.28, 0.0).with_scale(Vec3::new(0.42, 0.08, 0.42)),
    );
}

fn spawn_banner(parent: &mut Spawner<'_>, assets: &WorldAssets) {
    part(
        parent,
        &assets.cylinder,
        &assets.wood_dark,
        Transform::from_xyz(0.0, 1.9, 0.0).with_scale(Vec3::new(0.13, 3.8, 0.13)),
    );
    part(
        parent,
        &assets.cube,
        &assets.cloth_jade,
        Transform::from_xyz(0.55, 2.75, 0.0).with_scale(Vec3::new(1.15, 2.0, 0.06)),
    );
    part(
        parent,
        &assets.cube,
        &assets.gold,
        Transform::from_xyz(0.55, 3.66, 0.03).with_scale(Vec3::new(1.15, 0.14, 0.07)),
    );
    part(
        parent,
        &assets.sphere,
        &assets.gold,
        Transform::from_xyz(0.55, 2.75, 0.05).with_scale(Vec3::splat(0.3)),
    );
}

fn spawn_tree(parent: &mut Spawner<'_>, assets: &WorldAssets, variant: u32) {
    part(
        parent,
        &assets.cylinder,
        &assets.trunk,
        Transform::from_xyz(0.0, 1.25, 0.0).with_scale(Vec3::new(0.62, 2.5, 0.62)),
    );
    let canopy = match variant % 3 {
        0 => &assets.foliage_dark,
        1 => &assets.foliage_mid,
        _ => &assets.foliage_light,
    };
    part(
        parent,
        &assets.sphere,
        canopy,
        Transform::from_xyz(0.0, 3.45, 0.0).with_scale(Vec3::new(3.4, 2.7, 3.4)),
    );
    part(
        parent,
        &assets.sphere,
        &assets.foliage_mid,
        Transform::from_xyz(-0.95, 2.85, 0.45).with_scale(Vec3::new(2.2, 1.8, 2.2)),
    );
    part(
        parent,
        &assets.sphere,
        canopy,
        Transform::from_xyz(0.85, 2.95, -0.65).with_scale(Vec3::new(2.1, 1.75, 2.1)),
    );
    if variant.is_multiple_of(4) {
        part(
            parent,
            &assets.sphere,
            &assets.blossom,
            Transform::from_xyz(0.2, 4.2, 0.6).with_scale(Vec3::splat(0.55)),
        );
    }
}

fn spawn_rock(parent: &mut Spawner<'_>, assets: &WorldAssets, variant: u32) {
    let scale = 1.25 + (variant % 3) as f32 * 0.22;
    part(
        parent,
        &assets.ico,
        &assets.rock,
        Transform::from_xyz(0.0, 0.55 * scale, 0.0)
            .with_rotation(Quat::from_rotation_y(variant as f32 * 0.9))
            .with_scale(Vec3::new(1.15 * scale, 0.85 * scale, 1.0 * scale)),
    );
    part(
        parent,
        &assets.ico,
        &assets.stone_dark,
        Transform::from_xyz(0.8 * scale, 0.3 * scale, 0.35 * scale)
            .with_rotation(Quat::from_rotation_y(variant as f32 * 1.7))
            .with_scale(Vec3::new(0.65 * scale, 0.5 * scale, 0.62 * scale)),
    );
}

fn spawn_bush(parent: &mut Spawner<'_>, assets: &WorldAssets, variant: u32) {
    let material = if variant.is_multiple_of(2) {
        &assets.foliage_light
    } else {
        &assets.foliage_mid
    };
    part(
        parent,
        &assets.sphere,
        material,
        Transform::from_xyz(0.0, 0.55, 0.0).with_scale(Vec3::new(1.25, 0.95, 1.15)),
    );
    part(
        parent,
        &assets.sphere,
        &assets.foliage_dark,
        Transform::from_xyz(0.6, 0.42, 0.25).with_scale(Vec3::new(0.8, 0.65, 0.8)),
    );
    if variant.is_multiple_of(3) {
        part(
            parent,
            &assets.sphere,
            &assets.blossom,
            Transform::from_xyz(-0.35, 0.9, 0.15).with_scale(Vec3::splat(0.2)),
        );
    }
}
