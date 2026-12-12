pub mod performance;

pub const STAT_COUNT: usize = 13;
pub const SLOT_COUNT: usize = 4;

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

impl Stat {
    pub fn name(self) -> &'static str {
        match self {
            Self::Weight => "Weight",
            Self::Acceleration => "Acceleration",
            Self::OnRoadTraction => "On-road traction",
            Self::OffRoadTraction => "Traction",
            Self::MiniTurbo => "Mini-turbo",
            Self::GroundSpeed => "Ground speed",
            Self::WaterSpeed => "Water speed",
            Self::AntiGravitySpeed => "Anti-gravity speed",
            Self::AirSpeed => "Air speed",
            Self::GroundHandling => "Ground handling",
            Self::WaterHandling => "Water handling",
            Self::AntiGravityHandling => "Anti-gravity handling",
            Self::AirHandling => "Air handling",
        }
    }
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    Driver,
    Body,
    Tire,
    Glider,
}

impl Slot {
    pub const ALL: [Self; SLOT_COUNT] = [Self::Driver, Self::Body, Self::Tire, Self::Glider];

    pub fn name(self) -> &'static str {
        match self {
            Self::Driver => "Driver",
            Self::Body => "Body",
            Self::Tire => "Tires",
            Self::Glider => "Glider",
        }
    }

    pub fn initial(self) -> &'static str {
        &self.name()[..1]
    }

    pub fn parts(self) -> &'static [Part] {
        match self {
            Self::Driver => &performance::DRIVERS,
            Self::Body => &performance::BODIES,
            Self::Tire => &performance::TIRES,
            Self::Glider => &performance::GLIDERS,
        }
    }

    // part indices sharing the exact same points, in order of first appearance
    pub fn stat_groups(self) -> Vec<Vec<usize>> {
        let parts = self.parts();
        let mut groups: Vec<Vec<usize>> = Vec::new();

        for (i, part) in parts.iter().enumerate() {
            match groups
                .iter_mut()
                .find(|group| parts[group[0]].points == part.points)
            {
                Some(group) => group.push(i),
                None => groups.push(vec![i]),
            }
        }

        groups
    }
}
