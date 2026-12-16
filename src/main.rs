// IlahandGarden — отдельное приложение: поле из картинок.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, TryRecvError};

mod music;

const RED: egui::Color32 = egui::Color32::from_rgb(190, 50, 50);
const GREEN: egui::Color32 = egui::Color32::from_rgb(40, 140, 70);

const DEFAULT_GARDEN_SIZE: usize = 8;
const DEFAULT_GARDEN_CELLS: usize = DEFAULT_GARDEN_SIZE * DEFAULT_GARDEN_SIZE;
/// Доступные размеры поля.
const FIELD_SIZES: &[(&str, usize)] = &[
    ("8×8(Classic)", DEFAULT_GARDEN_SIZE),
    ("16×16(Big Territory)", 16),
    ("32×32(Map)", 32),
];
/// Пределы увеличения поля колёсиком мыши.
const MIN_BOARD_ZOOM: f32 = 1.0;
const MAX_BOARD_ZOOM: f32 = 32.0;
/// Толщина полос прокрутки поля и отступ до него.
const BOARD_SCROLLBAR: f32 = 12.0;
const BOARD_SCROLLBAR_GAP: f32 = 4.0;
/// Сколько шагов Undo/Redo хранить.
const HISTORY_LIMIT: usize = 100;

/// Режим «Will go to Ilahandiya»: картинка a1.png делится на 64 узких
/// вертикальных куска, а в окне одновременно видно 16 соседних.
const ILAHANDIYA_SLICES: usize = 64;
const ILAHANDIYA_VISIBLE_SLICES: usize = 16;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum AppMode {
    Garden,
    WillGoToIlahandiya,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum GardenTile {
    // Classic Set
    Grass,
    Spruce,
    OutdoorTable,
    Sand,
    Sea,
    BoatSea,
    OldHouse,
    House1,
    WildBerries,
    Garden,
    SandOldHouse,
    SandHouse1,
    SandWildBerries,
    SandGarden,
    FunnyEgg,
    SandFunnyEgg,
    SeaFunnyEgg,
    FormerMantis,
    SandFormerMantis,
    SeaFormerMantis,
    GrassWithBoat,
    SeaWithBridge,
    BoatWithFunnyEgg,
    BoatWithFormerMantis,
    BoatWithFunnyEggOnTheSea,
    BoatWithFormerMantisOnTheSea,
    TreeWithFunnyEgg,
    TreeWithFormerMantis,
    SequoiaWithFunnyEgg,
    SequoiaWithFormerMantis,
    GrassWithOakAndFunnyEgg,
    GrassWithOakAndFormerMantis,
    FunnyEggWithCandle,
    FormerMantisWithCandle,
    FunnyEggWithSpruce,
    FormerMantisWithSpruce,
    GrassWithFunnyEggs,
    SandWithFunnyEggs,
    SeaWithFunnyEggs,
    // Summer Camping Set
    Campfire,
    Tent,
    // Christmas Set 2027
    Snow,
    ChristmasTree,
    ChristmasTreeWithGift,
    SnowWithOldHouse,
    SnowWithHouse1,
    SnowWithWildBerries,
    SnowWithGarden,
    SnowWithFunnyEgg,
    SnowWithFormerMantis,
    Snowman,
    Gift,
    Glacier,
    GlacierWithFormerMantis,
    GlacierWithFunnyEgg,
    GlaciersWithFormerMantis,
    GlaciersWithFunnyEgg,
    SnowWithCampfire,
    SnowWithOutdoorTable,
    FunnyEggChristmas,
    FormerMantisChristmas,
    // Illyo City Set
    BlockOfFlats,
    Sauna,
    SaunaWithFormerMantis,
    SaunaWithFunnyEgg,
    Streetlight,
    StreetlightOnSand,
    StreetlightInTheSea,
    StreetlightWithFormerMantis,
    StreetlightWithFormerMantisOnSand,
    StreetlightWithFunnyEgg,
    StreetlightWithFunnyEggOnSand,
    // Island
    Island,
    IslandWithFormerMantis,
    IslandWithFunnyEgg,
}

/// Комбинация клавиш для клетки классического набора:
/// Alt+группа выбирает основную картинку, Alt+группа+цифры — её вариант.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
struct TileShortcut {
    group: egui::Key,
    digits: &'static [egui::Key],
}

impl TileShortcut {
    fn label(self) -> String {
        let mut label = format!("Alt+{}", self.group.name());
        for digit in self.digits {
            label.push('+');
            label.push_str(digit.name());
        }
        label
    }
}

impl GardenTile {
    /// Все картинки приложения. Наборы в поле не хранятся: каждая картинка
    /// здесь — самостоятельный объект.
    const ALL: &'static [GardenTile] = &[
        GardenTile::Grass,
        GardenTile::Spruce,
        GardenTile::OutdoorTable,
        GardenTile::Sand,
        GardenTile::Sea,
        GardenTile::BoatSea,
        GardenTile::OldHouse,
        GardenTile::House1,
        GardenTile::WildBerries,
        GardenTile::Garden,
        GardenTile::SandOldHouse,
        GardenTile::SandHouse1,
        GardenTile::SandWildBerries,
        GardenTile::SandGarden,
        GardenTile::FunnyEgg,
        GardenTile::SandFunnyEgg,
        GardenTile::SeaFunnyEgg,
        GardenTile::FormerMantis,
        GardenTile::SandFormerMantis,
        GardenTile::SeaFormerMantis,
        GardenTile::GrassWithBoat,
        GardenTile::SeaWithBridge,
        GardenTile::BoatWithFunnyEgg,
        GardenTile::BoatWithFormerMantis,
        GardenTile::BoatWithFunnyEggOnTheSea,
        GardenTile::BoatWithFormerMantisOnTheSea,
        GardenTile::TreeWithFunnyEgg,
        GardenTile::TreeWithFormerMantis,
        GardenTile::SequoiaWithFunnyEgg,
        GardenTile::SequoiaWithFormerMantis,
        GardenTile::GrassWithOakAndFunnyEgg,
        GardenTile::GrassWithOakAndFormerMantis,
        GardenTile::FunnyEggWithCandle,
        GardenTile::FormerMantisWithCandle,
        GardenTile::FunnyEggWithSpruce,
        GardenTile::FormerMantisWithSpruce,
        GardenTile::GrassWithFunnyEggs,
        GardenTile::SandWithFunnyEggs,
        GardenTile::SeaWithFunnyEggs,
        GardenTile::Campfire,
        GardenTile::Tent,
        GardenTile::Snow,
        GardenTile::ChristmasTree,
        GardenTile::ChristmasTreeWithGift,
        GardenTile::SnowWithOldHouse,
        GardenTile::SnowWithHouse1,
        GardenTile::SnowWithWildBerries,
        GardenTile::SnowWithGarden,
        GardenTile::SnowWithFunnyEgg,
        GardenTile::SnowWithFormerMantis,
        GardenTile::Snowman,
        GardenTile::Gift,
        GardenTile::Glacier,
        GardenTile::GlacierWithFormerMantis,
        GardenTile::GlacierWithFunnyEgg,
        GardenTile::GlaciersWithFormerMantis,
        GardenTile::GlaciersWithFunnyEgg,
        GardenTile::SnowWithCampfire,
        GardenTile::SnowWithOutdoorTable,
        GardenTile::FunnyEggChristmas,
        GardenTile::FormerMantisChristmas,
        GardenTile::BlockOfFlats,
        GardenTile::Sauna,
        GardenTile::SaunaWithFormerMantis,
        GardenTile::SaunaWithFunnyEgg,
        GardenTile::Streetlight,
        GardenTile::StreetlightOnSand,
        GardenTile::StreetlightInTheSea,
        GardenTile::StreetlightWithFormerMantis,
        GardenTile::StreetlightWithFormerMantisOnSand,
        GardenTile::StreetlightWithFunnyEgg,
        GardenTile::StreetlightWithFunnyEggOnSand,
        GardenTile::Island,
        GardenTile::IslandWithFormerMantis,
        GardenTile::IslandWithFunnyEgg,
    ];

    fn label(self) -> &'static str {
        match self {
            GardenTile::Grass => "Grass",
            GardenTile::Spruce => "Spruce",
            GardenTile::OutdoorTable => "Outdoor table",
            GardenTile::Sand => "Sand",
            GardenTile::Sea => "Sea",
            GardenTile::BoatSea => "Boat in the sea",
            GardenTile::OldHouse => "Old house",
            GardenTile::House1 => "House",
            GardenTile::WildBerries => "House with berries",
            GardenTile::Garden => "House with garden",
            GardenTile::SandOldHouse => "Old house on sand",
            GardenTile::SandHouse1 => "House on sand",
            GardenTile::SandWildBerries => "House with berries on sand",
            GardenTile::SandGarden => "House with garden on sand",
            GardenTile::FunnyEgg => "FunnyEgg",
            GardenTile::SandFunnyEgg => "FunnyEgg on sand",
            GardenTile::SeaFunnyEgg => "FunnyEgg in the sea",
            GardenTile::FormerMantis => "FormerMantis",
            GardenTile::SandFormerMantis => "FormerMantis on sand",
            GardenTile::SeaFormerMantis => "FormerMantis in the sea",
            GardenTile::GrassWithBoat => "Grass with boat",
            GardenTile::SeaWithBridge => "Sea with bridge",
            GardenTile::BoatWithFunnyEgg => "Boat with FunnyEgg",
            GardenTile::BoatWithFormerMantis => "Boat with FormerMantis",
            GardenTile::BoatWithFunnyEggOnTheSea => "Boat with FunnyEgg in the sea",
            GardenTile::BoatWithFormerMantisOnTheSea => "Boat with FormerMantis in the sea",
            GardenTile::TreeWithFunnyEgg => "Tree with FunnyEgg",
            GardenTile::TreeWithFormerMantis => "Tree with FormerMantis",
            GardenTile::SequoiaWithFunnyEgg => "Sequoia with FunnyEgg",
            GardenTile::SequoiaWithFormerMantis => "Sequoia with FormerMantis",
            GardenTile::GrassWithOakAndFunnyEgg => "Grass with oak and FunnyEgg",
            GardenTile::GrassWithOakAndFormerMantis => "Grass with oak and FormerMantis",
            GardenTile::FunnyEggWithCandle => "FunnyEgg with candle",
            GardenTile::FormerMantisWithCandle => "FormerMantis with candle",
            GardenTile::FunnyEggWithSpruce => "FunnyEgg with spruce",
            GardenTile::FormerMantisWithSpruce => "FormerMantis with spruce",
            GardenTile::GrassWithFunnyEggs => "Grass with FunnyEggs",
            GardenTile::SandWithFunnyEggs => "Sand with FunnyEggs",
            GardenTile::SeaWithFunnyEggs => "Sea with FunnyEggs",
            GardenTile::Campfire => "Campfire",
            GardenTile::Tent => "Tent",
            GardenTile::Snow => "Snow",
            GardenTile::ChristmasTree => "Christmas tree",
            GardenTile::ChristmasTreeWithGift => "Christmas tree with a gift",
            GardenTile::SnowWithOldHouse => "Old house",
            GardenTile::SnowWithHouse1 => "House",
            GardenTile::SnowWithWildBerries => "House with berries",
            GardenTile::SnowWithGarden => "House with garden",
            GardenTile::SnowWithFunnyEgg => "FunnyEgg",
            GardenTile::SnowWithFormerMantis => "FormerMantis",
            GardenTile::Snowman => "Snowman",
            GardenTile::Gift => "Gift",
            GardenTile::Glacier => "Candy cane",
            GardenTile::GlacierWithFormerMantis => "Candy cane with FormerMantis",
            GardenTile::GlacierWithFunnyEgg => "Candy cane with FunnyEgg",
            GardenTile::GlaciersWithFormerMantis => "Candy canes with FormerMantis",
            GardenTile::GlaciersWithFunnyEgg => "Candy canes with FunnyEgg",
            GardenTile::SnowWithCampfire => "Campfire",
            GardenTile::SnowWithOutdoorTable => "Outdoor table",
            GardenTile::FunnyEggChristmas => "Christmas tree with a gift and FunnyEgg",
            GardenTile::FormerMantisChristmas => "Christmas tree with a gift and FormerMantis",
            GardenTile::BlockOfFlats => "Block of flats",
            GardenTile::Sauna => "Sauna",
            GardenTile::SaunaWithFormerMantis => "Sauna with FormerMantis",
            GardenTile::SaunaWithFunnyEgg => "Sauna with FunnyEgg",
            GardenTile::Streetlight => "Streetlight",
            GardenTile::StreetlightOnSand => "Streetlight on sand",
            GardenTile::StreetlightInTheSea => "Streetlight in the sea",
            GardenTile::StreetlightWithFormerMantis => "Streetlight with FormerMantis",
            GardenTile::StreetlightWithFormerMantisOnSand => {
                "Streetlight with FormerMantis on sand"
            }
            GardenTile::StreetlightWithFunnyEgg => "Streetlight with FunnyEgg",
            GardenTile::StreetlightWithFunnyEggOnSand => "Streetlight with FunnyEgg on sand",
            GardenTile::Island => "Island",
            GardenTile::IslandWithFormerMantis => "Island with FormerMantis",
            GardenTile::IslandWithFunnyEgg => "Island with FunnyEgg",
        }
    }

    /// Комбинация клавиш для клетки в Classic Set.
    /// У клеток других наборов (костёр, палатка, ёлки) её нет.
    fn classic_shortcut(self) -> Option<TileShortcut> {
        use egui::Key;
        fn shortcut(group: egui::Key, digits: &'static [egui::Key]) -> TileShortcut {
            TileShortcut { group, digits }
        }
        Some(match self {
            GardenTile::Grass => shortcut(Key::G, &[]),
            GardenTile::Spruce => shortcut(Key::G, &[Key::Num8]),
            GardenTile::OutdoorTable => shortcut(Key::G, &[Key::Num9]),
            GardenTile::Sand => shortcut(Key::S, &[]),
            GardenTile::Sea => shortcut(Key::W, &[]),
            GardenTile::BoatSea => shortcut(Key::W, &[Key::Num6]),
            GardenTile::OldHouse => shortcut(Key::G, &[Key::Num4]),
            GardenTile::House1 => shortcut(Key::G, &[Key::Num1]),
            GardenTile::WildBerries => shortcut(Key::G, &[Key::Num2]),
            GardenTile::Garden => shortcut(Key::G, &[Key::Num3]),
            GardenTile::FunnyEgg => shortcut(Key::G, &[Key::Num5]),
            GardenTile::FormerMantis => shortcut(Key::G, &[Key::Num7]),
            GardenTile::SandFunnyEgg => shortcut(Key::S, &[Key::Num5]),
            GardenTile::SandFormerMantis => shortcut(Key::S, &[Key::Num7]),
            GardenTile::SandOldHouse => shortcut(Key::S, &[Key::Num4]),
            GardenTile::SandHouse1 => shortcut(Key::S, &[Key::Num1]),
            GardenTile::SandWildBerries => shortcut(Key::S, &[Key::Num2]),
            GardenTile::SandGarden => shortcut(Key::S, &[Key::Num3]),
            GardenTile::SeaFunnyEgg => shortcut(Key::W, &[Key::Num5]),
            GardenTile::SeaFormerMantis => shortcut(Key::W, &[Key::Num7]),
            GardenTile::GrassWithBoat => shortcut(Key::G, &[Key::Num6]),
            GardenTile::SeaWithBridge => shortcut(Key::W, &[Key::Num1, Key::Num3]),
            GardenTile::BoatWithFunnyEgg => shortcut(Key::G, &[Key::Num1, Key::Num0]),
            GardenTile::BoatWithFormerMantis => shortcut(Key::G, &[Key::Num1, Key::Num2]),
            GardenTile::BoatWithFunnyEggOnTheSea => shortcut(Key::W, &[Key::Num1, Key::Num0]),
            GardenTile::BoatWithFormerMantisOnTheSea => shortcut(Key::W, &[Key::Num1, Key::Num2]),
            GardenTile::TreeWithFunnyEgg => shortcut(Key::G, &[Key::Num1, Key::Num1]),
            GardenTile::TreeWithFormerMantis => shortcut(Key::G, &[Key::Num1, Key::Num3]),
            GardenTile::SequoiaWithFunnyEgg => shortcut(Key::G, &[Key::Num1, Key::Num4]),
            GardenTile::SequoiaWithFormerMantis => shortcut(Key::G, &[Key::Num1, Key::Num5]),
            GardenTile::GrassWithOakAndFunnyEgg => shortcut(Key::G, &[Key::Num1, Key::Num6]),
            GardenTile::GrassWithOakAndFormerMantis => shortcut(Key::G, &[Key::Num1, Key::Num7]),
            GardenTile::FunnyEggWithCandle => shortcut(Key::G, &[Key::Num1, Key::Num8]),
            GardenTile::FormerMantisWithCandle => shortcut(Key::G, &[Key::Num1, Key::Num9]),
            GardenTile::FunnyEggWithSpruce => shortcut(Key::G, &[Key::Num2, Key::Num0]),
            GardenTile::FormerMantisWithSpruce => shortcut(Key::G, &[Key::Num2, Key::Num1]),
            GardenTile::GrassWithFunnyEggs => shortcut(Key::G, &[Key::Num2, Key::Num2]),
            GardenTile::SandWithFunnyEggs => shortcut(Key::S, &[Key::Num8]),
            GardenTile::SeaWithFunnyEggs => shortcut(Key::W, &[Key::Num8]),
            _ => return None,
        })
    }

    fn classic_tile_for_shortcut(group: egui::Key, digits: &[egui::Key]) -> Option<GardenTile> {
        GardenTile::ALL.iter().copied().find(|tile| {
            tile.classic_shortcut()
                .is_some_and(|shortcut| shortcut.group == group && shortcut.digits == digits)
        })
    }

    fn has_longer_classic_shortcut(group: egui::Key, digits: &[egui::Key]) -> bool {
        GardenTile::ALL.iter().any(|tile| {
            tile.classic_shortcut().is_some_and(|shortcut| {
                shortcut.group == group
                    && shortcut.digits.len() > digits.len()
                    && shortcut.digits.starts_with(digits)
            })
        })
    }
}

/// Картинки классического набора — только для показа в меню.
const CLASSIC_SET_TILES: &[GardenTile] = &[
    GardenTile::Grass,
    GardenTile::Spruce,
    GardenTile::OutdoorTable,
    GardenTile::Sand,
    GardenTile::Sea,
    GardenTile::BoatSea,
    GardenTile::OldHouse,
    GardenTile::House1,
    GardenTile::WildBerries,
    GardenTile::Garden,
    GardenTile::SandOldHouse,
    GardenTile::SandHouse1,
    GardenTile::SandWildBerries,
    GardenTile::SandGarden,
    GardenTile::FunnyEgg,
    GardenTile::SandFunnyEgg,
    GardenTile::SeaFunnyEgg,
    GardenTile::FormerMantis,
    GardenTile::SandFormerMantis,
    GardenTile::SeaFormerMantis,
    GardenTile::GrassWithBoat,
    GardenTile::SeaWithBridge,
    GardenTile::BoatWithFunnyEgg,
    GardenTile::BoatWithFormerMantis,
    GardenTile::BoatWithFunnyEggOnTheSea,
    GardenTile::BoatWithFormerMantisOnTheSea,
    GardenTile::TreeWithFunnyEgg,
    GardenTile::TreeWithFormerMantis,
    GardenTile::SequoiaWithFunnyEgg,
    GardenTile::SequoiaWithFormerMantis,
    GardenTile::GrassWithOakAndFunnyEgg,
    GardenTile::GrassWithOakAndFormerMantis,
    GardenTile::FunnyEggWithCandle,
    GardenTile::FormerMantisWithCandle,
    GardenTile::FunnyEggWithSpruce,
    GardenTile::FormerMantisWithSpruce,
    GardenTile::GrassWithFunnyEggs,
    GardenTile::SandWithFunnyEggs,
    GardenTile::SeaWithFunnyEggs,
];

/// Картинки рождественского набора — только для показа в меню.
const CHRISTMAS_SET_TILES: &[GardenTile] = &[
    GardenTile::Snow,
    GardenTile::ChristmasTree,
    GardenTile::ChristmasTreeWithGift,
    GardenTile::Snowman,
    GardenTile::Gift,
    GardenTile::Glacier,
    GardenTile::GlacierWithFormerMantis,
    GardenTile::GlacierWithFunnyEgg,
    GardenTile::GlaciersWithFormerMantis,
    GardenTile::GlaciersWithFunnyEgg,
    GardenTile::SnowWithCampfire,
    GardenTile::SnowWithOutdoorTable,
    GardenTile::SnowWithOldHouse,
    GardenTile::SnowWithHouse1,
    GardenTile::SnowWithWildBerries,
    GardenTile::SnowWithGarden,
    GardenTile::SnowWithFunnyEgg,
    GardenTile::SnowWithFormerMantis,
    GardenTile::FunnyEggChristmas,
    GardenTile::FormerMantisChristmas,
];

/// Картинки летнего набора — только для показа в меню.
const SUMMER_CAMPING_SET_TILES: &[GardenTile] = &[GardenTile::Campfire, GardenTile::Tent];

/// Картинки набора Illyo City Set — только для показа в меню.
const ILLYO_CITY_SET_TILES: &[GardenTile] = &[
    GardenTile::BlockOfFlats,
    GardenTile::Sauna,
    GardenTile::SaunaWithFormerMantis,
    GardenTile::SaunaWithFunnyEgg,
    GardenTile::Streetlight,
    GardenTile::StreetlightOnSand,
    GardenTile::StreetlightInTheSea,
    GardenTile::StreetlightWithFormerMantis,
    GardenTile::StreetlightWithFormerMantisOnSand,
    GardenTile::StreetlightWithFunnyEgg,
    GardenTile::StreetlightWithFunnyEggOnSand,
];

/// Картинки набора Island — только для показа в меню.
const ISLAND_SET_TILES: &[GardenTile] = &[
    GardenTile::Island,
    GardenTile::IslandWithFormerMantis,
    GardenTile::IslandWithFunnyEgg,
];

/// Наборы существуют только визуально: это подписи и списки картинок
/// для меню. В клетках поля набор не хранится — только сама картинка.
const PICTURE_SETS: &[(&str, &[GardenTile])] = &[
    ("Classic Set", CLASSIC_SET_TILES),
    ("Christmas Set 2027", CHRISTMAS_SET_TILES),
    ("Summer Camping Set", SUMMER_CAMPING_SET_TILES),
    ("Illyo City Set", ILLYO_CITY_SET_TILES),
    ("Island", ISLAND_SET_TILES),
];

/// Выделенные клетки поля. Размер поля может быть любым из `FIELD_SIZES`,
/// поэтому храним индексы, а не битовую маску.
/// Shift+клик добавляет или убирает клетку, Ctrl+A выделяет всё поле,
/// Ctrl+D добавляет следующую клетку с таким же рисунком.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
struct GardenSelection {
    cells: std::collections::BTreeSet<usize>,
    /// Главная (активная) клетка выделения: двигается вместе с выделением.
    main: Option<usize>,
}

impl GardenSelection {
    fn all(cell_count: usize) -> Self {
        Self {
            cells: (0..cell_count).collect(),
            main: (cell_count > 0).then_some(0),
        }
    }

    fn one(index: usize) -> Self {
        Self {
            cells: [index].into_iter().collect(),
            main: Some(index),
        }
    }

    /// Верхняя половина поля — первая половина всех строк.
    fn upper_half(cell_count: usize) -> Self {
        Self {
            cells: (0..cell_count / 2).collect(),
            main: (cell_count / 2 > 0).then_some(0),
        }
    }

    fn toggled(mut self, index: usize) -> Self {
        if self.cells.remove(&index) {
            if self.main == Some(index) {
                self.main = self.cells.last().copied();
            }
        } else {
            self.cells.insert(index);
            self.main = Some(index);
        }
        self
    }

    fn with(mut self, index: usize) -> Self {
        self.cells.insert(index);
        self.main = Some(index);
        self
    }

    fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }

    #[cfg(test)]
    fn len(&self) -> usize {
        self.cells.len()
    }

    fn contains(&self, index: usize) -> bool {
        self.cells.contains(&index)
    }
}

/// Состояние поля для Undo/Redo: картинки в клетках и выделение.
#[derive(Clone, PartialEq, Eq, Debug)]
struct GardenState {
    tiles: Vec<GardenTile>,
    selection: GardenSelection,
}

struct App {
    /// Текущий режим: обычное поле или просмотр «Will go to Ilahandiya».
    mode: AppMode,
    /// Полная обрезанная картинка a1.png для режима «Will go to Ilahandiya».
    /// Загружается только при открытии режима, чтобы не тормозить запуск.
    ilahandiya_texture: Option<egui::TextureHandle>,
    /// Целевая позиция прокрутки режима в кусках (не ограничена,
    /// чтобы поворот через стык 64→1 шёл в нужную сторону).
    ilahandiya_target_slice: i64,
    /// Текущая плавная позиция: догоняет целевую, чтобы поворот
    /// выглядел как движение, а не как мгновенная смена картинки.
    ilahandiya_position: f32,
    /// Индекс набора в `PICTURE_SETS`: влияет только на меню, не на поле.
    picture_set: usize,
    picture_set_menu_open: bool,
    /// Выбранный размер поля и состояние его меню.
    field_size: usize,
    field_size_menu_open: bool,
    /// Выбранная мелодия и её меню.
    music: music::MusicPlayer,
    music_menu_open: bool,
    /// Увеличение поля колёсиком и смещение при перетаскивании.
    board_zoom: f32,
    board_pan: egui::Vec2,
    /// Группа (Alt+G / Alt+S / Alt+W), выбранная последней,
    /// чтобы следующие цифры выбрали вариант внутри неё.
    classic_group: Option<egui::Key>,
    /// Уже набранные цифры после группы (например, «1» перед «0»).
    classic_digits: Vec<egui::Key>,
    /// Готовые текстуры картинок. Создаются по мере надобности:
    /// при запуске грузится только то, что реально видно на экране.
    tile_textures: HashMap<GardenTile, egui::TextureHandle>,
    garden_tiles: Vec<GardenTile>,
    garden_selection: GardenSelection,
    /// Состояния до изменений — для Ctrl+Z;
    /// состояния после отмены — для Ctrl+Y.
    undo_stack: Vec<GardenState>,
    redo_stack: Vec<GardenState>,
    garden_saved: Option<String>,
    garden_error: Option<String>,
    garden_rx: Option<Receiver<GardenSaveOutcome>>,
}

/// Результат фонового сохранения IlahandGarden.
enum GardenSaveOutcome {
    Cancelled,
    Saved(PathBuf),
    Failed(String),
}

impl App {
    fn new(_ctx: &egui::Context) -> Self {
        Self {
            mode: AppMode::Garden,
            ilahandiya_texture: None,
            ilahandiya_target_slice: 0,
            ilahandiya_position: 0.0,
            picture_set: 0,
            picture_set_menu_open: false,
            field_size: DEFAULT_GARDEN_SIZE,
            field_size_menu_open: false,
            music: music::MusicPlayer::new(music::DEFAULT_MELODY),
            music_menu_open: false,
            board_zoom: MIN_BOARD_ZOOM,
            board_pan: egui::Vec2::ZERO,
            classic_group: None,
            classic_digits: Vec::new(),
            tile_textures: HashMap::new(),
            garden_tiles: vec![GardenTile::Grass; DEFAULT_GARDEN_CELLS],
            garden_selection: GardenSelection::default(),
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            garden_saved: None,
            garden_error: None,
            garden_rx: None,
        }
    }

    /// Загружает текстуру картинки при первом показе и возвращает её id.
    fn tile_texture_id(&mut self, ctx: &egui::Context, tile: GardenTile) -> egui::TextureId {
        if !self.tile_textures.contains_key(&tile) {
            let (name, bytes) = tile_image(tile);
            let texture = load_cropped_texture(ctx, name, bytes);
            self.tile_textures.insert(tile, texture);
        }
        self.tile_textures[&tile].id()
    }

    /// Для a1.png берём только полностью непрозрачную область:
    /// полупрозрачный край давал бы видимую линию на стыке 64 и 1.
    fn ensure_ilahandiya_texture(&mut self, ctx: &egui::Context) {
        if self.ilahandiya_texture.is_none() {
            self.ilahandiya_texture = Some(load_opaque_cropped_texture(
                ctx,
                "will_go_to_ilahandiya_a1",
                include_bytes!("../assets/new_mode/a1.png"),
            ));
        }
    }

    fn cell_count(&self) -> usize {
        self.field_size * self.field_size
    }

    fn open_will_go_to_ilahandiya(&mut self, ctx: &egui::Context) {
        self.mode = AppMode::WillGoToIlahandiya;
        // При открытии режима всегда показываются куски 1–16.
        self.ilahandiya_target_slice = 0;
        self.ilahandiya_position = 0.0;
        self.picture_set_menu_open = false;
        self.field_size_menu_open = false;
        self.music_menu_open = false;
        self.ensure_ilahandiya_texture(ctx);
    }

    /// Сдвинуть окно режима на один кусок влево (-1) или вправо (+1).
    /// Куски идут по кругу: после 49–64 идёт 50–64,1.
    fn scroll_will_go(&mut self, delta: isize) {
        self.ilahandiya_target_slice += delta as i64;
    }

    /// Плавно догоняет текущую позицию до целевой. Вызывается каждый кадр,
    /// пока идёт «поворот».
    fn advance_ilahandiya_turn(&mut self, ctx: &egui::Context) {
        let target = self.ilahandiya_target_slice as f32;
        let diff = target - self.ilahandiya_position;
        if diff.abs() <= 0.001 {
            self.ilahandiya_position = target;
            return;
        }
        let dt = ctx.input(|input| input.stable_dt).clamp(0.001, 0.05);
        let factor = 1.0 - (-12.0_f32 * dt).exp();
        self.ilahandiya_position += diff * factor;
        if (target - self.ilahandiya_position).abs() < 0.002 {
            self.ilahandiya_position = target;
        }
        ctx.request_repaint();
    }

    /// Подпись видимых кусков для тестов: «1-16», «49-64», «50-64,1» и т.д.
    #[cfg(test)]
    fn ilahandiya_visible_label(&self) -> String {
        let first_slice = self.ilahandiya_target_slice.rem_euclid(ILAHANDIYA_SLICES as i64) as usize;
        let first = first_slice + 1;
        let end = first_slice + ILAHANDIYA_VISIBLE_SLICES;
        if end <= ILAHANDIYA_SLICES {
            format!("Pieces {}-{} of {}", first, end, ILAHANDIYA_SLICES)
        } else {
            let last = end - ILAHANDIYA_SLICES;
            if first == ILAHANDIYA_SLICES {
                format!("Pieces {},1-{} of {}", first, last, ILAHANDIYA_SLICES)
            } else if last == 1 {
                format!("Pieces {}-{},1 of {}", first, ILAHANDIYA_SLICES, ILAHANDIYA_SLICES)
            } else {
                format!(
                    "Pieces {}-{},{}-{} of {}",
                    first, ILAHANDIYA_SLICES, 1, last, ILAHANDIYA_SLICES
                )
            }
        }
    }

    /// Экран режима «Will go to Ilahandiya»: 16 из 64 узких кусков a1.png
    /// без растяжения занимают почти всю высоту окна и стоят по центру,
    /// как поле в IlahandGarden. Куски листаются стрелками клавиатуры
    /// по кругу.
    fn show_will_go_to_ilahandiya(&mut self, ui: &mut egui::Ui) {
        self.ensure_ilahandiya_texture(ui.ctx());
        self.advance_ilahandiya_turn(ui.ctx());
        let (texture_id, texture_size) = {
            let texture = self
                .ilahandiya_texture
                .as_ref()
                .expect("a1 texture must be loaded");
            (texture.id(), texture.size_vec2())
        };
        let image_height = texture_size.y.max(1.0);
        let image_width = texture_size.x.max(1.0);
        // Пропорции 16 кусков из 64: они заполняют окно целиком.
        let group_aspect = image_width / image_height * ILAHANDIYA_VISIBLE_SLICES as f32
            / ILAHANDIYA_SLICES as f32;

        ui.add_space(6.0);
        ui.heading("Will go to Ilahandiya");
        ui.add_space(10.0);

        // Окно с пропорциями 16 кусков вписывается в свободное место
        // центральной панели и центрируется.
        let max_width = (ui.available_width() - 12.0).max(100.0);
        let max_height = (ui.available_height() - 16.0).max(80.0);
        let viewport_width = max_width.min(max_height * group_aspect);
        let viewport_height = viewport_width / group_aspect;
        ui.horizontal(|ui| {
            let left_pad = ((ui.available_width() - viewport_width) / 2.0).max(0.0);
            ui.add_space(left_pad);

            let (viewport, _) = ui.allocate_exact_size(
                egui::vec2(viewport_width, viewport_height),
                egui::Sense::hover(),
            );
            let painter = ui.painter().with_clip_rect(viewport);
            // Каждый кусок — 1/16 ширины окна, без растяжения;
            // номера кусков идут по кругу (после 64 снова 1).
            // Дробная позиция сдвигает все куски вбок: при нажатии стрелки
            // панорама плавно «поворачивается», а не перескакивает.
            let slice_width = viewport_width / ILAHANDIYA_VISIBLE_SLICES as f32;
            let position = self.ilahandiya_position;
            let base = position.floor();
            let frac = position - base;
            let base_index = base as i64;
            for offset in 0..=ILAHANDIYA_VISIBLE_SLICES {
                let x = viewport.left() + (offset as f32 - frac) * slice_width;
                if x >= viewport.right() - 0.001 {
                    continue;
                }
                let slice = (base_index + offset as i64)
                    .rem_euclid(ILAHANDIYA_SLICES as i64) as usize;
                let min = egui::pos2(x, viewport.top());
                let slice_rect =
                    egui::Rect::from_min_size(min, egui::vec2(slice_width, viewport_height));
                let uv = egui::Rect::from_min_max(
                    egui::pos2(slice as f32 / ILAHANDIYA_SLICES as f32, 0.0),
                    egui::pos2((slice + 1) as f32 / ILAHANDIYA_SLICES as f32, 1.0),
                );
                painter.image(texture_id, slice_rect, uv, egui::Color32::WHITE);
            }
            painter.rect_stroke(
                viewport,
                egui::CornerRadius::ZERO,
                egui::Stroke::new(1.5_f32, egui::Color32::from_rgb(30, 80, 35)),
                egui::StrokeKind::Outside,
            );
        });
    }

    /// Сменить размер поля. Совпадающие клетки сохраняются, новые
    /// заполняются травой. Выделение и история отмены сбрасываются.
    fn set_field_size(&mut self, size: usize) {
        if size == self.field_size {
            return;
        }
        let old_size = self.field_size;
        let overlap = old_size.min(size);
        let mut tiles = vec![GardenTile::Grass; size * size];
        for row in 0..overlap {
            for col in 0..overlap {
                tiles[row * size + col] = self.garden_tiles[row * old_size + col];
            }
        }
        self.field_size = size;
        self.garden_tiles = tiles;
        self.garden_selection = GardenSelection::default();
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.garden_saved = None;
        self.garden_error = None;
        self.board_zoom = MIN_BOARD_ZOOM;
        self.board_pan = egui::Vec2::ZERO;
    }

    /// Не даём пустой области вокруг поля уехать внутрь окна.
    fn clamp_board_pan(&mut self, viewport: egui::Rect) {
        let board_side = viewport.width() * self.board_zoom;
        let max_pan = ((board_side - viewport.width()) / 2.0).max(0.0);
        self.board_pan.x = self.board_pan.x.clamp(-max_pan, max_pan);
        self.board_pan.y = self.board_pan.y.clamp(-max_pan, max_pan);
    }

    /// Насколько далеко поле можно сдвинуть при текущем увеличении.
    fn board_max_pan(&self, viewport: egui::Rect) -> f32 {
        let board_side = viewport.width() * self.board_zoom;
        ((board_side - viewport.width()) / 2.0).max(0.0)
    }

    /// Положение полосы прокрутки: 0 — начало поля, 1 — конец.
    fn board_scroll_position(&self, viewport: egui::Rect, vertical: bool) -> f32 {
        let max_pan = self.board_max_pan(viewport);
        if max_pan <= 0.0 {
            return 0.0;
        }
        let pan = if vertical {
            self.board_pan.y
        } else {
            self.board_pan.x
        };
        ((max_pan - pan) / (2.0 * max_pan)).clamp(0.0, 1.0)
    }

    /// Переместить поле в положение полосы прокрутки: 0 — начало, 1 — конец.
    fn set_board_scroll_position(&mut self, viewport: egui::Rect, vertical: bool, position: f32) {
        let max_pan = self.board_max_pan(viewport);
        let pan = max_pan - position.clamp(0.0, 1.0) * 2.0 * max_pan;
        if vertical {
            self.board_pan.y = pan;
        } else {
            self.board_pan.x = pan;
        }
        self.clamp_board_pan(viewport);
    }

    /// Полоса прокрутки справа или снизу от поля.
    fn show_board_scrollbar(
        &mut self,
        ui: &mut egui::Ui,
        rect: egui::Rect,
        viewport: egui::Rect,
        vertical: bool,
    ) {
        let id = ui.id().with(("board_scrollbar", vertical));
        let response = ui.interact(rect, id, egui::Sense::click_and_drag());
        let track = rect.shrink(2.0);
        let track_len = if vertical {
            track.height()
        } else {
            track.width()
        };
        let visible_fraction = 1.0 / self.board_zoom;
        let thumb_len = (track_len * visible_fraction).clamp(16.0, track_len);
        let travel = track_len - thumb_len;

        if travel > 0.0 {
            if response.dragged() {
                let delta = if vertical {
                    response.drag_delta().y
                } else {
                    response.drag_delta().x
                };
                if delta != 0.0 {
                    let position = self.board_scroll_position(viewport, vertical) + delta / travel;
                    self.set_board_scroll_position(viewport, vertical, position);
                }
            } else if response.clicked() {
                if let Some(pointer) = response.interact_pointer_pos() {
                    let pointer_pos = if vertical {
                        pointer.y - track.top()
                    } else {
                        pointer.x - track.left()
                    };
                    self.set_board_scroll_position(viewport, vertical, pointer_pos / track_len);
                }
            }
        }

        let position = self.board_scroll_position(viewport, vertical);
        let thumb_min = if vertical {
            track.min + egui::vec2(0.0, position * travel)
        } else {
            track.min + egui::vec2(position * travel, 0.0)
        };
        let thumb = egui::Rect::from_min_size(
            thumb_min,
            if vertical {
                egui::vec2(track.width(), thumb_len)
            } else {
                egui::vec2(thumb_len, track.height())
            },
        );

        let visuals = ui.visuals();
        let track_color = visuals.extreme_bg_color;
        let thumb_color = if response.hovered() || response.dragged() {
            visuals.widgets.hovered.bg_fill
        } else {
            visuals.widgets.inactive.bg_fill
        };
        let painter = ui
            .painter()
            .with_clip_rect(rect.intersect(ui.painter().clip_rect()));
        painter.rect_filled(track, egui::CornerRadius::same(4), track_color);
        painter.rect_filled(thumb, egui::CornerRadius::same(4), thumb_color);
    }

    /// Увеличить/уменьшить поле колёсиком вокруг позиции курсора.
    fn zoom_board(&mut self, scroll: f32, pointer: egui::Pos2, viewport: egui::Rect) {
        let old_zoom = self.board_zoom;
        let new_zoom = (old_zoom * (scroll * 0.002).exp()).clamp(MIN_BOARD_ZOOM, MAX_BOARD_ZOOM);
        if (new_zoom - old_zoom).abs() < f32::EPSILON {
            return;
        }
        let old_side = viewport.width() * old_zoom;
        let old_center = viewport.center() + self.board_pan;
        let old_min = old_center - egui::vec2(old_side / 2.0, old_side / 2.0);
        let old_cell = old_side / self.field_size as f32;

        let new_side = viewport.width() * new_zoom;
        let new_cell = new_side / self.field_size as f32;
        let board_pos = (pointer - old_min) / old_cell;
        let new_min = pointer - board_pos * new_cell;
        let new_center = new_min + egui::vec2(new_side / 2.0, new_side / 2.0);

        self.board_zoom = new_zoom;
        self.board_pan = new_center - viewport.center();
        self.clamp_board_pan(viewport);
    }

    /// Сдвинуть всё выделение на одну клетку в заданном направлении.
    /// Главная клетка двигается вместе с выделением.
    /// Если хотя бы одна клетка выходит за поле, выделение не меняется.
    fn move_selection(&mut self, dx: isize, dy: isize) {
        if self.garden_selection.is_empty() {
            return;
        }
        let size = self.field_size as isize;
        let mut moved = GardenSelection::default();
        for &index in &self.garden_selection.cells {
            let row = index as isize / size;
            let col = index as isize % size;
            let new_row = row + dy;
            let new_col = col + dx;
            if new_row < 0 || new_row >= size || new_col < 0 || new_col >= size {
                return;
            }
            moved.cells.insert((new_row * size + new_col) as usize);
        }
        moved.main = self.garden_selection.main.map(|index| {
            let row = index as isize / size;
            let col = index as isize % size;
            ((row + dy) * size + (col + dx)) as usize
        });
        self.garden_selection = moved;
    }

    /// Верхний левый угол текущего выделения — от него строится квадрат.
    fn selection_top_left(&self) -> Option<(usize, usize)> {
        self.garden_selection
            .cells
            .iter()
            .fold(None, |bounds, &index| {
                let row = index / self.field_size;
                let col = index % self.field_size;
                Some(match bounds {
                    Some((top, left)) => (top.min(row), left.min(col)),
                    None => (row, col),
                })
            })
    }

    /// Ctrl+цифра или Ctrl+Shift+цифра: выделить квадрат нужной стороны
    /// от верхнего левого угла текущего выделения.
    /// Если квадрат не помещается — выделить всё.
    fn select_square(&mut self, side: usize) {
        let size = self.field_size;
        let Some((top, left)) = self.selection_top_left() else {
            self.garden_selection = GardenSelection::all(self.cell_count());
            return;
        };
        if side == 0 || side > size || top + side > size || left + side > size {
            self.garden_selection = GardenSelection::all(self.cell_count());
            return;
        }
        let mut selection = GardenSelection::default();
        for row in top..top + side {
            for col in left..left + side {
                selection = selection.with(row * size + col);
            }
        }
        self.garden_selection = selection;
    }

    /// Верхняя панель с кнопкой выбора набора картинок.
    fn show_top_bar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("picture_set_top").show(ctx, |ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button(PICTURE_SETS[self.picture_set].0).clicked() {
                    self.picture_set_menu_open = !self.picture_set_menu_open;
                    self.field_size_menu_open = false;
                    self.music_menu_open = false;
                }
            });
        });
    }

    /// Список наборов картинок открывается справа от кнопки набора.
    /// Набор только меняет содержимое меню и не влияет на поле.
    fn show_picture_set_menu(&mut self, ctx: &egui::Context) {
        if !self.picture_set_menu_open {
            return;
        }
        egui::SidePanel::right("picture_set_menu")
            .resizable(false)
            .default_width(190.0)
            .show(ctx, |ui| {
                ui.add_space(6.0);
                ui.heading("Picture set");
                ui.add_space(4.0);
                ui.separator();
                let width = ui.available_width();
                for (index, (label, _)) in PICTURE_SETS.iter().enumerate() {
                    if ui
                        .add(
                            egui::Button::new(*label)
                                .selected(self.picture_set == index)
                                .min_size(egui::vec2(width, 0.0)),
                        )
                        .clicked()
                    {
                        self.picture_set = index;
                        self.picture_set_menu_open = false;
                    }
                }
            });
    }

    /// Меню размера поля открывается кнопкой под «Сохранить как PNG».
    /// Доступны поля 8×8(Classic), 16×16(Big Territory) и 32×32(Map).
    fn show_field_size_menu(&mut self, ctx: &egui::Context) {
        if !self.field_size_menu_open {
            return;
        }
        egui::SidePanel::right("field_size_menu")
            .resizable(false)
            .default_width(190.0)
            .show(ctx, |ui| {
                ui.add_space(6.0);
                ui.heading("Field size");
                ui.add_space(4.0);
                ui.separator();
                let width = ui.available_width();
                for (label, size) in FIELD_SIZES {
                    if ui
                        .add(
                            egui::Button::new(*label)
                                .selected(self.field_size == *size)
                                .min_size(egui::vec2(width, 0.0)),
                        )
                        .clicked()
                    {
                        self.set_field_size(*size);
                        self.field_size_menu_open = false;
                    }
                }
            });
    }

    /// Меню музыки: список мелодий, выбранная помечена как активная.
    fn show_music_menu(&mut self, ctx: &egui::Context) {
        if !self.music_menu_open {
            return;
        }
        egui::SidePanel::right("music_menu")
            .resizable(false)
            .default_width(190.0)
            .show(ctx, |ui| {
                ui.add_space(6.0);
                ui.heading("Music");
                ui.add_space(4.0);
                ui.separator();
                let width = ui.available_width();
                for (index, label) in music::MELODY_NAMES.iter().enumerate() {
                    if ui
                        .add(
                            egui::Button::new(*label)
                                .selected(self.music.selected() == index)
                                .min_size(egui::vec2(width, 0.0)),
                        )
                        .clicked()
                    {
                        self.music.select(index);
                        self.music_menu_open = false;
                    }
                }
            });
    }

    fn show_garden(&mut self, ctx: &egui::Context) {
        egui::SidePanel::left("garden_menu")
            .resizable(false)
            .default_width(230.0)
            .show(ctx, |ui| {
                ui.add_space(6.0);
                ui.add_space(6.0);
                ui.add(egui::Label::new(egui::RichText::new("IlahandGarden").heading()).wrap());
                ui.add_space(10.0);
                if self.mode == AppMode::WillGoToIlahandiya {
                    if ui.button("Back to IlahandGarden").clicked() {
                        self.mode = AppMode::Garden;
                    }
                } else {
                    if ui
                        .add_enabled(self.garden_rx.is_none(), egui::Button::new("Save as PNG"))
                        .clicked()
                    {
                        self.start_garden_save(ctx);
                    }
                    ui.add_space(4.0);
                    if ui.add(egui::Button::new("Field size")).clicked() {
                        self.field_size_menu_open = !self.field_size_menu_open;
                        self.picture_set_menu_open = false;
                        self.music_menu_open = false;
                    }
                    ui.add_space(4.0);
                    if ui.add(egui::Button::new("Music")).clicked() {
                        self.music_menu_open = !self.music_menu_open;
                        self.picture_set_menu_open = false;
                        self.field_size_menu_open = false;
                    }
                    ui.add_space(4.0);
                    if ui.button("Will go to Ilahandiya").clicked() {
                        self.open_will_go_to_ilahandiya(ui.ctx());
                    }
                }
                if let Some(msg) = &self.garden_saved {
                    ui.add(egui::Label::new(egui::RichText::new(msg).color(GREEN)).wrap());
                }
                if let Some(msg) = &self.garden_error {
                    ui.add(egui::Label::new(egui::RichText::new(msg).color(RED)).wrap());
                }
            });

        // Правое меню выбора картинки для выбранной клетки.
        let mut pick: Option<GardenTile> = None;
        let mut close = false;
        if self.mode == AppMode::Garden
            && !self.garden_selection.is_empty()
            && !self.any_side_menu_open()
        {
            egui::SidePanel::right("garden_choice_menu")
                .resizable(false)
                .default_width(190.0)
                .show(ctx, |ui| {
                    ui.add_space(6.0);
                    ui.separator();
                    ui.add_space(6.0);
                    ui.label("Choose a picture:");
                    ui.add_space(8.0);

                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .max_height((ui.available_height() - 50.0).max(100.0))
                        .show(ui, |ui| {
                            // Набор — это только фильтр меню. Выбранная картинка
                            // сохраняется в клетке без набора.
                            let tiles = PICTURE_SETS[self.picture_set].1;
                            for &tile in tiles {
                                let texture_id = self.tile_texture_id(ui.ctx(), tile);
                                let image = egui::Image::new((
                                    texture_id,
                                    egui::vec2(130.0, 130.0),
                                ))
                                .fit_to_exact_size(egui::vec2(130.0, 130.0))
                                .sense(egui::Sense::click());
                                if ui.add(image).clicked() {
                                    pick = Some(tile);
                                }
                                ui.label(tile.label());
                                if let Some(shortcut) = tile.classic_shortcut() {
                                    ui.add(
                                        egui::Label::new(
                                            egui::RichText::new(shortcut.label()).small().weak(),
                                        )
                                        .wrap(),
                                    );
                                }
                                ui.add_space(8.0);
                            }
                        });
                    ui.add_space(10.0);
                    ui.separator();
                    ui.add_space(6.0);
                    if ui.button("Close").clicked() {
                        close = true;
                    }
                });
        }
        if let Some(tile) = pick {
            self.apply_pick(tile);
        } else if close {
            self.garden_selection = GardenSelection::default();
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            if self.mode == AppMode::WillGoToIlahandiya {
                self.show_will_go_to_ilahandiya(ui);
                return;
            }
            ui.vertical_centered(|ui| {
                ui.add_space(6.0);
                ui.heading("IlahandGarden");
                ui.add_space(10.0);
                let chrome = BOARD_SCROLLBAR + BOARD_SCROLLBAR_GAP;
                let viewport_side = (ui.available_width() - 12.0 - chrome)
                    .min(ui.available_height() - 8.0 - chrome)
                    .max(50.0);
                let area_side = viewport_side + chrome;
                let (area, _) =
                    ui.allocate_exact_size(egui::vec2(area_side, area_side), egui::Sense::hover());
                let viewport =
                    egui::Rect::from_min_size(area.min, egui::vec2(viewport_side, viewport_side));
                let vertical_scrollbar = egui::Rect::from_min_size(
                    egui::pos2(viewport.right() + BOARD_SCROLLBAR_GAP, viewport.top()),
                    egui::vec2(BOARD_SCROLLBAR, viewport_side),
                );
                let horizontal_scrollbar = egui::Rect::from_min_size(
                    egui::pos2(viewport.left(), viewport.bottom() + BOARD_SCROLLBAR_GAP),
                    egui::vec2(viewport_side, BOARD_SCROLLBAR),
                );
                let response = ui.interact(
                    viewport,
                    ui.id().with("garden_board"),
                    egui::Sense::click_and_drag(),
                );
                let size = self.field_size;

                // Колёсико увеличивает поле вокруг курсора.
                if response.hovered() {
                    let scroll = ui.input(|input| input.raw_scroll_delta.y);
                    if scroll != 0.0 {
                        let pointer = response.hover_pos().unwrap_or_else(|| viewport.center());
                        self.zoom_board(scroll, pointer, viewport);
                    }
                }
                // Средняя или правая кнопка мыши перетаскивает увеличенное поле.
                if response.dragged_by(egui::PointerButton::Middle)
                    || response.dragged_by(egui::PointerButton::Secondary)
                {
                    self.board_pan += response.drag_delta();
                    self.clamp_board_pan(viewport);
                }

                let board_side = viewport_side * self.board_zoom;
                let board_min = viewport.center() + self.board_pan
                    - egui::vec2(board_side / 2.0, board_side / 2.0);
                let board =
                    egui::Rect::from_min_size(board_min, egui::vec2(board_side, board_side));
                let cell = board_side / size as f32;

                if response.clicked() {
                    if let Some(pos) = response.interact_pointer_pos() {
                        let col = ((pos.x - board.left()) / cell).floor() as i32;
                        let row = ((pos.y - board.top()) / cell).floor() as i32;
                        if (0..size as i32).contains(&row) && (0..size as i32).contains(&col) {
                            let index = row as usize * size + col as usize;
                            let extend = ui.input(|input| input.modifiers.shift);
                            self.select_cell(index, extend);
                        }
                    }
                }

                // Рисуем только внутри квадратной области поля: при увеличении
                // колёсиком она остаётся того же размера и не закрывает надпись.
                let panel_clip = ui.painter().clip_rect();
                let painter = ui.painter().with_clip_rect(viewport.intersect(panel_clip));
                let clip = painter.clip_rect();
                let start_col = (((clip.left() - board.left()) / cell).floor() as i32)
                    .clamp(0, size as i32 - 1);
                let end_col =
                    (((clip.right() - board.left()) / cell).ceil() as i32).clamp(0, size as i32);
                let start_row =
                    (((clip.top() - board.top()) / cell).floor() as i32).clamp(0, size as i32 - 1);
                let end_row =
                    (((clip.bottom() - board.top()) / cell).ceil() as i32).clamp(0, size as i32);

                let uv = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
                for row in start_row..end_row {
                    for col in start_col..end_col {
                        let index = row as usize * size + col as usize;
                        let min = board.min + egui::vec2(col as f32 * cell, row as f32 * cell);
                        let max = min + egui::vec2(cell, cell);
                        let cell_rect = egui::Rect::from_min_max(min, max);
                        let tile = self.garden_tiles[index];
                        let texture_id = self.tile_texture_id(ui.ctx(), tile);
                        painter.image(texture_id, cell_rect, uv, egui::Color32::WHITE);
                    }
                }

                let grid_width = if cell < 4.0 { 0.5 } else { 1.0_f32 };
                let line = egui::Stroke::new(grid_width, egui::Color32::from_rgb(30, 80, 35));
                let visible_top = clip.top().max(board.top());
                let visible_bottom = clip.bottom().min(board.bottom());
                let visible_left = clip.left().max(board.left());
                let visible_right = clip.right().min(board.right());
                for i in start_col..=end_col {
                    let x = board.left() + i as f32 * cell;
                    painter.line_segment(
                        [egui::pos2(x, visible_top), egui::pos2(x, visible_bottom)],
                        line,
                    );
                }
                for i in start_row..=end_row {
                    let y = board.top() + i as f32 * cell;
                    painter.line_segment(
                        [egui::pos2(visible_left, y), egui::pos2(visible_right, y)],
                        line,
                    );
                }

                let selection_color = egui::Color32::from_rgb(255, 225, 80);
                let selection_width = (cell * 0.05).clamp(1.0, 3.0);
                for &index in &self.garden_selection.cells {
                    let row = index / size;
                    let col = index % size;
                    if row < start_row as usize
                        || row >= end_row as usize
                        || col < start_col as usize
                        || col >= end_col as usize
                    {
                        continue;
                    }
                    let min = board.min + egui::vec2(col as f32 * cell, row as f32 * cell);
                    let cell_rect = egui::Rect::from_min_size(min, egui::vec2(cell, cell));
                    painter.rect_stroke(
                        cell_rect,
                        egui::CornerRadius::ZERO,
                        egui::Stroke::new(selection_width, selection_color),
                        egui::StrokeKind::Inside,
                    );
                }
                painter.rect_stroke(
                    board,
                    egui::CornerRadius::ZERO,
                    egui::Stroke::new(2.0_f32, egui::Color32::from_rgb(30, 80, 35)),
                    egui::StrokeKind::Outside,
                );

                self.show_board_scrollbar(ui, vertical_scrollbar, viewport, true);
                self.show_board_scrollbar(ui, horizontal_scrollbar, viewport, false);
            });
        });
    }

    /// Запускает сохранение в отдельном потоке: диалог выбора файла,
    /// рендер PNG и запись на диск не должны блокировать окно.

    fn start_garden_save(&mut self, ctx: &egui::Context) {
        if self.garden_rx.is_some() {
            return;
        }
        self.garden_saved = None;
        self.garden_error = None;
        let (tx, rx) = std::sync::mpsc::channel();
        let tiles = self.garden_tiles.clone();
        let size = self.field_size;
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let outcome = save_garden_to_disk(&tiles, size);
            let _ = tx.send(outcome);
            // Разбудить окно, чтобы оно показало «Сохранено» или ошибку.
            ctx.request_repaint();
        });
        self.garden_rx = Some(rx);
    }

    fn poll_garden_save(&mut self, ctx: &egui::Context) {
        if self.garden_rx.is_none() {
            return;
        }
        let result = self.garden_rx.as_ref().map(|rx| rx.try_recv());
        match result {
            Some(Ok(GardenSaveOutcome::Saved(path))) => {
                self.garden_rx = None;
                self.garden_saved = Some(format!("Saved: {}", path.display()));
            }
            Some(Ok(GardenSaveOutcome::Failed(message))) => {
                self.garden_rx = None;
                self.garden_error = Some(message);
            }
            Some(Ok(GardenSaveOutcome::Cancelled)) => {
                self.garden_rx = None;
            }
            Some(Err(TryRecvError::Empty)) => {
                // Пока поток работает, перерисовываемся, чтобы окно не «замирало».
                ctx.request_repaint_after(std::time::Duration::from_millis(100));
            }
            Some(Err(TryRecvError::Disconnected)) => {
                self.garden_rx = None;
            }
            None => {}
        }
    }

    /// Ctrl+A выделяет всё поле, чтобы сменить картинку сразу во всех клетках.
    /// Ctrl+D выделяет верхнюю половину поля или добавляет следующую клетку
    /// с таким же рисунком.
    /// Стрелки сдвигают текущее выделение.
    /// Ctrl+цифра выделяет квадрат от верхнего левого угла выделения;
    /// Ctrl+Shift+цифра — квадрат со стороной «цифра + 10».
    /// Alt+буква и Alt+буква+цифра выбирают картинки Classic Set.
    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        // Ctrl+Shift+W выключает музыку, не открывая меню Music.
        let without_music = ctx.input_mut(|input| {
            input.consume_key(egui::Modifiers::CTRL | egui::Modifiers::SHIFT, egui::Key::W)
        });
        if without_music {
            self.music.select(0);
        }
        if self.mode == AppMode::WillGoToIlahandiya {
            // В этом режиме стрелки листают 64 куска a1.png, а не выделение.
            for (key, delta) in [
                (egui::Key::ArrowLeft, -1),
                (egui::Key::ArrowRight, 1),
            ] {
                if ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, key)) {
                    self.scroll_will_go(delta);
                }
            }
            for key in [egui::Key::ArrowUp, egui::Key::ArrowDown] {
                ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, key));
            }
            return;
        }
        let arrows = [
            (egui::Key::ArrowLeft, -1, 0),
            (egui::Key::ArrowRight, 1, 0),
            (egui::Key::ArrowUp, 0, -1),
            (egui::Key::ArrowDown, 0, 1),
        ];
        for (key, dx, dy) in arrows {
            if ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, key)) {
                self.move_selection(dx, dy);
            }
        }

        let select_all =
            ctx.input_mut(|input| input.consume_key(egui::Modifiers::CTRL, egui::Key::A));
        if select_all {
            self.garden_selection = GardenSelection::all(self.cell_count());
        }

        let select_same =
            ctx.input_mut(|input| input.consume_key(egui::Modifiers::CTRL, egui::Key::D));
        if select_same {
            self.select_next_same_picture();
        }

        // Ctrl+цифра: квадрат от верхнего левого угла выделения.
        // Ctrl+Shift+цифра: то же, но сторона = цифра + 10.
        // Сначала проверяем более длинное сочетание, чтобы Shift
        // не «потерялся» в обычном варианте.
        for (side, digit) in [
            (1, egui::Key::Num1),
            (2, egui::Key::Num2),
            (3, egui::Key::Num3),
            (4, egui::Key::Num4),
            (5, egui::Key::Num5),
            (6, egui::Key::Num6),
            (7, egui::Key::Num7),
            (8, egui::Key::Num8),
            (9, egui::Key::Num9),
        ] {
            let big_pressed = ctx.input_mut(|input| {
                input.consume_key(egui::Modifiers::CTRL | egui::Modifiers::SHIFT, digit)
            });
            if big_pressed {
                self.select_square(side + 10);
                continue;
            }
            let pressed = ctx.input_mut(|input| input.consume_key(egui::Modifiers::CTRL, digit));
            if pressed {
                self.select_square(side);
            }
        }

        // Ctrl+Y и Ctrl+Shift+Z возвращают отменённое изменение, Ctrl+Z отменяет.
        let redo = ctx.input_mut(|input| {
            input.consume_key(egui::Modifiers::CTRL | egui::Modifiers::SHIFT, egui::Key::Z)
                || input.consume_key(egui::Modifiers::CTRL, egui::Key::Y)
        });
        if redo {
            self.redo();
        }
        let undo = ctx.input_mut(|input| input.consume_key(egui::Modifiers::CTRL, egui::Key::Z));
        if undo {
            self.undo();
        }

        // Комбинации Classic Set работают всегда: выбранный набор — только
        // фильтр меню и на поле не влияет.
        // Если Alt отпущен, цепочка «буква, затем цифры» закончилась:
        // применяем набранное, если это короткий вариант вроде Alt+G+1.
        if !ctx.input(|input| input.modifiers.alt) {
            let pending = if self.classic_digits.is_empty() {
                None
            } else {
                self.classic_group.and_then(|group| {
                    GardenTile::classic_tile_for_shortcut(group, &self.classic_digits)
                })
            };
            self.classic_group = None;
            self.classic_digits.clear();
            if let Some(tile) = pending {
                if !self.garden_selection.is_empty() {
                    self.apply_pick(tile);
                }
            }
            return;
        }

        let mut chosen = None;
        for group in [egui::Key::G, egui::Key::S, egui::Key::W] {
            let pressed = ctx.input_mut(|input| input.consume_key(egui::Modifiers::ALT, group));
            if pressed {
                self.classic_group = Some(group);
                self.classic_digits.clear();
                // Основа группы — первая картинка с этой буквой без цифр.
                chosen = GardenTile::classic_tile_for_shortcut(group, &[]);
            }
        }

        let digits: Vec<egui::Key> = ctx.input_mut(|input| {
            let mut digits = Vec::new();
            input.events.retain(|event| {
                if let egui::Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } = event
                {
                    if modifiers.matches_logically(egui::Modifiers::ALT) && is_digit_key(*key) {
                        digits.push(*key);
                        return false;
                    }
                }
                true
            });
            digits
        });

        for digit in digits {
            let Some(group) = self.classic_group else {
                continue;
            };
            let mut candidate = self.classic_digits.clone();
            candidate.push(digit);
            let exact = GardenTile::classic_tile_for_shortcut(group, &candidate);
            let has_longer = GardenTile::has_longer_classic_shortcut(group, &candidate);
            if exact.is_some() || has_longer {
                self.classic_digits = candidate;
                if let Some(tile) = exact {
                    if has_longer {
                        // Например, Alt+G+1: ждём вторую цифру (0 или 2)
                        // либо отпускание Alt, чтобы выбрать House.
                        chosen = None;
                    } else {
                        chosen = Some(tile);
                        self.classic_digits.clear();
                    }
                } else {
                    chosen = None;
                }
            } else {
                // Текущая пара цифр не подходит. Если до неё уже был
                // готовый короткий вариант, применяем его, а новую цифру
                // пробуем как начало следующей комбинации.
                if let Some(tile) =
                    GardenTile::classic_tile_for_shortcut(group, &self.classic_digits)
                {
                    chosen = Some(tile);
                }
                self.classic_digits.clear();
                let single = [digit];
                let exact = GardenTile::classic_tile_for_shortcut(group, &single);
                let has_longer = GardenTile::has_longer_classic_shortcut(group, &single);
                if let Some(tile) = exact {
                    if has_longer {
                        self.classic_digits.push(digit);
                        chosen = None;
                    } else {
                        chosen = Some(tile);
                    }
                } else if has_longer {
                    self.classic_digits.push(digit);
                    chosen = None;
                }
            }
        }
        if let Some(tile) = chosen {
            if !self.garden_selection.is_empty() {
                self.apply_pick(tile);
            }
        }
    }

    /// Ctrl+D без выделения выделяет верхнюю половину поля.
    /// Если выделены клетки с одинаковым рисунком (та же самая картинка),
    /// добавляет к выделению следующую такую клетку: сначала справа
    /// от последней выделенной, затем по порядку до конца поля, после чего —
    /// с верхнего левого угла до исходной клетки. Если рисунки разные или
    /// таких клеток больше нет, ничего не меняется.
    fn select_next_same_picture(&mut self) {
        if self.garden_selection.is_empty() {
            self.garden_selection = GardenSelection::upper_half(self.cell_count());
            return;
        }

        let selection = self.garden_selection.clone();
        let mut same_cell = None;
        let mut start = 0;
        for index in 0..self.garden_tiles.len() {
            if !selection.contains(index) {
                continue;
            }
            start = index;
            let current = self.garden_tiles[index];
            match same_cell {
                Some(cell) if cell != current => return,
                None => same_cell = Some(current),
                _ => {}
            }
        }
        let Some(same_cell) = same_cell else {
            return;
        };

        for offset in 1..self.garden_tiles.len() {
            let index = (start + offset) % self.garden_tiles.len();
            if selection.contains(index) {
                continue;
            }
            if self.garden_tiles[index] == same_cell {
                self.garden_selection = selection.with(index);
                return;
            }
        }
    }

    /// Обычный клик выделяет одну клетку, Shift+клик добавляет или убирает клетку.
    fn select_cell(&mut self, index: usize, extend: bool) {
        self.garden_selection = if extend {
            self.garden_selection.clone().toggled(index)
        } else {
            GardenSelection::one(index)
        };
        self.close_side_menus();
    }

    /// Закрывает верхние боковые меню (набор, размер поля, музыка),
    /// чтобы справа одновременно показывалось только меню выбора картинки.
    fn close_side_menus(&mut self) {
        self.picture_set_menu_open = false;
        self.field_size_menu_open = false;
        self.music_menu_open = false;
    }

    fn any_side_menu_open(&self) -> bool {
        self.picture_set_menu_open || self.field_size_menu_open || self.music_menu_open
    }

    /// Текущее состояние поля — снимок для Undo/Redo.
    fn garden_state(&self) -> GardenState {
        GardenState {
            tiles: self.garden_tiles.clone(),
            selection: self.garden_selection.clone(),
        }
    }

    /// Кладёт снимок в стек Undo, не давая ему расти бесконечно.
    fn remember_undo(&mut self, state: GardenState) {
        self.undo_stack.push(state);
        if self.undo_stack.len() > HISTORY_LIMIT {
            self.undo_stack.remove(0);
        }
    }

    fn restore_garden_state(&mut self, state: GardenState) {
        self.garden_tiles = state.tiles;
        self.garden_selection = state.selection;
        self.garden_saved = None;
        self.garden_error = None;
    }

    /// Ctrl+Z: возвращает поле и выделение к состоянию до последнего изменения.
    fn undo(&mut self) {
        let Some(previous) = self.undo_stack.pop() else {
            return;
        };
        let current = self.garden_state();
        self.redo_stack.push(current);
        self.restore_garden_state(previous);
    }

    /// Ctrl+Y: повторяет последнее отменённое изменение.
    fn redo(&mut self) {
        let Some(next) = self.redo_stack.pop() else {
            return;
        };
        let current = self.garden_state();
        self.remember_undo(current);
        self.restore_garden_state(next);
    }

    /// Ставит выбранную картинку во все выделенные клетки.
    /// Выделение не сбрасывается, чтобы меню справа оставалось открытым.
    fn apply_pick(&mut self, picture: GardenTile) {
        let selection = self.garden_selection.clone();
        if selection.is_empty() {
            return;
        }
        let previous = self.garden_state();
        let mut changed = false;
        for (index, tile) in self.garden_tiles.iter_mut().enumerate() {
            if selection.contains(index) && *tile != picture {
                *tile = picture;
                changed = true;
            }
        }
        if !changed {
            return;
        }
        self.remember_undo(previous);
        self.redo_stack.clear();
        self.garden_saved = None;
        self.garden_error = None;
    }
}

fn is_digit_key(key: egui::Key) -> bool {
    matches!(
        key,
        egui::Key::Num0
            | egui::Key::Num1
            | egui::Key::Num2
            | egui::Key::Num3
            | egui::Key::Num4
            | egui::Key::Num5
            | egui::Key::Num6
            | egui::Key::Num7
            | egui::Key::Num8
            | egui::Key::Num9
    )
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_garden_save(ctx);
        self.music.sync();
        self.handle_shortcuts(ctx);
        if self.mode == AppMode::Garden {
            self.show_top_bar(ctx);
            self.show_picture_set_menu(ctx);
            self.show_field_size_menu(ctx);
            self.show_music_menu(ctx);
        }
        self.show_garden(ctx);
    }
}

fn load_cropped_texture(ctx: &egui::Context, name: &str, bytes: &[u8]) -> egui::TextureHandle {
    load_texture(ctx, name, cropped_rgba(name, bytes))
}

/// Вариант для картинки, которая листается по кругу: обрезаем всё,
/// что не полностью непрозрачно, чтобы на стыке краёв не было линии.
fn load_opaque_cropped_texture(
    ctx: &egui::Context,
    name: &str,
    bytes: &[u8],
) -> egui::TextureHandle {
    load_texture(ctx, name, cropped_opaque_rgba(name, bytes))
}

fn load_texture(
    ctx: &egui::Context,
    name: &str,
    img: image::RgbaImage,
) -> egui::TextureHandle {
    let size = [img.width() as usize, img.height() as usize];
    let color = egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw());
    let texture = ctx.load_texture(name, color, egui::TextureOptions::LINEAR);
    ctx.request_repaint();
    texture
}

/// В картинках есть прозрачные поля. Обрезаем их, чтобы изображение
/// занимало отведённое место целиком.
fn cropped_rgba(name: &str, bytes: &[u8]) -> image::RgbaImage {
    crop_rgba_where(name, bytes, false)
}

fn cropped_opaque_rgba(name: &str, bytes: &[u8]) -> image::RgbaImage {
    crop_rgba_where(name, bytes, true)
}

fn crop_rgba_where(name: &str, bytes: &[u8], opaque_only: bool) -> image::RgbaImage {
    let full = image::load_from_memory(bytes)
        .unwrap_or_else(|_| panic!("embedded picture {} must be readable", name))
        .to_rgba8();

    let (w, h) = full.dimensions();
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (w, h, 0, 0);
    for (x, y, pixel) in full.enumerate_pixels() {
        let keep = if opaque_only {
            pixel[3] == 255
        } else {
            pixel[3] != 0
        };
        if keep {
            min_x = min_x.min(x);
            min_y = min_y.min(y);
            max_x = max_x.max(x);
            max_y = max_y.max(y);
        }
    }
    if opaque_only && max_x >= min_x && max_y >= min_y {
        // Срезаем с краёв полупрозрачную кайму, пока весь прямоугольник
        // не станет полностью непрозрачным.
        loop {
            let mut changed = false;
            while min_y <= max_y
                && (min_x..=max_x).any(|x| full.get_pixel(x, min_y)[3] != 255)
            {
                min_y += 1;
                changed = true;
            }
            while min_y <= max_y
                && (min_x..=max_x).any(|x| full.get_pixel(x, max_y)[3] != 255)
            {
                max_y -= 1;
                changed = true;
            }
            while min_x <= max_x
                && (min_y..=max_y).any(|y| full.get_pixel(min_x, y)[3] != 255)
            {
                min_x += 1;
                changed = true;
            }
            while min_x <= max_x
                && (min_y..=max_y).any(|y| full.get_pixel(max_x, y)[3] != 255)
            {
                max_x -= 1;
                changed = true;
            }
            if !changed || min_x > max_x || min_y > max_y {
                break;
            }
        }
    }
    if max_x >= min_x && max_y >= min_y {
        image::imageops::crop_imm(&full, min_x, min_y, max_x - min_x + 1, max_y - min_y + 1)
            .to_image()
    } else {
        full
    }
}

/// Желаемая сторона сохраняемого PNG. Размер клетки подбирается так,
/// чтобы любое поле помещалось примерно в этот квадрат.
const GARDEN_PNG_SIDE: u32 = 2048;

fn garden_png_cell(size: usize) -> u32 {
    (GARDEN_PNG_SIDE / size as u32).max(1)
}

/// Картинка для клетки. Набора здесь нет: каждая картинка — отдельный объект.
fn tile_image(tile: GardenTile) -> (&'static str, &'static [u8]) {
    match tile {
        GardenTile::Grass => (
            "grass_ilahand",
            include_bytes!("../assets/grass_ilahand.png"),
        ),
        GardenTile::Spruce => (
            "grass_with_spruce",
            include_bytes!("../assets/grass_with_spruce.png"),
        ),
        GardenTile::OutdoorTable => (
            "grass_with_outdoor_table",
            include_bytes!("../assets/grass_with_outdoor_table_ilahand.png"),
        ),
        GardenTile::Sand => ("sand_ilahand", include_bytes!("../assets/sand_ilahand.png")),
        GardenTile::Sea => ("sea_ilahand", include_bytes!("../assets/sea_ilahand.png")),
        GardenTile::BoatSea => ("boat_sea", include_bytes!("../assets/boat_sea.png")),
        GardenTile::OldHouse => (
            "grass_with_old_house_ilahand",
            include_bytes!("../assets/grass_with_old_house_ilahand.png"),
        ),
        GardenTile::House1 => (
            "grass_with_house_1_ilahand",
            include_bytes!("../assets/grass_with_house_1_ilahand.png"),
        ),
        GardenTile::WildBerries => (
            "grass_with_house_with_wild_berries_ilahand",
            include_bytes!("../assets/grass_with_house_with_wild_berries_ilahand.png"),
        ),
        GardenTile::Garden => (
            "grass_with_house_with_garden_ilahand",
            include_bytes!("../assets/grass_with_house_with_garden_ilahand.png"),
        ),
        GardenTile::SandOldHouse => (
            "sand_with_old_house_ilahand",
            include_bytes!("../assets/sand_with_old_house_ilahand.png"),
        ),
        GardenTile::SandHouse1 => (
            "sand_with_house_1_ilahand",
            include_bytes!("../assets/sand_with_house_1_ilahand.png"),
        ),
        GardenTile::SandWildBerries => (
            "sand_with_house_with_wild_berries_ilahand",
            include_bytes!("../assets/sand_with_house_with_wild_berries_ilahand.png"),
        ),
        GardenTile::SandGarden => (
            "sand_with_house_with_garden_ilahand",
            include_bytes!("../assets/sand_with_house_with_garden_ilahand.png"),
        ),
        GardenTile::FunnyEgg => (
            "grass_with_funny_egg_ilahand",
            include_bytes!("../assets/grass_with_funny_egg_ilahand.png"),
        ),
        GardenTile::SandFunnyEgg => (
            "sand_with_funny_egg_ilahand",
            include_bytes!("../assets/sand_with_funny_egg_ilahand.png"),
        ),
        GardenTile::SeaFunnyEgg => (
            "sea_with_funny_egg_ilahand",
            include_bytes!("../assets/sea_with_funny_egg_ilahand.png"),
        ),
        GardenTile::FormerMantis => (
            "grass_with_former_mantis_ilahand",
            include_bytes!("../assets/grass_with_former_mantis_ilahand.png"),
        ),
        GardenTile::SandFormerMantis => (
            "sand_with_former_mantis_ilahand",
            include_bytes!("../assets/sand_with_former_mantis_ilahand.png"),
        ),
        GardenTile::SeaFormerMantis => (
            "sea_with_former_mantis_ilahand",
            include_bytes!("../assets/sea_with_former_mantis_ilahand.png"),
        ),
        GardenTile::GrassWithBoat => (
            "grass_with_boat",
            include_bytes!("../assets/classic/grass_with_boat.png"),
        ),
        GardenTile::SeaWithBridge => (
            "sea_with_bridge",
            include_bytes!("../assets/classic/sea_with_bridge.png"),
        ),
        GardenTile::BoatWithFunnyEgg => (
            "boat_with_funny_egg",
            include_bytes!("../assets/classic/boat_with_funny_egg.png"),
        ),
        GardenTile::BoatWithFormerMantis => (
            "boat_with_former_mantis",
            include_bytes!("../assets/classic/boat_with_former_mantis.png"),
        ),
        GardenTile::BoatWithFunnyEggOnTheSea => (
            "boat_with_funny_egg_on_the_sea",
            include_bytes!("../assets/classic/boat_with_funny_egg_on_the_sea.png"),
        ),
        GardenTile::BoatWithFormerMantisOnTheSea => (
            "boat_with_former_mantis_on_the_sea",
            include_bytes!("../assets/classic/boat_with_former_mantis_on_the_sea.png"),
        ),
        GardenTile::TreeWithFunnyEgg => (
            "tree_with_funny_egg",
            include_bytes!("../assets/classic/tree_with_funny_egg.png"),
        ),
        GardenTile::TreeWithFormerMantis => (
            "tree_with_former_mantis",
            include_bytes!("../assets/classic/tree_with_former_mantis.png"),
        ),
        GardenTile::SequoiaWithFunnyEgg => (
            "sequoia_with_funny_egg",
            include_bytes!("../assets/classic/sequoia_with_funny_egg.png"),
        ),
        GardenTile::SequoiaWithFormerMantis => (
            "sequoia_with_former_mantis",
            include_bytes!("../assets/classic/sequoia_with_former_mantis.png"),
        ),
        GardenTile::GrassWithOakAndFunnyEgg => (
            "grass_with_oak_and_funny_egg",
            include_bytes!("../assets/classic/grass_with_oak_and_funny_egg.png"),
        ),
        GardenTile::GrassWithOakAndFormerMantis => (
            "grass_with_oak_and_former_mantis",
            include_bytes!("../assets/classic/grass_with_oak_and_former_mantis.png"),
        ),
        GardenTile::FunnyEggWithCandle => (
            "funny_egg_with_candle",
            include_bytes!("../assets/classic/funny_egg_with_candle.png"),
        ),
        GardenTile::FormerMantisWithCandle => (
            "former_mantis_with_candle",
            include_bytes!("../assets/classic/former_mantis_with_candle.png"),
        ),
        GardenTile::FunnyEggWithSpruce => (
            "funny_egg_with_spruce",
            include_bytes!("../assets/classic/funny_egg_with_spruce.png"),
        ),
        GardenTile::FormerMantisWithSpruce => (
            "former_mantis_with_spruce",
            include_bytes!("../assets/classic/former_mantis_with_spruce.png"),
        ),
        GardenTile::GrassWithFunnyEggs => (
            "grass_with_funny_eggs",
            include_bytes!("../assets/classic/grass_with_funny_eggs.png"),
        ),
        GardenTile::SandWithFunnyEggs => (
            "sand_with_funny_eggs",
            include_bytes!("../assets/classic/sand_with_funny_eggs.png"),
        ),
        GardenTile::SeaWithFunnyEggs => (
            "sea_with_funny_eggs",
            include_bytes!("../assets/classic/sea_with_funny_eggs.png"),
        ),
        GardenTile::Campfire => (
            "campfire",
            include_bytes!("../assets/summer_camping/campfire.png"),
        ),
        GardenTile::Tent => ("tent", include_bytes!("../assets/summer_camping/tent.png")),
        GardenTile::Snow => ("snow", include_bytes!("../assets/christmas_2027/snow.png")),
        GardenTile::Snowman => (
            "snowman",
            include_bytes!("../assets/christmas_2027/snowman.png"),
        ),
        GardenTile::Gift => ("gift", include_bytes!("../assets/christmas_2027/gift.png")),
        GardenTile::Glacier => (
            "glacier",
            include_bytes!("../assets/christmas_2027/glacier.png"),
        ),
        GardenTile::GlacierWithFormerMantis => (
            "glacier_with_former_mantis",
            include_bytes!("../assets/christmas_2027/glacier_with_former_mantis.png"),
        ),
        GardenTile::GlacierWithFunnyEgg => (
            "glacier_with_funny_egg",
            include_bytes!("../assets/christmas_2027/glacier_with_funny_egg.png"),
        ),
        GardenTile::GlaciersWithFormerMantis => (
            "glaciers_with_former_mantis",
            include_bytes!("../assets/christmas_2027/glaciers_with_former_mantis.png"),
        ),
        GardenTile::GlaciersWithFunnyEgg => (
            "glaciers_with_funny_egg",
            include_bytes!("../assets/christmas_2027/glaciers_with_funny_egg.png"),
        ),
        GardenTile::SnowWithCampfire => (
            "snow_with_campfire",
            include_bytes!("../assets/christmas_2027/snow_with_campfire.png"),
        ),
        GardenTile::SnowWithOutdoorTable => (
            "snow_with_outdoor_table",
            include_bytes!("../assets/christmas_2027/snow_with_outdoor_table.png"),
        ),
        GardenTile::FunnyEggChristmas => (
            "funny_egg_christmas",
            include_bytes!("../assets/christmas_2027/funny_egg_christmas.png"),
        ),
        GardenTile::FormerMantisChristmas => (
            "former_mantis_christmas",
            include_bytes!("../assets/christmas_2027/former_mantis_christmas.png"),
        ),
        GardenTile::ChristmasTree => (
            "snow_with_christmas_tree",
            include_bytes!("../assets/christmas_2027/snow_with_christmas_tree.png"),
        ),
        GardenTile::ChristmasTreeWithGift => (
            "christmas_tree_with_gift",
            include_bytes!("../assets/christmas_2027/christmas_tree_with_gift.png"),
        ),
        GardenTile::SnowWithOldHouse => (
            "snow_with_old_house",
            include_bytes!("../assets/christmas_2027/snow_with_old_house.png"),
        ),
        GardenTile::SnowWithHouse1 => (
            "snow_with_house_1",
            include_bytes!("../assets/christmas_2027/snow_with_house_1.png"),
        ),
        GardenTile::SnowWithWildBerries => (
            "snow_with_house_with_wild_berries",
            include_bytes!("../assets/christmas_2027/snow_with_house_with_wild_berries.png"),
        ),
        GardenTile::SnowWithGarden => (
            "snow_with_house_with_garden",
            include_bytes!("../assets/christmas_2027/snow_with_house_with_garden.png"),
        ),
        GardenTile::SnowWithFunnyEgg => (
            "snow_with_funny_egg",
            include_bytes!("../assets/christmas_2027/snow_with_funny_egg.png"),
        ),
        GardenTile::SnowWithFormerMantis => (
            "snow_with_former_mantis",
            include_bytes!("../assets/christmas_2027/snow_with_former_mantis.png"),
        ),
        GardenTile::BlockOfFlats => (
            "block_of_flats",
            include_bytes!("../assets/illyo_city/block_of_flats.png"),
        ),
        GardenTile::Sauna => ("sauna", include_bytes!("../assets/illyo_city/sauna.png")),
        GardenTile::SaunaWithFormerMantis => (
            "sauna_with_former_mantis",
            include_bytes!("../assets/illyo_city/sauna_with_former_mantis.png"),
        ),
        GardenTile::SaunaWithFunnyEgg => (
            "sauna_with_funny_egg",
            include_bytes!("../assets/illyo_city/sauna_with_funny_egg.png"),
        ),
        GardenTile::Streetlight => (
            "streetlight",
            include_bytes!("../assets/illyo_city/streetlight.png"),
        ),
        GardenTile::StreetlightOnSand => (
            "streetlight_on_sand",
            include_bytes!("../assets/illyo_city/streetlight_on_sand.png"),
        ),
        GardenTile::StreetlightInTheSea => (
            "streetlight_in_the_sea",
            include_bytes!("../assets/illyo_city/streetlight_in_the_sea.png"),
        ),
        GardenTile::StreetlightWithFormerMantis => (
            "streetlight_with_former_mantis",
            include_bytes!("../assets/illyo_city/streetlight_with_former_mantis.png"),
        ),
        GardenTile::StreetlightWithFormerMantisOnSand => (
            "streetlight_with_former_mantis_on_sand",
            include_bytes!("../assets/illyo_city/streetlight_with_former_mantis_on_sand.png"),
        ),
        GardenTile::StreetlightWithFunnyEgg => (
            "streetlight_with_funny_egg",
            include_bytes!("../assets/illyo_city/streetlight_with_funny_egg.png"),
        ),
        GardenTile::StreetlightWithFunnyEggOnSand => (
            "streetlight_with_funny_egg_on_sand",
            include_bytes!("../assets/illyo_city/streetlight_with_funny_egg_on_sand.png"),
        ),
        GardenTile::Island => ("island", include_bytes!("../assets/island/island.png")),
        GardenTile::IslandWithFormerMantis => (
            "island_with_former_mantis",
            include_bytes!("../assets/island/island_with_former_mantis.png"),
        ),
        GardenTile::IslandWithFunnyEgg => (
            "island_with_funny_egg",
            include_bytes!("../assets/island/island_with_funny_egg.png"),
        ),
    }
}

/// Диалог сохранения иногда возвращает папку (например, Screenshots).
/// Тогда сохраняем в неё файл ilahandgarden.png с уникальным именем.
fn prepare_garden_png_path(mut path: PathBuf) -> PathBuf {
    if path.is_dir() || path.file_name().is_none() {
        path.push("ilahandgarden.png");
        return unique_path(path);
    }
    path.set_extension("png");
    path
}

fn unique_path(path: PathBuf) -> PathBuf {
    if !path.exists() {
        return path;
    }
    let parent = path.parent().map(Path::to_path_buf).unwrap_or_default();
    let stem = path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "ilahandgarden".to_string());
    let ext = path
        .extension()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "png".to_string());
    for n in 1..10_000 {
        let candidate = parent.join(format!("{}_{}.{}", stem, n, ext));
        if !candidate.exists() {
            return candidate;
        }
    }
    path
}

/// Стартовая папка диалога сохранения. Задаём её явно: портал GNOME
/// помнит последнюю папку приложения и показывает ошибку, если та была
/// удалена или переименована.
fn save_dialog_directory() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_dir())
}

/// Диалог, рендер и запись — всё в фоновом потоке (см. `start_garden_save`).
fn save_garden_to_disk(tiles: &[GardenTile], size: usize) -> GardenSaveOutcome {
    let mut dialog = rfd::FileDialog::new()
        .add_filter("PNG images", &["png"])
        .set_file_name("ilahandgarden.png");
    if let Some(directory) = save_dialog_directory() {
        dialog = dialog.set_directory(directory);
    }
    let Some(path) = dialog.save_file() else {
        return GardenSaveOutcome::Cancelled;
    };
    let path = prepare_garden_png_path(path);
    match render_garden_png(tiles, size) {
        Ok(data) => match std::fs::write(&path, data) {
            Ok(()) => GardenSaveOutcome::Saved(path),
            Err(e) => {
                GardenSaveOutcome::Failed(format!("Failed to save {}: {}", path.display(), e))
            }
        },
        Err(e) => GardenSaveOutcome::Failed(format!("Failed to create PNG: {}", e)),
    }
}

/// Один PNG на всё поле: клетки + линии сетки.
/// Итоговая сторона картинки примерно постоянная, чтобы большое поле
/// не превращалось в гигантский файл.
fn render_garden_png(tiles: &[GardenTile], size: usize) -> Result<Vec<u8>, String> {
    if size == 0 || tiles.len() != size * size {
        return Err("invalid field size".to_string());
    }
    let cell_px = garden_png_cell(size);
    let side = cell_px * size as u32;
    let mut canvas = image::RgbaImage::new(side, side);
    let mut cache = std::collections::HashMap::new();

    for row in 0..size {
        for col in 0..size {
            let tile = tiles[row * size + col];
            let cell = cache.entry(tile).or_insert_with(|| {
                let (_, bytes) = tile_image(tile);
                let img = cropped_rgba("IlahandGarden", bytes);
                image::imageops::resize(
                    &img,
                    cell_px,
                    cell_px,
                    image::imageops::FilterType::Lanczos3,
                )
            });
            image::imageops::overlay(
                &mut canvas,
                cell,
                (col as u32 * cell_px) as i64,
                (row as u32 * cell_px) as i64,
            );
        }
    }

    // Линии сетки, как в окне.
    let line = (cell_px / 64).clamp(1, 3);
    let color = image::Rgba([30, 80, 35, 255]);
    for i in 0..=size as u32 {
        let p = (i * cell_px).min(side - line);
        for t in 0..line {
            for x in 0..side {
                canvas.put_pixel(p + t, x, color);
                canvas.put_pixel(x, p + t, color);
            }
        }
    }

    let mut out = Vec::new();
    image::DynamicImage::ImageRgba8(canvas)
        .write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png)
        .map_err(|e| e.to_string())?;
    Ok(out)
}

/// Иконка приложения — та же змейка, что у старого IlStore.
fn app_icon() -> egui::IconData {
    let img = image::load_from_memory(include_bytes!("../assets/ilahand_snake.png"))
        .expect("embedded app icon must be readable")
        .to_rgba8();
    let (width, height) = img.dimensions();
    egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    }
}

fn main() -> eframe::Result {
    let mut options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([760.0, 560.0])
            .with_title("IlahandGarden")
            .with_icon(app_icon()),
        ..Default::default()
    };
    // Wayland не умеет передавать иконку окна, поэтому на Linux используем X11 (XWayland)
    #[cfg(target_os = "linux")]
    {
        options.event_loop_builder = Some(Box::new(|builder| {
            use winit::platform::x11::EventLoopBuilderExtX11;
            builder.with_x11();
        }));
    }
    eframe::run_native(
        "IlahandGarden",
        options,
        Box::new(|cc| Ok(Box::new(App::new(&cc.egui_ctx)))),
    )
}

#[cfg(test)]
mod ui_smoke_tests {
    use super::*;

    #[test]
    fn every_garden_label_is_not_empty() {
        for tile in GardenTile::ALL {
            assert!(!tile.label().is_empty(), "empty label for {:?}", tile);
        }
    }

    #[test]
    fn top_bar_shows_picture_set_button() {
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = App::new(&ctx);
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(760.0, 560.0),
            )),
            ..Default::default()
        };
        let output = ctx.run(input, |ctx| app.show_top_bar(ctx));
        let has_classic = output.shapes.iter().any(|clipped| match &clipped.shape {
            egui::Shape::Text(text) => text.galley.text() == "Classic Set",
            _ => false,
        });
        assert!(has_classic, "top bar must show the Classic Set button");
    }

    #[test]
    fn picture_set_menu_lists_all_sets() {
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = App::new(&ctx);
        app.picture_set_menu_open = true;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(760.0, 560.0),
            )),
            ..Default::default()
        };
        let output = ctx.run(input, |ctx| app.show_picture_set_menu(ctx));
        let texts: Vec<String> = output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
                _ => None,
            })
            .collect();
        assert!(texts.iter().any(|text| text == "Picture set"));
        assert!(texts.iter().any(|text| text == "Classic Set"));
        assert!(texts.iter().any(|text| text == "Christmas Set 2027"));
        assert!(texts.iter().any(|text| text == "Summer Camping Set"));
        assert!(texts.iter().any(|text| text == "Illyo City Set"));
        assert!(texts.iter().any(|text| text == "Island"));
    }

    #[test]
    fn field_size_menu_lists_all_sizes() {
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = App::new(&ctx);
        app.field_size_menu_open = true;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(760.0, 560.0),
            )),
            ..Default::default()
        };
        let output = ctx.run(input, |ctx| app.show_field_size_menu(ctx));
        let texts: Vec<String> = output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
                _ => None,
            })
            .collect();
        assert!(texts.iter().any(|text| text == "Field size"));
        assert!(texts.iter().any(|text| text == "8×8(Classic)"));
        assert!(texts.iter().any(|text| text == "16×16(Big Territory)"));
        assert!(texts.iter().any(|text| text == "32×32(Map)"));
    }

    #[test]
    fn music_is_enabled_by_default() {
        let ctx = egui::Context::default();
        let app = App::new(&ctx);
        assert_eq!(app.music.selected(), music::DEFAULT_MELODY);
        assert_eq!(
            music::MELODY_NAMES[app.music.selected()],
            "SongOfWaves"
        );
    }

    #[test]
    fn music_menu_lists_all_melodies() {
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = App::new(&ctx);
        app.music_menu_open = true;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(760.0, 560.0),
            )),
            ..Default::default()
        };
        let output = ctx.run(input, |ctx| app.show_music_menu(ctx));
        let texts: Vec<String> = output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
                _ => None,
            })
            .collect();
        assert!(texts.iter().any(|text| text == "Music"));
        assert!(texts.iter().any(|text| text == "Without Music"));
        assert!(texts.iter().any(|text| text == "SongOfWaves"));
    }

    #[test]
    fn selecting_without_music_switches_off_and_back() {
        let mut player = music::MusicPlayer::new(music::DEFAULT_MELODY);
        player.select(0);
        assert_eq!(player.selected(), 0);
        player.select(1);
        assert_eq!(player.selected(), 1);
    }

    #[test]
    fn ctrl_shift_w_switches_to_without_music_without_opening_menu() {
        let ctx = egui::Context::default();
        let mut app = App::new(&ctx);
        assert_eq!(app.music.selected(), music::DEFAULT_MELODY);
        assert!(!app.music_menu_open);
        press_keys(
            &mut app,
            &ctx,
            egui::Modifiers::CTRL | egui::Modifiers::SHIFT,
            &[egui::Key::W],
        );
        assert_eq!(app.music.selected(), 0);
        assert_eq!(music::MELODY_NAMES[app.music.selected()], "Without Music");
        assert!(!app.music_menu_open);
    }

    #[test]
    fn selecting_a_cell_closes_the_music_menu() {
        let ctx = egui::Context::default();
        let mut app = App::new(&ctx);
        app.music_menu_open = true;
        app.select_cell(0, false);
        assert!(!app.music_menu_open);
        assert!(!app.any_side_menu_open());
        assert!(!app.garden_selection.is_empty());
    }

    #[test]
    fn only_one_right_menu_is_considered_open() {
        let ctx = egui::Context::default();
        let mut app = App::new(&ctx);
        assert!(!app.any_side_menu_open());
        app.music_menu_open = true;
        assert!(app.any_side_menu_open());
        app.close_side_menus();
        assert!(!app.any_side_menu_open());
    }

    #[test]
    fn left_panel_has_music_button() {
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = App::new(&ctx);
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(760.0, 560.0),
            )),
            ..Default::default()
        };
        let output = ctx.run(input, |ctx| app.show_garden(ctx));
        let has_music = output.shapes.iter().any(|clipped| match &clipped.shape {
            egui::Shape::Text(text) => text.galley.text() == "Music",
            _ => false,
        });
        assert!(has_music, "left panel must show the Music button");
    }

    #[test]
    fn picture_sets_cover_every_tile_once() {
        let mut seen = std::collections::HashSet::new();
        for (label, tiles) in PICTURE_SETS {
            assert!(!label.is_empty());
            for tile in *tiles {
                assert!(
                    seen.insert(*tile),
                    "{:?} is listed in more than one set",
                    tile
                );
            }
        }
        assert_eq!(seen.len(), GardenTile::ALL.len());
        for tile in GardenTile::ALL {
            assert!(
                seen.contains(tile),
                "{:?} is missing from PICTURE_SETS",
                tile
            );
        }
    }

    #[test]
    fn christmas_set_uses_all_snow_pictures() {
        let expected = [
            (GardenTile::Snow, "snow"),
            (GardenTile::ChristmasTree, "snow_with_christmas_tree"),
            (
                GardenTile::ChristmasTreeWithGift,
                "christmas_tree_with_gift",
            ),
            (GardenTile::Snowman, "snowman"),
            (GardenTile::Gift, "gift"),
            (GardenTile::Glacier, "glacier"),
            (
                GardenTile::GlacierWithFormerMantis,
                "glacier_with_former_mantis",
            ),
            (GardenTile::GlacierWithFunnyEgg, "glacier_with_funny_egg"),
            (
                GardenTile::GlaciersWithFormerMantis,
                "glaciers_with_former_mantis",
            ),
            (GardenTile::GlaciersWithFunnyEgg, "glaciers_with_funny_egg"),
            (GardenTile::SnowWithCampfire, "snow_with_campfire"),
            (GardenTile::SnowWithOutdoorTable, "snow_with_outdoor_table"),
            (GardenTile::SnowWithOldHouse, "snow_with_old_house"),
            (GardenTile::SnowWithHouse1, "snow_with_house_1"),
            (
                GardenTile::SnowWithWildBerries,
                "snow_with_house_with_wild_berries",
            ),
            (GardenTile::SnowWithGarden, "snow_with_house_with_garden"),
            (GardenTile::SnowWithFunnyEgg, "snow_with_funny_egg"),
            (GardenTile::SnowWithFormerMantis, "snow_with_former_mantis"),
            (GardenTile::FunnyEggChristmas, "funny_egg_christmas"),
            (
                GardenTile::FormerMantisChristmas,
                "former_mantis_christmas",
            ),
        ];
        for (tile, name) in expected {
            let (actual_name, bytes) = tile_image(tile);
            assert_eq!(actual_name, name, "wrong snow picture for {:?}", tile);
            let image = image::load_from_memory(bytes)
                .unwrap_or_else(|_| panic!("Christmas picture for {:?} must be a valid PNG", tile));
            assert!(
                image.width() > 0 && image.height() > 0,
                "Christmas picture for {:?} must not be empty",
                tile
            );
        }
        assert_eq!(CHRISTMAS_SET_TILES.len(), expected.len());
    }

    #[test]
    fn christmas_set_labels_the_snow_as_snow() {
        assert_eq!(GardenTile::Grass.label(), "Grass");
        assert_eq!(GardenTile::Snow.label(), "Snow");
        assert_eq!(GardenTile::ChristmasTree.label(), "Christmas tree");
        assert_eq!(
            GardenTile::ChristmasTreeWithGift.label(),
            "Christmas tree with a gift"
        );
        assert_eq!(GardenTile::Glacier.label(), "Candy cane");
        assert_eq!(
            GardenTile::GlacierWithFormerMantis.label(),
            "Candy cane with FormerMantis"
        );
        assert_eq!(
            GardenTile::GlacierWithFunnyEgg.label(),
            "Candy cane with FunnyEgg"
        );
        assert_eq!(
            GardenTile::GlaciersWithFormerMantis.label(),
            "Candy canes with FormerMantis"
        );
        assert_eq!(
            GardenTile::GlaciersWithFunnyEgg.label(),
            "Candy canes with FunnyEgg"
        );
    }

    #[test]
    fn classic_set_uses_all_boat_and_bridge_pictures() {
        let expected = [
            (
                GardenTile::GrassWithBoat,
                "grass_with_boat",
                "Grass with boat",
            ),
            (
                GardenTile::SeaWithBridge,
                "sea_with_bridge",
                "Sea with bridge",
            ),
            (
                GardenTile::BoatWithFunnyEgg,
                "boat_with_funny_egg",
                "Boat with FunnyEgg",
            ),
            (
                GardenTile::BoatWithFormerMantis,
                "boat_with_former_mantis",
                "Boat with FormerMantis",
            ),
            (
                GardenTile::BoatWithFunnyEggOnTheSea,
                "boat_with_funny_egg_on_the_sea",
                "Boat with FunnyEgg in the sea",
            ),
            (
                GardenTile::BoatWithFormerMantisOnTheSea,
                "boat_with_former_mantis_on_the_sea",
                "Boat with FormerMantis in the sea",
            ),
        ];
        for (tile, name, label) in expected {
            let (actual_name, bytes) = tile_image(tile);
            assert_eq!(actual_name, name, "wrong classic picture for {:?}", tile);
            assert_eq!(tile.label(), label);
            let image = image::load_from_memory(bytes)
                .unwrap_or_else(|_| panic!("classic picture for {:?} must be a valid PNG", tile));
            assert!(
                image.width() > 0 && image.height() > 0,
                "classic picture for {:?} must not be empty",
                tile
            );
        }
    }

    #[test]
    fn classic_set_uses_the_new_candle_eggs_and_spruce_pictures() {
        let expected = [
            (
                GardenTile::FunnyEggWithCandle,
                "funny_egg_with_candle",
                "FunnyEgg with candle",
            ),
            (
                GardenTile::FormerMantisWithCandle,
                "former_mantis_with_candle",
                "FormerMantis with candle",
            ),
            (
                GardenTile::FunnyEggWithSpruce,
                "funny_egg_with_spruce",
                "FunnyEgg with spruce",
            ),
            (
                GardenTile::FormerMantisWithSpruce,
                "former_mantis_with_spruce",
                "FormerMantis with spruce",
            ),
            (
                GardenTile::GrassWithFunnyEggs,
                "grass_with_funny_eggs",
                "Grass with FunnyEggs",
            ),
            (
                GardenTile::SandWithFunnyEggs,
                "sand_with_funny_eggs",
                "Sand with FunnyEggs",
            ),
            (
                GardenTile::SeaWithFunnyEggs,
                "sea_with_funny_eggs",
                "Sea with FunnyEggs",
            ),
        ];
        for (tile, name, label) in expected {
            let (actual_name, bytes) = tile_image(tile);
            assert_eq!(actual_name, name, "wrong classic picture for {:?}", tile);
            assert_eq!(tile.label(), label);
            let image = image::load_from_memory(bytes)
                .unwrap_or_else(|_| panic!("classic picture for {:?} must be a valid PNG", tile));
            assert!(
                image.width() > 0 && image.height() > 0,
                "classic picture for {:?} must not be empty",
                tile
            );
        }
    }

    #[test]
    fn classic_set_uses_the_spruce_picture() {
        let (name, bytes) = tile_image(GardenTile::Spruce);
        assert_eq!(name, "grass_with_spruce");
        let image = image::load_from_memory(bytes).unwrap();
        assert!(image.width() > 0 && image.height() > 0);
        assert_eq!(GardenTile::Spruce.label(), "Spruce");
    }

    #[test]
    fn classic_set_uses_the_outdoor_table_picture() {
        let (name, bytes) = tile_image(GardenTile::OutdoorTable);
        assert_eq!(name, "grass_with_outdoor_table");
        let image = image::load_from_memory(bytes).unwrap();
        assert!(image.width() > 0 && image.height() > 0);
        assert_eq!(GardenTile::OutdoorTable.label(), "Outdoor table");
    }

    #[test]
    fn summer_camping_set_uses_the_campfire_picture() {
        let (name, bytes) = tile_image(GardenTile::Campfire);
        assert_eq!(name, "campfire");
        let image = image::load_from_memory(bytes).unwrap();
        assert!(image.width() > 0 && image.height() > 0);
        assert_eq!(GardenTile::Campfire.label(), "Campfire");
    }

    #[test]
    fn summer_camping_set_uses_the_tent_picture() {
        let (name, bytes) = tile_image(GardenTile::Tent);
        assert_eq!(name, "tent");
        let image = image::load_from_memory(bytes).unwrap();
        assert!(image.width() > 0 && image.height() > 0);
        assert_eq!(GardenTile::Tent.label(), "Tent");
    }

    #[test]
    fn illyo_city_set_uses_all_city_pictures() {
        let expected = [
            (GardenTile::BlockOfFlats, "block_of_flats", "Block of flats"),
            (GardenTile::Sauna, "sauna", "Sauna"),
            (
                GardenTile::SaunaWithFormerMantis,
                "sauna_with_former_mantis",
                "Sauna with FormerMantis",
            ),
            (
                GardenTile::SaunaWithFunnyEgg,
                "sauna_with_funny_egg",
                "Sauna with FunnyEgg",
            ),
            (GardenTile::Streetlight, "streetlight", "Streetlight"),
            (
                GardenTile::StreetlightOnSand,
                "streetlight_on_sand",
                "Streetlight on sand",
            ),
            (
                GardenTile::StreetlightInTheSea,
                "streetlight_in_the_sea",
                "Streetlight in the sea",
            ),
            (
                GardenTile::StreetlightWithFormerMantis,
                "streetlight_with_former_mantis",
                "Streetlight with FormerMantis",
            ),
            (
                GardenTile::StreetlightWithFormerMantisOnSand,
                "streetlight_with_former_mantis_on_sand",
                "Streetlight with FormerMantis on sand",
            ),
            (
                GardenTile::StreetlightWithFunnyEgg,
                "streetlight_with_funny_egg",
                "Streetlight with FunnyEgg",
            ),
            (
                GardenTile::StreetlightWithFunnyEggOnSand,
                "streetlight_with_funny_egg_on_sand",
                "Streetlight with FunnyEgg on sand",
            ),
        ];
        for (tile, name, label) in expected {
            let (actual_name, bytes) = tile_image(tile);
            assert_eq!(actual_name, name, "wrong city picture for {:?}", tile);
            assert_eq!(tile.label(), label);
            let image = image::load_from_memory(bytes)
                .unwrap_or_else(|_| panic!("city picture for {:?} must be a valid PNG", tile));
            assert!(
                image.width() > 0 && image.height() > 0,
                "city picture for {:?} must not be empty",
                tile
            );
        }
        assert_eq!(ILLYO_CITY_SET_TILES.len(), expected.len());
    }

    #[test]
    fn island_set_uses_all_island_pictures() {
        let expected = [
            (GardenTile::Island, "island", "Island"),
            (
                GardenTile::IslandWithFormerMantis,
                "island_with_former_mantis",
                "Island with FormerMantis",
            ),
            (
                GardenTile::IslandWithFunnyEgg,
                "island_with_funny_egg",
                "Island with FunnyEgg",
            ),
        ];
        for (tile, name, label) in expected {
            let (actual_name, bytes) = tile_image(tile);
            assert_eq!(actual_name, name, "wrong island picture for {:?}", tile);
            assert_eq!(tile.label(), label);
            let image = image::load_from_memory(bytes)
                .unwrap_or_else(|_| panic!("island picture for {:?} must be a valid PNG", tile));
            assert!(
                image.width() > 0 && image.height() > 0,
                "island picture for {:?} must not be empty",
                tile
            );
        }
        assert_eq!(ISLAND_SET_TILES.len(), expected.len());
    }

    #[test]
    fn christmas_set_renders_a_whole_garden_png() {
        let tiles = vec![GardenTile::Snow; DEFAULT_GARDEN_CELLS];
        let data = render_garden_png(&tiles, DEFAULT_GARDEN_SIZE).unwrap();
        let img = image::load_from_memory(&data).unwrap().to_rgba8();
        let cell = garden_png_cell(DEFAULT_GARDEN_SIZE);
        let side = cell * DEFAULT_GARDEN_SIZE as u32;
        assert_eq!(img.dimensions(), (side, side));
        assert_eq!(img.get_pixel(cell / 2, cell / 2).0[3], 255);
    }

    #[test]
    fn switching_set_keeps_placed_tile_pictures() {
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = App::new(&ctx);
        app.garden_tiles[0] = GardenTile::Snow;
        app.garden_tiles[1] = GardenTile::Grass;
        app.picture_set = 0;

        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(760.0, 560.0),
            )),
            ..Default::default()
        };
        let output = ctx.run(input, |ctx| app.show_garden(ctx));
        let snow_id = app.tile_textures[&GardenTile::Snow].id();
        let grass_id = app.tile_textures[&GardenTile::Grass].id();
        let mut saw_snow = false;
        let mut saw_grass = false;
        for clipped in &output.shapes {
            if let egui::Shape::Mesh(mesh) = &clipped.shape {
                if mesh.vertices.len() == 4 && clipped.shape.visual_bounding_rect().width() > 20.0 {
                    saw_snow |= mesh.texture_id == snow_id;
                    saw_grass |= mesh.texture_id == grass_id;
                }
            }
        }
        assert!(saw_snow, "the Snow cell must keep its snow picture");
        assert!(saw_grass, "the Grass cell must keep its grass picture");
    }

    #[test]
    fn garden_page_draws_8x8_grass_tiles() {
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = App::new(&ctx);
        for set_index in 0..PICTURE_SETS.len() {
            app.picture_set = set_index;
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(760.0, 560.0),
                )),
                ..Default::default()
            };
            let output = ctx.run(input, |ctx| app.show_garden(ctx));
            let tiles = output
                .shapes
                .iter()
                .filter(|clipped| {
                    matches!(&clipped.shape, egui::Shape::Mesh(mesh) if mesh.vertices.len() == 4)
                        && clipped.shape.visual_bounding_rect().width() > 20.0
                        && clipped
                            .clip_rect
                            .intersects(clipped.shape.visual_bounding_rect())
                })
                .count();
            assert_eq!(
                tiles, 64,
                "IlahandGarden must draw 64 tiles for {:?}",
                PICTURE_SETS[set_index].0
            );
        }
    }

    #[test]
    fn garden_page_draws_big_field() {
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = App::new(&ctx);
        app.set_field_size(32);
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(760.0, 560.0),
            )),
            ..Default::default()
        };
        let output = ctx.run(input, |ctx| app.show_garden(ctx));
        let tiles = output
            .shapes
            .iter()
            .filter(|clipped| {
                matches!(&clipped.shape, egui::Shape::Mesh(mesh) if mesh.vertices.len() == 4)
                    && clipped.shape.visual_bounding_rect().width() > 0.0
            })
            .count();
        assert!(tiles > 0, "32×32 field must draw its cells");
    }

    #[test]
    fn zoomed_board_is_clipped_to_its_square_viewport() {
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = App::new(&ctx);
        app.board_zoom = 8.0;
        app.board_pan = egui::vec2(60.0, 40.0);
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(760.0, 560.0),
            )),
            ..Default::default()
        };
        let output = ctx.run(input, |ctx| app.show_garden(ctx));

        let mut heading_bottom = None;
        let mut board_clip = None;
        for clipped in &output.shapes {
            match &clipped.shape {
                egui::Shape::Text(text) if text.galley.text() == "IlahandGarden" => {
                    heading_bottom = Some(clipped.shape.visual_bounding_rect().bottom());
                }
                egui::Shape::Mesh(mesh)
                    if mesh.vertices.len() == 4
                        && clipped.shape.visual_bounding_rect().width() > 20.0 =>
                {
                    match board_clip {
                        Some(rect) => assert_eq!(rect, clipped.clip_rect),
                        None => board_clip = Some(clipped.clip_rect),
                    }
                }
                _ => {}
            }
        }

        let board_clip = board_clip.expect("zoomed board must draw tiles");
        let heading_bottom = heading_bottom.expect("IlahandGarden heading must be drawn");
        assert!((board_clip.width() - board_clip.height()).abs() < 0.5);
        assert!(
            board_clip.top() >= heading_bottom,
            "zoomed board must not cover the IlahandGarden heading"
        );
    }

    #[test]
    fn board_scrollbars_move_the_field_from_start_to_end() {
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = App::new(&ctx);
        app.set_field_size(32);
        app.board_zoom = 8.0;
        let viewport = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 400.0));
        let max_pan = app.board_max_pan(viewport);
        assert!(max_pan > 0.0);

        for vertical in [true, false] {
            app.set_board_scroll_position(viewport, vertical, 0.0);
            assert_eq!(app.board_scroll_position(viewport, vertical), 0.0);
            let pan = if vertical {
                app.board_pan.y
            } else {
                app.board_pan.x
            };
            assert!((pan - max_pan).abs() < 0.001);

            app.set_board_scroll_position(viewport, vertical, 0.5);
            let pan = if vertical {
                app.board_pan.y
            } else {
                app.board_pan.x
            };
            assert!(pan.abs() < 0.001);
            assert!((app.board_scroll_position(viewport, vertical) - 0.5).abs() < 0.001);

            app.set_board_scroll_position(viewport, vertical, 1.0);
            assert_eq!(app.board_scroll_position(viewport, vertical), 1.0);
            let pan = if vertical {
                app.board_pan.y
            } else {
                app.board_pan.x
            };
            assert!((pan + max_pan).abs() < 0.001);
        }
    }

    #[test]
    fn garden_choice_menu_draws_all_tiles() {
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = App::new(&ctx);
        for (set_index, expected_choices, present, absent) in [
            (0, 39, "Grass", None),
            (1, 20, "Snow", Some("Grass")),
            (2, 2, "Campfire", Some("Grass")),
            (3, 11, "Block of flats", Some("Grass")),
            (4, 3, "Island", Some("Grass")),
        ] {
            app.picture_set = set_index;
            app.garden_selection = GardenSelection::one(0);
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(760.0, 10000.0),
                )),
                ..Default::default()
            };
            let output = ctx.run(input, |ctx| app.show_garden(ctx));
            let tiles = output
                .shapes
                .iter()
                .filter(|clipped| {
                    matches!(&clipped.shape, egui::Shape::Mesh(mesh) if mesh.vertices.len() == 4)
                        && clipped.shape.visual_bounding_rect().width() > 20.0
                })
                .count();
            let choices = output
                .shapes
                .iter()
                .filter(|clipped| {
                    matches!(&clipped.shape, egui::Shape::Rect(shape) if shape.brush.is_some())
                        && clipped.shape.visual_bounding_rect().width() > 100.0
                })
                .count();
            let texts: Vec<String> = output
                .shapes
                .iter()
                .filter_map(|clipped| match &clipped.shape {
                    egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
                    _ => None,
                })
                .collect();
            assert_eq!(tiles, 64, "field must still have 64 cells");
            assert_eq!(
                choices, expected_choices,
                "right menu must show only the pictures of {:?}",
                PICTURE_SETS[set_index].0
            );
            assert!(
                texts.iter().any(|text| text == present),
                "right menu must contain the label {:?}",
                present
            );
            if let Some(absent) = absent {
                assert!(
                    !texts.iter().any(|text| text == absent),
                    "right menu must not contain the classic label {:?}",
                    absent
                );
            }
        }
    }

    #[test]
    fn ctrl_a_selects_the_whole_garden() {
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = App::new(&ctx);
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(760.0, 560.0),
            )),
            events: vec![egui::Event::Key {
                key: egui::Key::A,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::CTRL,
            }],
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| app.handle_shortcuts(ctx));
        assert_eq!(app.garden_selection, GardenSelection::all(app.cell_count()));
    }

    fn press_ctrl(app: &mut App, ctx: &egui::Context, key: egui::Key) {
        press_ctrl_keys(app, ctx, &[key]);
    }

    fn press_ctrl_keys(app: &mut App, ctx: &egui::Context, keys: &[egui::Key]) {
        press_keys(app, ctx, egui::Modifiers::CTRL, keys);
    }

    fn press_ctrl_shift_keys(app: &mut App, ctx: &egui::Context, keys: &[egui::Key]) {
        press_keys(
            app,
            ctx,
            egui::Modifiers::CTRL | egui::Modifiers::SHIFT,
            keys,
        );
    }

    fn press_keys(
        app: &mut App,
        ctx: &egui::Context,
        modifiers: egui::Modifiers,
        keys: &[egui::Key],
    ) {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(760.0, 560.0),
            )),
            modifiers,
            events: keys
                .iter()
                .map(|key| egui::Event::Key {
                    key: *key,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers,
                })
                .collect(),
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| app.handle_shortcuts(ctx));
    }

    #[test]
    fn ctrl_digit_selects_a_square_from_the_selection() {
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = App::new(&ctx);
        app.select_cell(3 * 8 + 3, false);

        press_ctrl_keys(&mut app, &ctx, &[egui::Key::Num3]);

        assert_eq!(app.garden_selection.len(), 9);
        for row in 3..6 {
            for col in 3..6 {
                assert!(app.garden_selection.contains(row * 8 + col));
            }
        }
        assert!(!app.garden_selection.contains(2 * 8 + 2));
        assert!(!app.garden_selection.contains(6 * 8 + 6));
    }

    #[test]
    fn ctrl_digit_square_uses_the_last_digit_and_scales_with_the_field() {
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = App::new(&ctx);
        app.set_field_size(24);
        app.select_cell(5 * 24 + 5, false);

        press_ctrl_keys(&mut app, &ctx, &[egui::Key::Num9]);

        assert_eq!(app.garden_selection.len(), 81);
        assert!(app.garden_selection.contains(5 * 24 + 5));
        assert!(app.garden_selection.contains(13 * 24 + 13));
        assert!(!app.garden_selection.contains(4 * 24 + 4));
        assert!(!app.garden_selection.contains(14 * 24 + 14));
    }

    #[test]
    fn ctrl_shift_digit_adds_ten_to_the_square_side() {
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = App::new(&ctx);
        app.set_field_size(24);
        app.select_cell(5 * 24 + 5, false);

        press_ctrl_shift_keys(&mut app, &ctx, &[egui::Key::Num3]);

        assert_eq!(app.garden_selection.len(), 13 * 13);
        assert!(app.garden_selection.contains(5 * 24 + 5));
        assert!(app.garden_selection.contains(17 * 24 + 17));
        assert!(!app.garden_selection.contains(4 * 24 + 4));
        assert!(!app.garden_selection.contains(18 * 24 + 18));
    }

    #[test]
    fn ctrl_shift_digit_selects_everything_when_the_big_square_does_not_fit() {
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = App::new(&ctx);
        app.select_cell(0, false);

        press_ctrl_shift_keys(&mut app, &ctx, &[egui::Key::Num1]);

        assert_eq!(app.garden_selection.len(), app.cell_count());
    }

    #[test]
    fn ctrl_digit_selects_everything_when_the_square_does_not_fit() {
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = App::new(&ctx);
        app.select_cell(7 * 8 + 7, false);

        press_ctrl_keys(&mut app, &ctx, &[egui::Key::Num3]);

        assert_eq!(app.garden_selection.len(), app.cell_count());
    }

    #[test]
    fn ctrl_digit_without_selection_selects_everything() {
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = App::new(&ctx);

        press_ctrl_keys(&mut app, &ctx, &[egui::Key::Num4]);

        assert_eq!(app.garden_selection.len(), app.cell_count());
    }

    #[test]
    fn arrows_move_a_single_selection() {
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = App::new(&ctx);
        app.select_cell(3 * 8 + 3, false);

        press_keys(
            &mut app,
            &ctx,
            egui::Modifiers::NONE,
            &[egui::Key::ArrowRight],
        );
        assert_eq!(app.garden_selection, GardenSelection::one(3 * 8 + 4));

        press_keys(
            &mut app,
            &ctx,
            egui::Modifiers::NONE,
            &[egui::Key::ArrowDown],
        );
        assert_eq!(app.garden_selection, GardenSelection::one(4 * 8 + 4));

        press_keys(
            &mut app,
            &ctx,
            egui::Modifiers::NONE,
            &[egui::Key::ArrowLeft],
        );
        press_keys(&mut app, &ctx, egui::Modifiers::NONE, &[egui::Key::ArrowUp]);
        assert_eq!(app.garden_selection, GardenSelection::one(3 * 8 + 3));
    }

    #[test]
    fn arrows_move_the_whole_selection_as_a_block() {
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = App::new(&ctx);
        app.select_cell(2 * 8 + 2, false);
        app.select_cell(2 * 8 + 3, true);
        app.select_cell(3 * 8 + 2, true);
        app.select_cell(3 * 8 + 3, true);

        press_keys(
            &mut app,
            &ctx,
            egui::Modifiers::NONE,
            &[egui::Key::ArrowRight],
        );

        assert_eq!(app.garden_selection.len(), 4);
        for row in 2..4 {
            for col in 3..5 {
                assert!(app.garden_selection.contains(row * 8 + col));
            }
        }
        assert!(!app.garden_selection.contains(2 * 8 + 2));
    }

    #[test]
    fn arrows_do_not_move_selection_outside_the_field() {
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = App::new(&ctx);
        app.select_cell(0, false);

        press_keys(
            &mut app,
            &ctx,
            egui::Modifiers::NONE,
            &[egui::Key::ArrowLeft],
        );
        press_keys(&mut app, &ctx, egui::Modifiers::NONE, &[egui::Key::ArrowUp]);
        assert_eq!(app.garden_selection, GardenSelection::one(0));

        let last = 7 * 8 + 7;
        app.select_cell(last, false);
        press_keys(
            &mut app,
            &ctx,
            egui::Modifiers::NONE,
            &[egui::Key::ArrowRight],
        );
        press_keys(
            &mut app,
            &ctx,
            egui::Modifiers::NONE,
            &[egui::Key::ArrowDown],
        );
        assert_eq!(app.garden_selection, GardenSelection::one(last));
    }

    #[test]
    fn arrows_move_irregular_selection_without_changing_its_shape() {
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = App::new(&ctx);
        app.select_cell(1 * 8 + 1, false);
        app.select_cell(1 * 8 + 3, true);
        app.select_cell(4 * 8 + 6, true);
        app.select_cell(6 * 8 + 2, true);

        press_keys(
            &mut app,
            &ctx,
            egui::Modifiers::NONE,
            &[egui::Key::ArrowRight],
        );

        assert_eq!(app.garden_selection.len(), 4);
        assert!(app.garden_selection.contains(1 * 8 + 2));
        assert!(app.garden_selection.contains(1 * 8 + 4));
        assert!(app.garden_selection.contains(4 * 8 + 7));
        assert!(app.garden_selection.contains(6 * 8 + 3));
        assert!(!app.garden_selection.contains(1 * 8 + 1));
        assert!(!app.garden_selection.contains(1 * 8 + 3));
        assert!(!app.garden_selection.contains(1 * 8 + 5));
    }

    #[test]
    fn arrows_do_nothing_without_selection() {
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = App::new(&ctx);

        press_keys(
            &mut app,
            &ctx,
            egui::Modifiers::NONE,
            &[egui::Key::ArrowRight],
        );

        assert!(app.garden_selection.is_empty());
    }

    #[test]
    fn ctrl_d_without_selection_selects_the_upper_half() {
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = App::new(&ctx);

        press_ctrl(&mut app, &ctx, egui::Key::D);

        assert_eq!(
            app.garden_selection,
            GardenSelection::upper_half(app.cell_count())
        );
        for index in 0..app.garden_tiles.len() {
            assert_eq!(
                app.garden_selection.contains(index),
                index < app.garden_tiles.len() / 2,
                "Ctrl+D must select exactly the first four rows"
            );
        }
    }

    #[test]
    fn ctrl_d_adds_the_next_cell_with_the_same_picture() {
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = App::new(&ctx);
        app.garden_tiles[6] = GardenTile::Sand;
        app.garden_selection = GardenSelection::one(5);

        press_ctrl(&mut app, &ctx, egui::Key::D);
        // Клетка 6 — песок, поэтому следующая трава находится в клетке 7.
        assert_eq!(app.garden_selection, GardenSelection::one(5).with(7));

        press_ctrl(&mut app, &ctx, egui::Key::D);
        assert_eq!(
            app.garden_selection,
            GardenSelection::one(5).with(7).with(8)
        );
    }

    #[test]
    fn ctrl_d_wraps_to_the_beginning_of_the_field() {
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = App::new(&ctx);
        app.garden_selection = GardenSelection::one(63);

        press_ctrl(&mut app, &ctx, egui::Key::D);

        assert_eq!(app.garden_selection, GardenSelection::one(63).with(0));
    }

    #[test]
    fn ctrl_d_does_nothing_when_selected_pictures_differ() {
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = App::new(&ctx);
        app.garden_tiles[5] = GardenTile::Sand;
        let selection = GardenSelection::one(0).toggled(5);
        app.garden_selection = selection.clone();

        press_ctrl(&mut app, &ctx, egui::Key::D);

        assert_eq!(app.garden_selection, selection);
    }

    #[test]
    fn ctrl_d_does_nothing_when_there_are_no_more_same_pictures() {
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = App::new(&ctx);
        app.garden_tiles = vec![GardenTile::Sand; DEFAULT_GARDEN_CELLS];
        app.garden_tiles[5] = GardenTile::Grass;
        let selection = GardenSelection::one(5);
        app.garden_selection = selection.clone();

        press_ctrl(&mut app, &ctx, egui::Key::D);

        assert_eq!(app.garden_selection, selection);
    }

    #[test]
    fn ctrl_d_does_nothing_when_the_whole_field_is_selected() {
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = App::new(&ctx);
        app.garden_selection = GardenSelection::all(DEFAULT_GARDEN_CELLS);

        press_ctrl(&mut app, &ctx, egui::Key::D);

        assert_eq!(
            app.garden_selection,
            GardenSelection::all(DEFAULT_GARDEN_CELLS)
        );
    }

    #[test]
    fn ctrl_z_and_ctrl_y_undo_and_redo_picture_changes() {
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = App::new(&ctx);
        let sand = GardenTile::Sand;
        app.garden_selection = GardenSelection::one(5);
        app.apply_pick(sand);
        assert_eq!(app.garden_tiles[5], sand);

        press_ctrl(&mut app, &ctx, egui::Key::Z);
        assert_eq!(app.garden_tiles[5], GardenTile::Grass);

        press_ctrl(&mut app, &ctx, egui::Key::Y);
        assert_eq!(app.garden_tiles[5], sand);
    }

    #[test]
    fn undo_and_redo_keep_several_steps() {
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = App::new(&ctx);
        let sand = GardenTile::Sand;
        let sea = GardenTile::Sea;
        app.garden_selection = GardenSelection::one(0);
        app.apply_pick(sand);
        app.garden_selection = GardenSelection::one(1);
        app.apply_pick(sea);

        press_ctrl(&mut app, &ctx, egui::Key::Z);
        assert_eq!(app.garden_tiles[0], sand);
        assert_eq!(app.garden_tiles[1], GardenTile::Grass);

        press_ctrl(&mut app, &ctx, egui::Key::Z);
        assert_eq!(app.garden_tiles[0], GardenTile::Grass);

        press_ctrl(&mut app, &ctx, egui::Key::Y);
        assert_eq!(app.garden_tiles[0], sand);
        press_ctrl(&mut app, &ctx, egui::Key::Y);
        assert_eq!(app.garden_tiles[1], sea);
    }

    #[test]
    fn a_new_edit_clears_the_redo_history() {
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = App::new(&ctx);
        app.garden_selection = GardenSelection::one(2);
        app.apply_pick(GardenTile::Sand);
        press_ctrl(&mut app, &ctx, egui::Key::Z);

        app.garden_selection = GardenSelection::one(3);
        app.apply_pick(GardenTile::Sea);
        press_ctrl(&mut app, &ctx, egui::Key::Y);

        assert_eq!(
            app.garden_tiles[2],
            GardenTile::Grass,
            "redo must not bring back an edit that was replaced by a new one"
        );
        assert_eq!(app.garden_tiles[3], GardenTile::Sea);
    }

    #[test]
    fn undo_restores_the_selection_from_before_the_edit() {
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = App::new(&ctx);
        app.garden_selection = GardenSelection::one(5);
        app.apply_pick(GardenTile::Sand);
        app.garden_selection = GardenSelection::one(9);

        press_ctrl(&mut app, &ctx, egui::Key::Z);

        assert_eq!(app.garden_selection, GardenSelection::one(5));
        assert_eq!(app.garden_tiles[5], GardenTile::Grass);
    }

    #[test]
    fn classic_set_shortcuts_cover_every_tile_and_are_unique() {
        let mut seen = std::collections::HashSet::new();
        for tile in GardenTile::ALL {
            match tile.classic_shortcut() {
                Some(shortcut) => assert!(
                    seen.insert(shortcut),
                    "duplicate shortcut {} for {:?}",
                    shortcut.label(),
                    tile
                ),
                None => assert!(
                    !CLASSIC_SET_TILES.contains(tile),
                    "{:?} belongs to Classic Set but has no shortcut",
                    tile
                ),
            }
        }
        assert_eq!(seen.len(), 39, "Classic Set must have 39 pictures");
        assert_eq!(CLASSIC_SET_TILES.len(), 39);
    }

    fn press_alt(app: &mut App, ctx: &egui::Context, keys: &[egui::Key]) {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(760.0, 560.0),
            )),
            modifiers: egui::Modifiers::ALT,
            events: keys
                .iter()
                .map(|key| egui::Event::Key {
                    key: *key,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers::ALT,
                })
                .collect(),
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| app.handle_shortcuts(ctx));
    }

    fn release_alt(app: &mut App, ctx: &egui::Context) {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(760.0, 560.0),
            )),
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| app.handle_shortcuts(ctx));
    }

    #[test]
    fn classic_shortcuts_select_tiles_in_the_selection() {
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = App::new(&ctx);
        app.garden_selection = GardenSelection::one(0);

        press_alt(&mut app, &ctx, &[egui::Key::G]);
        assert_eq!(app.garden_tiles[0], GardenTile::Grass);

        press_alt(&mut app, &ctx, &[egui::Key::Num8]);
        assert_eq!(app.garden_tiles[0], GardenTile::Spruce);

        press_alt(&mut app, &ctx, &[egui::Key::S]);
        assert_eq!(app.garden_tiles[0], GardenTile::Sand);
        press_alt(&mut app, &ctx, &[egui::Key::Num5]);
        assert_eq!(app.garden_tiles[0], GardenTile::SandFunnyEgg);

        // Alt+W+7 одним нажатием.
        press_alt(&mut app, &ctx, &[egui::Key::W, egui::Key::Num7]);
        assert_eq!(app.garden_tiles[0], GardenTile::SeaFormerMantis);

        // Alt+W+6 — лодка в море.
        press_alt(&mut app, &ctx, &[egui::Key::W, egui::Key::Num6]);
        assert_eq!(app.garden_tiles[0], GardenTile::BoatSea);

        press_alt(&mut app, &ctx, &[egui::Key::G, egui::Key::Num6]);
        assert_eq!(app.garden_tiles[0], GardenTile::GrassWithBoat);
        press_alt(
            &mut app,
            &ctx,
            &[egui::Key::G, egui::Key::Num1, egui::Key::Num0],
        );
        assert_eq!(app.garden_tiles[0], GardenTile::BoatWithFunnyEgg);
        press_alt(
            &mut app,
            &ctx,
            &[egui::Key::G, egui::Key::Num1, egui::Key::Num2],
        );
        assert_eq!(app.garden_tiles[0], GardenTile::BoatWithFormerMantis);
        press_alt(
            &mut app,
            &ctx,
            &[egui::Key::W, egui::Key::Num1, egui::Key::Num3],
        );
        assert_eq!(app.garden_tiles[0], GardenTile::SeaWithBridge);
        press_alt(
            &mut app,
            &ctx,
            &[egui::Key::W, egui::Key::Num1, egui::Key::Num0],
        );
        assert_eq!(app.garden_tiles[0], GardenTile::BoatWithFunnyEggOnTheSea);
        press_alt(
            &mut app,
            &ctx,
            &[egui::Key::W, egui::Key::Num1, egui::Key::Num2],
        );
        assert_eq!(
            app.garden_tiles[0],
            GardenTile::BoatWithFormerMantisOnTheSea
        );
    }

    #[test]
    fn classic_two_digit_shortcuts_select_digits_one_by_one() {
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = App::new(&ctx);
        app.garden_selection = GardenSelection::one(0);

        press_alt(&mut app, &ctx, &[egui::Key::G]);
        press_alt(&mut app, &ctx, &[egui::Key::Num1]);
        assert_eq!(app.garden_tiles[0], GardenTile::Grass);
        press_alt(&mut app, &ctx, &[egui::Key::Num0]);
        assert_eq!(app.garden_tiles[0], GardenTile::BoatWithFunnyEgg);

        press_alt(&mut app, &ctx, &[egui::Key::G, egui::Key::Num1]);
        assert_eq!(app.garden_tiles[0], GardenTile::BoatWithFunnyEgg);
        release_alt(&mut app, &ctx);
        assert_eq!(app.garden_tiles[0], GardenTile::House1);

        press_alt(&mut app, &ctx, &[egui::Key::W, egui::Key::Num1]);
        release_alt(&mut app, &ctx);
        assert_eq!(app.garden_tiles[0], GardenTile::House1);
    }

    #[test]
    fn classic_shortcuts_work_in_every_visual_set() {
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = App::new(&ctx);
        // Набор — только фильтр меню, на комбинации он не влияет.
        app.picture_set = 1;
        app.garden_selection = GardenSelection::one(0);
        app.garden_tiles[0] = GardenTile::Sand;

        press_alt(&mut app, &ctx, &[egui::Key::G]);
        assert_eq!(app.garden_tiles[0], GardenTile::Grass);
    }

    #[test]
    fn applying_a_picture_to_the_whole_selection_changes_every_cell() {
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = App::new(&ctx);
        app.garden_selection = GardenSelection::all(DEFAULT_GARDEN_CELLS);
        let picture = GardenTile::Sand;
        app.apply_pick(picture);
        assert!(app.garden_tiles.iter().all(|tile| *tile == picture));
        assert_eq!(
            app.garden_selection,
            GardenSelection::all(DEFAULT_GARDEN_CELLS)
        );
    }

    #[test]
    fn choice_menu_stays_open_after_a_picture_is_applied() {
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = App::new(&ctx);
        app.garden_selection = GardenSelection::one(0);
        app.apply_pick(GardenTile::Sand);
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(760.0, 10000.0),
            )),
            ..Default::default()
        };
        let output = ctx.run(input, |ctx| app.show_garden(ctx));
        let choices = output
            .shapes
            .iter()
            .filter(|clipped| {
                matches!(&clipped.shape, egui::Shape::Rect(shape) if shape.brush.is_some())
                    && clipped.shape.visual_bounding_rect().width() > 100.0
            })
            .count();
        assert_eq!(
            choices, 39,
            "the right menu must stay open after a picture is applied"
        );
    }

    #[test]
    fn applying_a_picture_to_one_cell_keeps_the_other_cells() {
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = App::new(&ctx);
        app.garden_selection = GardenSelection::one(5);
        let picture = GardenTile::Sea;
        app.apply_pick(picture);
        assert_eq!(app.garden_tiles[5], picture);
        assert_eq!(app.garden_tiles[4], GardenTile::Grass);
        assert_eq!(app.garden_selection, GardenSelection::one(5));
    }

    #[test]
    fn shift_click_selects_several_cells_and_changes_only_them() {
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = App::new(&ctx);
        app.select_cell(0, false);
        app.select_cell(5, true);
        app.select_cell(9, true);
        // Повторный Shift+клик по выбранной клетке убирает её из выделения.
        app.select_cell(5, true);
        assert!(app.garden_selection.contains(0));
        assert!(!app.garden_selection.contains(5));
        assert!(app.garden_selection.contains(9));
        assert!(!app.garden_selection.contains(1));

        let picture = GardenTile::Sand;
        app.apply_pick(picture);
        assert_eq!(app.garden_tiles[0], picture);
        assert_eq!(app.garden_tiles[9], picture);
        assert_eq!(app.garden_tiles[5], GardenTile::Grass);
        assert!(app.garden_selection.contains(0));
        assert!(app.garden_selection.contains(9));
        assert!(!app.garden_selection.contains(5));
    }

    #[test]
    fn garden_png_path_from_folder_gets_filename() {
        let dir = std::env::temp_dir().join(format!(
            "ilahandgarden_png_path_{}_{}",
            std::process::id(),
            std::thread::current().name().unwrap_or("test")
        ));
        if dir.exists() {
            std::fs::remove_dir_all(&dir).unwrap();
        }
        std::fs::create_dir_all(&dir).unwrap();
        let path = prepare_garden_png_path(dir.clone());
        assert_eq!(path.parent(), Some(dir.as_path()));
        assert_eq!(path.file_name().unwrap(), "ilahandgarden.png");

        std::fs::write(&path, b"x").unwrap();
        let second = prepare_garden_png_path(dir.clone());
        assert_eq!(second.file_name().unwrap(), "ilahandgarden_1.png");

        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn garden_png_has_whole_8x8_field() {
        let tiles = vec![GardenTile::Grass; DEFAULT_GARDEN_CELLS];
        let data = render_garden_png(&tiles, DEFAULT_GARDEN_SIZE).unwrap();
        let img = image::load_from_memory(&data).unwrap().to_rgba8();
        let cell = garden_png_cell(DEFAULT_GARDEN_SIZE);
        let side = cell * DEFAULT_GARDEN_SIZE as u32;
        assert_eq!(img.dimensions(), (side, side));
        assert_eq!(img.get_pixel(cell / 2, cell / 2).0[3], 255);
        assert_eq!(
            img.get_pixel(
                cell * (DEFAULT_GARDEN_SIZE as u32 - 1) + cell / 2,
                cell * (DEFAULT_GARDEN_SIZE as u32 - 1) + cell / 2,
            )
            .0[3],
            255
        );
        assert_eq!(img.get_pixel(0, 0).0, [30, 80, 35, 255]);
    }

    #[test]
    fn garden_png_keeps_the_picture_of_each_cell() {
        let mut tiles = vec![GardenTile::Grass; DEFAULT_GARDEN_CELLS];
        tiles[0] = GardenTile::Snow;
        let data = render_garden_png(&tiles, DEFAULT_GARDEN_SIZE).unwrap();
        let img = image::load_from_memory(&data).unwrap().to_rgba8();
        let cell = garden_png_cell(DEFAULT_GARDEN_SIZE);
        let center = cell / 2;
        assert_eq!(
            img.get_pixel(center, center).0,
            [230, 230, 230, 255],
            "the Snow cell must be saved as snow"
        );
        assert_eq!(
            img.get_pixel(cell + center, center).0,
            [0, 128, 0, 255],
            "the Grass cell must be saved as grass"
        );
    }

    #[test]
    fn field_size_menu_offers_all_sizes_and_switches_the_field() {
        for (label, size) in FIELD_SIZES {
            assert!(matches!(
                *label,
                "8×8(Classic)" | "16×16(Big Territory)" | "32×32(Map)"
            ));
            assert!(*size >= DEFAULT_GARDEN_SIZE);
        }
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = App::new(&ctx);
        app.garden_tiles[0] = GardenTile::Snow;

        for size in [16, 32] {
            app.board_zoom = 5.0;
            app.board_pan = egui::vec2(10.0, 10.0);
            app.set_field_size(size);
            assert_eq!(app.field_size, size);
            assert_eq!(app.garden_tiles.len(), size * size);
            assert_eq!(app.garden_tiles[0], GardenTile::Snow);
            assert!(
                app.garden_tiles[1..]
                    .iter()
                    .all(|tile| *tile == GardenTile::Grass)
            );
            assert_eq!(app.board_zoom, MIN_BOARD_ZOOM);
            assert_eq!(app.board_pan, egui::Vec2::ZERO);
        }
        assert!(app.garden_selection.is_empty());
    }

    #[test]
    fn wheel_zoom_increases_and_is_limited() {
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = App::new(&ctx);
        let viewport = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(400.0, 400.0));

        app.zoom_board(100.0, viewport.center(), viewport);
        assert!(app.board_zoom > MIN_BOARD_ZOOM);
        assert_eq!(app.board_pan, egui::Vec2::ZERO);

        for _ in 0..100 {
            app.zoom_board(1000.0, viewport.center(), viewport);
        }
        assert!((app.board_zoom - MAX_BOARD_ZOOM).abs() < 0.0001);

        for _ in 0..100 {
            app.zoom_board(-1000.0, viewport.center(), viewport);
        }
        assert!((app.board_zoom - MIN_BOARD_ZOOM).abs() < 0.0001);
    }

    #[test]
    fn garden_png_renders_big_fields() {
        for size in [16, 32] {
            let tiles = vec![GardenTile::Grass; size * size];
            let data = render_garden_png(&tiles, size).unwrap();
            let img = image::load_from_memory(&data).unwrap().to_rgba8();
            let side = garden_png_cell(size) * size as u32;
            assert_eq!(img.dimensions(), (side, side));
            assert_eq!(img.get_pixel(0, 0).0, [30, 80, 35, 255]);
        }
    }

    #[test]
    fn every_garden_label_is_english() {
        let labels = [
            (GardenTile::Grass, "Grass"),
            (GardenTile::Sea, "Sea"),
            (GardenTile::Campfire, "Campfire"),
            (GardenTile::Snowman, "Snowman"),
        ];
        for (tile, label) in labels {
            assert_eq!(tile.label(), label);
        }
    }

    #[test]
    fn will_go_to_ilahandiya_scrolls_sixteen_of_64_pieces() {
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = App::new(&ctx);
        app.open_will_go_to_ilahandiya(&ctx);
        let texture = app
            .ilahandiya_texture
            .as_ref()
            .expect("a1 texture must load when the mode opens");
        assert!(texture.size()[0] > 0 && texture.size()[1] > 0);
        assert_eq!(app.mode, AppMode::WillGoToIlahandiya);
        assert_eq!(app.ilahandiya_visible_label(), "Pieces 1-16 of 64");

        app.scroll_will_go(1);
        assert_eq!(app.ilahandiya_visible_label(), "Pieces 2-17 of 64");
        app.scroll_will_go(-1);
        assert_eq!(app.ilahandiya_visible_label(), "Pieces 1-16 of 64");
        app.scroll_will_go(-1);
        assert_eq!(app.ilahandiya_visible_label(), "Pieces 64,1-15 of 64");
        app.scroll_will_go(1);
        assert_eq!(app.ilahandiya_visible_label(), "Pieces 1-16 of 64");

        for _ in 0..48 {
            app.scroll_will_go(1);
        }
        assert_eq!(app.ilahandiya_visible_label(), "Pieces 49-64 of 64");
        app.scroll_will_go(1);
        assert_eq!(app.ilahandiya_visible_label(), "Pieces 50-64,1 of 64");
        app.scroll_will_go(1);
        assert_eq!(app.ilahandiya_visible_label(), "Pieces 51-64,1-2 of 64");
        app.scroll_will_go(-1);
        assert_eq!(app.ilahandiya_visible_label(), "Pieces 50-64,1 of 64");
        app.scroll_will_go(-2);
        assert_eq!(app.ilahandiya_visible_label(), "Pieces 48-63 of 64");

        app.mode = AppMode::Garden;
        app.open_will_go_to_ilahandiya(&ctx);
        assert_eq!(app.ilahandiya_visible_label(), "Pieces 1-16 of 64");
    }

    #[test]
    fn will_go_to_ilahandiya_arrow_keys_scroll_the_pieces() {
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = App::new(&ctx);
        app.open_will_go_to_ilahandiya(&ctx);

        press_keys(
            &mut app,
            &ctx,
            egui::Modifiers::NONE,
            &[egui::Key::ArrowRight],
        );
        assert_eq!(app.ilahandiya_visible_label(), "Pieces 2-17 of 64");
        press_keys(
            &mut app,
            &ctx,
            egui::Modifiers::NONE,
            &[egui::Key::ArrowLeft],
        );
        assert_eq!(app.ilahandiya_visible_label(), "Pieces 1-16 of 64");
        press_keys(
            &mut app,
            &ctx,
            egui::Modifiers::NONE,
            &[egui::Key::ArrowLeft],
        );
        assert_eq!(app.ilahandiya_visible_label(), "Pieces 64,1-15 of 64");
        for _ in 0..50 {
            press_keys(
                &mut app,
                &ctx,
                egui::Modifiers::NONE,
                &[egui::Key::ArrowRight],
            );
        }
        assert_eq!(app.ilahandiya_visible_label(), "Pieces 50-64,1 of 64");
    }

    #[test]
    fn will_go_to_ilahandiya_turns_smoothly() {
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = App::new(&ctx);
        app.open_will_go_to_ilahandiya(&ctx);
        app.scroll_will_go(1);

        let frame = || egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(760.0, 560.0),
            )),
            ..Default::default()
        };
        let _ = ctx.run(frame(), |ctx| app.advance_ilahandiya_turn(ctx));
        assert!(
            app.ilahandiya_position > 0.0 && app.ilahandiya_position < 1.0,
            "turn must start smoothly instead of jumping"
        );

        for _ in 0..200 {
            let _ = ctx.run(frame(), |ctx| app.advance_ilahandiya_turn(ctx));
        }
        assert!((app.ilahandiya_position - 1.0).abs() < 0.01);

        // Назад через стык 64→1 позиция должна уходить в минус,
        // а не прыгать вперёд через всю панораму.
        app.scroll_will_go(-2);
        let _ = ctx.run(frame(), |ctx| app.advance_ilahandiya_turn(ctx));
        assert!(
            app.ilahandiya_position < 1.0 && app.ilahandiya_position > -1.0,
            "wrapping turn must move left smoothly"
        );
    }

    #[test]
    fn will_go_to_ilahandiya_draws_sixteen_slices_of_a1() {
        let opaque = cropped_opaque_rgba("a1", include_bytes!("../assets/new_mode/a1.png"));
        assert!(
            opaque.pixels().all(|pixel| pixel[3] == 255),
            "no semi-transparent edge may remain at the 64|1 seam"
        );
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(1.0);
        let mut app = App::new(&ctx);
        app.open_will_go_to_ilahandiya(&ctx);
        let texture_id = app.ilahandiya_texture.as_ref().unwrap().id();
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(760.0, 560.0),
            )),
            ..Default::default()
        };
        let output = ctx.run(input, |ctx| app.show_garden(ctx));
        let mut slices = 0;
        let mut strip: Option<egui::Rect> = None;
        for clipped in &output.shapes {
            if let egui::Shape::Mesh(mesh) = &clipped.shape {
                if mesh.vertices.len() == 4 && mesh.texture_id == texture_id {
                    slices += 1;
                    let rect = clipped.shape.visual_bounding_rect();
                    strip = Some(match strip {
                        Some(union) => union.union(rect),
                        None => rect,
                    });
                }
            }
        }
        assert_eq!(slices, ILAHANDIYA_VISIBLE_SLICES);
        let strip = strip.expect("the 16 slices must be drawn");
        let texture_size = app.ilahandiya_texture.as_ref().unwrap().size_vec2();
        let image_aspect = texture_size.x / texture_size.y;
        // 16 кусков занимают всё окно и сохраняют свои пропорции:
        // группа из 16 кусков — это четверть ширины всей картинки.
        let expected_aspect = image_aspect * ILAHANDIYA_VISIBLE_SLICES as f32
            / ILAHANDIYA_SLICES as f32;
        let actual_aspect = strip.width() / strip.height();
        assert!(
            (actual_aspect - expected_aspect).abs() < 0.05,
            "window aspect {actual_aspect} must match 16-slice aspect {expected_aspect}"
        );
        assert!(
            strip.height() > 300.0,
            "the picture display must take almost the whole window height"
        );
        let texts: Vec<String> = output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
                _ => None,
            })
            .collect();
        assert!(texts.iter().any(|text| text == "Will go to Ilahandiya"));
        assert!(!texts.iter().any(|text| text.contains("Pieces ")));
        assert!(!texts.iter().any(|text| text == "←" || text == "→"));
    }
}
