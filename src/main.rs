mod utils;
use clap::Parser;
use colored::Colorize;
use indicatif::{ProgressBar, ProgressStyle};
use itertools::Itertools;
use perk_solver::{
    Solver,
    calc_gizmo_probabilities,
    // component_prices::{load_component_prices, PRICES},
    prelude::*,
    result::{self, format_float, format_price},
};
use std::str::FromStr;
use std::sync::atomic::{self, Ordering::Relaxed};
use std::thread;
use std::time::Duration;

fn main() {
    #[cfg(feature = "precise-time")]
    let timer = howlong::HighResolutionTimer::new();
    // temp();
    let cli = Cli::parse();

    match cli.command {
        Commands::Gizmo { .. } => {
            let args = Args::create(&cli).unwrap_or_else(|err| utils::print_error(err.as_str()));
            perk_solver(args);
        }
        Commands::MaterialInput { mats } => {
            let data = Data::load();
            let mut materials = vec![];
            for mat_str in mats {
                if mat_str.trim().len() == 0 {
                    continue;
                }
                let mat = MaterialName::from_str(&mat_str);
                match mat {
                    Ok(mat) => materials.push(mat),
                    Err(err) => utils::print_error(format!("{err} '{mat_str}'").as_str()),
                }
            }
            println!(
                "Materials: {}",
                materials.iter().map(|x| x.to_string()).join(", ")
            );
            if (!cli.ancient && materials.len() > 5) || materials.len() > 9 {
                utils::print_error("Too many materials")
            }
            if cli.invention_level[0] == 0 || cli.invention_level[0] > 137 {
                utils::print_error("Invalid invention level")
            }
            let budget = Budget::create(cli.invention_level[0] as usize, cli.ancient);
            let gizmos =
                calc_gizmo_probabilities(&data, &budget, &materials, cli.gizmo_type, cli.ancient);

            for gizmo in gizmos {
                let prob_str = format!("{}", gizmo.probability);
                let zeros = prob_str
                    .find(['1', '2', '3', '4', '5', '6', '7', '8', '9'])
                    .unwrap_or(2)
                    - 2;
                println!(
                    "{:<20} {:<20}: {:.*}",
                    perk_to_string(&data, gizmo.perks.0.name, gizmo.perks.0.rank),
                    perk_to_string(&data, gizmo.perks.1.name, gizmo.perks.1.rank),
                    zeros + 4,
                    gizmo.probability
                );
            }
        }
    }

    #[cfg(feature = "precise-time")]
    println!("\n{:?}", timer.elapsed());
}

fn perk_to_string(data: &Data, perk: PerkName, rank: u8) -> String {
    if data.perks[perk].ranks.len() <= 2 {
        perk.to_string()
    } else {
        format!("{} {}", perk, rank)
    }
}

pub fn perk_solver(args: Args) {
    let data = Data::load();
    let solver =
        Solver::new(args, data, None).unwrap_or_else(|err| utils::print_error(err.as_str()));
    let meta = solver.meta.clone();
    println!("{}\n", meta.args.as_ref());
    println!("{}\n", meta.materials);

    // let x = setupData.bar_progress.clone();
    let bar_handler = thread::spawn(move || {
        let bar = ProgressBar::new(meta.total_combination_count);
        bar.set_style(
            ProgressStyle::with_template(
                "[{elapsed_precise}] {bar:60} {human_pos}/{human_len} ({percent}%)",
            )
            .unwrap(),
        );
        let interval = Duration::from_millis(100);

        loop {
            std::thread::sleep(interval);
            bar.set_position(meta.bar_progress.load(Relaxed));
            if meta.bar_progress.load(Relaxed) == meta.total_combination_count {
                bar.finish();
                break;
            }
        }
    });

    let best_per_level = solver.run();

    bar_handler.join().ok();
    println!("\n");

    print_result(&best_per_level, &meta.args);
    result::write_best_mats_to_file(&best_per_level, &meta.args);
}

pub fn print_result(best_per_level: &Vec<Vec<ResultLine>>, args: &Args) {
    if let Some((best_gizmo_index, best_attempt_index, best_price_index)) =
        result::get_best_of_each(best_per_level)
    {
        let best_wanted_index = match args.sort_type {
            SortType::Gizmo => best_gizmo_index,
            SortType::Attempt => best_attempt_index,
            SortType::Price => best_price_index,
        };

        let best_wanted = &best_per_level[best_wanted_index][0];
        let best_gizmo_prob = best_per_level[best_gizmo_index][0].prob_gizmo;
        let best_attempt_prob = best_per_level[best_attempt_index][0].prob_attempt;
        let best_price = best_per_level[best_price_index][0].price;

        println!("┌───────┬───────────────────────────┬───────────┐");
        println!("│       │      Probability (%)      │           │");
        println!("│ Level ├─────────────┬─────────────┤   Price   │");
        println!("│       │    Gizmo    │   Attempt   │           │");
        println!("├───────┼─────────────┼─────────────┼───────────┤");

        for (i, line) in best_per_level.iter().enumerate() {
            let (r1, g1, b1) = get_color(line[0].prob_gizmo / best_gizmo_prob);
            let (r2, g2, b2) = get_color(line[0].prob_attempt / best_attempt_prob);
            let (r3, g3, b3) = get_color(best_price / line[0].price);

            print!(
                "│ {:>4}  │  {:>9}  │  {:>9}  │ {:>9} │",
                line[0].level,
                format_float(line[0].prob_gizmo).truecolor(r1, g1, b1),
                format_float(line[0].prob_attempt).truecolor(r2, g2, b2),
                format_price(line[0].price).truecolor(r3, g3, b3)
            );

            if i == best_wanted_index {
                println!(" <====")
            } else {
                println!()
            }
        }

        println!("└───────┴─────────────┴─────────────┴───────────┘\n");

        let val = match args.sort_type {
            SortType::Price => format_price(best_per_level[best_wanted_index][0].price),
            SortType::Gizmo => format!(
                "{}%",
                format_float(best_per_level[best_wanted_index][0].prob_gizmo)
            ),
            SortType::Attempt => format!(
                "{}%",
                format_float(best_per_level[best_wanted_index][0].prob_attempt)
            ),
        };
        println!(
            "Best combination at level {}:\n {:<8}: {}",
            best_wanted.level,
            val,
            MaterialName::vec_to_string(best_wanted.mat_combination.as_ref())
        );

        if args.result_depth > 1 {
            println!("\nAlts:");
            for alt in result::find_best_alts(best_per_level, args) {
                let val = match args.sort_type {
                    SortType::Price => format_price(alt.price),
                    SortType::Gizmo => format!("{}%", format_float(alt.prob_gizmo)),
                    SortType::Attempt => format!("{}%", format_float(alt.prob_attempt)),
                };
                println!(
                    " {:<8} @lvl {}: {}",
                    val,
                    alt.level,
                    MaterialName::vec_to_string(alt.mat_combination.as_ref())
                );
            }
        }

        #[cfg(feature = "wiki-template")]
        {
            let counts = best_wanted.mat_combination.iter().counts();
            let mut mats = vec![];
            for mat in best_wanted.mat_combination.iter().unique() {
                let s = mat
                    .to_string()
                    .replace(" parts", "")
                    .replace(" components", "");
                for _ in 0..counts[mat] {
                    mats.push(s.clone());
                }
            }
            if mats.len() >= 3 {
                mats.swap(0, 2);
                mats.swap(0, 1);
            }
            let mats = mats.join("|");
            let gizmo_type = args.gizmo_type.to_string().to_lowercase();
            let gizmo_image = match args.ancient {
                true => format!("Ancient {gizmo_type}"),
                false => {
                    let (x, y) = gizmo_type.split_at(1);
                    format!("{}{y}", x.to_uppercase())
                }
            };
            let (level, potion) = match best_wanted.level {
                ..=120 => ((best_wanted.level / 2) * 2, "none"),
                121..=123 => (120, "normal"),
                124..=125 => (120, "super"),
                126.. => (120, "extreme"),
            };
            println!(
                "[[File:{gizmo_image} gizmo.png|link=]] {{{{Perk calclink|{mats}|gizmo={gizmo_type}|level={level}|potion={potion}|text='''Probability: {:.2}%'''}}}}",
                best_wanted.prob_gizmo * 100.0
            );
            println!(
                "{{{{Perk calclink|{mats}|gizmo={gizmo_type}|level={level}|potion={potion}|text={} {}, {} {}}}}} ({:.2}%)",
                args.perk,
                args.rank,
                args.perk_two,
                args.rank_two,
                best_wanted.prob_gizmo * 100.0
            );
        }
    } else {
        println!("No material combination found that can produce this gizmo.");
    }
}

fn get_color(ratio: f64) -> (u8, u8, u8) {
    if ratio > 0.98 {
        (44, 186, 0) // Green
    } else if ratio > 0.95 {
        (149, 229, 0) // Light green
    } else if ratio > 0.90 {
        (255, 244, 0) // Yellow
    } else if ratio > 0.50 {
        (255, 167, 0) // Orange
    } else if ratio > 0.10 {
        (219, 108, 108) // Red
    } else {
        (255, 0, 0) // Strong red
    }
}

// fn temp() {
//     let data = Data::load();
//     load_component_prices(&None, true).ok();
//     let mut tiebreakers = vec![];
//     for (mat, mat_data) in data.comps.iter() {
//         if mat_data.weapon.len() == 0 {
//             continue;
//         }
//         let mut good = true;
//         for compval in mat_data.weapon.iter() {
//             if data.perks.get(compval.perk).ranks[1].threshold
//                 < (compval.base as u16 + compval.roll as u16)
//             {
//                 good = false;
//             }
//         }
//         if good {
//             tiebreakers.push((
//                 mat,
//                 mat_data.weapon.len(),
//                 PRICES.read().unwrap().as_ref().unwrap().get_adjusted(mat) as usize,
//             ));
//         }
//     }
//     tiebreakers.sort_by(|x, y| {
//         if x.1 == y.1 {
//             x.2.cmp(&y.2)
//         } else {
//             x.1.cmp(&y.1)
//         }
//     });
//     tiebreakers = tiebreakers.into_iter().unique_by(|x| x.1).collect_vec();
//     println!("{:#?}", tiebreakers);
// }
