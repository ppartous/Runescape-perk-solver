use crate::wiki::WikiImage;
use dioxus::prelude::*;
use perk_solver::{
    component_prices::{self, PriceMap, PriceSource},
    prelude::*,
};
use std::sync::RwLock;

#[component]
pub fn PricesTab(prices_status: Signal<Option<Result<PriceSource, String>>>) -> Element {
    let mut price_map = use_signal(|| &component_prices::PRICES);

    rsx! {
        if let Some(status) = prices_status.read().cloned() {
            button {
                r#type: "button",
                class: "btn btn-primary",
                float: "right",
                onclick: move |_| {
                    *price_map.write().write().unwrap() = None;
                    prices_status.set(None);
                },
                "Reload"
            }
            match status {
                Err(err) => rsx! { "{err}" },
                Ok(source) => rsx! {
                    if source == PriceSource::Local {
                        "Failed to load prices from Runescape.wiki, falling back to local price file."
                    }
                    h3 { "Common materials" }
                    div {
                        class: "prices-container",
                        table {
                            for mat in COMMON_MATERIALS.iter() {
                                PriceTabElement { mat: *mat, price_map: price_map }
                            }
                        }
                    }
                    h3 { "Uncommon materials" }
                    div {
                        class: "prices-container",
                        table {
                            for mat in UNCOMMON_MATERIALS.iter() {
                                PriceTabElement { mat: *mat, price_map: price_map }
                            }
                        }
                    }
                    h3 { "Rare materials" }
                    div {
                        class: "prices-container",
                        table {
                            for mat in RARE_MATERIALS.iter() {
                                PriceTabElement { mat: *mat, price_map: price_map }
                            }
                        }
                    }
                    h3 { "Gizmo shells" }
                    div { "Prices are calculated based on the material prices above." }
                    table {
                        class: "wikitable align-left-1",
                        tr {
                            th { "Shell" }
                            th { "Price" }
                            th { "Source materials" }
                        }
                        {PriceTabShellElement(GizmoType::Weapon, false,
                            &[(10, MaterialName::BladeParts), (5, MaterialName::CraftedParts), (2, MaterialName::StrongComponents)], price_map)}
                        {PriceTabShellElement(GizmoType::Armour, false,
                            &[(10, MaterialName::DeflectingParts), (5, MaterialName::CraftedParts), (2, MaterialName::ProtectiveComponents)], price_map)}
                        {PriceTabShellElement(GizmoType::Tool, false,
                            &[(10, MaterialName::HeadParts), (5, MaterialName::CraftedParts), (2, MaterialName::PreciseComponents)], price_map)}
                        {PriceTabShellElement(GizmoType::Weapon, true,
                            &[(20, MaterialName::BladeParts), (20, MaterialName::HistoricComponents), (2, MaterialName::ClassicComponents), (2, MaterialName::StrongComponents)], price_map)}
                        {PriceTabShellElement(GizmoType::Armour, true,
                            &[(20, MaterialName::DeflectingParts), (20, MaterialName::HistoricComponents), (2, MaterialName::ClassicComponents), (2, MaterialName::ProtectiveComponents)], price_map)}
                        {PriceTabShellElement(GizmoType::Tool, true,
                            &[(20, MaterialName::HeadParts), (20, MaterialName::HistoricComponents), (2, MaterialName::ClassicComponents), (2, MaterialName::PreciseComponents)], price_map)}
                    }
                }
            }
        } else {
            "Fetching component prices from Runescape.wiki..."
        }
    }
}

fn PriceTabShellElement(
    shell: GizmoType,
    ancient: bool,
    comb: &[(u8, MaterialName)],
    x: Signal<&'static RwLock<Option<PriceMap>>>,
) -> Element {
    x.read_unchecked();

    let name = if ancient {
        format!("Ancient {} gizmo shell", shell.to_string().to_lowercase())
    } else {
        format!("{} gizmo shell", shell.to_string())
    };

    rsx! {
        tr {
            td {
                {WikiImage(name.as_str())}
                "{name}"
            }
            td { "{component_prices::get_shell_price(shell, ancient):.0}" }
            td {
                for (i, (n, mat)) in comb.iter().enumerate() {
                    if i > 0 {
                        ", "
                    }
                    "{n} × "
                    {WikiImage(mat.to_str())}
                }
            }
        }
    }
}

#[component]
fn PriceTabElement(
    mat: MaterialName,
    price_map: Signal<&'static RwLock<Option<PriceMap>>>,
) -> Element {
    rsx! {
        tr {
            td {
                {WikiImage(mat.to_str())}
                "{mat}:"
            }
            td {
                input {
                    r#type: "number",
                    min: "0",
                    value: price_map.read().read().unwrap().as_ref().unwrap().get(mat),
                    oninput: move |ev| {
                        if let Some(prices) = price_map.write().write().unwrap().as_mut() {
                            prices.set(mat, ev.value().parse().unwrap_or(0.0));
                        }
                    }
                }
            }
        }
    }
}
