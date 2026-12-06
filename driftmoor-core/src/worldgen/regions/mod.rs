//! One pass per kingdom. Each `build` adds that kingdom's towns, buildings, shops,
//! banks, people, monsters, bosses, mines, dungeons and loot spawns.

pub mod asgarnia;
pub mod desert;
pub mod fremennik;
pub mod kandarin;
pub mod karamja;
pub mod misthalin;
pub mod morytania;
pub mod tirannwn;
pub mod underworld;
pub mod wilderness;

use super::Builder;

pub fn build_all(b: &mut Builder) {
    use super::Realm;
    let passes: [(Realm, fn(&mut Builder)); 10] = [
        (Realm::Misthalin, misthalin::build),
        (Realm::Asgarnia, asgarnia::build),
        (Realm::Kandarin, kandarin::build),
        (Realm::Fremennik, fremennik::build),
        (Realm::Wilderness, wilderness::build),
        (Realm::Desert, desert::build),
        (Realm::Morytania, morytania::build),
        (Realm::Karamja, karamja::build),
        (Realm::Tirannwn, tirannwn::build),
        (Realm::Underworld, underworld::build),
    ];
    for (realm, build) in passes {
        b.realm = Some(realm);
        build(b);
    }
    b.realm = None;
}
