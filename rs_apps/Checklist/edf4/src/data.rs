use once_cell::sync::Lazy;

pub struct Weapon {
    pub name:  &'static str,
    pub level: u8,
}
impl Weapon {
    pub const fn new(name: &'static str, level: u8) -> Self {
        Self {name, level}
    }
}

pub struct WeaponType {
    pub name: &'static str,
    pub weapons: Vec<Weapon>,
}
impl WeaponType {
    pub const fn new(name: &'static str, weapons: Vec<Weapon>) -> Self {
        Self {name, weapons}
    }
    pub fn sort(&mut self) {
        self.weapons.sort_by_key(|v| v.level);
    }
}

pub struct ClassWeapons {
    pub name:  &'static str,
    pub types: Vec<WeaponType>,
}
impl ClassWeapons {
    pub const fn new(name: &'static str, types: Vec<WeaponType>) -> Self {
        Self {name, types}
    }
    pub fn sort(&mut self) {
        for c_type in self.types.iter_mut() {
            c_type.sort();
        }
    }
}

pub static CLASS_WEAPONS: Lazy<Vec<ClassWeapons>> = Lazy::new(|| {
    let mut data = vec![
        ClassWeapons::new("Ranger", vec![
            WeaponType::new("Assault Rifles", vec![
                Weapon::new("AF14",    0),
                Weapon::new("AF15",    7),
                Weapon::new("AF16",   12),
                Weapon::new("AF-V",   13),
                Weapon::new("AF17",   18),
                Weapon::new("AF18",   23),
                Weapon::new("AF18-X", 26),
                Weapon::new("AF19",   32),
                Weapon::new("AF20",   46),
                Weapon::new("AF99",   64),
                Weapon::new("AF100",  85),
                //
                Weapon::new("AF14-RA",   1),
                Weapon::new("AF14-RAR",  4),
                Weapon::new("AF16-RA",  16),
                Weapon::new("AF18-RA",  25),
                Weapon::new("AF19-RA",  38),
                Weapon::new("AF20-RAR", 56),
                //
                Weapon::new("AF14-ST",  2),
                Weapon::new("AF15-ST", 10),
                Weapon::new("AF19-ST", 28),
                Weapon::new("AF20-ST", 51),
                Weapon::new("AF99-ST", 69),
                //
                Weapon::new("AF14-B3",   5),
                Weapon::new("AF19X-B3", 43),
                Weapon::new("AF21-B4",  60),
                //
                Weapon::new("Fusion Blaster",     2),
                Weapon::new("Fusion Blaster G1", 12),
                Weapon::new("Fusion Blaster G2", 32),
                Weapon::new("Fusion Blaster DA", 61),
                Weapon::new("Fusion Blaster ZD", 75),
            ]),
            WeaponType::new("Shotguns", vec![
                Weapon::new("Wideshot",       11),
                Weapon::new("Wideshot VR",    14),
                Weapon::new("Wideshot A1",    35),
                Weapon::new("Wideshot A1-VR", 44),
                //
                Weapon::new("Buffalo G1",        0),
                Weapon::new("Buffalo G2",        3),
                Weapon::new("Buffalo G3-Burst", 17),
                Weapon::new("Buffalo G3",       20),
                Weapon::new("Buffalo G4",       41),
                Weapon::new("Buffalo G9",       50),
                Weapon::new("Buffalo GSS",      69),
                Weapon::new("Buffalo Wide",     92),
                //
                Weapon::new("Governor 25",   8),
                Weapon::new("Governor 50",  30),
                Weapon::new("Governor 100", 65),
                //
                Weapon::new("Sparrow Shot",    15),
                Weapon::new("Sparrow Shot M2", 27),
                Weapon::new("Sparrow Shot M3", 55),
                Weapon::new("Sparrow Shot MX", 72),
                //
                Weapon::new("Sting Shot", 0),
                Weapon::new("Slug Shot", 0),
                Weapon::new("Slug Shot", 0),
                Weapon::new("Slug Shot", 0),
                Weapon::new("Slug Shot", 0),
            ]),
            WeaponType::new("Sniper Rifles", vec![
                Weapon::new("MMF40",     0),
                Weapon::new("MMF41",     6),
                Weapon::new("MMF42",    17),
                Weapon::new("MMF43",    28),
                Weapon::new("MMF50",    39),
                Weapon::new("MMF100",   47),
                Weapon::new("MMF200",   60),
                Weapon::new("Hercules", 77),
                //
                Weapon::new("MMF40-RA",  2),
                Weapon::new("MMF42-RA", 21),
                //
                Weapon::new("MMF41-B3",  9),
                Weapon::new("MMF41-B2", 32),
                //
                Weapon::new("Five Card XA", 41),
                Weapon::new("Five Card XB", 48),
                //
                Weapon::new("Zero Laser Rifle", 25),
                //
                Weapon::new("Stringer",     4),
                Weapon::new("Stringer J2", 36),
                Weapon::new("Stringer J3", 50),
                Weapon::new("Stringer J9", 75),
                //
                Weapon::new("Lysander",   13),
                Weapon::new("Lysander 2", 45),
                Weapon::new("Lysander F", 70),
                Weapon::new("Lysander Z", 90),
                //
                Weapon::new("Nova Buster",    18),
                Weapon::new("Nova Buster DA", 55),
                Weapon::new("Nova Buster ZD", 72),
            ]),
            WeaponType::new("Rocket Launchers", vec![
                Weapon::new("Stingray M1",   0),
                Weapon::new("Stingray ST",   0),
                Weapon::new("Stingray ST2",  7),
                Weapon::new("Stingray M2",  20),
                Weapon::new("Stingray M3",  26),
                Weapon::new("Stingray M4",  40),
                Weapon::new("Stingray M99", 62),
                Weapon::new("Stingray MF",  78),
                //
                Weapon::new("Volcano 3A",       4),
                Weapon::new("Volcano 3W-Burst", 9),
                Weapon::new("Volcano B10",     43),
                Weapon::new("Volcano 6W",      53),
                //
                Weapon::new("Cascade 1",    10),
                Weapon::new("Cascade 2",    31),
                Weapon::new("Cascade Iota", 70),
                //
                Weapon::new("A1 Plasma Bomber", 11),
                Weapon::new("A2 Plasma Bomber", 29),
                Weapon::new("A3 Plasma Bomber", 57),
                //
                Weapon::new("Goliath D1", 11),
                Weapon::new("Goliath D2", 29),
                Weapon::new("Goliath Z",  57),
            ]),
            WeaponType::new("Missle Launchers", vec![
                Weapon::new("ME1 Emerald",   0),
                Weapon::new("ME2 Emerald",   4),
                Weapon::new("ME3 Emerald",  15),
                Weapon::new("ME4 Emerald",  35),
                Weapon::new("MEX5 Emerald", 77),
                //
                Weapon::new("MLRA",     1),
                Weapon::new("MLRA-2",  10),
                Weapon::new("MLRA-30", 21),
                Weapon::new("MLRA-TW", 47),
                //
                Weapon::new("FORK-A15",  7),
                Weapon::new("FORK-A20", 29),
                Weapon::new("FORK-X20", 67),
                //
                Weapon::new("Air Tortoise O1",  0),
                Weapon::new("Air Tortoise O2",  3),
                Weapon::new("Air Tortoise ME", 43),
                //
                Weapon::new("Prominence M1", 23),
                Weapon::new("Prominence M2", 62),
                Weapon::new("Prominence MA", 82),
            ]),
            WeaponType::new("Grenade", vec![
                Weapon::new("MG11",  0),
                Weapon::new("MG12",  5),
                Weapon::new("MG13",  8),
                Weapon::new("MG14", 14),
                Weapon::new("MG20", 27),
                //
                Weapon::new("MG11J",          0),
                Weapon::new("MG13J",         12),
                Weapon::new("MG14J",         15),
                Weapon::new("MG21J",         38),
                Weapon::new("Bound Grenade", 52),
                //
                Weapon::new("DNG1",  2),
                Weapon::new("DNG2", 21),
                Weapon::new("DNG3", 45),
                Weapon::new("DNG9", 72),
                //
                Weapon::new("Splash Grenade",   22),
                Weapon::new("Splash Grenade α", 37),
                //
                Weapon::new("Sticky Grenade Prototype", 0),
                Weapon::new("Sticky Grenade",          46),
                Weapon::new("Sticky Grenade α",        62),
                //
                Weapon::new("BRUTE-J Triple Grenade Launcher", 31),
                Weapon::new("BRUTE Triple Grenade Launcher",   42),
                Weapon::new("CRUMBLE Twin Grenade Launcher",   52),
                //
                Weapon::new("Volatile Napalm",     2),
                Weapon::new("Flame Geyser",       35),
                Weapon::new("Volatile Napalm D",  40),
                Weapon::new("Volcanic Napalm",    55),
                Weapon::new("Flame Geyser DA",    69),
                Weapon::new("Volatile Napalm ZD", 80),
                //
                Weapon::new("Stampede M1",  5),
                Weapon::new("Stampede M2", 46),
                Weapon::new("Stampede XM", 71),
                //
                Weapon::new("UM1-J Grenade Launcher",  2),
                Weapon::new("UM2-J Grenade Launcher", 12),
                Weapon::new("UM3-J Grenade Launcher", 19),
                //
                Weapon::new("UM1 Grenade Launcher",   0),
                Weapon::new("UM2 Grenade Launcher",   7),
                Weapon::new("UMRA Grenade Launcher", 17),
                Weapon::new("UM4 Grenade Launcher",  28),
                Weapon::new("UMAX Grenade Launcher", 67),
                Weapon::new("UMAZ Grenade Launcher", 90),
            ]),
            WeaponType::new("Special Weapons", vec![
                Weapon::new("Pure Decoy Launcher [Karia]",  2),
                Weapon::new("Pure Decoy Launcher [Moegi]",  2),
                Weapon::new("Pure Decoy Launcher [Ouka]",   2),
                Weapon::new("Pure Decoy Launcher [Rinrin]", 2),
                Weapon::new("Pure Decoy Launcher [Chiri]",  2),
                //
                Weapon::new("Acid Shot Prototype", 7),
                Weapon::new("Acid Gun",           20),
                Weapon::new("Acid Shot",          37),
                Weapon::new("Wide Acid Gun",      52),
                Weapon::new("Super Acid Gun",     57),
                //
                Weapon::new("Torch",           0),
                Weapon::new("Flamethrower",    5),
                Weapon::new("Flamethrower α", 29),
                Weapon::new("Flame Cannon",   55),
                Weapon::new("Magma Cannon",   82),
                //
                Weapon::new("Firecracker 1",      5),
                Weapon::new("Firecracker 2",     18),
                Weapon::new("Firecracker 3",     25),
                Weapon::new("Firecracker 4",     42),
                Weapon::new("Burst Firecracker", 55),
                //
                Weapon::new("P78 Bound Gun",    3),
                Weapon::new("P79 Bound Gun",   10),
                Weapon::new("P80 Bound Gun",   33),
                Weapon::new("P89 Bound Gun",   58),
                Weapon::new("PX50 Bound Shot", 73),
                //
                Weapon::new("Proto Reverser", 0),
                Weapon::new("Reverser",       1),
                Weapon::new("Reverser M2",   28),
                Weapon::new("Reverser M3",   42),
                Weapon::new("Reverser X",    70),
                //
                Weapon::new("Reverse Gun",        12),
                Weapon::new("Reverse Shooter T1", 35),
                Weapon::new("Reverse Bomber",     47),
                Weapon::new("Reverse Shooter T2", 62),
                Weapon::new("Reverse Shooter X",  77),
                //
                Weapon::new("High Cycle Reverser",    20),
                Weapon::new("High Cycle Reverser D",  51),
                Weapon::new("High Cycle Reverser ZD", 80),
            ]),
        ]),
        ClassWeapons::new("Wing Diver", vec![
            WeaponType::new("Short-Range", vec![
                Weapon::new("", 0),
            ]),
            WeaponType::new("Mid-Rg Lasers", vec![
                Weapon::new("", 0),
            ]),
            WeaponType::new("Mid-Rg Electroshock", vec![
                Weapon::new("", 0),
            ]),
            WeaponType::new("Particle Cannons", vec![
                Weapon::new("", 0),
            ]),
            WeaponType::new("Sniper Weapons", vec![
                Weapon::new("", 0),
            ]),
            WeaponType::new("Ranged Attacks", vec![
                Weapon::new("", 0),
            ]),
            WeaponType::new("Homing Weapons", vec![
                Weapon::new("", 0),
            ]),
            WeaponType::new("Special Weapons", vec![
                Weapon::new("", 0),
            ]),
        ]),
        ClassWeapons::new("Air Raider", vec![
            WeaponType::new("Guidance Equipment", vec![
                Weapon::new("", 0),
            ]),
            WeaponType::new("Calling for Support", vec![
                Weapon::new("", 0),
            ]),
            WeaponType::new("Support Equipment", vec![
                Weapon::new("", 0),
            ]),
            WeaponType::new("Limpet Guns", vec![
                Weapon::new("", 0),
            ]),
            WeaponType::new("Stationary Weapons", vec![
                Weapon::new("", 0),
            ]),
            WeaponType::new("Special Weapons", vec![
                Weapon::new("", 0),
            ]),
            WeaponType::new("Tanks", vec![
                Weapon::new("", 0),
            ]),
            WeaponType::new("Ground Vehicles", vec![
                Weapon::new("", 0),
            ]),
            WeaponType::new("Helicopter", vec![
                Weapon::new("", 0),
            ]),
            WeaponType::new("Power Suits", vec![
                Weapon::new("", 0),
            ]),
        ]),
        ClassWeapons::new("Fencer", vec![
            WeaponType::new("CC Strikers", vec![
                Weapon::new("", 0),
            ]),
            WeaponType::new("CC Piercers", vec![
                Weapon::new("", 0),
            ]),
            WeaponType::new("Shields", vec![
                Weapon::new("", 0),
            ]),
            WeaponType::new("Auto Artillery", vec![
                Weapon::new("", 0),
            ]),
            WeaponType::new("Artillery", vec![
                Weapon::new("", 0),
            ]),
            WeaponType::new("Missle Launchers", vec![
                Weapon::new("", 0),
            ]),
        ]),
    ];
    for c_class in data.iter_mut() {
        c_class.sort();
    }
    data
});

//const MY_WEAPON_0: Weapon = Weapon::new("Fuck", 8);
//const MY_WEAPON_1: Weapon = Weapon::new("Fuck", 8);
//
//const MY_TYPE_0: WeaponType = WeaponType::new("Fuck", vec![MY_WEAPON_0, MY_WEAPON_1]);
//
