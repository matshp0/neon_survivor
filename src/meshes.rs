use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, TAU};
use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology, VertexAttributeValues};
use bevy::render::render_asset::RenderAssetUsages;

use crate::components::PlayerShipKind;

/// All reusable 3D primitive & custom polyhedron meshes, 3D glowing wireframe edge meshes,
/// shaded dark body materials, and high-HDR neon edge materials.
#[derive(Resource)]
pub struct GameAssets {
    // 3D Solid Shape Meshes
    pub player_ships: HashMap<PlayerShipKind, (Handle<Mesh>, Handle<Mesh>)>,
    pub player_halo_ring: Handle<Mesh>,
    pub octahedron: Handle<Mesh>,
    pub tetrahedron: Handle<Mesh>,
    pub star_poly: Handle<Mesh>,
    pub cross_3d: Handle<Mesh>,
    pub cube: Handle<Mesh>,
    pub cone: Handle<Mesh>,
    pub cylinder: Handle<Mesh>,
    pub capsule: Handle<Mesh>,
    pub torus: Handle<Mesh>,
    pub thin_torus: Handle<Mesh>,
    pub sphere: Handle<Mesh>,
    pub boss_warden: Handle<Mesh>,
    pub boss_lancer: Handle<Mesh>,
    pub boss_harbinger: Handle<Mesh>,
    pub boss_citadel: Handle<Mesh>,
    pub boss_dreadnought: Handle<Mesh>,
    pub bolt_capsule: Handle<Mesh>,
    pub laser_cylinder: Handle<Mesh>,
    pub mini_shard: Handle<Mesh>,

    // 3D Neon Wireframe Edge Meshes (give every shape razor-sharp glowing edges!)
    pub edges_octahedron: Handle<Mesh>,
    pub edges_tetrahedron: Handle<Mesh>,
    pub edges_star_poly: Handle<Mesh>,
    pub edges_cross_3d: Handle<Mesh>,
    pub edges_cube: Handle<Mesh>,
    pub edges_cone: Handle<Mesh>,
    pub edges_cylinder: Handle<Mesh>,
    pub edges_capsule: Handle<Mesh>,
    pub edges_torus: Handle<Mesh>,
    pub edges_boss_warden: Handle<Mesh>,
    pub edges_boss_lancer: Handle<Mesh>,
    pub edges_boss_harbinger: Handle<Mesh>,
    pub edges_boss_citadel: Handle<Mesh>,
    pub edges_boss_dreadnought: Handle<Mesh>,

    // Shaded Solid Body Materials (low emissive so 3D facets catch light & shadow!)
    pub mat_player_core: Handle<StandardMaterial>,
    pub mat_dash_ghost: Handle<StandardMaterial>,

    pub mat_enemy_cube: Handle<StandardMaterial>,
    pub mat_enemy_dart: Handle<StandardMaterial>,
    pub mat_enemy_octa: Handle<StandardMaterial>,
    pub mat_enemy_tank: Handle<StandardMaterial>,
    pub mat_enemy_tank_ring: Handle<StandardMaterial>,
    pub mat_enemy_splitter: Handle<StandardMaterial>,
    pub mat_enemy_shooter: Handle<StandardMaterial>,
    pub mat_boss_warden: Handle<StandardMaterial>,
    pub mat_boss_lancer: Handle<StandardMaterial>,
    pub mat_boss_harbinger: Handle<StandardMaterial>,
    pub mat_boss_harbinger_ring: Handle<StandardMaterial>,
    pub mat_boss_citadel: Handle<StandardMaterial>,
    pub mat_boss_citadel_ring: Handle<StandardMaterial>,
    pub mat_enemy_boss: Handle<StandardMaterial>,
    pub mat_enemy_boss_ring: Handle<StandardMaterial>,
    pub mat_hit_flash: Handle<StandardMaterial>,

    pub mat_proj_pulse: [Handle<StandardMaterial>; 3],
    pub mat_proj_orbit: [Handle<StandardMaterial>; 3],
    pub mat_proj_nova: [Handle<StandardMaterial>; 3],
    pub mat_proj_shard: [Handle<StandardMaterial>; 3],
    pub mat_proj_laser: [Handle<StandardMaterial>; 3],
    pub mat_proj_laser_core: Handle<StandardMaterial>,
    pub mat_proj_enemy: Handle<StandardMaterial>,

    pub mat_xp_orb: Handle<StandardMaterial>,
    pub mat_pickup_health: Handle<StandardMaterial>,
    pub mat_pickup_magnet: Handle<StandardMaterial>,
    pub mat_pickup_bomb: Handle<StandardMaterial>,

    // High-HDR Neon Edge Materials (only the edges bloom!)
    pub mat_edge_player: Handle<StandardMaterial>,
    pub mat_edge_cube: Handle<StandardMaterial>,
    pub mat_edge_dart: Handle<StandardMaterial>,
    pub mat_edge_octa: Handle<StandardMaterial>,
    pub mat_edge_tank: Handle<StandardMaterial>,
    pub mat_edge_splitter: Handle<StandardMaterial>,
    pub mat_edge_shooter: Handle<StandardMaterial>,
    pub mat_edge_boss_warden: Handle<StandardMaterial>,
    pub mat_edge_boss_lancer: Handle<StandardMaterial>,
    pub mat_edge_boss_harbinger: Handle<StandardMaterial>,
    pub mat_edge_boss_citadel: Handle<StandardMaterial>,
    pub mat_edge_boss: Handle<StandardMaterial>,
    pub mat_edge_orbit: [Handle<StandardMaterial>; 3],
    pub mat_edge_shard: [Handle<StandardMaterial>; 3],
    pub mat_edge_xp_orb: Handle<StandardMaterial>,
    pub mat_edge_health: Handle<StandardMaterial>,
    pub mat_edge_magnet: Handle<StandardMaterial>,
    pub mat_edge_bomb: Handle<StandardMaterial>,

    // Main Menu 3D Synthwave Scene Materials (SPEC.md palette)
    pub mat_menu_ship_body: Handle<StandardMaterial>,
    pub mat_menu_ship_edge: Handle<StandardMaterial>,

    pub mat_particles: Vec<Handle<StandardMaterial>>,
}

impl GameAssets {
    pub fn player_ship_meshes(&self, kind: PlayerShipKind) -> (Handle<Mesh>, Handle<Mesh>) {
        let (solid, edges) = &self.player_ships[&kind];
        (solid.clone(), edges.clone())
    }

    pub fn pulse_mat(&self, tier: u8) -> Handle<StandardMaterial> {
        self.mat_proj_pulse[(tier as usize).min(2)].clone()
    }

    pub fn orbit_mats(&self, tier: u8) -> (Handle<StandardMaterial>, Handle<StandardMaterial>) {
        let i = (tier as usize).min(2);
        (self.mat_proj_orbit[i].clone(), self.mat_edge_orbit[i].clone())
    }

    pub fn nova_mat(&self, tier: u8) -> Handle<StandardMaterial> {
        self.mat_proj_nova[(tier as usize).min(2)].clone()
    }

    pub fn shard_mats(&self, tier: u8) -> (Handle<StandardMaterial>, Handle<StandardMaterial>) {
        let i = (tier as usize).min(2);
        (self.mat_proj_shard[i].clone(), self.mat_edge_shard[i].clone())
    }

    pub fn laser_mat(&self, tier: u8) -> Handle<StandardMaterial> {
        self.mat_proj_laser[(tier as usize).min(2)].clone()
    }

    pub fn weapon_particle_color(tier: u8) -> usize {
        match tier {
            0 => 0, // cyan
            1 => 3, // hyper violet
            _ => 6, // solar gold
        }
    }
}

impl FromWorld for GameAssets {
    fn from_world(world: &mut World) -> Self {
        // Build raw meshes first so we can extract crisp 3D wireframe edge meshes from them.
        let raw_player_ships: [(PlayerShipKind, Mesh, f32); 8] = [
            (PlayerShipKind::ClassicPyramid, build_elongated_pyramid(0.50, 0.50, 1.38, 0.75), 0.032),
            (PlayerShipKind::CrossDart, build_cross_dart(), 0.026),
            (PlayerShipKind::BipyramidLance, build_bipyramid_lance(), 0.024),
            (PlayerShipKind::WingletPyramid, build_winglet_pyramid(), 0.025),
            (PlayerShipKind::DeltaArrowhead, build_delta_arrowhead(), 0.025),
            (PlayerShipKind::TriWingPrism, build_tri_wing_prism(), 0.026),
            (PlayerShipKind::HaloedSpear, build_haloed_spear(), 0.026),
            (PlayerShipKind::BarbedHarpoon, build_barbed_harpoon(), 0.025),
        ];
        let raw_player_halo = build_hex_halo_mesh(0.86, 0.034);
        let raw_octahedron = build_octahedron(0.65, 1.0);
        let raw_tetrahedron = build_tetrahedron(0.65);
        let raw_star_poly = build_star_polyhedron(0.65);
        let raw_cross_3d = build_3d_cross(0.62, 0.22);
        let raw_cube: Mesh = Cuboid::new(1.0, 1.0, 1.0).into();
        let raw_icosphere: Mesh = Sphere::new(1.0).mesh().ico(1).unwrap();
        let raw_boss_warden = build_boss_warden();
        let raw_boss_lancer = build_boss_lancer();
        let raw_boss_harbinger = build_boss_harbinger();
        let raw_boss_citadel = build_boss_citadel();
        let raw_boss_dreadnought = build_boss_dreadnought(&raw_icosphere);

        // Build crisp 3D wireframe edge tubes for every shape
        let raw_ship_pairs: Vec<(PlayerShipKind, Mesh, Mesh)> = raw_player_ships
            .into_iter()
            .map(|(kind, solid, tube_r)| {
                let edges = build_edges_from_mesh(&solid, tube_r, 15.0);
                (kind, solid, edges)
            })
            .collect();
        let e_octahedron = build_edges_from_mesh(&raw_octahedron, 0.032, 15.0);
        let e_tetrahedron = build_edges_from_mesh(&raw_tetrahedron, 0.030, 15.0);
        let e_star_poly = build_edges_from_mesh(&raw_star_poly, 0.026, 15.0);
        let e_cross_3d = build_edges_from_mesh(&raw_cross_3d, 0.024, 20.0);
        let e_cube = build_edges_from_mesh(&raw_cube, 0.034, 20.0);
        let e_cone = build_cone_edges(0.48, 1.25, 12, 6, 0.028);
        let e_cylinder = build_cylinder_edges(0.62, 1.2, 12, 6, 0.032);
        let e_capsule = build_capsule_edges(0.38, 0.36, 0.026);
        let e_torus = build_torus_edges(0.45, 0.78, 0.024);
        let e_boss_warden = build_edges_from_mesh(&raw_boss_warden, 0.028, 18.0);
        let e_boss_lancer = build_edges_from_mesh(&raw_boss_lancer, 0.028, 15.0);
        let e_boss_harbinger = build_edges_from_mesh(&raw_boss_harbinger, 0.025, 14.0);
        let e_boss_citadel = build_edges_from_mesh(&raw_boss_citadel, 0.026, 16.0);
        let e_boss_dreadnought = build_edges_from_mesh(&raw_boss_dreadnought, 0.022, 10.0);

        let mut meshes = world.resource_mut::<Assets<Mesh>>();
        let mut player_ships = HashMap::new();
        for (kind, solid, edges) in raw_ship_pairs {
            player_ships.insert(kind, (meshes.add(solid), meshes.add(edges)));
        }
        let player_halo_ring = meshes.add(raw_player_halo);
        let octahedron = meshes.add(raw_octahedron);
        let tetrahedron = meshes.add(raw_tetrahedron);
        let star_poly = meshes.add(raw_star_poly);
        let cross_3d = meshes.add(raw_cross_3d);
        let cube = meshes.add(raw_cube);
        let cone = meshes.add(Cone { radius: 0.48, height: 1.25 });
        let cylinder = meshes.add(Cylinder::new(0.62, 1.2));
        let capsule = meshes.add(Capsule3d::new(0.38, 0.72));
        let torus = meshes.add(Torus::new(0.45, 0.78));
        let thin_torus = meshes.add(Torus::new(0.88, 1.0));
        let sphere = meshes.add(Sphere::new(0.5).mesh().ico(2).unwrap());
        let boss_warden = meshes.add(raw_boss_warden);
        let boss_lancer = meshes.add(raw_boss_lancer);
        let boss_harbinger = meshes.add(raw_boss_harbinger);
        let boss_citadel = meshes.add(raw_boss_citadel);
        let boss_dreadnought = meshes.add(raw_boss_dreadnought);
        let bolt_capsule = meshes.add(Capsule3d::new(0.16, 0.65));
        let laser_cylinder = meshes.add(Cylinder::new(0.25, 1.0));
        let mini_shard = meshes.add(build_octahedron(0.22, 0.32));

        let edges_octahedron = meshes.add(e_octahedron);
        let edges_tetrahedron = meshes.add(e_tetrahedron);
        let edges_star_poly = meshes.add(e_star_poly);
        let edges_cross_3d = meshes.add(e_cross_3d);
        let edges_cube = meshes.add(e_cube);
        let edges_cone = meshes.add(e_cone);
        let edges_cylinder = meshes.add(e_cylinder);
        let edges_capsule = meshes.add(e_capsule);
        let edges_torus = meshes.add(e_torus);
        let edges_boss_warden = meshes.add(e_boss_warden);
        let edges_boss_lancer = meshes.add(e_boss_lancer);
        let edges_boss_harbinger = meshes.add(e_boss_harbinger);
        let edges_boss_citadel = meshes.add(e_boss_citadel);
        let edges_boss_dreadnought = meshes.add(e_boss_dreadnought);

        let mut materials = world.resource_mut::<Assets<StandardMaterial>>();

        // Shaded dark-tinted solid body: catches directional light & facet contrast!
        let body = |materials: &mut Assets<StandardMaterial>,
                    base: Color,
                    subtle_emissive: LinearRgba| {
            materials.add(StandardMaterial {
                base_color: base,
                emissive: subtle_emissive,
                metallic: 0.22,
                perceptual_roughness: 0.55,
                ..default()
            })
        };

        // High-HDR neon glow material for edges, lasers, particles, and hit-flash!
        let neon = |materials: &mut Assets<StandardMaterial>,
                    base: Color,
                    emissive: LinearRgba| {
            materials.add(StandardMaterial {
                base_color: base,
                emissive,
                metallic: 0.05,
                perceptual_roughness: 0.2,
                ..default()
            })
        };

        let neon_alpha = |materials: &mut Assets<StandardMaterial>,
                          base: Color,
                          emissive: LinearRgba| {
            materials.add(StandardMaterial {
                base_color: base,
                emissive,
                alpha_mode: AlphaMode::Blend,
                unlit: true,
                ..default()
            })
        };

        let mat_particles = vec![
            neon(&mut materials, Color::srgb(0.1, 0.95, 1.0), LinearRgba::rgb(0.1, 4.2, 5.5)), // 0 cyan
            neon(&mut materials, Color::srgb(1.0, 0.1, 0.7), LinearRgba::rgb(5.2, 0.3, 3.0)), // 1 magenta
            neon(&mut materials, Color::srgb(1.0, 0.6, 0.1), LinearRgba::rgb(5.2, 2.0, 0.2)), // 2 orange
            neon(&mut materials, Color::srgb(0.7, 0.2, 1.0), LinearRgba::rgb(3.2, 0.5, 5.5)), // 3 purple
            neon(&mut materials, Color::srgb(1.0, 0.1, 0.2), LinearRgba::rgb(5.5, 0.25, 0.4)), // 4 crimson
            neon(&mut materials, Color::srgb(0.2, 1.0, 0.3), LinearRgba::rgb(0.5, 5.0, 0.9)), // 5 lime
            neon(&mut materials, Color::srgb(1.0, 0.92, 0.15), LinearRgba::rgb(5.2, 4.2, 0.3)), // 6 gold
            neon(&mut materials, Color::srgb(0.95, 0.98, 1.0), LinearRgba::rgb(5.5, 5.5, 6.0)), // 7 white
        ];

        Self {
            player_ships,
            player_halo_ring,
            octahedron,
            tetrahedron,
            star_poly,
            cross_3d,
            cube,
            cone,
            cylinder,
            capsule,
            torus,
            thin_torus,
            sphere,
            boss_warden,
            boss_lancer,
            boss_harbinger,
            boss_citadel,
            boss_dreadnought,
            bolt_capsule,
            laser_cylinder,
            mini_shard,

            edges_octahedron,
            edges_tetrahedron,
            edges_star_poly,
            edges_cross_3d,
            edges_cube,
            edges_cone,
            edges_cylinder,
            edges_capsule,
            edges_torus,
            edges_boss_warden,
            edges_boss_lancer,
            edges_boss_harbinger,
            edges_boss_citadel,
            edges_boss_dreadnought,

            // Glowing solid bodies (HDR emissive for rich bloom while keeping facet contrast!)
            mat_player_core: body(&mut materials, Color::srgb(0.08, 0.42, 0.58), LinearRgba::rgb(0.15, 1.35, 2.0)),
            mat_dash_ghost: neon_alpha(&mut materials, Color::srgba(0.0, 0.9, 1.0, 0.4), LinearRgba::rgb(0.1, 3.8, 5.5)),

            mat_enemy_cube: body(&mut materials, Color::srgb(0.48, 0.08, 0.32), LinearRgba::rgb(1.45, 0.12, 0.90)),
            mat_enemy_dart: body(&mut materials, Color::srgb(0.54, 0.25, 0.05), LinearRgba::rgb(1.60, 0.62, 0.08)),
            mat_enemy_octa: body(&mut materials, Color::srgb(0.34, 0.10, 0.56), LinearRgba::rgb(0.95, 0.18, 1.75)),
            mat_enemy_tank: body(&mut materials, Color::srgb(0.50, 0.06, 0.14), LinearRgba::rgb(1.55, 0.10, 0.24)),
            mat_enemy_tank_ring: neon(&mut materials, Color::srgb(1.0, 0.45, 0.15), LinearRgba::rgb(8.5, 2.4, 0.4)),
            mat_enemy_splitter: body(&mut materials, Color::srgb(0.52, 0.40, 0.05), LinearRgba::rgb(1.60, 1.22, 0.08)),
            mat_enemy_shooter: body(&mut materials, Color::srgb(0.54, 0.14, 0.08), LinearRgba::rgb(1.60, 0.28, 0.10)),
            mat_boss_warden: body(&mut materials, Color::srgb(0.42, 0.08, 0.44), LinearRgba::rgb(1.45, 0.14, 1.30)),
            mat_boss_lancer: body(&mut materials, Color::srgb(0.54, 0.22, 0.05), LinearRgba::rgb(1.65, 0.58, 0.08)),
            mat_boss_harbinger: body(&mut materials, Color::srgb(0.28, 0.08, 0.56), LinearRgba::rgb(0.95, 0.20, 1.85)),
            mat_boss_harbinger_ring: neon(&mut materials, Color::srgb(0.55, 0.85, 1.0), LinearRgba::rgb(3.6, 5.2, 10.5)),
            mat_boss_citadel: body(&mut materials, Color::srgb(0.48, 0.05, 0.12), LinearRgba::rgb(1.65, 0.12, 0.26)),
            mat_boss_citadel_ring: neon(&mut materials, Color::srgb(1.0, 0.32, 0.18), LinearRgba::rgb(10.2, 1.8, 0.6)),
            mat_enemy_boss: body(&mut materials, Color::srgb(0.48, 0.05, 0.12), LinearRgba::rgb(1.75, 0.14, 0.35)),
            mat_enemy_boss_ring: neon(&mut materials, Color::srgb(1.0, 0.78, 0.15), LinearRgba::rgb(9.6, 6.4, 0.5)),
            mat_hit_flash: neon(&mut materials, Color::WHITE, LinearRgba::rgb(8.0, 8.0, 8.5)),

            // 3-tier Weapon Evolution Palettes:
            // [0] Standard (LV.1-4) = Electric Cyan
            // [1] Overdrive (LV.5-8) = Hyper Violet
            // [2] Apex (LV.9) = Blazing Solar Gold
            mat_proj_pulse: [
                neon(&mut materials, Color::srgb(0.20, 1.0, 1.0), LinearRgba::rgb(0.3, 4.8, 6.0)),
                neon(&mut materials, Color::srgb(0.88, 0.30, 1.0), LinearRgba::rgb(5.4, 0.9, 8.2)),
                neon(&mut materials, Color::srgb(1.0, 0.88, 0.25), LinearRgba::rgb(8.5, 6.2, 0.9)),
            ],
            mat_proj_orbit: [
                body(&mut materials, Color::srgb(0.08, 0.42, 0.58), LinearRgba::rgb(0.15, 1.35, 2.0)),
                body(&mut materials, Color::srgb(0.36, 0.10, 0.58), LinearRgba::rgb(1.45, 0.22, 2.55)),
                body(&mut materials, Color::srgb(0.56, 0.40, 0.08), LinearRgba::rgb(2.65, 1.80, 0.24)),
            ],
            mat_proj_nova: [
                neon_alpha(&mut materials, Color::srgba(0.20, 0.90, 1.0, 0.72), LinearRgba::rgb(0.4, 4.2, 6.2)),
                neon_alpha(&mut materials, Color::srgba(0.86, 0.28, 1.0, 0.78), LinearRgba::rgb(5.0, 0.9, 8.0)),
                neon_alpha(&mut materials, Color::srgba(1.0, 0.86, 0.22, 0.84), LinearRgba::rgb(8.4, 5.8, 0.8)),
            ],
            mat_proj_shard: [
                body(&mut materials, Color::srgb(0.08, 0.42, 0.58), LinearRgba::rgb(0.15, 1.35, 2.0)),
                body(&mut materials, Color::srgb(0.38, 0.10, 0.60), LinearRgba::rgb(1.55, 0.24, 2.65)),
                body(&mut materials, Color::srgb(0.58, 0.42, 0.08), LinearRgba::rgb(2.85, 1.95, 0.25)),
            ],
            mat_proj_laser: [
                neon_alpha(&mut materials, Color::srgba(0.25, 0.95, 1.0, 0.85), LinearRgba::rgb(0.5, 5.2, 7.5)),
                neon_alpha(&mut materials, Color::srgba(0.88, 0.30, 1.0, 0.88), LinearRgba::rgb(5.6, 1.1, 8.8)),
                neon_alpha(&mut materials, Color::srgba(1.0, 0.84, 0.22, 0.92), LinearRgba::rgb(9.0, 6.2, 0.9)),
            ],
            mat_proj_laser_core: neon_alpha(
                &mut materials,
                Color::srgba(1.0, 0.98, 0.95, 0.95),
                LinearRgba::rgb(9.5, 9.2, 10.5),
            ),
            mat_proj_enemy: neon(&mut materials, Color::srgb(1.0, 0.3, 0.1), LinearRgba::rgb(5.8, 0.9, 0.15)),

            mat_xp_orb: body(&mut materials, Color::srgb(0.06, 0.45, 0.20), LinearRgba::rgb(0.04, 0.32, 0.10)),
            mat_pickup_health: body(&mut materials, Color::srgb(0.06, 0.45, 0.18), LinearRgba::rgb(0.02, 0.22, 0.08)),
            mat_pickup_magnet: body(&mut materials, Color::srgb(0.08, 0.24, 0.50), LinearRgba::rgb(0.04, 0.12, 0.28)),
            mat_pickup_bomb: body(&mut materials, Color::srgb(0.46, 0.10, 0.44), LinearRgba::rgb(0.22, 0.04, 0.20)),

            // Crisp HDR Glowing Edge Materials
            mat_edge_player: neon(&mut materials, Color::srgb(0.25, 1.0, 1.0), LinearRgba::rgb(0.8, 9.6, 13.0)),
            mat_edge_cube: neon(&mut materials, Color::srgb(1.0, 0.25, 0.78), LinearRgba::rgb(10.4, 0.8, 6.4)),
            mat_edge_dart: neon(&mut materials, Color::srgb(1.0, 0.65, 0.15), LinearRgba::rgb(11.0, 4.4, 0.5)),
            mat_edge_octa: neon(&mut materials, Color::srgb(0.78, 0.32, 1.0), LinearRgba::rgb(6.8, 1.2, 12.4)),
            mat_edge_tank: neon(&mut materials, Color::srgb(1.0, 0.22, 0.32), LinearRgba::rgb(11.6, 0.7, 1.3)),
            mat_edge_splitter: neon(&mut materials, Color::srgb(1.0, 0.90, 0.22), LinearRgba::rgb(11.4, 9.2, 0.8)),
            mat_edge_shooter: neon(&mut materials, Color::srgb(1.0, 0.38, 0.18), LinearRgba::rgb(11.2, 1.9, 0.5)),
            mat_edge_boss_warden: neon(&mut materials, Color::srgb(1.0, 0.30, 0.86), LinearRgba::rgb(10.8, 1.2, 7.6)),
            mat_edge_boss_lancer: neon(&mut materials, Color::srgb(1.0, 0.62, 0.16), LinearRgba::rgb(11.8, 4.6, 0.6)),
            mat_edge_boss_harbinger: neon(&mut materials, Color::srgb(0.76, 0.38, 1.0), LinearRgba::rgb(7.2, 1.8, 12.6)),
            mat_edge_boss_citadel: neon(&mut materials, Color::srgb(1.0, 0.24, 0.36), LinearRgba::rgb(12.2, 0.9, 1.8)),
            mat_edge_boss: neon(&mut materials, Color::srgb(1.0, 0.82, 0.22), LinearRgba::rgb(12.4, 6.8, 0.7)),
            mat_edge_orbit: [
                neon(&mut materials, Color::srgb(0.25, 1.0, 1.0), LinearRgba::rgb(0.4, 5.2, 6.8)),
                neon(&mut materials, Color::srgb(0.92, 0.38, 1.0), LinearRgba::rgb(7.2, 1.4, 11.0)),
                neon(&mut materials, Color::srgb(1.0, 0.90, 0.30), LinearRgba::rgb(11.5, 8.2, 1.2)),
            ],
            mat_edge_shard: [
                neon(&mut materials, Color::srgb(0.25, 1.0, 1.0), LinearRgba::rgb(0.4, 5.2, 6.8)),
                neon(&mut materials, Color::srgb(0.92, 0.38, 1.0), LinearRgba::rgb(7.2, 1.4, 11.0)),
                neon(&mut materials, Color::srgb(1.0, 0.90, 0.30), LinearRgba::rgb(11.5, 8.2, 1.2)),
            ],
            mat_edge_xp_orb: neon(&mut materials, Color::srgb(0.20, 1.0, 0.48), LinearRgba::rgb(0.28, 4.8, 1.6)),
            mat_edge_health: neon(&mut materials, Color::srgb(0.25, 1.0, 0.5), LinearRgba::rgb(0.4, 5.4, 1.5)),
            mat_edge_magnet: neon(&mut materials, Color::srgb(0.3, 0.68, 1.0), LinearRgba::rgb(0.5, 2.6, 6.2)),
            mat_edge_bomb: neon(&mut materials, Color::srgb(1.0, 0.35, 0.95), LinearRgba::rgb(6.0, 0.9, 5.2)),

            // Main Menu Hero dark faces (#07041A / #0C0730) + electric #22F0FF glowing edges
            mat_menu_ship_body: body(
                &mut materials,
                Color::srgb(0.047, 0.027, 0.188),
                LinearRgba::rgb(0.015, 0.020, 0.095),
            ),
            mat_menu_ship_edge: neon(
                &mut materials,
                Color::srgb(0.133, 0.941, 1.0),
                LinearRgba::rgb(0.45, 5.8, 7.2),
            ),

            mat_particles,
        }
    }
}

/// Helper to build a flat-shaded 3D mesh from triangles so every facet catches crisp directional light.
fn flat_mesh_from_tris(tris: &[[Vec3; 3]]) -> Mesh {
    let mut positions = Vec::with_capacity(tris.len() * 3);
    let mut normals = Vec::with_capacity(tris.len() * 3);
    let mut uvs = Vec::with_capacity(tris.len() * 3);
    let mut indices = Vec::with_capacity(tris.len() * 3);

    for (i, tri) in tris.iter().enumerate() {
        let normal = (tri[1] - tri[0]).cross(tri[2] - tri[0]).normalize_or_zero();
        for (j, &v) in tri.iter().enumerate() {
            positions.push([v.x, v.y, v.z]);
            normals.push([normal.x, normal.y, normal.z]);
            uvs.push(match j {
                0 => [0.0, 0.0],
                1 => [1.0, 0.0],
                _ => [0.5, 1.0],
            });
            indices.push((i * 3 + j) as u32);
        }
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Automatically extracts sharp geometric edges from any TriangleList mesh and turns them
/// into crisp 3D neon wireframe tubes.
fn build_edges_from_mesh(mesh: &Mesh, tube_radius: f32, min_angle_deg: f32) -> Mesh {
    let Some(VertexAttributeValues::Float32x3(pos_attr)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
        return flat_mesh_from_tris(&[]);
    };
    let positions: Vec<Vec3> = pos_attr.iter().map(|&p| Vec3::from_array(p)).collect();

    let tri_indices: Vec<[usize; 3]> = match mesh.indices() {
        Some(Indices::U32(idx)) => idx
            .chunks_exact(3)
            .map(|c| [c[0] as usize, c[1] as usize, c[2] as usize])
            .collect(),
        Some(Indices::U16(idx)) => idx
            .chunks_exact(3)
            .map(|c| [c[0] as usize, c[1] as usize, c[2] as usize])
            .collect(),
        None => (0..positions.len() / 3)
            .map(|i| [i * 3, i * 3 + 1, i * 3 + 2])
            .collect(),
    };

    let quant = |v: Vec3| -> (i32, i32, i32) {
        (
            (v.x * 1000.0).round() as i32,
            (v.y * 1000.0).round() as i32,
            (v.z * 1000.0).round() as i32,
        )
    };

    let mut edge_map: HashMap<((i32, i32, i32), (i32, i32, i32)), (Vec3, Vec3, Vec<Vec3>)> =
        HashMap::new();

    for [i0, i1, i2] in tri_indices {
        let p0 = positions[i0];
        let p1 = positions[i1];
        let p2 = positions[i2];
        let normal = (p1 - p0).cross(p2 - p0).normalize_or_zero();
        if normal.length_squared() < 0.01 {
            continue;
        }
        for (a, b) in [(p0, p1), (p1, p2), (p2, p0)] {
            let qa = quant(a);
            let qb = quant(b);
            let key = if qa <= qb { (qa, qb) } else { (qb, qa) };
            let entry = edge_map.entry(key).or_insert_with(|| (a, b, Vec::new()));
            entry.2.push(normal);
        }
    }

    let cos_thresh = min_angle_deg.to_radians().cos();
    let mut sharp_edges = Vec::new();
    for (_, (a, b, normals)) in edge_map {
        let is_sharp = if normals.len() <= 1 {
            true
        } else {
            let mut found = false;
            'outer: for i in 0..normals.len() {
                for j in (i + 1)..normals.len() {
                    if normals[i].dot(normals[j]) < cos_thresh {
                        found = true;
                        break 'outer;
                    }
                }
            }
            found
        };
        if is_sharp {
            sharp_edges.push((a, b));
        }
    }

    build_edge_tubes(&sharp_edges, tube_radius)
}

/// Converts a list of 3D edge segments into a single solid TriangleList mesh of thin 4-sided neon bars.
fn build_edge_tubes(edges: &[(Vec3, Vec3)], radius: f32) -> Mesh {
    let mut tris = Vec::with_capacity(edges.len() * 8);
    for &(a, b) in edges {
        let delta = b - a;
        let len = delta.length();
        if len < 1e-4 {
            continue;
        }
        let d = delta / len;
        let ref_up = if d.y.abs() < 0.9 { Vec3::Y } else { Vec3::X };
        let u = d.cross(ref_up).normalize() * radius;
        let v = d.cross(u).normalize() * radius;

        // Slight extension at corners so adjacent tubes join seamlessly
        let a0 = a - d * (radius * 0.55);
        let b0 = b + d * (radius * 0.55);

        let ring_a = [a0 + u, a0 + v, a0 - u, a0 - v];
        let ring_b = [b0 + u, b0 + v, b0 - u, b0 - v];

        for i in 0..4 {
            let next = (i + 1) % 4;
            tris.push([ring_a[i], ring_b[i], ring_b[next]]);
            tris.push([ring_a[i], ring_b[next], ring_a[next]]);
        }
    }
    flat_mesh_from_tris(&tris)
}

fn build_cone_edges(radius: f32, height: f32, segs: usize, ribs: usize, tube_r: f32) -> Mesh {
    let mut edges = Vec::new();
    let apex = Vec3::new(0.0, height * 0.5, 0.0);
    let base_y = -height * 0.5;
    let ring: Vec<Vec3> = (0..segs)
        .map(|i| {
            let a = (i as f32 / segs as f32) * TAU;
            Vec3::new(a.cos() * radius, base_y, a.sin() * radius)
        })
        .collect();
    for i in 0..segs {
        edges.push((ring[i], ring[(i + 1) % segs]));
    }
    for i in 0..ribs {
        let a = (i as f32 / ribs as f32) * TAU;
        let p = Vec3::new(a.cos() * radius, base_y, a.sin() * radius);
        edges.push((apex, p));
    }
    build_edge_tubes(&edges, tube_r)
}

fn build_cylinder_edges(radius: f32, height: f32, segs: usize, ribs: usize, tube_r: f32) -> Mesh {
    let mut edges = Vec::new();
    let hy = height * 0.5;
    for i in 0..segs {
        let a0 = (i as f32 / segs as f32) * TAU;
        let a1 = ((i + 1) as f32 / segs as f32) * TAU;
        edges.push((
            Vec3::new(a0.cos() * radius, hy, a0.sin() * radius),
            Vec3::new(a1.cos() * radius, hy, a1.sin() * radius),
        ));
        edges.push((
            Vec3::new(a0.cos() * radius, -hy, a0.sin() * radius),
            Vec3::new(a1.cos() * radius, -hy, a1.sin() * radius),
        ));
    }
    for i in 0..ribs {
        let a = (i as f32 / ribs as f32) * TAU;
        edges.push((
            Vec3::new(a.cos() * radius, -hy, a.sin() * radius),
            Vec3::new(a.cos() * radius, hy, a.sin() * radius),
        ));
    }
    build_edge_tubes(&edges, tube_r)
}

fn build_capsule_edges(radius: f32, half_len: f32, tube_r: f32) -> Mesh {
    let mut edges = Vec::new();
    let ring_segs = 12usize;
    for &y in &[-half_len, half_len] {
        for i in 0..ring_segs {
            let a0 = (i as f32 / ring_segs as f32) * TAU;
            let a1 = ((i + 1) as f32 / ring_segs as f32) * TAU;
            edges.push((
                Vec3::new(a0.cos() * radius, y, a0.sin() * radius),
                Vec3::new(a1.cos() * radius, y, a1.sin() * radius),
            ));
        }
    }
    // 4 meridian ribs including hemisphere caps
    let cap_steps = 5usize;
    for m in 0..4 {
        let phi = (m as f32 / 4.0) * TAU;
        let dir = Vec3::new(phi.cos(), 0.0, phi.sin());
        edges.push((
            dir * radius + Vec3::new(0.0, -half_len, 0.0),
            dir * radius + Vec3::new(0.0, half_len, 0.0),
        ));
        for sign in [-1.0_f32, 1.0] {
            for s in 0..cap_steps {
                let t0 = (s as f32 / cap_steps as f32) * std::f32::consts::FRAC_PI_2;
                let t1 = ((s + 1) as f32 / cap_steps as f32) * std::f32::consts::FRAC_PI_2;
                let p0 = dir * (t0.cos() * radius) + Vec3::new(0.0, sign * (half_len + t0.sin() * radius), 0.0);
                let p1 = dir * (t1.cos() * radius) + Vec3::new(0.0, sign * (half_len + t1.sin() * radius), 0.0);
                edges.push((p0, p1));
            }
        }
    }
    build_edge_tubes(&edges, tube_r)
}

fn build_torus_edges(inner_r: f32, outer_r: f32, tube_r: f32) -> Mesh {
    let minor = (outer_r - inner_r) * 0.5;
    let major = outer_r - minor;
    let mut edges = Vec::new();
    let maj_segs = 18usize;
    let min_segs = 8usize;

    // 4 longitudinal loops (outer, inner, top, bottom)
    for &theta in &[0.0_f32, std::f32::consts::FRAC_PI_2, std::f32::consts::PI, 3.0 * std::f32::consts::FRAC_PI_2] {
        let r = major + minor * theta.cos();
        let y = minor * theta.sin();
        for i in 0..maj_segs {
            let a0 = (i as f32 / maj_segs as f32) * TAU;
            let a1 = ((i + 1) as f32 / maj_segs as f32) * TAU;
            edges.push((
                Vec3::new(a0.cos() * r, y, a0.sin() * r),
                Vec3::new(a1.cos() * r, y, a1.sin() * r),
            ));
        }
    }
    // 9 cross-section rings around the torus
    for i in 0..9 {
        let phi = (i as f32 / 9.0) * TAU;
        let radial = Vec3::new(phi.cos(), 0.0, phi.sin());
        for j in 0..min_segs {
            let t0 = (j as f32 / min_segs as f32) * TAU;
            let t1 = ((j + 1) as f32 / min_segs as f32) * TAU;
            let p0 = radial * (major + minor * t0.cos()) + Vec3::Y * (minor * t0.sin());
            let p1 = radial * (major + minor * t1.cos()) + Vec3::Y * (minor * t1.sin());
            edges.push((p0, p1));
        }
    }
    build_edge_tubes(&edges, tube_r)
}

/// Sleek elongated 4-sided 3D pyramid pointing forward along -Z for the player ship.
fn build_elongated_pyramid(half_w: f32, half_h: f32, tip_z: f32, base_z: f32) -> Mesh {
    let tip = Vec3::new(0.0, 0.0, -tip_z);
    let tr = Vec3::new(half_w, half_h, base_z);
    let tl = Vec3::new(-half_w, half_h, base_z);
    let bl = Vec3::new(-half_w, -half_h, base_z);
    let br = Vec3::new(half_w, -half_h, base_z);

    let tris = [
        // Top facet (+Y)
        [tip, tl, tr],
        // Left facet (-X)
        [tip, bl, tl],
        // Bottom facet (-Y)
        [tip, br, bl],
        // Right facet (+X)
        [tip, tr, br],
        // Rear square base (+Z)
        [tl, bl, br],
        [tl, br, tr],
    ];
    flat_mesh_from_tris(&tris)
}

// ===========================================================================
// COMPLEX 3D PLAYER HULL BUILDERS (all pointing forward along -Z)
// ===========================================================================

fn push_tri_outward(tris: &mut Vec<[Vec3; 3]>, a: Vec3, b: Vec3, c: Vec3, interior: Vec3) {
    let n = (b - a).cross(c - a);
    if n.dot(a - interior) < 0.0 {
        tris.push([a, c, b]);
    } else {
        tris.push([a, b, c]);
    }
}

fn z_ring(n: usize, r_even: f32, r_odd: f32, z: f32, angle_offset: f32) -> Vec<Vec3> {
    (0..n)
        .map(|i| {
            let a = (i as f32 / n as f32) * TAU + angle_offset;
            let r = if i % 2 == 0 { r_even } else { r_odd };
            Vec3::new(a.cos() * r, a.sin() * r, z)
        })
        .collect()
}

fn add_front_cone(tris: &mut Vec<[Vec3; 3]>, apex: Vec3, ring: &[Vec3]) {
    let n = ring.len();
    for i in 0..n {
        let next = (i + 1) % n;
        tris.push([apex, ring[next], ring[i]]);
    }
}

fn add_rear_cone(tris: &mut Vec<[Vec3; 3]>, apex: Vec3, ring: &[Vec3]) {
    let n = ring.len();
    for i in 0..n {
        let next = (i + 1) % n;
        tris.push([apex, ring[i], ring[next]]);
    }
}

fn add_ring_strip(tris: &mut Vec<[Vec3; 3]>, front: &[Vec3], back: &[Vec3]) {
    let n = front.len();
    for i in 0..n {
        let next = (i + 1) % n;
        tris.push([front[i], front[next], back[next]]);
        tris.push([front[i], back[next], back[i]]);
    }
}

/// Adds a closed 5-vertex 3D beveled fin / winglet / barb rotated around Z by `angle`.
fn add_radial_blade(
    tris: &mut Vec<[Vec3; 3]>,
    angle: f32,
    p_front: (f32, f32),
    p_tip: (f32, f32),
    p_back: (f32, f32),
    p_ridge: (f32, f32),
    half_thick: f32,
) {
    let radial = Vec3::new(angle.cos(), angle.sin(), 0.0);
    let tangent = Vec3::new(-angle.sin(), angle.cos(), 0.0);
    let to_world = |(r, z): (f32, f32), t: f32| radial * r + tangent * t + Vec3::Z * z;

    let vf = to_world(p_front, 0.0);
    let vt = to_world(p_tip, 0.0);
    let vb = to_world(p_back, 0.0);
    let rp = to_world(p_ridge, half_thick);
    let rn = to_world(p_ridge, -half_thick);
    let center = (vf + vt + vb + rp + rn) * 0.2;

    push_tri_outward(tris, vf, vt, rp, center);
    push_tri_outward(tris, vt, vb, rp, center);
    push_tri_outward(tris, vb, vf, rp, center);

    push_tri_outward(tris, vf, rn, vt, center);
    push_tri_outward(tris, vt, rn, vb, center);
    push_tri_outward(tris, vb, rn, vf, center);
}

/// #1 Swept-Fin Cross Dart: sleek 4-sided bipyramid core + 4 cruciform swept delta fins.
fn build_cross_dart() -> Mesh {
    let mut tris = Vec::new();
    let waist = z_ring(4, 0.42, 0.42, 0.24, FRAC_PI_4);
    add_front_cone(&mut tris, Vec3::new(0.0, 0.0, -1.48), &waist);
    add_rear_cone(&mut tris, Vec3::new(0.0, 0.0, 0.86), &waist);

    for i in 0..4 {
        let a = (i as f32) * FRAC_PI_2;
        add_radial_blade(
            &mut tris,
            a,
            (0.18, -0.44),
            (1.08, 0.82),
            (0.20, 0.62),
            (0.46, 0.34),
            0.11,
        );
    }
    flat_mesh_from_tris(&tris)
}

/// #2 Faceted Bipyramid Lance: cut-gem double-tapered monolithic spear with octagonal beveled waist.
fn build_bipyramid_lance() -> Mesh {
    let mut tris = Vec::new();
    let ring1 = z_ring(8, 0.52, 0.43, -0.22, 0.0);
    let ring2 = z_ring(8, 0.64, 0.50, 0.26, 0.0);
    let ring3 = z_ring(8, 0.34, 0.28, 0.62, 0.0);

    add_front_cone(&mut tris, Vec3::new(0.0, 0.0, -1.52), &ring1);
    add_ring_strip(&mut tris, &ring1, &ring2);
    add_ring_strip(&mut tris, &ring2, &ring3);
    add_rear_cone(&mut tris, Vec3::new(0.0, 0.0, 0.96), &ring3);

    flat_mesh_from_tris(&tris)
}

/// #3 Floating-Winglet Pyramid: faceted pyramid core flanked by 4 detached hovering winglet shards.
fn build_winglet_pyramid() -> Mesh {
    let mut tris = Vec::new();
    let waist = z_ring(4, 0.46, 0.46, 0.28, FRAC_PI_4);
    add_front_cone(&mut tris, Vec3::new(0.0, 0.0, -1.46), &waist);
    add_rear_cone(&mut tris, Vec3::new(0.0, 0.0, 0.82), &waist);

    for i in 0..4 {
        let a = (i as f32) * FRAC_PI_2 + FRAC_PI_4;
        add_radial_blade(
            &mut tris,
            a,
            (0.64, -0.18),
            (1.10, 0.78),
            (0.60, 0.56),
            (0.78, 0.38),
            0.11,
        );
    }
    flat_mesh_from_tris(&tris)
}

/// #4 V-Notched Delta Arrowhead: wide-swept vector interceptor with rear V-notch & floating engine crystal.
fn build_delta_arrowhead() -> Mesh {
    let mut tris = Vec::new();
    let nose = Vec3::new(0.0, 0.0, -1.46);
    let spine_t = Vec3::new(0.0, 0.34, 0.02);
    let notch = Vec3::new(0.0, 0.0, 0.26);
    let sh_t = Vec3::new(0.52, 0.16, 0.22);
    let tip = Vec3::new(1.18, 0.0, 0.86);
    let inner = Vec3::new(0.44, 0.0, 0.54);

    let upper_right = [
        [nose, spine_t, sh_t],
        [nose, sh_t, tip],
        [spine_t, notch, sh_t],
        [sh_t, notch, inner],
        [sh_t, inner, tip],
    ];

    let flip_y = |v: Vec3| Vec3::new(v.x, -v.y, v.z);
    let flip_x = |v: Vec3| Vec3::new(-v.x, v.y, v.z);

    for [a, b, c] in upper_right {
        // Upper right
        tris.push([a, b, c]);
        // Lower right
        tris.push([flip_y(a), flip_y(c), flip_y(b)]);
        // Upper left
        tris.push([flip_x(a), flip_x(c), flip_x(b)]);
        // Lower left
        tris.push([flip_x(flip_y(a)), flip_x(flip_y(b)), flip_x(flip_y(c))]);
    }

    // Floating mini diamond engine core inside the V-notch
    let c = Vec3::new(0.0, 0.0, 0.78);
    let cr = 0.21;
    let ring = [
        c + Vec3::new(cr, 0.0, 0.0),
        c + Vec3::new(0.0, cr, 0.0),
        c + Vec3::new(-cr, 0.0, 0.0),
        c + Vec3::new(0.0, -cr, 0.0),
    ];
    add_front_cone(&mut tris, c + Vec3::new(0.0, 0.0, -0.26), &ring);
    add_rear_cone(&mut tris, c + Vec3::new(0.0, 0.0, 0.28), &ring);

    flat_mesh_from_tris(&tris)
}

/// #5 Tri-Wing Stealth Prism: 3-fold razor needle core with 3 swept notched stealth wings.
fn build_tri_wing_prism() -> Mesh {
    let mut tris = Vec::new();
    let waist = z_ring(3, 0.42, 0.42, 0.30, FRAC_PI_2);
    add_front_cone(&mut tris, Vec3::new(0.0, 0.0, -1.52), &waist);
    add_rear_cone(&mut tris, Vec3::new(0.0, 0.0, 0.86), &waist);

    for i in 0..3 {
        let a = (i as f32 / 3.0) * TAU + FRAC_PI_2;
        add_radial_blade(
            &mut tris,
            a,
            (0.18, -0.52),
            (1.12, 0.86),
            (0.20, 0.54),
            (0.50, 0.32),
            0.12,
        );
    }
    flat_mesh_from_tris(&tris)
}

/// #6 Haloed Crystal Spear: 6-sided faceted spear (paired with counter-spinning gyro halo ring).
fn build_haloed_spear() -> Mesh {
    let mut tris = Vec::new();
    let ring1 = z_ring(6, 0.48, 0.48, 0.08, 0.0);
    let ring2 = z_ring(6, 0.26, 0.26, 0.58, 0.0);

    add_front_cone(&mut tris, Vec3::new(0.0, 0.0, -1.50), &ring1);
    add_ring_strip(&mut tris, &ring1, &ring2);
    add_rear_cone(&mut tris, Vec3::new(0.0, 0.0, 0.92), &ring2);

    flat_mesh_from_tris(&tris)
}

/// Hexagonal glowing wireframe gyro-halo ring encircling the Haloed Crystal Spear.
fn build_hex_halo_mesh(radius: f32, tube_r: f32) -> Mesh {
    let n = 6usize;
    let pts: Vec<Vec3> = (0..n)
        .map(|i| {
            let a = (i as f32 / n as f32) * TAU;
            Vec3::new(a.cos() * radius, a.sin() * radius, 0.0)
        })
        .collect();
    let mut edges = Vec::with_capacity(n + 3);
    for i in 0..n {
        edges.push((pts[i], pts[(i + 1) % n]));
    }
    // Small outer crystal accent ticks on alternating vertices
    for i in (0..n).step_by(2) {
        let dir = pts[i].normalize();
        edges.push((pts[i], pts[i] + dir * 0.16));
    }
    build_edge_tubes(&edges, tube_r)
}

/// #7 Barbed Crystal Harpoon: 6-sided crystal javelin armed with 4 backward-swept geometric barbs.
fn build_barbed_harpoon() -> Mesh {
    let mut tris = Vec::new();
    let crown = z_ring(6, 0.44, 0.44, -0.26, 0.0);
    let waist = z_ring(6, 0.28, 0.28, 0.26, 0.0);
    let flare = z_ring(6, 0.36, 0.36, 0.62, 0.0);

    add_front_cone(&mut tris, Vec3::new(0.0, 0.0, -1.56), &crown);
    add_ring_strip(&mut tris, &crown, &waist);
    add_ring_strip(&mut tris, &waist, &flare);
    add_rear_cone(&mut tris, Vec3::new(0.0, 0.0, 0.96), &flare);

    for i in 0..4 {
        let a = (i as f32) * FRAC_PI_2 + FRAC_PI_4;
        add_radial_blade(
            &mut tris,
            a,
            (0.26, -0.44),
            (0.98, 0.56),
            (0.22, 0.18),
            (0.52, 0.08),
            0.11,
        );
    }
    flat_mesh_from_tris(&tris)
}

/// Crisp 8-face 3D Octahedron / Diamond.
fn build_octahedron(r: f32, h: f32) -> Mesh {
    let top = Vec3::new(0.0, h, 0.0);
    let bot = Vec3::new(0.0, -h, 0.0);
    let px = Vec3::new(r, 0.0, 0.0);
    let nx = Vec3::new(-r, 0.0, 0.0);
    let pz = Vec3::new(0.0, 0.0, r);
    let nz = Vec3::new(0.0, 0.0, -r);

    let tris = [
        [top, pz, px],
        [top, px, nz],
        [top, nz, nx],
        [top, nx, pz],
        [bot, px, pz],
        [bot, nz, px],
        [bot, nx, nz],
        [bot, pz, nx],
    ];
    flat_mesh_from_tris(&tris)
}

/// Crisp 4-face 3D Regular Tetrahedron.
fn build_tetrahedron(s: f32) -> Mesh {
    let v0 = Vec3::new(0.0, s, 0.0);
    let v1 = Vec3::new(s * 0.94, -s * 0.33, 0.0);
    let v2 = Vec3::new(-s * 0.47, -s * 0.33, s * 0.81);
    let v3 = Vec3::new(-s * 0.47, -s * 0.33, -s * 0.81);

    let tris = [
        [v0, v2, v1],
        [v0, v1, v3],
        [v0, v3, v2],
        [v1, v2, v3],
    ];
    flat_mesh_from_tris(&tris)
}

/// Dual-interlocking spiky 3D star (Stellated Octahedron / Merkaba) for Nova Bombs.
fn build_star_polyhedron(s: f32) -> Mesh {
    let mut tris = Vec::new();
    let t1 = [
        Vec3::new(0.0, s * 1.1, 0.0),
        Vec3::new(s * 0.94, -s * 0.38, 0.0),
        Vec3::new(-s * 0.47, -s * 0.38, s * 0.81),
        Vec3::new(-s * 0.47, -s * 0.38, -s * 0.81),
    ];
    tris.extend_from_slice(&[
        [t1[0], t1[2], t1[1]],
        [t1[0], t1[1], t1[3]],
        [t1[0], t1[3], t1[2]],
        [t1[1], t1[2], t1[3]],
    ]);
    let t2 = [
        Vec3::new(0.0, -s * 1.1, 0.0),
        Vec3::new(-s * 0.94, s * 0.38, 0.0),
        Vec3::new(s * 0.47, s * 0.38, -s * 0.81),
        Vec3::new(s * 0.47, s * 0.38, s * 0.81),
    ];
    tris.extend_from_slice(&[
        [t2[0], t2[1], t2[2]],
        [t2[0], t2[3], t2[1]],
        [t2[0], t2[2], t2[3]],
        [t2[1], t2[3], t2[2]],
    ]);
    flat_mesh_from_tris(&tris)
}

/// 3D Plus / Cross shape for Health Pickups.
fn build_3d_cross(arm_len: f32, thickness: f32) -> Mesh {
    let mut tris = Vec::new();
    let add_box = |tris: &mut Vec<[Vec3; 3]>, hx: f32, hy: f32, hz: f32| {
        let c = [
            Vec3::new(-hx, -hy, -hz),
            Vec3::new(hx, -hy, -hz),
            Vec3::new(hx, hy, -hz),
            Vec3::new(-hx, hy, -hz),
            Vec3::new(-hx, -hy, hz),
            Vec3::new(hx, -hy, hz),
            Vec3::new(hx, hy, hz),
            Vec3::new(-hx, hy, hz),
        ];
        let faces = [
            (4, 5, 6, 7),
            (1, 0, 3, 2),
            (5, 1, 2, 6),
            (0, 4, 7, 3),
            (7, 6, 2, 3),
            (0, 1, 5, 4),
        ];
        for (a, b, d, e) in faces {
            tris.push([c[a], c[b], c[d]]);
            tris.push([c[a], c[d], c[e]]);
        }
    };
    add_box(&mut tris, arm_len, thickness, thickness);
    add_box(&mut tris, thickness, thickness, arm_len);
    add_box(&mut tris, thickness, arm_len * 0.75, thickness);
    flat_mesh_from_tris(&tris)
}

// ===========================================================================
// 5-TIER PROGRESSIVE BOSS 3D MODELS
// ===========================================================================

fn y_ring(n: usize, r_even: f32, r_odd: f32, y: f32, angle_offset: f32) -> Vec<Vec3> {
    (0..n)
        .map(|i| {
            let a = (i as f32 / n as f32) * TAU + angle_offset;
            let r = if i % 2 == 0 { r_even } else { r_odd };
            Vec3::new(a.cos() * r, y, a.sin() * r)
        })
        .collect()
}

fn add_y_ring_strip(tris: &mut Vec<[Vec3; 3]>, top: &[Vec3], bot: &[Vec3], center: Vec3) {
    let n = top.len();
    for i in 0..n {
        let next = (i + 1) % n;
        push_tri_outward(tris, top[i], top[next], bot[next], center);
        push_tri_outward(tris, top[i], bot[next], bot[i], center);
    }
}

fn add_y_cap(tris: &mut Vec<[Vec3; 3]>, apex: Vec3, ring: &[Vec3], center: Vec3) {
    let n = ring.len();
    for i in 0..n {
        let next = (i + 1) % n;
        push_tri_outward(tris, apex, ring[i], ring[next], center);
    }
}

/// Tier I — WARDEN MONOLITH: heavy beveled armored cube-obelisk with 6 recessed bastion plates.
fn build_boss_warden() -> Mesh {
    let mut tris = Vec::new();
    let core = 0.62_f32;
    let out = 0.92_f32;
    let cap = 0.36_f32;

    let axes = [
        (Vec3::X, Vec3::Y, Vec3::Z),
        (Vec3::NEG_X, Vec3::Y, Vec3::NEG_Z),
        (Vec3::Y, Vec3::Z, Vec3::X),
        (Vec3::NEG_Y, Vec3::Z, Vec3::NEG_X),
        (Vec3::Z, Vec3::X, Vec3::Y),
        (Vec3::NEG_Z, Vec3::X, Vec3::NEG_Y),
    ];

    for (n, u, v) in axes {
        let inner = [
            n * core + u * core + v * core,
            n * core - u * core + v * core,
            n * core - u * core - v * core,
            n * core + u * core - v * core,
        ];
        let outer = [
            n * out + u * cap + v * cap,
            n * out - u * cap + v * cap,
            n * out - u * cap - v * cap,
            n * out + u * cap - v * cap,
        ];
        // Outer square face plate
        push_tri_outward(&mut tris, outer[0], outer[1], outer[2], Vec3::ZERO);
        push_tri_outward(&mut tris, outer[0], outer[2], outer[3], Vec3::ZERO);
        // 4 beveled armor slopes
        for i in 0..4 {
            let next = (i + 1) % 4;
            push_tri_outward(&mut tris, inner[i], inner[next], outer[next], Vec3::ZERO);
            push_tri_outward(&mut tris, inner[i], outer[next], outer[i], Vec3::ZERO);
        }
    }

    flat_mesh_from_tris(&tris)
}

/// Tier II — APEX LANCER: aggressive wide-swept twin-fang battle predator pointing forward along -Z.
fn build_boss_lancer() -> Mesh {
    let mut tris = Vec::new();
    let waist = z_ring(4, 0.50, 0.50, 0.14, FRAC_PI_4);
    add_front_cone(&mut tris, Vec3::new(0.0, 0.0, -1.48), &waist);
    add_rear_cone(&mut tris, Vec3::new(0.0, 0.0, 0.96), &waist);

    // Wide swept outer scythe wings (±X)
    for angle in [0.0_f32, std::f32::consts::PI] {
        add_radial_blade(
            &mut tris,
            angle,
            (0.24, -0.52),
            (1.32, 0.64),
            (0.24, 0.72),
            (0.62, 0.24),
            0.14,
        );
        // Forward-jutting predator shoulder fangs
        add_radial_blade(
            &mut tris,
            angle,
            (0.42, 0.10),
            (0.84, -0.78),
            (0.32, -0.45),
            (0.56, -0.24),
            0.10,
        );
    }

    // Sharp dorsal predator crest (+Y)
    add_radial_blade(
        &mut tris,
        FRAC_PI_2,
        (0.22, -0.55),
        (0.88, 0.52),
        (0.22, 0.78),
        (0.46, 0.24),
        0.11,
    );

    flat_mesh_from_tris(&tris)
}

/// Tier III — PRISM HARBINGER: tall fluted 8-sided crystal spire flanked by 4 floating obelisk shards.
fn build_boss_harbinger() -> Mesh {
    let mut tris = Vec::new();
    let r_upper = y_ring(8, 0.56, 0.44, 0.40, 0.0);
    let r_lower = y_ring(8, 0.74, 0.58, -0.18, 0.0);

    add_y_cap(&mut tris, Vec3::new(0.0, 1.38, 0.0), &r_upper, Vec3::ZERO);
    add_y_ring_strip(&mut tris, &r_upper, &r_lower, Vec3::ZERO);
    add_y_cap(&mut tris, Vec3::new(0.0, -1.16, 0.0), &r_lower, Vec3::ZERO);

    // 4 detached hovering crystal prism shards around the equator
    for i in 0..4 {
        let a = (i as f32) * FRAC_PI_2 + FRAC_PI_4;
        let sc = Vec3::new(a.cos() * 1.08, 0.08, a.sin() * 1.08);
        let ring: Vec<Vec3> = (0..4)
            .map(|j| {
                let b = (j as f32) * FRAC_PI_2 + a;
                sc + Vec3::new(b.cos() * 0.19, 0.0, b.sin() * 0.19)
            })
            .collect();
        add_y_cap(&mut tris, sc + Vec3::Y * 0.48, &ring, sc);
        add_y_cap(&mut tris, sc - Vec3::Y * 0.44, &ring, sc);
    }

    flat_mesh_from_tris(&tris)
}

/// Tier IV — CRUCIBLE CITADEL: massive flanged hexagonal siege fortress with 6 armored bastion fins.
fn build_boss_citadel() -> Mesh {
    let mut tris = Vec::new();
    let r_top = y_ring(6, 0.76, 0.76, 0.56, 0.0);
    let r_mid = y_ring(6, 0.56, 0.56, 0.0, 0.0);
    let r_bot = y_ring(6, 0.76, 0.76, -0.56, 0.0);

    add_y_cap(&mut tris, Vec3::new(0.0, 1.02, 0.0), &r_top, Vec3::ZERO);
    add_y_ring_strip(&mut tris, &r_top, &r_mid, Vec3::ZERO);
    add_y_ring_strip(&mut tris, &r_mid, &r_bot, Vec3::ZERO);
    add_y_cap(&mut tris, Vec3::new(0.0, -1.02, 0.0), &r_bot, Vec3::ZERO);

    // 6 heavy radial armored bastion buttresses
    for i in 0..6 {
        let a = (i as f32 / 6.0) * TAU;
        let rad = Vec3::new(a.cos(), 0.0, a.sin());
        let tan = Vec3::new(-a.sin(), 0.0, a.cos());
        let in_t = rad * 0.50 + Vec3::Y * 0.54;
        let in_b = rad * 0.50 - Vec3::Y * 0.54;
        let out_tip = rad * 1.22;
        let side_p = rad * 0.80 + tan * 0.16;
        let side_n = rad * 0.80 - tan * 0.16;
        let center = rad * 0.74;

        for (p1, p2, p3) in [
            (in_t, out_tip, side_p),
            (out_tip, in_b, side_p),
            (in_b, in_t, side_p),
            (in_t, side_n, out_tip),
            (out_tip, side_n, in_b),
            (in_b, side_n, in_t),
        ] {
            push_tri_outward(&mut tris, p1, p2, p3, center);
        }
    }

    flat_mesh_from_tris(&tris)
}

/// Tier V — OMEGA DREADNOUGHT: stellated celestial icosphere core pierced by 6 crown spikes.
fn build_boss_dreadnought(ico: &Mesh) -> Mesh {
    let mut tris = Vec::new();

    if let Some(VertexAttributeValues::Float32x3(pos_attr)) = ico.attribute(Mesh::ATTRIBUTE_POSITION) {
        let positions: Vec<Vec3> = pos_attr
            .iter()
            .map(|&p| Vec3::from_array(p) * 0.94)
            .collect();
        let tri_indices: Vec<[usize; 3]> = match ico.indices() {
            Some(Indices::U32(idx)) => idx
                .chunks_exact(3)
                .map(|c| [c[0] as usize, c[1] as usize, c[2] as usize])
                .collect(),
            Some(Indices::U16(idx)) => idx
                .chunks_exact(3)
                .map(|c| [c[0] as usize, c[1] as usize, c[2] as usize])
                .collect(),
            None => (0..positions.len() / 3)
                .map(|i| [i * 3, i * 3 + 1, i * 3 + 2])
                .collect(),
        };
        for [i0, i1, i2] in tri_indices {
            push_tri_outward(&mut tris, positions[i0], positions[i1], positions[i2], Vec3::ZERO);
        }
    }

    // 6 dramatic celestial crown spikes along ±X, ±Y, ±Z
    let spike_axes = [
        (Vec3::X, Vec3::Y, Vec3::Z),
        (Vec3::NEG_X, Vec3::Y, Vec3::NEG_Z),
        (Vec3::Y, Vec3::Z, Vec3::X),
        (Vec3::NEG_Y, Vec3::Z, Vec3::NEG_X),
        (Vec3::Z, Vec3::X, Vec3::Y),
        (Vec3::NEG_Z, Vec3::X, Vec3::NEG_Y),
    ];
    for (n, u, v) in spike_axes {
        let tip = n * 1.46;
        let base_c = n * 0.68;
        let bw = 0.34;
        let ring = [
            base_c + u * bw + v * bw,
            base_c - u * bw + v * bw,
            base_c - u * bw - v * bw,
            base_c + u * bw - v * bw,
        ];
        for i in 0..4 {
            let next = (i + 1) % 4;
            push_tri_outward(&mut tris, tip, ring[i], ring[next], base_c);
        }
    }

    flat_mesh_from_tris(&tris)
}
