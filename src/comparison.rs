use crate::combo::Combo;

pub const MAX_COMBO_COUNT: usize = 4;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ComboTag {
    A,
    B,
    C,
    D,
}

impl ComboTag {
    pub const ALL: [Self; MAX_COMBO_COUNT] = [Self::A, Self::B, Self::C, Self::D];

    pub fn letter(self) -> &'static str {
        match self {
            Self::A => "A",
            Self::B => "B",
            Self::C => "C",
            Self::D => "D",
        }
    }
}

#[derive(Clone, Copy)]
pub struct ComboEntry {
    pub tag: ComboTag,
    pub combo: Combo,
}

// entries are never empty and stay sorted by tag, a combo keeps its tag until it is removed
pub struct Comparison {
    entries: Vec<ComboEntry>,
    active: usize,
    reference: Option<ComboTag>,
}

impl Default for Comparison {
    fn default() -> Self {
        Self {
            entries: vec![ComboEntry {
                tag: ComboTag::A,
                combo: Combo::default(),
            }],
            active: 0,
            reference: None,
        }
    }
}

impl Comparison {
    pub fn entries(&self) -> &[ComboEntry] {
        &self.entries
    }

    pub fn active(&self) -> &ComboEntry {
        &self.entries[self.active]
    }

    pub fn active_combo_mut(&mut self) -> &mut Combo {
        &mut self.entries[self.active].combo
    }

    pub fn is_single(&self) -> bool {
        self.entries.len() == 1
    }

    pub fn is_full(&self) -> bool {
        self.entries.len() == MAX_COMBO_COUNT
    }

    // the combo the others are shown as differences from, if any
    pub fn reference(&self) -> Option<ComboTag> {
        self.reference
    }

    pub fn reference_position(&self) -> Option<usize> {
        self.reference.and_then(|tag| self.position(tag))
    }

    pub fn set_reference(&mut self, reference: Option<ComboTag>) {
        self.reference = reference.filter(|tag| self.position(*tag).is_some());
    }

    pub fn activate(&mut self, tag: ComboTag) {
        if let Some(position) = self.position(tag) {
            self.active = position;
        }
    }

    // the new combo starts as a copy of the active one, so comparing only takes changing a part
    pub fn add(&mut self) {
        let combo = self.active().combo;
        let free_tag = ComboTag::ALL
            .into_iter()
            .find(|tag| self.position(*tag).is_none());
        let Some(tag) = free_tag else {
            return;
        };
        let position = self.entries.partition_point(|entry| entry.tag < tag);

        self.entries.insert(position, ComboEntry { tag, combo });
        self.active = position;
    }

    pub fn remove(&mut self, tag: ComboTag) {
        if self.is_single() {
            return;
        }
        let Some(position) = self.position(tag) else {
            return;
        };

        self.entries.remove(position);
        if self.reference == Some(tag) {
            self.reference = None;
        }
        if self.active > position || self.active == self.entries.len() {
            self.active -= 1;
        }
    }

    fn position(&self, tag: ComboTag) -> Option<usize> {
        self.entries.iter().position(|entry| entry.tag == tag)
    }
}
