use crate::data;

use gloo_storage::{Storage, LocalStorage};
use gloo_console::log as println;

use std::collections::{HashMap, HashSet};

const STORAGE_KEY: &str = "EDF4.1CHECKLIST";

type WeaponType   = HashSet<String>;
type WeaponClass  = HashMap<String, WeaponType>;
type StorageClass = HashMap<String, WeaponClass>;

fn get_counts(cookie: &StorageClass) -> Vec<(usize, usize, Vec<(usize, usize)>)>{
    let inner = |i, j| {
        Some(cookie.get(i)?
            .get(j)?
            .len())
    };
    let mut out = Vec::new();
    for vi in data::CLASS_WEAPONS.iter() {
        let mut class_tot = 0;
        let mut class_cur = 0;
        let mut type_counts = Vec::new();
        for vj in vi.types.iter() {
            let c_tot = vj.weapons.len();
            let c_cur = inner(vi.name, vj.name).unwrap_or(0);
            class_tot += c_tot;
            class_cur += c_cur;
            type_counts.push((c_tot, c_cur));
        }
        out.push((class_tot, class_cur, type_counts));
    }
    out
}

pub struct Cookie {
    counts: Vec<(usize, usize, Vec<(usize, usize)>)>,
    data: StorageClass,
}
impl Cookie {
    pub fn load() -> Self {
        let data = match get_cookie() {
            Some(data) => {
                println!(format!("Got cookie: {:?}", data));
                data
            },
            _ => {
                println!("No cookie stored");
                let data = StorageClass::new();
                set_cookie(&data);
                data
            }
        };
        let counts = get_counts(&data);
        Self{data, counts}
    }
    pub fn save(&self) {
        println!("Save called");
        set_cookie(&self.data);
    }
    pub fn check(&self, class_index: usize, type_index: usize, weapon_index: usize) -> bool {
        let class_key  = data::CLASS_WEAPONS[class_index].name.to_string();
        let type_key   = data::CLASS_WEAPONS[class_index].types[type_index].name.to_string();
        let weapon_key = data::CLASS_WEAPONS[class_index].types[type_index].weapons[weapon_index].name.to_string();
        let inner = || {
            if self.data.get(&class_key)?
                .get(&type_key)?
                .contains(&weapon_key) {
                Some(())
            }else {
                None
            }
        };
        inner().is_some()
    }
    pub fn toggle(&mut self, class_index: usize, type_index: usize, weapon_index: usize) {
        let class_key  = data::CLASS_WEAPONS[class_index].name.to_string();
        let type_key   = data::CLASS_WEAPONS[class_index].types[type_index].name.to_string();
        let weapon_key = data::CLASS_WEAPONS[class_index].types[type_index].weapons[weapon_index].name.to_string();
        let set = self.data.entry(class_key)
            .or_insert_with(|| HashMap::new())
            .entry(type_key)
            .or_insert_with(|| HashSet::new());
        if ! set.remove(&weapon_key) {
            set.insert(weapon_key);
        }
        self.counts = get_counts(&self.data);
        self.save();
    }
    pub fn class_counts(&self, class_index: usize) -> (usize, usize) {
        let (a, b, _) = self.counts[class_index];
        (a, b)
    }
    pub fn type_counts(&self, class_index: usize, type_index: usize) -> (usize, usize) {
        self.counts[class_index].2[type_index]
    }
}

fn get_cookie() -> Option<StorageClass> {
    match LocalStorage::get(STORAGE_KEY) {
        Ok(v) => Some(v),
        Err(e) => {
            println!("Error getting cookie: {}", e.to_string());
            None
        }
    }
}

fn set_cookie(cookie: &StorageClass) {

    if let Err(e) = LocalStorage::set(STORAGE_KEY, cookie) {
        println!("Failed to set cookie: ", e.to_string());
    }else {
        println!("Cookie set successful");
    }
}
