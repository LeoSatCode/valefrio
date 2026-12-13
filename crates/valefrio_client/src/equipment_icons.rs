use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use valefrio_sim::{ContainerKind, EquipmentSlot, ItemKind};

const ICON_SIZE: usize = 24;

#[derive(Resource)]
pub struct EquipmentIcons {
    slot_silhouettes: HashMap<EquipmentSlot, Handle<Image>>,
    item_icons: HashMap<ItemKind, Handle<Image>>,
    container_icons: HashMap<ContainerKind, Handle<Image>>,
    mouse_left: Handle<Image>,
    mouse_right: Handle<Image>,
    sort_arrows: Handle<Image>,
    equipment_panel: Handle<Image>,
    bag_panel: Handle<Image>,
}

impl EquipmentIcons {
    pub fn build(images: &mut Assets<Image>) -> Self {
        let mut slot_silhouettes = HashMap::new();
        for slot in EquipmentSlot::ALL {
            let pattern = slot_pattern(slot);
            let handle = images.add(rasterize_icon(pattern, silhouette_color));
            slot_silhouettes.insert(slot, handle);
        }

        let mut item_icons = HashMap::new();
        for kind in ItemKind::ALL {
            let pattern = item_pattern(kind);
            let handle = images.add(rasterize_icon(pattern, |ch| item_color(kind, ch)));
            item_icons.insert(kind, handle);
        }

        let mut container_icons = HashMap::new();
        for kind in [
            ContainerKind::Chest,
            ContainerKind::LootBag,
            ContainerKind::Stash,
        ] {
            let pattern = container_pattern(kind);
            let handle = images.add(rasterize_icon(pattern, |ch| container_color(kind, ch)));
            container_icons.insert(kind, handle);
        }

        let mouse_left = images.add(rasterize_icon(MOUSE_PATTERN, mouse_left_color));
        let mouse_right = images.add(rasterize_icon(MOUSE_PATTERN, mouse_right_color));
        let sort_arrows = images.add(rasterize_icon(SORT_ARROWS_PATTERN, sort_arrow_color));
        let equipment_panel = images.add(rasterize_icon(
            EQUIPMENT_PANEL_PATTERN,
            equipment_panel_color,
        ));
        let bag_panel = images.add(rasterize_icon(BAG_PANEL_PATTERN, bag_panel_color));

        Self {
            slot_silhouettes,
            item_icons,
            container_icons,
            mouse_left,
            mouse_right,
            sort_arrows,
            equipment_panel,
            bag_panel,
        }
    }

    pub fn silhouette(&self, slot: EquipmentSlot) -> Handle<Image> {
        self.slot_silhouettes[&slot].clone()
    }

    pub fn item(&self, kind: ItemKind) -> Handle<Image> {
        self.item_icons[&kind].clone()
    }

    pub fn container(&self, kind: ContainerKind) -> Handle<Image> {
        self.container_icons[&kind].clone()
    }

    pub fn mouse_left(&self) -> Handle<Image> {
        self.mouse_left.clone()
    }

    pub fn mouse_right(&self) -> Handle<Image> {
        self.mouse_right.clone()
    }

    pub fn sort_arrows(&self) -> Handle<Image> {
        self.sort_arrows.clone()
    }

    pub fn equipment_panel(&self) -> Handle<Image> {
        self.equipment_panel.clone()
    }

    pub fn bag_panel(&self) -> Handle<Image> {
        self.bag_panel.clone()
    }
}

fn rasterize_icon(rows: [&str; ICON_SIZE], palette: impl Fn(u8) -> [u8; 4]) -> Image {
    let mut data = vec![0u8; ICON_SIZE * ICON_SIZE * 4];
    for (y, row) in rows.iter().enumerate() {
        for (x, ch) in row.bytes().take(ICON_SIZE).enumerate() {
            let color = palette(ch);
            let offset = (y * ICON_SIZE + x) * 4;
            data[offset..offset + 4].copy_from_slice(&color);
        }
    }
    let mut image = Image::new(
        Extent3d {
            width: ICON_SIZE as u32,
            height: ICON_SIZE as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::nearest();
    image
}

fn silhouette_color(ch: u8) -> [u8; 4] {
    match ch {
        b'#' => [32, 29, 26, 200],
        b'M' => [68, 63, 56, 210],
        b'L' => [90, 84, 75, 210],
        b'D' => [48, 44, 39, 205],
        b'A' => [76, 70, 62, 210],
        _ => [0, 0, 0, 0],
    }
}

fn item_color(kind: ItemKind, ch: u8) -> [u8; 4] {
    match kind {
        ItemKind::OldPants => match ch {
            b'#' => [24, 18, 14, 255],
            b'D' => [66, 52, 40, 255],
            b'M' => [96, 76, 58, 255],
            b'L' => [124, 100, 76, 255],
            b'A' => [146, 118, 86, 255],
            _ => [0, 0, 0, 0],
        },
        ItemKind::GreatSword => match ch {
            b'#' => [20, 20, 24, 255],
            b'D' => [82, 86, 94, 255],
            b'M' => [138, 144, 154, 255],
            b'L' => [196, 204, 216, 255],
            b'A' => [156, 108, 56, 255],
            _ => [0, 0, 0, 0],
        },
        ItemKind::ShortSword => match ch {
            b'#' => [22, 19, 18, 255],
            b'D' => [76, 68, 62, 255],
            b'M' => [118, 108, 98, 255],
            b'L' => [164, 152, 138, 255],
            b'A' => [98, 64, 40, 255],
            _ => [0, 0, 0, 0],
        },
        ItemKind::CrackedShield => match ch {
            b'#' => [22, 15, 11, 255],
            b'D' => [64, 43, 27, 255],
            b'M' => [104, 72, 44, 255],
            b'L' => [138, 100, 62, 255],
            b'A' => [92, 92, 96, 255],
            _ => [0, 0, 0, 0],
        },
        _ => match ch {
            b'#' => [24, 18, 15, 255],
            b'D' => [84, 58, 44, 255],
            b'M' => [124, 88, 66, 255],
            b'L' => [162, 126, 102, 255],
            b'A' => [178, 142, 92, 255],
            _ => [0, 0, 0, 0],
        },
    }
}

const SHORT_SWORD_PATTERN: [&str; ICON_SIZE] = [
    "........................",
    "........................",
    "........................",
    "........................",
    "................###.....",
    "...............#LL#.....",
    "..............#LLM#.....",
    ".............#LLMM#.....",
    "............#LLMM#......",
    "...........#LLMM#.......",
    "..........#LLMM#........",
    "......##.#LLMM#.........",
    "......#A#LLMM#..........",
    ".......#AAA##...........",
    ".......#AA#A#...........",
    "......#AA#.#A#..........",
    ".....#AA#...##..........",
    "....#LA#................",
    "....###.................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
];

const SHIELD_PATTERN: [&str; ICON_SIZE] = [
    "........................",
    "........................",
    "...##################...",
    "...#LMMDLMMDLMM#LMMD#...",
    "...#LMMDLMMDLMM#LMMD#...",
    "...#LMMDLMMDLM#DLMMD#...",
    "...#AAAAAAAAAAAAAAAA#...",
    "...#AAAAAAAAAAAAAAAA#...",
    "...#LMMDLMMDLM#DLMMD#...",
    "...#LMMDLMMDL#MDLMMD#...",
    "...#LMMDLMMDL#MDLMMD#...",
    "...#LMMDLMMD#MMDLMMD#...",
    "...#LMMDLMMDLMMDLMMD#...",
    "...#AAAAAAAAAAAAAAAA#...",
    "...#AAAAAAAAAAAAAAAA#...",
    "...#LMMDLMMDLMMDLMMD#...",
    "...#LMMDLMMDLMMDLMMD#...",
    "...###MDLMMDLMMDLM###...",
    ".....###LMMDLMMD###.....",
    ".......###MDLM###.......",
    ".........##DL##.........",
    "..........####..........",
    "........................",
    "........................",
];

const fn item_pattern(kind: ItemKind) -> [&'static str; ICON_SIZE] {
    match kind {
        ItemKind::ShortSword => SHORT_SWORD_PATTERN,
        _ => slot_pattern(kind.slot()),
    }
}

const fn slot_pattern(slot: EquipmentSlot) -> [&'static str; ICON_SIZE] {
    match slot {
        EquipmentSlot::OffHand => SHIELD_PATTERN,
        EquipmentSlot::Head => [
            "........................",
            "........................",
            ".........######.........",
            ".......##LLLLLL##.......",
            "......#LLMMMMMMLL#......",
            ".....#LMMMMMMMMMML#.....",
            "....#LMMMMMAAAMMMML#....",
            "....#MMMMMMAAAMMMMM#....",
            "...#LMMMMMMAAAMMMMML#...",
            "...#MMMMMMMAAAMMMMMM#...",
            "...#MMMM###AA###MMMM#...",
            "...#MMMD..#AA#..DMMM#...",
            "...#MMMD..#AA#..DMMM#...",
            "...#MMMD..####..DMMM#...",
            "...#MMMD........DMMM#...",
            "...#MMMD........DMMM#...",
            "....#MMD........DMM#....",
            "....#MMD........DMM#....",
            ".....#DD........DD#.....",
            "......##........##......",
            "........................",
            "........................",
            "........................",
            "........................",
        ],
        EquipmentSlot::Torso => [
            "........................",
            "........................",
            ".....####......####.....",
            "....#LLLL#....#LLLL#....",
            "...#LMMMM######MMMML#...",
            "..#LMMMMMMMMMMMMMMMML#..",
            "..#MMMMMMMMMMMMMMMMMM#..",
            "..#MMM#MMMMMMMMMM#MMM#..",
            "..#DDD#MMMMLLMMMM#DDD#..",
            "...###.MMMMMMMMMM.###...",
            ".......#MMMAAMMM#.......",
            ".......#MMMAAMMM#.......",
            ".......#MMMMMMMM#.......",
            ".......#MMMMMMMM#.......",
            ".......#MMDDDDMM#.......",
            ".......#DDDDDDDD#.......",
            "......#LAAAAAAAAAL#.....",
            "......#MMMMMMMMMMM#.....",
            "......#DDDDDDDDDDD#.....",
            ".......###########......",
            "........................",
            "........................",
            "........................",
            "........................",
        ],
        EquipmentSlot::Shoulders => [
            "........................",
            "........................",
            "........................",
            "........................",
            "........................",
            "...######......######...",
            "..#LLLLLL#....#LLLLLL#..",
            ".#LMMMMMML#..#LMMMMMML#.",
            ".#MMAAAAMM#..#MMAAAAMM#.",
            ".#MMMMMMMM#..#MMMMMMMM#.",
            ".#MMDDDDMM#..#MMDDDDMM#.",
            "..#DDDDDD#....#DDDDDD#..",
            "..#LMMMMM#....#MMMMML#..",
            "...#DDDD#......#DDDD#...",
            "....####........####....",
            "........................",
            "........................",
            "........................",
            "........................",
            "........................",
            "........................",
            "........................",
            "........................",
            "........................",
        ],
        EquipmentSlot::Hands => [
            "........................",
            "........................",
            "........................",
            "....#.#..........#.#....",
            "...#L#L#.#....#.#L#L#...",
            "...#M#M#L#....#L#M#M#...",
            "..#L#M#M#M#..#M#M#M#L#..",
            "..#M#M#M#M#..#M#M#M#M#..",
            "..#MMMMMMM#..#MMMMMMM#..",
            "..#MMMMMM#L..L#MMMMMM#..",
            "..#MMMMMMML..LMMMMMMM#..",
            "..#DDDDDDD#..#DDDDDDD#..",
            "...#AAAAAD#..#DAAAAA#...",
            "...#MMMMMD#..#DMMMMM#...",
            "...#DDDDDD#..#DDDDDD#...",
            "....######....######....",
            "........................",
            "........................",
            "........................",
            "........................",
            "........................",
            "........................",
            "........................",
            "........................",
        ],
        EquipmentSlot::Legs => [
            "........................",
            "........................",
            "......############......",
            ".....#AAAAAAAAAAAA#.....",
            ".....#MMMMMMMMMMMM#.....",
            ".....#MMMMM##MMMMM#.....",
            ".....#MMMM#..#MMMM#.....",
            ".....#LMMM#..#MMML#.....",
            ".....#MMMM#..#MMMM#.....",
            ".....#MMMM#..#MMMM#.....",
            ".....#DMMD#..#DMMD#.....",
            ".....#LLLL#..#LLLL#.....",
            ".....#MMMM#..#MMMM#.....",
            ".....#MMMM#..#MMMM#.....",
            ".....#MMMM#..#MMMM#.....",
            ".....#DMMD#..#DMMD#.....",
            ".....#DDDD#..#DDDD#.....",
            ".....#DDDD#..#DDDD#.....",
            "......####....####......",
            "........................",
            "........................",
            "........................",
            "........................",
            "........................",
        ],
        EquipmentSlot::Feet => [
            "........................",
            "........................",
            "........................",
            "....#####......#####....",
            "....#LLLL#....#LLLL#....",
            "....#MMMM#....#MMMM#....",
            "....#MMMM#....#MMMM#....",
            "....#DMMD#....#DMMD#....",
            "....#MMMM#....#MMMM#....",
            "....#MMMM#....#MMMM#....",
            "...#LMMMM#....#MMMML#...",
            "..#LMMMMM#....#MMMMML#..",
            ".#LMMMMMM#....#MMMMMML#.",
            ".#DDDDDDD#....#DDDDDDD#.",
            ".#########....#########.",
            "........................",
            "........................",
            "........................",
            "........................",
            "........................",
            "........................",
            "........................",
            "........................",
            "........................",
        ],
        EquipmentSlot::Weapon => [
            "........................",
            "...................###..",
            "..................#LL#..",
            ".................#LLM#..",
            "................#LLMM#..",
            "...............#LLMM#...",
            "..............#LLMM#....",
            ".............#LLMM#.....",
            "............#LLMM#......",
            "...........#LLMM#.......",
            "..........#LLMM#........",
            ".........#LLMM#.........",
            "........#LLMM#..........",
            "....##.#LLMM#...........",
            "....#A#LLMM#............",
            ".....#AAA##.............",
            ".....#AA#A#.............",
            "....#AA#.#A#............",
            "...#AA#...##............",
            "..#LA#..................",
            "..###...................",
            "........................",
            "........................",
            "........................",
        ],
    }
}

fn container_color(kind: ContainerKind, ch: u8) -> [u8; 4] {
    match kind {
        ContainerKind::Chest | ContainerKind::Stash => match ch {
            b'#' => [20, 15, 12, 255],
            b'D' => [72, 46, 30, 255],
            b'M' => [112, 74, 46, 255],
            b'L' => [146, 148, 156, 255],
            b'A' => [198, 154, 72, 255],
            _ => [0, 0, 0, 0],
        },
        ContainerKind::LootBag => match ch {
            b'#' => [22, 16, 12, 255],
            b'D' => [78, 52, 34, 255],
            b'M' => [118, 82, 54, 255],
            b'L' => [150, 108, 72, 255],
            b'A' => [186, 150, 94, 255],
            _ => [0, 0, 0, 0],
        },
    }
}

const fn container_pattern(kind: ContainerKind) -> [&'static str; ICON_SIZE] {
    match kind {
        ContainerKind::Chest | ContainerKind::Stash => [
            "........................",
            "........................",
            "........................",
            "....################....",
            "...#L#DDDDDDDDDDDD#L#...",
            "..#LL#MMMMMMMMMMMM#LL#..",
            "..#LL#MMMMMMMMMMMM#LL#..",
            "..#LL#DDDDDDDDDDDD#LL#..",
            "..#LL#MMMMMMMMMMMM#LL#..",
            "..#LL######AA######LL#..",
            "..#LLLLLL#AAAA#LLLLLL#..",
            "..#DDDDDD#AAAA#DDDDDD#..",
            "..#LL#DDDD#AA#DDDD#LL#..",
            "..#LL#MMMMMMMMMMMM#LL#..",
            "..#LL#MMMMMMMMMMMM#LL#..",
            "..#LL#DDDDDDDDDDDD#LL#..",
            "..#LL#MMMMMMMMMMMM#LL#..",
            "..#LL#DDDDDDDDDDDD#LL#..",
            "..#LL##############LL#..",
            "...##################...",
            "........................",
            "........................",
            "........................",
            "........................",
        ],
        ContainerKind::LootBag => [
            "........................",
            "........................",
            ".........######.........",
            "........#LLMMLL#........",
            "........#MMMMMM#........",
            ".........#DDDD#.........",
            "........#AAAAAA#........",
            ".......#AAAAAAAA#.......",
            "......#LLMMMMMMLL#......",
            ".....#LLMMMMMMMMLL#.....",
            "....#LMMMMMMMMMMMML#....",
            "....#LMMMMMAAAMMMML#....",
            "...#LMMMMMMAAAMMMMML#...",
            "...#MMMMMMMMMMMMMMMM#...",
            "...#MMMMDDDDDDDDMMMM#...",
            "...#MMMDDDDDDDDDDMMM#...",
            "....#DDDDDDDDDDDDDD#....",
            "....#DDDDDDDDDDDDDD#....",
            ".....#DDDDDDDDDDDD#.....",
            "......############......",
            "........................",
            "........................",
            "........................",
            "........................",
        ],
    }
}

const MOUSE_PATTERN: [&str; ICON_SIZE] = [
    "........................",
    ".........######.........",
    ".......##LL##RR##.......",
    "......#LLLLWWRRRR#......",
    ".....#LLLLLWWRRRRR#.....",
    ".....#LLLLLWWRRRRR#.....",
    ".....#LLLLLWWRRRRR#.....",
    ".....#LLLLL##RRRRR#.....",
    ".....#LLLLL##RRRRR#.....",
    ".....##############.....",
    ".....#BBBBBBBBBBBB#.....",
    ".....#BBBBBBBBBBBB#.....",
    ".....#BBBBBBBBBBBB#.....",
    ".....#BBBBBBBBBBBB#.....",
    ".....#BBBBBBBBBBBB#.....",
    ".....#BBBBBBBBBBBB#.....",
    "......#BBBBBBBBBB#......",
    "......#BBBBBBBBBB#......",
    ".......#BBBBBBBB#.......",
    "........#BBBBBB#........",
    ".........######.........",
    "........................",
    "........................",
    "........................",
];

fn mouse_left_color(ch: u8) -> [u8; 4] {
    mouse_color(ch, [228, 178, 88, 255], [72, 66, 60, 255])
}

fn mouse_right_color(ch: u8) -> [u8; 4] {
    mouse_color(ch, [72, 66, 60, 255], [214, 88, 66, 255])
}

fn mouse_color(ch: u8, left: [u8; 4], right: [u8; 4]) -> [u8; 4] {
    match ch {
        b'#' => [22, 19, 17, 255],
        b'L' => left,
        b'R' => right,
        b'W' => [176, 166, 152, 255],
        b'B' => [118, 108, 96, 255],
        _ => [0, 0, 0, 0],
    }
}

const SORT_ARROWS_PATTERN: [&str; ICON_SIZE] = [
    "........................",
    "........................",
    "........................",
    "......AA........AA......",
    ".....AAAA.......AA......",
    "....AAAAAA......AA......",
    "...AA.AA.AA.....AA......",
    "......AA........AA......",
    "......AA........AA......",
    "......AA........AA......",
    "......AA........AA......",
    "......AA........AA......",
    "......AA........AA......",
    "......AA........AA......",
    "......AA........AA......",
    "......AA........AA......",
    "......AA........AA......",
    "......AA.....AA.AA.AA...",
    "......AA......AAAAAA....",
    "......AA.......AAAA.....",
    "......AA........AA......",
    "........................",
    "........................",
    "........................",
];

fn sort_arrow_color(ch: u8) -> [u8; 4] {
    match ch {
        b'A' => [219, 171, 87, 255],
        _ => [0, 0, 0, 0],
    }
}

const EQUIPMENT_PANEL_PATTERN: [&str; ICON_SIZE] = [
    "........................",
    "........................",
    "........................",
    "....################....",
    "....#LLLLLLLLLLLLLL#....",
    "....#LMMMMMAAAMMMML#....",
    "....#LMMMMMAAAMMMML#....",
    "....#LMMMMMAAAMMMML#....",
    "....#LAAAAAAAAAAAAL#....",
    "....#LAAAAALLAAAAAL#....",
    "....#LMMMMMAAAMMMML#....",
    "....#LMMMMMAAAMMMML#....",
    ".....#MMMMMAAAMMMM#.....",
    ".....#MMMMMAAAMMMM#.....",
    "......#DDDDAAADDD#......",
    "......#DDDDAAADDD#......",
    ".......#DDDAAADD#.......",
    "........#DDAADD#........",
    ".........#DAAD#.........",
    "..........#DD#..........",
    "...........##...........",
    "........................",
    "........................",
    "........................",
];

fn equipment_panel_color(ch: u8) -> [u8; 4] {
    match ch {
        b'#' => [20, 17, 15, 255],
        b'D' => [70, 74, 82, 255],
        b'M' => [114, 120, 130, 255],
        b'L' => [166, 172, 182, 255],
        b'A' => [219, 171, 87, 255],
        _ => [0, 0, 0, 0],
    }
}

const BAG_PANEL_PATTERN: [&str; ICON_SIZE] = [
    "........................",
    "........................",
    ".........######.........",
    "........#AAAAAA#........",
    ".......#AA#..#AA#.......",
    "......#AA#....#AA#......",
    ".....##############.....",
    "....#LLLLLLLLLLLLLL#....",
    "....#LMMMMMMMMMMMML#....",
    "....#MMMMMMMMMMMMMM#....",
    "....#MMMMMMAAMMMMMM#....",
    "....#DDDDDDAADDDDDD#....",
    "....#DDDD##AA##DDDD#....",
    "....#MMMMMMMMMMMMMM#....",
    "....#MMMMMMMMMMMMMM#....",
    "....#MMMMDDDDDDMMMM#....",
    "....#MMMDDDDDDDDMMM#....",
    "....#DDDDDDDDDDDDDD#....",
    ".....#DDDDDDDDDDDD#.....",
    "......############......",
    "........................",
    "........................",
    "........................",
    "........................",
];

fn bag_panel_color(ch: u8) -> [u8; 4] {
    match ch {
        b'#' => [22, 16, 12, 255],
        b'D' => [82, 54, 34, 255],
        b'M' => [124, 84, 52, 255],
        b'L' => [156, 112, 72, 255],
        b'A' => [208, 164, 82, 255],
        _ => [0, 0, 0, 0],
    }
}
