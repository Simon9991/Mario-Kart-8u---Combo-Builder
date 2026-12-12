use super::measure::Measure;
use crate::{
    combo::Combo,
    data::{
        Stat,
        performance::{
            ACCELERATION_LEVELS, AIR_HANDLING_LEVELS, AIR_SPEED_LEVELS,
            ANTI_GRAVITY_HANDLING_LEVELS, ANTI_GRAVITY_SPEED_LEVELS, GROUND_HANDLING_LEVELS,
            GROUND_SPEED_LEVELS, MINI_TURBO_LEVELS, OFF_ROAD_TRACTION_LEVELS,
            ON_ROAD_TRACTION_LEVELS, WATER_HANDLING_LEVELS, WATER_SPEED_LEVELS, WEIGHT_LEVELS,
        },
    },
    theme,
};

pub const TABLE_COUNT: usize = 7;

const TERRAIN_NAMES: [&str; 3] = ["Dirt", "Sand", "Ice"];
const DEPTH_COUNT: usize = 3;
const SLIP_OFFSET: usize = TERRAIN_NAMES.len() * DEPTH_COUNT;
const OFF_ROAD_COLUMNS: [&str; 6] = [
    "Speed L", "Speed M", "Speed H", "Slip L", "Slip M", "Slip H",
];

pub enum RowContent {
    Header(&'static [&'static str]),
    Measures(Vec<Measure>),
}

pub struct RealValueRow {
    pub label: &'static str,
    pub content: RowContent,
}

impl RealValueRow {
    fn new(label: &'static str, measures: Vec<Measure>) -> Self {
        Self {
            label,
            content: RowContent::Measures(measures),
        }
    }

    fn header(columns: &'static [&'static str]) -> Self {
        Self {
            label: "",
            content: RowContent::Header(columns),
        }
    }

    fn coin_speeds(label: &'static str, level: [f32; 2]) -> Self {
        let [no_coins, ten_coins] = level;

        Self::new(
            label,
            vec![Measure::fixed(no_coins, 2), Measure::fixed(ten_coins, 2)],
        )
    }

    fn steering(label: &'static str, level: [f32; 3]) -> Self {
        let [steer, drift, auto_drift_charge] = level;

        Self::new(
            label,
            vec![
                Measure::fixed(steer, 4),
                Measure::fixed(drift, 4),
                Measure::fixed(auto_drift_charge, 1),
            ],
        )
    }

    fn off_road(terrain: usize, level: &[f32]) -> Self {
        let speeds = &level[terrain * DEPTH_COUNT..][..DEPTH_COUNT];
        let slips = &level[SLIP_OFFSET + terrain * DEPTH_COUNT..][..DEPTH_COUNT];

        Self::new(
            TERRAIN_NAMES[terrain],
            speeds
                .iter()
                .chain(slips)
                .map(|value| Measure::fixed(*value, 3))
                .collect(),
        )
    }

    pub fn is_header(&self) -> bool {
        matches!(self.content, RowContent::Header(_))
    }

    pub fn texts(&self) -> Vec<String> {
        match &self.content {
            RowContent::Header(columns) => {
                columns.iter().map(|column| column.to_string()).collect()
            }
            RowContent::Measures(measures) => measures.iter().map(Measure::text).collect(),
        }
    }

    fn measures(&self) -> &[Measure] {
        match &self.content {
            RowContent::Header(_) => &[],
            RowContent::Measures(measures) => measures,
        }
    }

    fn cell_count(&self) -> usize {
        match &self.content {
            RowContent::Header(columns) => columns.len(),
            RowContent::Measures(measures) => measures.len(),
        }
    }
}

pub struct RealValueTable {
    pub title: &'static str,
    pub color: u32,
    pub columns: &'static [&'static str],
    pub rows: Vec<RealValueRow>,
    pub is_compact: bool,
}

impl RealValueTable {
    // column meanings follow the game's parameter names, listed in the README
    pub fn all(combo: &Combo) -> [Self; TABLE_COUNT] {
        [
            Self::speed(combo),
            Self::handling(combo),
            Self::acceleration(combo),
            Self::mini_turbo(combo),
            Self::weight(combo),
            Self::on_road_traction(combo),
            Self::off_road_traction(combo),
        ]
    }

    pub fn column_count(&self) -> usize {
        self.rows
            .iter()
            .map(RealValueRow::cell_count)
            .chain([self.columns.len()])
            .max()
            .unwrap_or(0)
    }

    fn measures(&self) -> impl Iterator<Item = Measure> {
        self.rows
            .iter()
            .flat_map(|row| row.measures().iter().copied())
    }

    fn speed(combo: &Combo) -> Self {
        let ground = GROUND_SPEED_LEVELS[combo.level_index(Stat::GroundSpeed)];
        let water = WATER_SPEED_LEVELS[combo.level_index(Stat::WaterSpeed)];
        let anti_gravity = ANTI_GRAVITY_SPEED_LEVELS[combo.level_index(Stat::AntiGravitySpeed)];
        let [gliding] = AIR_SPEED_LEVELS[combo.level_index(Stat::AirSpeed)];

        Self {
            title: "Speed",
            color: theme::SPEED,
            columns: &["0 coins", "10 coins"],
            rows: vec![
                RealValueRow::coin_speeds("Ground", ground),
                RealValueRow::coin_speeds("Water", water),
                RealValueRow::coin_speeds("Anti-gravity", anti_gravity),
                RealValueRow::header(&["Gliding"]),
                RealValueRow::new("Air", vec![Measure::fixed(gliding, 2)]),
            ],
            is_compact: false,
        }
    }

    fn handling(combo: &Combo) -> Self {
        let ground = GROUND_HANDLING_LEVELS[combo.level_index(Stat::GroundHandling)];
        let water = WATER_HANDLING_LEVELS[combo.level_index(Stat::WaterHandling)];
        let anti_gravity =
            ANTI_GRAVITY_HANDLING_LEVELS[combo.level_index(Stat::AntiGravityHandling)];
        let [roll, movement] = AIR_HANDLING_LEVELS[combo.level_index(Stat::AirHandling)];

        Self {
            title: "Handling",
            color: theme::HANDLING,
            columns: &["Steer", "Drift", "Auto-drift"],
            rows: vec![
                RealValueRow::steering("Ground", ground),
                RealValueRow::steering("Water", water),
                RealValueRow::steering("Anti-gravity", anti_gravity),
                RealValueRow::header(&["Roll", "Move"]),
                RealValueRow::new(
                    "Air",
                    vec![Measure::fixed(roll, 3), Measure::fixed(movement, 2)],
                ),
            ],
            is_compact: false,
        }
    }

    fn acceleration(combo: &Combo) -> Self {
        let [cap, factor] = ACCELERATION_LEVELS[combo.level_index(Stat::Acceleration)];

        Self {
            title: "Acceleration",
            color: theme::GENERAL,
            columns: &[],
            rows: vec![
                RealValueRow::new("Factor", vec![Measure::fixed(factor, 3)]),
                RealValueRow::new("Cap per frame", vec![Measure::fixed(cap, 3)]),
            ],
            is_compact: false,
        }
    }

    fn mini_turbo(combo: &Combo) -> Self {
        let [mini_turbo, super_mini_turbo] = MINI_TURBO_LEVELS[combo.level_index(Stat::MiniTurbo)];

        Self {
            title: "Mini-turbo",
            color: theme::GENERAL,
            columns: &["Frames"],
            rows: vec![
                RealValueRow::new("Mini-Turbo", vec![Measure::fixed(mini_turbo as f32, 0)]),
                RealValueRow::new(
                    "Super Mini-Turbo",
                    vec![Measure::fixed(super_mini_turbo as f32, 0)],
                ),
            ],
            is_compact: false,
        }
    }

    fn weight(combo: &Combo) -> Self {
        let [mass_l, mass_h, mass_d] = WEIGHT_LEVELS[combo.level_index(Stat::Weight)];

        Self {
            title: "Weight",
            color: theme::GENERAL,
            columns: &[],
            rows: vec![
                RealValueRow::new("Mass L", vec![Measure::shortest(mass_l)]),
                RealValueRow::new("Mass H", vec![Measure::shortest(mass_h)]),
                RealValueRow::new("Mass D", vec![Measure::shortest(mass_d)]),
            ],
            is_compact: false,
        }
    }

    fn on_road_traction(combo: &Combo) -> Self {
        let [slip] = ON_ROAD_TRACTION_LEVELS[combo.level_index(Stat::OnRoadTraction)];

        Self {
            title: "On-road traction",
            color: theme::GENERAL,
            columns: &[],
            rows: vec![RealValueRow::new("Slip", vec![Measure::fixed(slip, 2)])],
            is_compact: false,
        }
    }

    fn off_road_traction(combo: &Combo) -> Self {
        let level = &OFF_ROAD_TRACTION_LEVELS[combo.level_index(Stat::OffRoadTraction)];
        let header = RealValueRow::header(&OFF_ROAD_COLUMNS);
        let terrains =
            (0..TERRAIN_NAMES.len()).map(|terrain| RealValueRow::off_road(terrain, level));

        Self {
            title: "Traction",
            color: theme::GENERAL,
            columns: &[],
            rows: [header].into_iter().chain(terrains).collect(),
            is_compact: true,
        }
    }
}

pub struct ComparedLine {
    pub label: &'static str,
    pub qualifier: &'static str,
    pub measures: Vec<Measure>,
}

impl ComparedLine {
    pub fn texts(&self) -> Vec<String> {
        self.measures.iter().map(Measure::text).collect()
    }

    pub fn is_identical(&self) -> bool {
        self.texts().windows(2).all(|pair| pair[0] == pair[1])
    }
}

pub struct ComparedTable {
    pub title: &'static str,
    pub lines: Vec<ComparedLine>,
}

impl ComparedTable {
    // every combo yields the same tables and lines, only the values differ
    pub fn all(combos: &[Combo]) -> Vec<Self> {
        let mut compared: Vec<Self> = Vec::new();

        for combo in combos {
            let tables = RealValueTable::all(combo);

            if compared.is_empty() {
                compared = tables.iter().map(Self::without_measures).collect();
            }
            for (compared_table, table) in compared.iter_mut().zip(&tables) {
                for (line, measure) in compared_table.lines.iter_mut().zip(table.measures()) {
                    line.measures.push(measure);
                }
            }
        }

        compared
    }

    // one line per value, qualified by the header above its cell
    fn without_measures(table: &RealValueTable) -> Self {
        let mut columns = table.columns;
        let mut lines = Vec::new();

        for row in &table.rows {
            if let RowContent::Header(header) = &row.content {
                columns = header;
                continue;
            }
            for i in 0..row.cell_count() {
                lines.push(ComparedLine {
                    label: row.label,
                    qualifier: columns.get(i).copied().unwrap_or_default(),
                    measures: Vec::new(),
                });
            }
        }

        Self {
            title: table.title,
            lines,
        }
    }
}
