use serde::{Deserialize, Serialize};

use crate::GroundVector;

pub const DEFAULT_INVENTORY_CAPACITY: usize = 24;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ItemCategory {
    Weapon,
    Armor,
}

impl ItemCategory {
    pub const ALL: [Self; 2] = [Self::Weapon, Self::Armor];

    pub const fn index(self) -> usize {
        match self {
            Self::Weapon => 0,
            Self::Armor => 1,
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Weapon => "Armas",
            Self::Armor => "Armaduras",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EquipmentSlot {
    Head,
    Torso,
    Shoulders,
    Hands,
    Legs,
    Feet,
    Weapon,
    OffHand,
}

impl EquipmentSlot {
    pub const COUNT: usize = 8;

    pub const ALL: [Self; Self::COUNT] = [
        Self::Head,
        Self::Torso,
        Self::Shoulders,
        Self::Hands,
        Self::Legs,
        Self::Feet,
        Self::Weapon,
        Self::OffHand,
    ];

    pub const fn index(self) -> usize {
        match self {
            Self::Head => 0,
            Self::Torso => 1,
            Self::Shoulders => 2,
            Self::Hands => 3,
            Self::Legs => 4,
            Self::Feet => 5,
            Self::Weapon => 6,
            Self::OffHand => 7,
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Head => "Elmo",
            Self::Torso => "Torso",
            Self::Shoulders => "Ombros",
            Self::Hands => "Mãos",
            Self::Legs => "Pernas",
            Self::Feet => "Pés",
            Self::Weapon => "Arma",
            Self::OffHand => "Mão Secundária",
        }
    }

    pub const fn category(self) -> ItemCategory {
        match self {
            Self::Weapon | Self::OffHand => ItemCategory::Weapon,
            Self::Head | Self::Torso | Self::Shoulders | Self::Hands | Self::Legs | Self::Feet => {
                ItemCategory::Armor
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ItemKind {
    RustyTorso,
    RustyShoulders,
    RustyGloves,
    OldPants,
    RustyBoots,
    GreatSword,
    ShortSword,
    CrackedShield,
}

impl ItemKind {
    pub const ALL: [Self; 8] = [
        Self::RustyTorso,
        Self::RustyShoulders,
        Self::RustyGloves,
        Self::OldPants,
        Self::RustyBoots,
        Self::GreatSword,
        Self::ShortSword,
        Self::CrackedShield,
    ];

    pub const fn slot(self) -> EquipmentSlot {
        match self {
            Self::RustyTorso => EquipmentSlot::Torso,
            Self::RustyShoulders => EquipmentSlot::Shoulders,
            Self::RustyGloves => EquipmentSlot::Hands,
            Self::OldPants => EquipmentSlot::Legs,
            Self::RustyBoots => EquipmentSlot::Feet,
            Self::GreatSword | Self::ShortSword => EquipmentSlot::Weapon,
            Self::CrackedShield => EquipmentSlot::OffHand,
        }
    }

    pub const fn is_two_handed(self) -> bool {
        matches!(self, Self::GreatSword)
    }

    pub const fn category(self) -> ItemCategory {
        self.slot().category()
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::RustyTorso => "Cota Enferrujada",
            Self::RustyShoulders => "Ombreiras Enferrujadas",
            Self::RustyGloves => "Manoplas Enferrujadas",
            Self::OldPants => "Calças Puídas",
            Self::RustyBoots => "Botas Enferrujadas",
            Self::GreatSword => "Montante de Ferro",
            Self::ShortSword => "Espada Curta Gasta",
            Self::CrackedShield => "Escudo Rachado",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ItemInstanceId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct EquipmentItem {
    pub id: ItemInstanceId,
    pub kind: ItemKind,
    pub level: u8,
}

impl EquipmentItem {
    pub const fn new(id: ItemInstanceId, kind: ItemKind, level: u8) -> Self {
        Self { id, kind, level }
    }

    pub const fn slot(self) -> EquipmentSlot {
        self.kind.slot()
    }

    pub const fn category(self) -> ItemCategory {
        self.kind.category()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct GroundItem {
    pub item: EquipmentItem,
    pub position: GroundVector,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EquipmentError {
    ItemNotInInventory,
    SlotEmpty,
    InventoryFull,
    PlayerBusy,
    NoItemInRange,
    NoContainerInRange,
    ContainerNotOpen,
    ContainerFull,
    ItemNotInContainer,
    InvalidSlot,
    SlotOccupied,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Loadout {
    slots: [Option<EquipmentItem>; EquipmentSlot::COUNT],
}

impl Loadout {
    pub fn starter() -> Self {
        let mut loadout = Self::default();
        for item in Self::starter_kit() {
            loadout.equip(item);
        }
        loadout
    }

    pub fn starter_kit() -> [EquipmentItem; 7] {
        [
            (1, ItemKind::RustyTorso),
            (2, ItemKind::RustyShoulders),
            (3, ItemKind::RustyGloves),
            (4, ItemKind::OldPants),
            (5, ItemKind::RustyBoots),
            (6, ItemKind::ShortSword),
            (7, ItemKind::CrackedShield),
        ]
        .map(|(id, kind)| EquipmentItem::new(ItemInstanceId(id), kind, 1))
    }

    pub fn equipped(&self, slot: EquipmentSlot) -> Option<EquipmentItem> {
        self.slots[slot.index()]
    }

    pub fn equip(&mut self, item: EquipmentItem) -> Option<EquipmentItem> {
        let index = item.slot().index();
        self.slots[index].replace(item)
    }

    pub fn hand_in_the_way(&self, item: EquipmentItem) -> Option<EquipmentSlot> {
        let weapon_is_two_handed = self
            .equipped(EquipmentSlot::Weapon)
            .is_some_and(|weapon| weapon.kind.is_two_handed());
        if item.kind.is_two_handed() && self.equipped(EquipmentSlot::OffHand).is_some() {
            Some(EquipmentSlot::OffHand)
        } else if item.slot() == EquipmentSlot::OffHand && weapon_is_two_handed {
            Some(EquipmentSlot::Weapon)
        } else {
            None
        }
    }

    pub fn unequip(&mut self, slot: EquipmentSlot) -> Option<EquipmentItem> {
        self.slots[slot.index()].take()
    }

    pub fn iter(&self) -> impl Iterator<Item = (EquipmentSlot, Option<EquipmentItem>)> + '_ {
        EquipmentSlot::ALL
            .into_iter()
            .map(|slot| (slot, self.equipped(slot)))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Inventory {
    slots: Vec<Option<EquipmentItem>>,
}

impl Default for Inventory {
    fn default() -> Self {
        Self::new(DEFAULT_INVENTORY_CAPACITY)
    }
}

impl Inventory {
    pub fn new(capacity: usize) -> Self {
        Self {
            slots: vec![None; capacity],
        }
    }

    pub fn capacity(&self) -> usize {
        self.slots.len()
    }

    pub fn slots(&self) -> &[Option<EquipmentItem>] {
        &self.slots
    }

    pub fn item_count(&self) -> usize {
        self.slots.iter().filter(|slot| slot.is_some()).count()
    }

    pub fn items(&self) -> Vec<EquipmentItem> {
        self.slots.iter().copied().flatten().collect()
    }

    pub fn is_full(&self) -> bool {
        self.slots.iter().all(Option::is_some)
    }

    pub fn get(&self, index: usize) -> Option<EquipmentItem> {
        self.slots.get(index).copied().flatten()
    }

    pub fn add(&mut self, item: EquipmentItem) -> Result<(), EquipmentError> {
        let Some(slot) = self.slots.iter_mut().find(|slot| slot.is_none()) else {
            return Err(EquipmentError::InventoryFull);
        };
        *slot = Some(item);
        Ok(())
    }

    pub fn remove(&mut self, id: ItemInstanceId) -> Option<EquipmentItem> {
        let index = self.find_slot(id)?;
        self.slots[index].take()
    }

    pub fn find(&self, id: ItemInstanceId) -> Option<EquipmentItem> {
        self.slots
            .iter()
            .copied()
            .flatten()
            .find(|item| item.id == id)
    }

    pub fn find_slot(&self, id: ItemInstanceId) -> Option<usize> {
        self.slots
            .iter()
            .position(|slot| slot.is_some_and(|item| item.id == id))
    }

    pub fn place_at(
        &mut self,
        index: usize,
        item: EquipmentItem,
    ) -> Result<Option<EquipmentItem>, EquipmentError> {
        let Some(slot) = self.slots.get_mut(index) else {
            return Err(EquipmentError::InvalidSlot);
        };
        Ok(slot.replace(item))
    }

    pub fn swap_slots(&mut self, from: usize, to: usize) -> Result<(), EquipmentError> {
        if from >= self.slots.len() || to >= self.slots.len() {
            return Err(EquipmentError::InvalidSlot);
        }
        self.slots.swap(from, to);
        Ok(())
    }

    pub fn sort_by_equipment_type(&mut self) {
        let mut items = self.items();
        items.sort_by_key(|item| {
            (
                item.category().index(),
                item.slot().index(),
                item.kind.display_name(),
                std::cmp::Reverse(item.level),
                item.id.0,
            )
        });
        self.slots.fill(None);
        for (slot, item) in self.slots.iter_mut().zip(items) {
            *slot = Some(item);
        }
    }
}
