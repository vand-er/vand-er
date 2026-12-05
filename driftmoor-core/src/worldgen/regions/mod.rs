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
    misthalin::build(b);
    asgarnia::build(b);
    kandarin::build(b);
    fremennik::build(b);
    wilderness::build(b);
    desert::build(b);
    morytania::build(b);
    karamja::build(b);
    tirannwn::build(b);
    underworld::build(b);
}
