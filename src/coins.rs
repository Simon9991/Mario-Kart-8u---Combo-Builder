use crate::{
    combo::Combo,
    data::{
        Stat,
        performance::{ANTI_GRAVITY_SPEED_LEVELS, GROUND_SPEED_LEVELS, WATER_SPEED_LEVELS},
    },
};

pub const MAX_COINS: u32 = 10;
pub const MIN_SECONDS: u32 = 1;
pub const MAX_SECONDS: u32 = 600;

const DEFAULT_COINS: u32 = 8;
const DEFAULT_SECONDS: u32 = 15;

#[derive(Clone, Copy)]
pub enum Surface {
    Ground,
    Water,
    AntiGravity,
}

impl Surface {
    pub const ALL: [Self; 3] = [Self::Ground, Self::Water, Self::AntiGravity];

    pub fn name(self) -> &'static str {
        match self {
            Self::Ground => "Ground",
            Self::Water => "Water",
            Self::AntiGravity => "Anti-gravity",
        }
    }

    // the game only stores the top speed with 0 and with 10 coins,
    // the coins in between are assumed to each add the same amount
    pub fn speed(self, combo: &Combo, coins: u32) -> f32 {
        let [no_coins, max_coins] = match self {
            Self::Ground => GROUND_SPEED_LEVELS[combo.level_index(Stat::GroundSpeed)],
            Self::Water => WATER_SPEED_LEVELS[combo.level_index(Stat::WaterSpeed)],
            Self::AntiGravity => {
                ANTI_GRAVITY_SPEED_LEVELS[combo.level_index(Stat::AntiGravitySpeed)]
            }
        };
        let ratio = coins.min(MAX_COINS) as f32 / MAX_COINS as f32;

        no_coins + (max_coins - no_coins) * ratio
    }
}

#[derive(Clone, Copy)]
pub struct CoinCalculator {
    pub coins: u32,
    pub reference_coins: u32,
    pub seconds: u32,
}

impl Default for CoinCalculator {
    fn default() -> Self {
        Self {
            coins: DEFAULT_COINS,
            reference_coins: MAX_COINS,
            seconds: DEFAULT_SECONDS,
        }
    }
}

impl CoinCalculator {
    pub fn step_coins(&mut self, step: i32) {
        self.coins = self.coins.saturating_add_signed(step).min(MAX_COINS);
    }

    pub fn step_reference_coins(&mut self, step: i32) {
        self.reference_coins = self
            .reference_coins
            .saturating_add_signed(step)
            .min(MAX_COINS);
    }

    pub fn step_seconds(&mut self, step: i32) {
        self.seconds = self
            .seconds
            .saturating_add_signed(step)
            .clamp(MIN_SECONDS, MAX_SECONDS);
    }

    // seconds lost (positive) or gained (negative) over the distance driven
    // in `seconds` at top speed with the reference coins
    pub fn time_difference(&self, surface: Surface, combo: &Combo) -> f32 {
        let speed = surface.speed(combo, self.coins);
        let reference_speed = surface.speed(combo, self.reference_coins);

        if speed <= 0.0 {
            return 0.0;
        }

        self.seconds as f32 * (reference_speed / speed - 1.0)
    }
}
