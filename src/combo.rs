use crate::data::{Part, SLOT_COUNT, Slot, Stat};

pub const MAX_POINTS: u8 = 20;

#[derive(Clone, Copy, Default)]
pub struct Combo {
    selected: [usize; SLOT_COUNT],
}

impl Combo {
    pub fn part(&self, slot: Slot) -> &'static Part {
        &slot.parts()[self.selected[slot as usize]]
    }

    pub fn is_selected(&self, slot: Slot, index: usize) -> bool {
        self.selected[slot as usize] == index
    }

    pub fn select(&mut self, slot: Slot, index: usize) {
        if index >= slot.parts().len() {
            return;
        }

        self.selected[slot as usize] = index;
    }

    pub fn points(&self, stat: Stat) -> u8 {
        Slot::ALL
            .iter()
            .map(|slot| self.part(*slot).points_for(stat))
            .sum()
    }

    // the game calls the point sum "level", from 1 to 20: level 1 is the first table row
    pub fn level_index(&self, stat: Stat) -> usize {
        usize::from(self.points(stat).clamp(1, MAX_POINTS)) - 1
    }

    pub fn in_game_value(&self, stat: Stat) -> f32 {
        (f32::from(self.points(stat)) + 3.0) / 4.0
    }
}
