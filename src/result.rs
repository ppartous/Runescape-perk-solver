use crate::{prelude::*, utils::print_warning};
use itertools::Itertools;
use std::{
    collections::HashMap,
    fs,
    sync::{
        Arc,
        mpsc::{Receiver, SyncSender},
    },
    thread::JoinHandle,
    time::{Duration, Instant},
};

pub fn result_handler(
    args: Arc<Args>,
    rx: Receiver<Vec<ResultLine>>,
    tx: Option<SyncSender<Vec<Vec<ResultLine>>>>,
) -> JoinHandle<Vec<Vec<ResultLine>>> {
    std::thread::spawn(move || {
        let mut best_per_level = HashMap::new();
        match args.invention_level {
            InventionLevel::Single(x) => {
                best_per_level.insert(
                    x,
                    vec![
                        ResultLine {
                            ..Default::default()
                        };
                        args.result_depth as usize
                    ],
                );
            }
            InventionLevel::Range(x, y) => {
                for lvl in (x..=y).step_by(2) {
                    best_per_level.insert(
                        lvl,
                        vec![
                            ResultLine {
                                ..Default::default()
                            };
                            args.result_depth as usize
                        ],
                    );
                }
            }
        }

        let mut next_update = Instant::now() + Duration::from_secs(1);
        let sort_result = |best_per_level: HashMap<u8, Vec<ResultLine>>| {
            best_per_level
                .into_values()
                .sorted_by(|x, y| x[0].level.cmp(&y[0].level))
                .filter(|x| x[0].prob_gizmo > 0.0)
                .collect_vec()
        };

        while let Ok(lines) = rx.recv() {
            for line in lines.into_iter() {
                let current_bests = best_per_level.get_mut(&line.level).unwrap();

                if let Some((i, x)) = current_bests
                    .iter()
                    .find_position(|x| line.is_better(x, args.sort_type))
                {
                    if !line.eq(x, args.sort_type) {
                        current_bests.pop();
                        current_bests.insert(i, line);
                    }
                }
            }

            if let Some(tx) = tx.as_ref()
                && Instant::now() > next_update
            {
                tx.send(sort_result(best_per_level.clone())).ok();
                next_update = Instant::now() + Duration::from_secs(1);
            }
        }

        sort_result(best_per_level)
    })
}

pub fn format_float(num: f64) -> String {
    let num = num.min(1.0) * 100.0;
    if num > 1e-2 {
        format!("{:.5}", num)
    } else if num > 1e-9 {
        format!("{:.4e}", num)
    } else if num > 1e-99 {
        format!("{:.3e}", num)
    } else {
        format!("{:.2e}", num)
    }
}

pub fn format_price(num: f64) -> String {
    if num < 1e4 {
        format!("{:.0}", num)
    } else if num < 1e7 {
        format!("{:.0} k", (num / 1e3))
    } else if num < 1e10 {
        format!("{:.1} M", num / 1e6)
    } else if num < 1e13 {
        format!("{:.1} B", num / 1e9)
    } else {
        format!("{:.2e}", num)
    }
}

pub fn get_best_of_each(best_per_level: &Vec<Vec<ResultLine>>) -> Option<(usize, usize, usize)> {
    let best_gizmo = best_per_level
        .iter()
        .position_max_by(|x, y| x[0].prob_gizmo.partial_cmp(&y[0].prob_gizmo).unwrap());
    let best_attempt = best_per_level
        .iter()
        .position_max_by(|x, y| x[0].prob_attempt.partial_cmp(&y[0].prob_attempt).unwrap());
    let best_price = best_per_level
        .iter()
        .position_min_by(|x, y| x[0].price.partial_cmp(&y[0].price).unwrap());

    if best_gizmo.is_some() {
        Some((
            best_gizmo.unwrap(),
            best_attempt.unwrap(),
            best_price.unwrap(),
        ))
    } else {
        None
    }
}

pub fn find_best_alts<'a>(
    best_per_level: &'a Vec<Vec<ResultLine>>,
    args: &Args,
) -> Vec<&'a ResultLine> {
    best_per_level
        .iter()
        .flatten()
        .filter(|x| x.prob_gizmo > 0.0)
        .sorted_by(|x, y| {
            if x.eq(y, args.sort_type) {
                x.level.cmp(&y.level)
            } else if x.is_better(y, args.sort_type) {
                std::cmp::Ordering::Less
            } else {
                std::cmp::Ordering::Greater
            }
        })
        .unique_by(|x| gizmo_combination_sort(&x.mat_combination))
        .skip(1)
        .take(args.result_depth as usize - 1)
        .collect()
}

pub fn write_best_mats_to_file(best_per_level: &Vec<Vec<ResultLine>>, args: &Args) {
    if let Some(out_file) = &args.out_file {
        colored::control::set_override(false);
        let content = best_per_level
            .iter()
            .cloned()
            .flatten()
            .filter(|x| x.prob_gizmo > 0.0)
            .map(|x| {
                format!(
                    "{}, {:.3e}, {:.3e}, {:.3e}, {}",
                    x.level,
                    x.prob_gizmo * 100.0,
                    x.prob_attempt * 100.0,
                    x.price,
                    MaterialName::vec_to_string(x.mat_combination.as_ref())
                )
            })
            .join("\n");
        let content = format!(
            "Level, Prob gizmo (%), Prob attemp (%), Price, Materials\n{}",
            content
        );
        let res = fs::write(out_file, content);
        colored::control::unset_override();
        if let Err(err) = res {
            print_warning(format!("Unable to write result to file: {}", err).as_str());
        }
    }
}

pub fn gizmo_combination_sort(v: &[MaterialName]) -> Vec<MaterialName> {
    let counts = v.iter().counts();
    v.iter()
        .copied()
        .unique()
        .map(|x| {
            let count = *counts.get(&x).unwrap();
            vec![x; count]
        })
        .flatten()
        .collect_vec()
}
