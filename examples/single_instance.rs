//! Single instance without a window: run it twice. The first run waits and prints each
//! later launch; the second one hands over and quits.
//!
//! ```text
//! cargo run --example single_instance            # first: waits 30 s
//! cargo run --example single_instance -- a b     # second: hands over "a", "b", quits
//! cargo run --example single_instance -- 5       # first, waiting 5 s
//! ```
use karbon_ui::instance::{Claim, SingleInstance};
use std::time::Duration;

fn main() -> std::io::Result<()> {
    let seconds = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(30);
    match SingleInstance::claim("karbon-ui.single-instance-example", |arguments| {
        println!("another launch handed over, with {arguments:?}");
    })? {
        Claim::Primary(_instance) => {
            println!("first instance, waiting {seconds} s");
            std::thread::sleep(Duration::from_secs(seconds));
        }
        Claim::Secondary => println!("already running: handed over"),
    }
    Ok(())
}
