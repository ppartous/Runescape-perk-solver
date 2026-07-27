mod utils;
use clap::Parser;
use itertools::Itertools;
use perk_solver::{
    calc_gizmo_probabilities,
    // component_prices::{load_component_prices, PRICES},
    perk_solver,
    prelude::*,
};
use std::str::FromStr;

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
