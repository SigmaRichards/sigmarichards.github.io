use std::collections::HashMap;

use gloo_console::log as println;
use once_cell::sync::Lazy;
use serde_json::{json, Value};
use web_sys::wasm_bindgen::{JsValue, JsCast, closure::Closure};
use web_sys::{HtmlAnchorElement, Blob, Url, BlobPropertyBag};

type WeaponData   = u8;
type WeaponType   = HashMap<String, WeaponData>;
type ClassWeapons = HashMap<String, WeaponType>;
type AllClassData = HashMap<String, ClassWeapons>;

const JSON_VALUE: Lazy<Value> = Lazy::new(||{
    let value = json!({
        "Ranger":  {
            "Assault Rifles": {
                "AF14":    0,
                "AF15":    7,
                "AF16":   12,
                "AF-V":   13,
                "AF17":   18,
                "AF18":   23,
                "AF18-X": 26,
                "AF19":   32,
                "AF20":   46,
                "AF99":   64,
                "AF100":  85,
                //
                "AF14-RA":   1,
                "AF14-RAR":  4,
                "AF16-RA":  16,
                "AF18-RA":  25,
                "AF19-RA":  38,
                "AF20-RAR": 56,
                //
                "AF14-ST":  2,
                "AF15-ST": 10,
                "AF19-ST": 28,
                "AF20-ST": 51,
                "AF99-ST": 69,
                //
                "AF14-B3":   5,
                "AF19X-B3": 43,
                "AF21-B4":  60,
                //
                "Fusion Blaster":     2,
                "Fusion Blaster G1": 12,
                "Fusion Blaster G2": 32,
                "Fusion Blaster DA": 61,
                "Fusion Blaster ZD": 75,
            },
            "Shotguns": {
                "Wideshot":       11,
                "Wideshot VR":    14,
                "Wideshot A1":    35,
                "Wideshot A1-VR": 44,
                //
                "Buffalo G1":        0,
                "Buffalo G2":        3,
                "Buffalo G3-Burst": 17,
                "Buffalo G3":       20,
                "Buffalo G4":       41,
                "Buffalo G9":       50,
                "Buffalo GSS":      69,
                "Buffalo Wide":     92,
                //
                "Governor 25":   8,
                "Governor 50":  30,
                "Governor 100": 65,
                //
                "Sparrow Shot":    15,
                "Sparrow Shot M2": 27,
                "Sparrow Shot M3": 55,
                "Sparrow Shot MX": 72,
                //
                "Sting Shot":    2,
                "Slug Shot":    10,
                "Slug Shot BC": 30,
                "Slug Shot DA": 71,
                "Slug Shot EA": 82,
            },
            "Sniper Rifles": {
                "MMF40":     0,
                "MMF41":     6,
                "MMF42":    17,
                "MMF43":    28,
                "MMF50":    39,
                "MMF100":   47,
                "MMF200":   60,
                "Hercules": 77,
                //
                "MMF40-RA":  2,
                "MMF42-RA": 21,
                //
                "MMF41-B3":  9,
                "MMF41-B2": 32,
                //
                "Five Card XA": 41,
                "Five Card XB": 48,
                //
                "Zero Laser Rifle": 25,
                //
                "Stringer":     4,
                "Stringer J2": 36,
                "Stringer J3": 50,
                "Stringer J9": 75,
                //
                "Lysander":   13,
                "Lysander 2": 45,
                "Lysander F": 70,
                "Lysander Z": 90,
                //
                "Nova Buster":    18,
                "Nova Buster DA": 55,
                "Nova Buster ZD": 72,
            },
            "Rocket Launchers": {
                "Stingray M1":   0,
                "Stingray ST":   0,
                "Stingray ST2":  7,
                "Stingray M2":  20,
                "Stingray M3":  26,
                "Stingray M4":  40,
                "Stingray M99": 62,
                "Stingray MF":  78,
                //
                "Volcano 3A":       4,
                "Volcano 3W-Burst": 9,
                "Volcano B10":     43,
                "Volcano 6W":      53,
                //
                "Cascade 1":    10,
                "Cascade 2":    31,
                "Cascade Iota": 70,
                //
                "A1 Plasma Bomber": 11,
                "A2 Plasma Bomber": 29,
                "A3 Plasma Bomber": 57,
                //
                "Goliath D1": 11,
                "Goliath D2": 29,
                "Goliath Z":  57,
            },
            "Missle Launchers": {
                "ME1 Emerald":   0,
                "ME2 Emerald":   4,
                "ME3 Emerald":  15,
                "ME4 Emerald":  35,
                "MEX5 Emerald": 77,
                //
                "MLRA":     1,
                "MLRA-2":  10,
                "MLRA-30": 21,
                "MLRA-TW": 47,
                //
                "FORK-A15":  7,
                "FORK-A20": 29,
                "FORK-X20": 67,
                //
                "Air Tortoise O1":  0,
                "Air Tortoise O2":  3,
                "Air Tortoise ME": 43,
                //
                "Prominence M1": 23,
                "Prominence M2": 62,
                "Prominence MA": 82,
            },
            "Grenade": {
                "MG11":  0,
                "MG12":  5,
                "MG13":  8,
                "MG14": 14,
                "MG20": 27,
                //
                "MG11J":          0,
                "MG13J":         12,
                "MG14J":         15,
                "MG21J":         38,
                "Bound Grenade": 52,
                //
                "DNG1":  2,
                "DNG2": 21,
                "DNG3": 45,
                "DNG9": 72,
                //
                "Splash Grenade":   22,
                "Splash Grenade α": 37,
                //
                "Sticky Grenade Prototype": 0,
                "Sticky Grenade":          46,
                "Sticky Grenade α":        62,
                //
                "BRUTE-J Triple Grenade Launcher": 31,
                "BRUTE Triple Grenade Launcher":   42,
                "CRUMBLE Twin Grenade Launcher":   52,
                //
                "Volatile Napalm":     2,
                "Flame Geyser":       35,
                "Volatile Napalm D":  40,
                "Volcanic Napalm":    55,
                "Flame Geyser DA":    69,
                "Volatile Napalm ZD": 80,
                //
                "Stampede M1":  5,
                "Stampede M2": 46,
                "Stampede XM": 71,
                //
                "UM1-J Grenade Launcher":  2,
                "UM2-J Grenade Launcher": 12,
                "UM3-J Grenade Launcher": 19,
                //
                "UM1 Grenade Launcher":   0,
                "UM2 Grenade Launcher":   7,
                "UMRA Grenade Launcher": 17,
                "UM4 Grenade Launcher":  28,
                "UMAX Grenade Launcher": 67,
                "UMAZ Grenade Launcher": 90,
            },
            "Special Weapons": {
                "Pure Decoy Launcher [Karia]":  2,
                "Pure Decoy Launcher [Moegi]":  2,
                "Pure Decoy Launcher [Ouka]":   2,
                "Pure Decoy Launcher [Rinrin]": 2,
                "Pure Decoy Launcher [Chiri]":  2,
                //
                "Acid Shot Prototype": 7,
                "Acid Gun":           20,
                "Acid Shot":          37,
                "Wide Acid Gun":      52,
                "Super Acid Gun":     57,
                //
                "Torch":           0,
                "Flamethrower":    5,
                "Flamethrower α": 29,
                "Flame Cannon":   55,
                "Magma Cannon":   82,
                //
                "Firecracker 1":      5,
                "Firecracker 2":     18,
                "Firecracker 3":     25,
                "Firecracker 4":     42,
                "Burst Firecracker": 55,
                //
                "P78 Bound Gun":    3,
                "P79 Bound Gun":   10,
                "P80 Bound Gun":   33,
                "P89 Bound Gun":   58,
                "PX50 Bound Shot": 73,
                //
                "Proto Reverser": 0,
                "Reverser":       1,
                "Reverser M2":   28,
                "Reverser M3":   42,
                "Reverser X":    70,
                //
                "Reverse Gun":        12,
                "Reverse Shooter T1": 35,
                "Reverse Bomber":     47,
                "Reverse Shooter T2": 62,
                "Reverse Shooter X":  77,
                //
                "High Cycle Reverser":    20,
                "High Cycle Reverser D":  51,
                "High Cycle Reverser ZD": 80,
            },
        },
        "Fencer": {
            "CC Strikers": {
                "Vulcan Hammer": 15,
                "Vulcan Hammer D": 43,
                "Vulcan Hammer ZD": 56,
                //
                "Vibro Hammer": 0,
                "Vibro Hammer F3": 1,
                "Vibro Hammer FA": 9,
                "Vibro Hammer FV": 35,
                "Finest Hammer": 69,
                //
                "Vibro Roller": 4,
                "Vibro Roller D2": 30,
                "Vibro Roller D3": 46,
                "Vibro Roller D9": 79,
                //
                //
                "Vibro Haken": 13,
                "Quake Haken": 41,
                "Quake Haken ZD": 54,
                //
                "Force Ax": 39,
                "Force Ax G2": 66,
                "Force Ax G3": 76,
                //
                "Force Blade": 2,
                "Force Blade D": 11,
                "Force Blade MA": 61,
                //
                "Dynamo Blade": 19,
                "Dynamo Blade M2": 50,
                "Dynamo Force Blade": 83,
            },
            "CC Piercers": {},
            "Shields": {},
            "Auto Artillery": {},
            "Artillery": {},
            "Missle Launchers": {},
        },
        "Wing Diver": {
            "Short-Range": {},
            "Mid-Rg Lasers": {},
            "Mid-Rg Electroshock": {},
            "Particle Cannons": {},
            "Sniper Weapons": {},
            "Ranged Attacks": {},
            "Homing Weapons": {},
            "Special Weapons": {},
        },
        "Air Raider":  {
            "Guidance Equipment": {},
            "Calling for Support": {},
            "Support Equipment": {},
            "Limpet Guns": {},
            "Stationary Weapons": {},
            "Special Weapons": {},
            "Tanks": {},
            "Ground Vehicles": {},
            "Helicopter": {},
            "Power Suits": {},
        },
    });
    value
});

pub static CLASS_WEAPONS: Lazy<AllClassData> = Lazy::new(|| {
    let value = JSON_VALUE.clone();
    let out = serde_json::from_value(value).unwrap();
    println!("Class data created");
    out
});

pub static KEYS: Lazy<Vec<(String, Vec<(String, Vec<String>)>)>> = Lazy::new(||{
    let mut out = Vec::new();
    for (k0, v0) in CLASS_WEAPONS.iter() {
        let mut a0 = Vec::new();
        for (k1, v1) in v0.iter() {
            let mut ws : Vec<(&String, &WeaponData)> = v1.iter().collect();
            ws.sort_by_key(|(_a, b)| *b);
            let mut a1 = Vec::new();
            for (k2, _) in ws.drain(..) {
                a1.push(k2.clone());
            }
            a0.push((k1.clone(), a1));
        }
        out.push((k0.clone(), a0));
    }
    out
});

pub fn download_weapon_json() -> Result<(), JsValue> {
    download_json(&JSON_VALUE, "weapons.json")
}

fn download_json(value: &Value, filename: &str) -> Result<(), JsValue> {
    download_bytes(value.to_string().as_bytes(),  filename, "application/json")
}

fn download_bytes(bytes: &[u8], filename: &str, mime_type: &str) -> Result<(), JsValue> {
    let parts = js_sys::Array::new();
    parts.push(&js_sys::Uint8Array::from(bytes));

    let options = BlobPropertyBag::new();
    options.set_type(mime_type);

    let blob = Blob::new_with_u8_array_sequence_and_options(&parts, &options)?;
    let url = Url::create_object_url_with_blob(&blob)?;

    let window = web_sys::window().ok_or_else(|| JsValue::from_str("No window"))?;
    let document = window
        .document()
        .ok_or_else(|| JsValue::from_str("No document"))?;

    let anchor = document
        .create_element("a")?
        .dyn_into::<HtmlAnchorElement>()?;

    anchor.set_href(&url);
    anchor.set_download(filename);
    anchor.click();

    // Revoke after the browser has had a chance to start the download.
    let url_to_revoke = url.clone();
    let callback = Closure::once_into_js(move || {
        let _ = Url::revoke_object_url(&url_to_revoke);
    });

    window.set_timeout_with_callback_and_timeout_and_arguments_0(
        callback.unchecked_ref(),
        1_000,
    )?;

    Ok(())
}
