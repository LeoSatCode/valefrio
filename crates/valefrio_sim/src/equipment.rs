use serde::{Deserialize, Serialize};

use crate::GroundVector;

pub const DEFAULT_INVENTORY_CAPACITY: usize = 24;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EquipmentSlot {
    Head,
    Torso,
    Shoulders,
    Hands,
    Legs,
    Feet,
    Weapon,
}

impl EquipmentSlot {
    pub const COUNT: usize = 7;

    pub const ALL: [Self; Self::COUNT] = [
        Self::Head,
        Self::Torso,
        Self::Shoulders,
        Self::Hands,
        Self::Legs,
        Self::Feet,
        Self::Weapon,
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
}

impl ItemKind {
    pub const fn slot(self) -> EquipmentSlot {
        match self {
            Self::RustyTorso => EquipmentSlot::Torso,
            Self::RustyShoulders => EquipmentSlot::Shoulders,
            Self::RustyGloves => EquipmentSlot::Hands,
            Self::OldPants => EquipmentSlot::Legs,
            Self::RustyBoots => EquipmentSlot::Feet,
            Self::GreatSword => EquipmentSlot::Weapon,
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::RustyTorso => "Cota Enferrujada",
            Self::RustyShoulders => "Ombreiras Enferrujadas",
            Self::RustyGloves => "Manoplas Enferrujadas",
            Self::OldPants => "Calças Puídas",
            Self::RustyBoots => "Botas Enferrujadas",
            Self::GreatSword => "Montante de Ferro",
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
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Loadout {
    slots: [Option<EquipmentItem>; EquipmentSlot::COUNT],
}

impl Loadout {
    pub fn starter() -> Self {
        let mut loadout = Self::default();
        let starter_items = [
            (1, ItemKind::RustyTorso),
            (2, ItemKind::RustyShoulders),
            (3, ItemKind::RustyGloves),
            (4, ItemKind::OldPants),
            (5, ItemKind::RustyBoots),
            (6, ItemKind::GreatSword),
        ];
        for (id, kind) in starter_items {
            loadout.equip(EquipmentItem::new(ItemInstanceId(id), kind, 1));
        }
        loadout
    }

    pub fn equipped(&self, slot: EquipmentSlot) -> Option<EquipmentItem> {
        self.slots[slot.index()]
    }

    pub fn equip(&mut self, item: EquipmentItem) -> Option<EquipmentItem> {
        let index = item.slot().index();
        self.slots[index].replace(item)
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
    capacity: usize,
    items: Vec<EquipmentItem>,
}

impl Default for Inventory {
    fn default() -> Self {
        Self::new(DEFAULT_INVENTORY_CAPACITY)
    }
}

impl Inventory {
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity,
            items: Vec::with_capacity(capacity),
        }
    }

    pub fn capacity(&self) -> usize {
        self.capacity
    }

    pub fn items(&self) -> &[EquipmentItem] {
        &self.items
    }

    pub fn is_full(&self) -> bool {
        self.items.len() >= self.capacity
    }

    pub fn add(&mut self, item: EquipmentItem) -> Result<(), EquipmentError> {
        if self.is_full() {
            return Err(EquipmentError::InventoryFull);
        }
        self.items.push(item);
        Ok(())
    }

    pub fn remove(&mut self, id: ItemInstanceId) -> Option<EquipmentItem> {
        let position = self.items.iter().position(|item| item.id == id)?;
        Some(self.items.swap_remove(position))
    }

    pub fn find(&self, id: ItemInstanceId) -> Option<EquipmentItem> {
        self.items.iter().copied().find(|item| item.id == id)
    }
}
