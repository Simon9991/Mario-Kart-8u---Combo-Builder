pub mod performance;

pub const STAT_COUNT: usize = 13;

// variant order matches the stat columns of Performance.bin
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stat {
    Weight,
    Acceleration,
    OnRoadTraction,
    OffRoadTraction,
    MiniTurbo,
    GroundSpeed,
    WaterSpeed,
    AntiGravitySpeed,
    AirSpeed,
    GroundHandling,
    WaterHandling,
    AntiGravityHandling,
    AirHandling,
}

pub struct Part {
    pub name: &'static str,
    pub points: [u8; STAT_COUNT],
}

impl Part {
    pub fn points_for(&self, stat: Stat) -> u8 {
        self.points[stat as usize]
    }
}
