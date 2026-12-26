//! Where in a ride the metres of its lines are met: `ride_legs cave chasm`.

use minecart_gen::mine::{Places, Ride, Settings, NAMED};

fn main() {
    for name in std::env::args().skip(1) {
        let Some(n) = NAMED.iter().find(|n| n.name == name) else {
            continue;
        };
        let dug = Places::new(n.seed).dig(n.id, &Settings::default());
        let routes = dug.routes(n.over).expect("lines of the place");
        let ride = Ride::new(dug, &routes).expect("a named ride");
        let mut s = 0.0;
        println!("{name}");
        for leg in &ride.legs {
            println!(
                "  at {s:.1}: into {:.1}, own {:.1}, to seam {:.1}, past {:.1}, over {:?}",
                leg.into.len(),
                leg.len,
                leg.to_seam,
                leg.past_seam,
                leg.over
            );
            s += leg.len + leg.to_seam + leg.past_seam;
        }
        println!("  a lap {s:.1}");
    }
}
