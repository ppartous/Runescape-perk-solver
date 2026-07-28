use std::str::FromStr;

use clap::ValueEnum;
use dioxus::prelude::*;
use perk_solver::prelude::*;
use strum::VariantNames;

#[component]
pub fn ArgsForm(on_submit: EventHandler<FormEvent>, is_running: bool) -> Element {
    let mut perk_one = use_signal(|| PerkName::Empty);
    let rank_one = use_signal(|| String::new());
    let mut perk_two = use_signal(|| PerkName::Empty);
    let rank_two = use_signal(|| String::new());

    let max_rank = |perk| Data::load().perks.get(perk).ranks.len() - 1;

    let rank_input = move |perk, mut rank: Signal<String>, str: String| {
        if perk == PerkName::Empty {
            rank.set(String::new())
        } else {
            let value = str.parse::<usize>().unwrap_or(10);
            let max_rank = max_rank(perk);
            rank.set(value.min(max_rank).to_string())
        }
    };

    rsx! {
        form {
            id: "ArgsForm",
            onsubmit: on_submit,
            div {
                table {
                    tr {
                        th { "Perk one:" }
                        td {
                            select {
                                name: "perk one",
                                margin_right: "3px",
                                oninput: move |ev| {
                                    perk_one.set(PerkName::from_str(ev.value().as_str()).unwrap_or(PerkName::Empty));
                                    rank_input(*perk_one.peek(), rank_one, rank_one.to_string());
                                },
                                for &x in PerkName::VARIANTS.iter() {
                                    option { value: x, {x} }
                                }
                            }
                            input {
                                r#type: "number",
                                name: "rank one",
                                placeholder: "Rank",
                                oninput: move |ev| rank_input(*perk_one.read(), rank_one, ev.value()),
                                min: "1",
                                max: max_rank(*perk_one.read()),
                                value: rank_one
                            }
                        }
                    }
                    tr {
                        th { "Perk two:" }
                        td {
                            select {
                                name: "perk two",
                                margin_right: "3px",
                                oninput: move |ev| {
                                    perk_two.set(PerkName::from_str(ev.value().as_str()).unwrap_or(PerkName::Empty));
                                    rank_input(*perk_two.peek(), rank_two, rank_two.to_string());
                                },
                                for &x in ["Any"].iter().chain(PerkName::VARIANTS) {
                                    option { value: x, {x} }
                                }
                            }
                            input {
                                r#type: "number",
                                name: "rank two",
                                placeholder: "Rank",
                                oninput: move |ev| rank_input(*perk_two.read(), rank_two, ev.value()),
                                min: "1",
                                max: max_rank(*perk_two.read()),
                                value: rank_two
                            }
                        }
                    }
                    tr {
                        th { "Invention level:" }
                        td {
                            input { r#type: "number", name: "invention level low", min: "1", max: "137", value: "1", margin_right: "3px" }
                            span { "—" }
                            input { r#type: "number", name: "invention level high", min: "1", max: "137", value: "137", margin_left: "3px" }
                        }
                    }
                    tr {
                        th { "Ancient:" }
                        td {
                            input { r#type: "checkbox", name: "ancient", checked: "true" }
                        }
                    }
                }
                table {
                    tr {
                        th {
                            colspan: "2",
                            "Gizmo type:"
                        }
                    }
                    for x in ["Weapon", "Armour", "Tool"] {
                        tr {
                            td {
                                colspan: "2",
                                input { r#type: "radio", name: "gizmo type", id: x, value: x, class: "form-check-input", checked: x == "Weapon" }
                                label { r#for: x, {x} }
                            }
                        }
                    }
                }
                table {
                    tr {
                        th { "Sort on:" }
                    }
                    for x in [("Lowest price", "Price"), ("Best gizmo chance", "Gizmo"), ("Best attempt chance", "Attempt")] {
                        tr {
                            td {
                                input {
                                    r#type: "radio",
                                    name: "sort type",
                                    id: x.0,
                                    value: x.1,
                                    checked: if x.1 == "Price" { "true" } else { "false" },
                                }
                                label { r#for: x.0, {x.0} }
                            }
                        }
                    }
                }
                table {
                    tr {
                        th {
                            class: "help",
                            title: "Amount of additional unique material combination to show after the best one.",
                            "Alt count:"
                        }
                        td {
                            input { r#type: "number", name: "alt count", min: "0", max: "254", value: "5" }
                        }
                    }
                    tr {
                        th {
                            class: "help",
                            title: "Comma separated list of material values to exclude. Uses basic substring matching.",
                            "Exclude filter:"
                        }
                        td {
                            input { r#type: "text", name: "exclude filter", placeholder: "e.g.: noxious, direct" }
                        }
                    }
                    tr {
                        th {
                            class: "help",
                            title: "Comma separated list of material values to always include. Uses basic substring matching.",
                            "Force include:"
                        }
                        td {
                            input { r#type: "text", name: "include extra", placeholder: "e.g.: noxious, direct" }
                        }
                    }
                    tr {
                        th {
                            class: "help",
                            title: "Add some materials that could potentially change the unstable sorting Jagex uses into a more favourable order.",
                            "Include tiebreakers:"
                        }
                        td {
                            input { r#type: "checkbox", name: "tiebreakers", checked: "true" }
                        }
                    }
                    tr {
                        th {
                            class: "help",
                            title: "Limit the number of threads used to 80% of the amount available on the system rounded down.",
                            "Limit CPU usage:"
                        }
                        td {
                            input { r#type: "checkbox", name: "limit CPU", checked: "false" }
                        }
                    }
                }
            }
            if is_running {
                button { r#type: "submit", value: "Submit", class: "btn btn-danger" , "Cancel" }
            } else {
                button { r#type: "submit", value: "Submit", class: "btn btn-primary", "Start!" }
            }
        }
    }
}

fn get_form_value(ev: &FormEvent, name: &str) -> Option<String> {
    let Some(FormValue::Text(str)) = ev.get_first(name) else {
        return None;
    };
    Some(str)
}

pub fn form_to_args(ev: &FormEvent) -> Result<Args, String> {
    let gizmo_type = GizmoType::from_str(
        get_form_value(ev, "gizmo type")
            .ok_or(String::from("Please select a gizmo type"))?
            .as_str(),
        true,
    )?;
    let mut invention_level = vec![];
    if let Some(x) = get_form_value(ev, "invention level low") {
        if !x.is_empty() {
            invention_level.push(x.parse().unwrap());
        }
    }
    if let Some(x) = get_form_value(ev, "invention level high") {
        if !x.is_empty() {
            invention_level.push(x.parse().unwrap());
        }
    }
    let rank = get_form_value(ev, "rank one")
        .map(|x| x.parse().unwrap_or(1))
        .unwrap_or(1);
    let rank_two = get_form_value(ev, "rank two")
        .map(|x| x.parse().unwrap_or(1))
        .unwrap_or(1);
    let exclude = get_form_value(ev, "exclude filter")
        .map(|x| x.replace(", ", ",").split(",").map(String::from).collect())
        .unwrap_or_default();
    let include = get_form_value(ev, "include extra")
        .map(|x| x.replace(", ", ",").split(",").map(String::from).collect())
        .unwrap_or_default();
    let sort_type = SortType::from_str(
        get_form_value(ev, "sort type")
            .ok_or(String::from("Please select a sort type"))?
            .as_str(),
        true,
    )?;
    let alt_count = get_form_value(ev, "alt count")
        .map(|x| x.parse().unwrap_or(0))
        .unwrap_or(0);
    let ancient = get_form_value(ev, "ancient")
        .unwrap_or(String::from("off"))
        .eq("on");
    let limit_cpu = get_form_value(ev, "limit CPU")
        .unwrap_or(String::from("off"))
        .eq("on");
    let include_tiebreakers = get_form_value(ev, "tiebreakers")
        .unwrap_or(String::from("off"))
        .eq("on");

    let cli = Cli {
        ancient,
        gizmo_type,
        invention_level,
        command: Commands::Gizmo {
            perk: get_form_value(ev, "perk one").unwrap(),
            rank,
            perk_two: get_form_value(ev, "perk two").map(String::from),
            rank_two,
            fuzzy: false,
            exclude,
            include,
            sort_type,
            out_file: String::from("false"),
            price_file: Args::default().price_file.unwrap_or(String::from("false")),
            alt_count,
            limit_cpu,
            include_tiebreakers,
        },
    };
    Args::create(&cli)
}
