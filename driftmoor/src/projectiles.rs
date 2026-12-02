use crate::types::TilePos;
use macroquad::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectileKind {
    FrostStorm,
    CrimsonDrain,
    Arrow,
    GustBolt,
    FlameBolt,
    Dragonfire,
}

#[derive(Debug, Clone)]
pub struct Projectile {
    pub kind: ProjectileKind,
    pub start_pos: TilePos,
    pub end_pos: TilePos,
    pub progress: f32, // 0.0 -> 1.0
    pub speed: f32,    // progress per second
}

impl Projectile {
    pub fn new(kind: ProjectileKind, start_pos: TilePos, end_pos: TilePos) -> Self {
        Self {
            kind,
            start_pos,
            end_pos,
            progress: 0.0,
            speed: 3.4,
        }
    }

    pub fn update(&mut self, dt: f32) -> bool {
        self.progress += self.speed * dt;
        self.progress < 1.0
    }

    pub fn draw_3d(&self) {
        let a = vec3(
            self.start_pos.x as f32 + 0.5,
            1.05,
            self.start_pos.y as f32 + 0.5,
        );
        let b = vec3(
            self.end_pos.x as f32 + 0.5,
            0.95,
            self.end_pos.y as f32 + 0.5,
        );
        let arc_y = (self.progress * std::f32::consts::PI).sin() * 0.45;
        let pos = a.lerp(b, self.progress.clamp(0.0, 1.0)) + vec3(0.0, arc_y, 0.0);

        match self.kind {
            ProjectileKind::FrostStorm => {
                draw_cube(
                    pos,
                    vec3(0.45, 0.65, 0.45),
                    None,
                    Color::from_rgba(120, 220, 255, 210),
                );
                draw_cube_wires(pos, vec3(0.55, 0.75, 0.55), WHITE);
            }
            ProjectileKind::CrimsonDrain => {
                draw_sphere(pos, 0.24, None, Color::from_rgba(190, 15, 30, 235));
                draw_sphere(pos, 0.34, None, Color::from_rgba(255, 40, 60, 110));
            }
            ProjectileKind::Arrow => {
                draw_cube(
                    pos,
                    vec3(0.10, 0.10, 0.55),
                    None,
                    Color::from_rgba(165, 115, 60, 255),
                );
                draw_sphere(pos + vec3(0.0, 0.0, 0.25), 0.07, None, LIGHTGRAY);
            }
            ProjectileKind::GustBolt => {
                draw_sphere(pos, 0.18, None, Color::from_rgba(225, 240, 255, 235));
                draw_sphere(pos, 0.26, None, Color::from_rgba(160, 210, 255, 110));
            }
            ProjectileKind::FlameBolt => {
                draw_sphere(pos, 0.20, None, ORANGE);
                draw_sphere(pos, 0.28, None, Color::from_rgba(255, 65, 20, 130));
            }
            ProjectileKind::Dragonfire => {
                draw_sphere(pos, 0.28, None, RED);
                draw_sphere(pos, 0.38, None, Color::from_rgba(255, 140, 0, 150));
            }
        }
    }
}
