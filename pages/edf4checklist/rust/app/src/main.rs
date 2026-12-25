#![recursion_limit = "256"]

mod json;
use json::{CLASS_WEAPONS, KEYS};
mod storage;
use storage::Cookie;

use std::collections::HashMap;

use yew::prelude::*;
use gloo_console::log as println;
use web_sys::HtmlInputElement;
use web_sys::wasm_bindgen::JsCast;

fn get_class_tab(index: usize, c_class: String, is_active: bool, ctx: &Context<App>, (count_tot, count_cur): (usize, usize)) -> Html {
    let class_class = if is_active {"classWeaponsTab active"} else {"classWeaponsTab inactive"};
    let onclick = ctx.link().callback(move |_| {
        Msg::SetIndex(index)
    });
    html!{
        <div class={class_class} onclick={onclick}>
            <p class="className">{&c_class}</p>
            <p class="classCount">{format!("({}/{})", count_cur, count_tot)}</p>
        </div>
    }
}

pub enum Msg {
    DownloadWeapons,
    SetIndex(usize),
    ToggleCollapsed(String),
    ToggleChecked(String, String),
    SetFilterLo(String),
    SetFilterHi(String),
}

pub struct App {
    index: usize,
    collapsed: HashMap<String, HashMap<String, bool>>,
    cookie: Cookie,
    filter_lo: String,
    filter_hi: String,
}

impl Component for App {
    type Message = Msg;
    type Properties = ();
    fn create(_ctx: &Context<Self>) -> Self {
        println!("Creating app");
        let mut collapsed = HashMap::new();
        for (k_class, c_types) in CLASS_WEAPONS.iter() {
            let mut c_vec = HashMap::new();
            for (k_type,_) in c_types {
                c_vec.insert(k_type.clone(), true);
            }
            collapsed.insert(k_class.clone(), c_vec);
        }
        let index = 0usize;
        let cookie = Cookie::load();
        Self{ index, collapsed, cookie, filter_lo: "0".to_string(), filter_hi: "100".to_string() }
    }
    fn view(&self, ctx: &Context<Self>) -> Html {
        let _ = once_cell::sync::Lazy::force(&KEYS);
        let _ = once_cell::sync::Lazy::force(&KEYS);
        let filter_lo: i32 = self.filter_lo.trim().parse().unwrap_or(0);
        let filter_hi: i32 = self.filter_hi.trim().parse().unwrap_or(100);
        let link = ctx.link().clone();
        let weapon_level = |i: &String, j: &String| {
            CLASS_WEAPONS
                [&KEYS[self.index].0]
                [i]
                [j]
        };
        let weapon_filter = |i: &String,  j: &String| {
            let c_lvl = weapon_level(i, j);
            (c_lvl as i32 >= filter_lo) && (c_lvl as i32 <= filter_hi)
        };
        let collapse_onclick = |i: String| {
            link.callback(move |_| {
                Msg::ToggleCollapsed(i.clone())
            })
        };
        let get_type_collapsed = |i: &String| {
            let v = &self.collapsed[&KEYS[self.index].0];
            if v[i] {
                "weaponType active"
            }else {
                "weaponType inactive"
            }
        };
        let get_weapon_class = |i: &String, j: &String| {
            if self.cookie.check(&KEYS[self.index].0, i, j) {
                "weapon checked"
            }else {
                "weapon unchecked"
            }
        };
        let link = ctx.link().clone();
        let weapon_onclick = |i: String, j: String| {
            link.callback(move |_| {
                Msg::ToggleChecked(i.clone(), j.clone())
            })
        };
        let format_type_count = |i: &String, j: &String| {
            let (tot, cur) = &self.cookie.type_counts(i, j);
            format!("({}/{})", cur, tot)
        };

        html! { 
            <div id="allClasses">
                <h2>{"EDF 4.1 - Weapon Checklist"}</h2>
                <br/>
                <div id="classTabs">
                for (i, (class_name, _)) in KEYS.iter().enumerate() {
                    {get_class_tab(i, class_name.clone(), i == self.index, ctx, self.cookie.class_counts(class_name))}
                }
                </div>
                <br/>
                <div id="filterBox">
                    <p>{"Level Filter: "}</p>
                    <input
                        value={self.filter_lo.clone()}
                        oninput={ctx.link().callback(move |e: InputEvent|{
                            let target = e.target().expect("Action must have target");
                            let value: String = target.unchecked_into::<HtmlInputElement>().value();
                            Msg::SetFilterLo(value)
                        })}/>
                    <input
                        value={self.filter_hi.clone()}
                        oninput={ctx.link().callback(move |e: InputEvent|{
                            let target = e.target().expect("Action must have target");
                            let value: String = target.unchecked_into::<HtmlInputElement>().value();
                            Msg::SetFilterHi(value)
                        })}/>
                </div>
                <div id="mainContent">
                <h2 id="className">{&KEYS[self.index].0}</h2>
                for (_i, (k_type, w_keys)) in KEYS[self.index].1.iter().enumerate() {
                    <div class={get_type_collapsed(k_type)}>
                        <div class="collapse" onclick={collapse_onclick(k_type.clone())}>
                            <h3>{k_type}</h3>
                            <p>{format_type_count(&KEYS[self.index].0, k_type)}</p>
                        </div>
                        <div class="weaponsInType">
                            <hr/>
                            <br/>
                            <div>
                            for k_weapon in w_keys.iter() {
                                if weapon_filter(k_type, k_weapon) {
                                    <div class={get_weapon_class(k_type, k_weapon)} onclick={weapon_onclick(k_type.clone(), k_weapon.clone())}>
                                        <p class="weaponName">
                                            <span class="label">{"Name: "}</span>
                                            <span class="value">{k_weapon}</span>
                                        </p>
                                        <p class="weaponLevel">
                                            <span class="label">{"Lvl: "}</span>
                                            <span class="value">{weapon_level(k_type, k_weapon)}</span>
                                        </p>
                                    </div>
                                }
                            }
                            </div>
                            <br/>
                        </div>
                    </div>
                    <br/>
                }
                </div>
                <div class="downloads">
                    <button onclick={
                        ctx.link().callback(move |_|  {
                            Msg::DownloadWeapons
                        })
                    }>{"Download Weapon Data"}</button>
                </div>
            </div>
        }
    }
    fn update(&mut self, _ctx: &Context<Self>, msg: Self::Message) -> bool {
        match msg {
            Msg::DownloadWeapons => {
                let _ = json::download_weapon_json();
                false
            },
            Msg::SetFilterLo(s) => {
                self.filter_lo = s;
                true
            },
            Msg::SetFilterHi(s) => {
                self.filter_hi = s;
                true
            },
            Msg::ToggleChecked(i, j) => {
                self.cookie.toggle(&KEYS[self.index].0, &i, &j);
                true
            },
            Msg::SetIndex(index) => {
                self.index = index;
                true
            },
            Msg::ToggleCollapsed(index) => {
                let k = &KEYS[self.index].0;
                let old_val = self.collapsed[k][&index];
                self.collapsed.get_mut(k).expect("invalid collapse key").insert(index, !old_val);
                true
            }
        }
    }
}

fn main() {
    match gloo::utils::document().get_element_by_id("appRoot") {
        Some(root) => {
            yew::Renderer::<App>::with_root(root).render();
        },
        None => {
            yew::Renderer::<App>::new().render();
        }
    }
}

