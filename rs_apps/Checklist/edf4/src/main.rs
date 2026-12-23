//#![feature(hash_set_entry)]
mod storage;
use storage::Cookie;

mod data;
use data::CLASS_WEAPONS;

use std::ops::Deref;

use yew::prelude::*;
//use gloo_console::log as println;
use web_sys::HtmlInputElement;
use web_sys::wasm_bindgen::JsCast;

fn get_class_tab(c_class: &data::ClassWeapons, index: usize, is_active: bool, ctx: &Context<App>, (count_tot, count_cur): (usize, usize)) -> Html {
    let onclick = ctx.link().callback(move |_| {
        Msg::SetIndex(index)
    });
    let class_class = if is_active {"classWeaponsTab active"} else {"classWeaponsTab inactive"};
    html!{
        <div class={class_class} onclick={onclick}>
            <p class="className">{c_class.name}</p>
            <p class="classCount">{format!("({}/{})", count_cur, count_tot)}</p>
        </div>
    }
}

pub enum Msg {
    SetIndex(usize),
    ToggleCollapsed(usize),
    ToggleChecked(usize, usize),
    SetFilterLo(String),
    SetFilterHi(String),
}

pub struct App {
    index: usize,
    collapsed: Vec<Vec<bool>>,
    cookie: Cookie,
    filter_lo: String,
    filter_hi: String,
}

impl Component for App {
    type Message = Msg;
    type Properties = ();
    fn create(_ctx: &Context<Self>) -> Self {
        let mut collapsed = Vec::new();
        for c_class in CLASS_WEAPONS.deref() {
            let mut c_vec = Vec::new();
            for _c_type in &c_class.types {
                c_vec.push(true);
            }
            collapsed.push(c_vec);
        }
        let cookie = Cookie::load();
        Self{ index: 0, collapsed, cookie, filter_lo: "0".to_string(), filter_hi: "100".to_string() }
    }
    fn view(&self, ctx: &Context<Self>) -> Html {
        let filter_lo: i32 = self.filter_lo.trim().parse().unwrap_or(0);
        let filter_hi: i32 = self.filter_hi.trim().parse().unwrap_or(100);
        let link = ctx.link().clone();
        let collapse_onclick = |i: usize| {
            link.callback(move |_| {
                Msg::ToggleCollapsed(i)
            })
        };
        let get_type_collapsed = |i: usize| {
            if self.collapsed[self.index][i] {
                "weaponType active"
            }else {
                "weaponType inactive"
            }
        };
        let get_weapon_class = |i: usize, j: usize| {
            if self.cookie.check(self.index, i, j) {
                "weapon checked"
            }else {
                "weapon unchecked"
            }
        };
        let link = ctx.link().clone();
        let weapon_onclick = |i: usize, j: usize| {
            link.callback(move |_| {
                Msg::ToggleChecked(i, j)
            })
        };
        let format_type_count = |i: usize, j: usize| {
            let (tot, cur) = &self.cookie.type_counts(i, j);
            format!("({}/{})", cur, tot)
        };
        html! { 
            <div id="allClasses">
                <h2>{"EDF 4.1 - Weapon Checklist"}</h2>
                <br/>
                <div id="classTabs">
                for (i, c_class) in CLASS_WEAPONS.deref().iter().enumerate() {
                    {get_class_tab(c_class, i, i == self.index, ctx, self.cookie.class_counts(i))}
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
                <h2 id="className">{CLASS_WEAPONS.deref()[self.index].name}</h2>
                for (i, c_type) in CLASS_WEAPONS.deref()[self.index].types.iter().enumerate() {
                    <div class={get_type_collapsed(i)}>
                        <div class="collapse" onclick={collapse_onclick(i)}>
                            <h3>{c_type.name}</h3>
                            <p>{format_type_count(self.index, i)}</p>
                        </div>
                        <div class="weaponsInType">
                            <hr/>
                            <br/>
                            <div>
                            for (j, c_weapon) in c_type.weapons.iter().enumerate() {
                                if (c_weapon.level as i32 >= filter_lo) && (c_weapon.level as i32 <= filter_hi){
                                    <div class={get_weapon_class(i, j)} onclick={weapon_onclick(i, j)}>
                                        <p class="weaponName">
                                            <span class="label">{"Name: "}</span>
                                            <span class="value">{c_weapon.name}</span>
                                        </p>
                                        <p class="weaponLevel">
                                            <span class="label">{"Lvl: "}</span>
                                            <span class="value">{c_weapon.level}</span>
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
            </div>
        }
    }
    fn update(&mut self, _ctx: &Context<Self>, msg: Self::Message) -> bool {
        match msg {
            Msg::SetFilterLo(s) => {
                self.filter_lo = s;
                true
            },
            Msg::SetFilterHi(s) => {
                self.filter_hi = s;
                true
            },
            Msg::ToggleChecked(i, j) => {
                self.cookie.toggle(self.index, i, j);
                true
            },
            Msg::SetIndex(index) => {
                self.index = index;
                true
            },
            Msg::ToggleCollapsed(index) => {
                let old_val = self.collapsed[self.index][index];
                self.collapsed[self.index][index] = !old_val;
                true
            }
        }
    }
}

        //for c_class in CLASS_WEAPONS.deref() {
        //    <div class="classWeapons">
        //        <h2>{c_class.name}</h2>
        //        for c_type in &c_class.types {
        //            <h3>{c_type.name}</h3>
        //            <div class="weaponType">
        //                for c_weapon in &c_type.weapons {
        //                    <div class="weapon">
        //                        <p class="name">{c_weapon.name}</p>
        //                        <p class="level">{format!("Lvl: {}", c_weapon.level)}</p>
        //                    </div>
        //                }
        //            </div>
        //        }
        //    </div>
        //}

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

