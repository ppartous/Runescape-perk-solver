#![allow(non_snake_case)]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")] // Prevents opening a console window alongside the gui
mod args;
mod prices_tab;
mod result;
mod wiki;

use std::sync::{atomic::Ordering, mpsc};
use std::time::Duration;

use dioxus::prelude::*;
use dioxus_desktop::tao::window::Icon;
use dioxus_desktop::{Config, LogicalSize, WindowBuilder};

use indicatif::HumanCount;
use itertools::Itertools;
use perk_solver::{Solver, SolverMetadata, component_prices, prelude::*};
use strum::{EnumIter, IntoEnumIterator, IntoStaticStr};
use strum_macros::VariantNames;
use tokio::time;
use wiki::WikiImage;

fn main() {
    colored::control::set_override(false); // Disable colored error message strings
    let icon = Icon::from_rgba(include_bytes!("../../images/icon.bin").to_vec(), 32, 32).unwrap();

    let window = WindowBuilder::default()
        .with_title(format!("Perk solver {}", env!("CARGO_PKG_VERSION")))
        .with_inner_size(LogicalSize::new(1100.0, 950.0))
        .with_resizable(true)
        .with_window_icon(Some(icon));
    let config = Config::new().with_window(window).with_menu(None);

    LaunchBuilder::new().with_cfg(config).launch(App);
}

#[component]
fn App() -> Element {
    let mut solver = use_signal(|| None::<SolverMetadata>);
    let mut error = use_signal(|| None);
    let mut result = use_signal(|| None);
    let mut progress = use_signal(|| 0);
    let mut start_time = use_signal(|| None);
    let mut end_time = use_signal(|| None);
    let mut tab_selection = use_signal(|| TabSelection::Result);
    let mut prices_status = use_signal(|| None::<Result<component_prices::PriceSource, String>>);

    let on_submit = move |ev: FormEvent| {
        if solver.read().is_some() && end_time.read().is_none() {
            solver
                .write()
                .as_mut()
                .unwrap()
                .cancel_signal
                .store(true, Ordering::Relaxed);
        } else {
            *result.write() = None;
            *solver.write() = None;
            start_time.set(None);
            end_time.set(None);
            error.set(None);
            let (inter_result_tx, inter_result_rx) = mpsc::sync_channel(1);

            match args::form_to_args(&ev) {
                Ok(args) => match Solver::new(args, Data::load(), Some(inter_result_tx)) {
                    Ok(s) => {
                        *solver.write() = Some(s.meta.clone());
                        progress.set(0);
                        start_time.set(Some(time::Instant::now()));

                        spawn({
                            to_owned![result, end_time];
                            async move {
                                let res = tokio::task::spawn_blocking(move || s.run()).await;
                                *result.write() = Some(res.unwrap());
                                end_time.set(Some(time::Instant::now()));
                            }
                        });

                        spawn({
                            to_owned![progress, solver, result, end_time];
                            async move {
                                let mut interval = time::interval(Duration::from_millis(200));
                                loop {
                                    interval.tick().await;
                                    if let Some(solver) = solver.read().as_ref() {
                                        let val = solver.bar_progress.load(Ordering::Relaxed);
                                        progress.set(val);
                                        if val == solver.total_combination_count {
                                            break;
                                        }
                                    }
                                    if end_time.read().is_some() {
                                        break;
                                    }
                                    if let Ok(res) = inter_result_rx.try_recv() {
                                        *result.write() = Some(res);
                                    }
                                }
                            }
                        });
                    }
                    Err(err) => {
                        error.set(Some(err));
                    }
                },
                Err(err) => {
                    error.set(Some(err));
                }
            }
        }
    };

    use_resource(move || async move {
        if prices_status.read().is_none() {
            let res = tokio::task::spawn_blocking(|| {
                perk_solver::component_prices::load_component_prices(
                    &Args::default().price_file,
                    true,
                )
            })
            .await;
            prices_status.set(Some(res.unwrap()));
        }
    });

    rsx! {
        style { {include_str!("./css/common.css")} }
        args::ArgsForm {
            on_submit: on_submit,
            is_running: solver.read().is_some() && result.read().is_none()
        }
        div {
            class: "tabber",
            for x in TabSelection::iter() {
                button {
                    onclick: move |_| tab_selection.set(x),
                    class: if *tab_selection.read() == x { "tab is-selected"} else { "tab" },
                    {Into::<&'static str>::into(x)}
                }
            }
        }
        div {
            id: "content",
            match tab_selection.read().cloned() {
                TabSelection::Result => rsx! {
                    if let Some(err) = error.read().cloned() {
                        div {
                            class: "error",
                            b { "Error: " },
                            {err}
                        }
                    }
                    if let Some(solver) = solver.read().as_ref() {
                        {MaterialsList(solver)},
                        ProgressBar {
                            val: *progress.read(),
                            max: solver.total_combination_count,
                            is_running: result.read().is_none(),
                            ellapsed: if let Some(end_t) = end_time.read().as_ref() {
                                end_t.duration_since(start_time.read().unwrap())
                            } else {
                                start_time.read().unwrap().elapsed()
                            }
                        }
                        if let Some(result) = result.read().as_ref() {
                            {result::ResultTable(&result, &solver.args)}
                        }
                    }
                },
                TabSelection::FullResult => rsx! {
                    if let Some(result) = result.read().as_ref() {
                        {result::FullResultTable(&result)}
                    }
                },
                TabSelection::Prices => rsx! {
                    prices_tab::PricesTab { prices_status: prices_status }
                }
            }
        }
    }
}

#[derive(EnumIter, VariantNames, IntoStaticStr, Clone, Copy, PartialEq, Eq)]
enum TabSelection {
    Result,
    #[strum(serialize = "Full result")]
    FullResult,
    Prices,
}

#[component]
fn ProgressBar(val: u64, max: u64, is_running: bool, ellapsed: time::Duration) -> Element {
    let width_val = val as f64 / max as f64 * 100.0;
    let val = HumanCount(val);
    let max = HumanCount(max);
    let hours = ellapsed.as_secs() / 3600;
    let mins = (ellapsed.as_secs() / 60) % 60;
    let secs = ellapsed.as_secs() % 60;

    rsx!(
        div {
            class: "progressbar-wrapper",
            div {
                class: "progressbar",
                div {
                    class: if is_running { "progressbar-bg progress-bar-animated" } else {"progressbar-bg"},
                    width: "{width_val}%",
                }
            }
            div {
                class: "progressbar-text",
                div {
                    "{hours:02}:{mins:02}:{secs:02}"
                }
                div {
                    "{val} / {max} ({width_val:.0}%)"
                }
            }
        }
    )
}

fn MaterialsList(solver: &SolverMetadata) -> Element {
    rsx! {
        div {
            class: "materials",
            b { "Materials: " }
            span {
                for (i, mat) in solver.materials.conflict.iter().chain(&solver.materials.no_conflict).sorted().enumerate() {
                    if i > 0 {
                        ", "
                    }
                    {WikiImage(mat.to_str())}
                    "{mat}"
                }
            }
        }
        if solver.args.include_tiebreakers {
            div {
                class: "tiebreaker-materials",
                b { "Tiebreakers: " }
                span {
                    for (i, mat) in solver.materials.tiebreakers.iter().enumerate() {
                        if i > 0 {
                            ", "
                        }
                        {WikiImage(mat.to_str())}
                        "{mat}"
                    }
                }
            }
        }
        if !solver.args.exclude.is_empty() {
            div {
                class: "excluded-materials",
                b { "Excluded: " }
                span {
                    for (i, mat) in solver.args.exclude.iter().enumerate() {
                        if i > 0 {
                            ", "
                        }
                        {WikiImage(mat.to_str())}
                        "{mat}"
                    }
                }
            }
        }
    }
}
