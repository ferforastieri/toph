use super::*;

pub(super) fn terrain_color(x: f32, z: f32, height: f32) -> [f32; 4] {
    let radius = (x * x + z * z).sqrt();
    let noise = ((x * 0.23).sin() * (z * 0.19).cos() + 1.0) * 0.5;
    let grass_dark = Color::srgb(0.10, 0.34, 0.20);
    let grass_light = Color::srgb(0.24, 0.52, 0.28);
    let grass = grass_dark.mix(
        &grass_light,
        (noise * 0.7 + (height + 0.4) * 0.25).clamp(0.0, 1.0),
    );
    let sand = Color::srgb(0.74, 0.64, 0.44);
    let shore = smoothstep(37.2, 40.8, radius);
    let land = grass.mix(&sand, shore);
    let water_depth = smoothstep(40.2, 45.0, radius);
    let seabed = Color::srgb(0.05, 0.22, 0.25);
    let color = land.mix(&seabed, water_depth);
    let linear = LinearRgba::from(color);
    [linear.red, linear.green, linear.blue, 1.0]
}

pub(super) fn build_terrain(meshes: &mut Assets<Mesh>) -> Handle<Mesh> {
    const HALF: f32 = 46.0;
    const N: usize = 72;
    let step = (HALF * 2.0) / N as f32;
    let row = N + 1;
    let mut positions = Vec::with_capacity(row * row);
    let mut normals = Vec::with_capacity(row * row);
    let mut colors = Vec::with_capacity(row * row);
    let mut indices = Vec::with_capacity(N * N * 6);
    for iz in 0..=N {
        for ix in 0..=N {
            let x = -HALF + ix as f32 * step;
            let z = -HALF + iz as f32 * step;
            let h = ground_height(x, z);
            positions.push([x, h, z]);
            let eps = 0.6;
            let dx = (ground_height(x + eps, z) - ground_height(x - eps, z)) / (2.0 * eps);
            let dz = (ground_height(x, z + eps) - ground_height(x, z - eps)) / (2.0 * eps);
            let normal = Vec3::new(-dx, 1.0, -dz).normalize();
            normals.push([normal.x, normal.y, normal.z]);
            colors.push(terrain_color(x, z, h));
        }
    }
    for iz in 0..N {
        for ix in 0..N {
            let a = (iz * row + ix) as u32;
            let b = a + 1;
            let c = a + row as u32;
            let d = c + 1;
            indices.extend_from_slice(&[a, c, b, b, c, d]);
        }
    }
    let mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_indices(Indices::U32(indices));
    meshes.add(mesh)
}
