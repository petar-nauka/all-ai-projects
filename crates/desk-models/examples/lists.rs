//! Asks the real places for the lists that are for everybody, once each and without a key:
//! `cargo run --example lists`.

use desk_models::{Fits, PLATFORMS, Place, Price, Servers};
use std::time::Instant;

fn main() {
    let ready = PLATFORMS.iter().map(|one| one.id).chain([desk_models::OLLAMA_CLOUD_ID]);
    for id in ready {
        let begun = Instant::now();
        match Servers::default().list(&Place::ready(id).unwrap(), None, &|| false) {
            Err(why) => println!("{id}: {why:?}"),
            Ok(list) => {
                let of = |fits| list.models.iter().filter(|one| one.fits == fits).count();
                let price = |this: fn(&Price) -> bool| {
                    list.models.iter().filter(|one| this(&one.price)).count()
                };
                println!(
                    "{id}: {} models, {} names left out, {} not offered; fit {}, no tools {}, short {}, unknown {}; \
                     price known {}, free {}, unknown {}; {} ms",
                    list.models.len(),
                    list.left_out,
                    list.not_offered,
                    of(Fits::Yes),
                    of(Fits::NoTools),
                    of(Fits::ShortContext),
                    of(Fits::Unknown),
                    price(|one| matches!(one, Price::Known { .. })),
                    price(|one| *one == Price::Free),
                    price(|one| *one == Price::Unknown),
                    begun.elapsed().as_millis()
                );
            }
        }
    }
}
