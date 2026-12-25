use crate::json::CLASS_WEAPONS;

use gloo_storage::{Storage, LocalStorage};
use gloo_console::log as println;

use std::collections::{HashMap, HashSet};

const STORAGE_KEY: &str = "EDF4.1CHECKLIST";

type WeaponType   = HashSet<String>;
type WeaponClass  = HashMap<String, WeaponType>;
type StorageClass = HashMap<String, WeaponClass>;

fn get_counts(cookie: &StorageClass) -> HashMap<String, ((usize, usize), HashMap<String, (usize, usize)>)>{
    let inner = |i, j| {
        Some(cookie
            .get(i)?
            .get(j)?
            .len()
        )
    };
    let mut out = HashMap::new();
    for (kc,vi) in CLASS_WEAPONS.iter() {
        let mut class_tot = 0;
        let mut class_cur = 0;
        let mut type_counts = HashMap::new();
        for (kt,vj) in vi.iter() {
            let c_tot = vj.len();
            let c_cur = inner(kc, kt).unwrap_or(0);
            class_tot += c_tot;
            class_cur += c_cur;
            type_counts.insert(kt.clone(), (c_tot, c_cur));
        }
        out.insert(kc.clone(), ((class_tot, class_cur), type_counts));
    }
    out
}

pub struct Cookie {
    counts: HashMap<String, ((usize, usize), HashMap<String, (usize, usize)>)>,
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
    pub fn check(&self, c_class: &String, c_type: &String, c_weapon: &String) -> bool {
        let inner = || {
            if self.data
                .get(c_class)?
                .get(c_type)?
                .contains(c_weapon) {
                Some(())
            }else {
                None
            }
        };
        inner().is_some()
    }
    pub fn toggle(&mut self, c_class: &String, c_type: &String, c_weapon: &String) {
        let set = self.data
            .entry(c_class.clone())
            .or_insert_with(|| HashMap::new())
            .entry(c_type.clone())
            .or_insert_with(|| HashSet::new());
        if ! set.remove(c_weapon) {
            set.insert(c_weapon.clone());
        }
        self.counts = get_counts(&self.data);
        self.save();
    }
    pub fn class_counts(&self, c_class: &String) -> (usize, usize) {
        let (a, b) = self.counts
            .get(c_class)
            .expect("unexpected key")
            .0;
        (a, b)
    }
    pub fn type_counts(&self, c_class: &String, c_type: &String) -> (usize, usize) {
        println!("COunts: {}, {}", c_class, c_type);
        let (a, b) = self.counts
            .get(c_class)
            .expect("unexpected key")
            .1
            .get(c_type)
            .expect("unexpect type key");
        (*a, *b)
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
