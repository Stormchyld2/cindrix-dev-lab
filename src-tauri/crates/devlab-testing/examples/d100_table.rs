//! Prints `target,roll,outcome` for every target 1-99 and roll 1-100, and the target reached from a
//! range of bases and difficulties, so another implementation can be compared line by line.

use std::path::PathBuf;

use devlab_contracts::{ActionRequest, DiceRoll};
use devlab_knowledge::Vault;
use devlab_mechanics::{Dice, Engine};
use serde_json::json;

fn main() {
    let root =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures/foundation-resolution");
    let book = Vault::open(&root).expect("the fixture vault").book;
    let check = |base: i32, roll: u32, params: &[(&str, &str)]| {
        let mut e = Engine::new(
            book.clone(),
            Dice::replay([DiceRoll {
                dice: "1d100".into(),
                rolls: vec![roll],
                total: roll,
            }]),
        );
        e.state.get_mut("lead").expect("the test sheet")["base"] = json!(base);
        let params = params.iter().map(|&(k, v)| (k.into(), v.into())).collect();
        e.resolve(ActionRequest {
            mechanic: "foundation-check".into(),
            actor: "lead".into(),
            target: String::new(),
            params,
        })
    };
    for t in 1..=99 {
        for roll in 1..=100 {
            println!(
                "{t},{roll},{}",
                check(t, roll, &[]).outcome.unwrap_or_default()
            );
        }
    }
    for base in -20..=140 {
        for d in [
            "very easy",
            "easy",
            "favorable",
            "standard",
            "challenging",
            "difficult",
            "severe",
            "extreme",
        ] {
            for h in ["0", "1", "2"] {
                let r = check(base, 50, &[("difficulty", d), ("helpers", h)]);
                println!("{base},{d},{h},{}", r.roll_target.unwrap_or(f64::NAN));
            }
        }
    }
}
