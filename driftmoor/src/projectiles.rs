use crate::types::TilePos;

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
}
