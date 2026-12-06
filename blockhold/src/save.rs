//! Dependency-free binary save format: both dimensions, player state, inventory, armor,
//! furnace and every placed chest's contents.

use crate::item::{ArmorSlot, Block, Item, ItemStack, ToolKind, ToolTier};
use crate::player::Player;
use crate::world::{CHUNK_HEIGHT, CHUNK_SIZE, Chunk, Dimension, World};
use macroquad::prelude::*;
use std::fs::File;
use std::io::{BufReader, BufWriter, Error, ErrorKind, Read, Result, Write};

const SAVE_MAGIC: &[u8; 8] = b"BLKHLD02";

/// Where the world is saved: the per-user app data folder, so it works even when the
/// game itself sits in a read-only place (e.g. a macOS app bundle).
/// Windows: %APPDATA%\Blockhold   macOS: ~/Library/Application Support/Blockhold
/// Linux: $XDG_DATA_HOME/blockhold or ~/.local/share/blockhold
pub fn save_path() -> std::path::PathBuf {
    use std::env::var_os;
    use std::path::PathBuf;
    let dir = if cfg!(windows) {
        var_os("APPDATA").map(|d| PathBuf::from(d).join("Blockhold"))
    } else if cfg!(target_os = "macos") {
        var_os("HOME").map(|h| PathBuf::from(h).join("Library/Application Support/Blockhold"))
    } else {
        var_os("XDG_DATA_HOME")
            .map(|d| PathBuf::from(d).join("blockhold"))
            .or_else(|| var_os("HOME").map(|h| PathBuf::from(h).join(".local/share/blockhold")))
    };
    dir.unwrap_or_else(|| PathBuf::from("."))
        .join("blockhold_world.dat")
}

pub fn save_game(
    path: &str,
    dim: Dimension,
    world_time: f32,
    player: &Player,
    overworld: &World,
    under: &World,
) -> Result<()> {
    let mut w = BufWriter::new(File::create(path)?);
    w.write_all(SAVE_MAGIC)?;
    w.write_all(&[match dim {
        Dimension::Overworld => 0,
        Dimension::Underworld => 1,
    }])?;
    write_f32(&mut w, world_time)?;

    for v in [
        player.pos.x,
        player.pos.y,
        player.pos.z,
        player.yaw,
        player.pitch,
    ] {
        write_f32(&mut w, v)?;
    }
    for v in [
        player.spawn_point.x,
        player.spawn_point.y,
        player.spawn_point.z,
    ] {
        write_f32(&mut w, v)?;
    }
    w.write_all(&player.health.to_le_bytes())?;
    w.write_all(&[player.selected_slot as u8])?;

    for slot in player
        .inventory
        .iter()
        .chain(&player.armor)
        .chain(&player.crafting_grid)
    {
        write_stack(&mut w, *slot)?;
    }
    for slot in [
        player.furnace_input,
        player.furnace_fuel,
        player.furnace_output,
    ] {
        write_stack(&mut w, slot)?;
    }
    for v in [
        player.furnace_burn_remaining,
        player.furnace_burn_total,
        player.furnace_cook_progress,
    ] {
        write_f32(&mut w, v)?;
    }

    write_world(&mut w, overworld)?;
    write_world(&mut w, under)?;
    w.flush()
}

pub fn load_game(
    path: &str,
    player: &mut Player,
    overworld: &mut World,
    under: &mut World,
) -> Result<(Dimension, f32)> {
    let mut r = BufReader::new(File::open(path)?);
    let mut magic = [0u8; 8];
    r.read_exact(&mut magic)?;
    if &magic != SAVE_MAGIC {
        return Err(Error::new(
            ErrorKind::InvalidData,
            "not a save file (or an older format)",
        ));
    }
    let dim = if read_u8(&mut r)? == 1 {
        Dimension::Underworld
    } else {
        Dimension::Overworld
    };
    let world_time = read_f32(&mut r)?;

    player.pos = vec3(read_f32(&mut r)?, read_f32(&mut r)?, read_f32(&mut r)?);
    player.yaw = read_f32(&mut r)?;
    player.pitch = read_f32(&mut r)?;
    player.spawn_point = vec3(read_f32(&mut r)?, read_f32(&mut r)?, read_f32(&mut r)?);
    player.health = read_i32(&mut r)?;
    player.selected_slot = (read_u8(&mut r)? as usize).min(8);
    player.vel = Vec3::ZERO;
    player.fall_distance = 0.0;

    for slot in player
        .inventory
        .iter_mut()
        .chain(player.armor.iter_mut())
        .chain(player.crafting_grid.iter_mut())
    {
        *slot = read_stack(&mut r)?;
    }
    player.furnace_input = read_stack(&mut r)?;
    player.furnace_fuel = read_stack(&mut r)?;
    player.furnace_output = read_stack(&mut r)?;
    player.furnace_burn_remaining = read_f32(&mut r)?;
    player.furnace_burn_total = read_f32(&mut r)?;
    player.furnace_cook_progress = read_f32(&mut r)?;

    read_world(&mut r, overworld)?;
    read_world(&mut r, under)?;
    Ok((dim, world_time))
}

fn write_world<W: Write>(w: &mut W, world: &World) -> Result<()> {
    w.write_all(&(world.chunks.len() as u32).to_le_bytes())?;
    let mut raw = vec![0u8; CHUNK_SIZE * CHUNK_HEIGHT * CHUNK_SIZE];
    for (&(cx, cz), chunk) in &world.chunks {
        w.write_all(&cx.to_le_bytes())?;
        w.write_all(&cz.to_le_bytes())?;
        let mut i = 0;
        for x in 0..CHUNK_SIZE {
            for y in 0..CHUNK_HEIGHT {
                for z in 0..CHUNK_SIZE {
                    raw[i] = chunk.blocks[x][y][z].to_u8();
                    i += 1;
                }
            }
        }
        w.write_all(&raw)?;
    }
    w.write_all(&(world.chests.len() as u32).to_le_bytes())?;
    for (&(x, y, z), inv) in &world.chests {
        for v in [x, y, z] {
            w.write_all(&v.to_le_bytes())?;
        }
        for slot in inv {
            write_stack(w, *slot)?;
        }
    }
    w.write_all(&(world.saplings.len() as u32).to_le_bytes())?;
    for &(x, y, z, t) in &world.saplings {
        for v in [x, y, z] {
            w.write_all(&v.to_le_bytes())?;
        }
        write_f32(w, t)?;
    }
    Ok(())
}

fn read_world<R: Read>(r: &mut R, world: &mut World) -> Result<()> {
    world.chunks.clear();
    world.chests.clear();
    world.saplings.clear();
    world.fluid_queue.clear();

    let count = read_u32(r)?;
    let mut raw = vec![0u8; CHUNK_SIZE * CHUNK_HEIGHT * CHUNK_SIZE];
    for _ in 0..count {
        let cx = read_i32(r)?;
        let cz = read_i32(r)?;
        r.read_exact(&mut raw)?;
        let mut blocks = [[[Block::Air; CHUNK_SIZE]; CHUNK_HEIGHT]; CHUNK_SIZE];
        let mut i = 0;
        for x in 0..CHUNK_SIZE {
            for y in 0..CHUNK_HEIGHT {
                for z in 0..CHUNK_SIZE {
                    blocks[x][y][z] = Block::from_u8(raw[i]);
                    i += 1;
                }
            }
        }
        world.chunks.insert((cx, cz), Chunk::empty(blocks));
    }
    for _ in 0..read_u32(r)? {
        let pos = (read_i32(r)?, read_i32(r)?, read_i32(r)?);
        let mut inv = [None; 27];
        for slot in inv.iter_mut() {
            *slot = read_stack(r)?;
        }
        world.chests.insert(pos, inv);
    }
    for _ in 0..read_u32(r)? {
        let (x, y, z) = (read_i32(r)?, read_i32(r)?, read_i32(r)?);
        let t = read_f32(r)?;
        world.saplings.push((x, y, z, t));
    }
    let all: Vec<(i32, i32)> = world.chunks.keys().copied().collect();
    world.relight_chunks(&all);
    Ok(())
}

fn write_stack<W: Write>(w: &mut W, stack: Option<ItemStack>) -> Result<()> {
    match stack {
        None => w.write_all(&[0u8]),
        Some(s) => {
            let (tag, a, b) = encode_item(s.item);
            w.write_all(&[1u8, s.count])?;
            w.write_all(&s.durability.to_le_bytes())?;
            w.write_all(&[tag, a, b])
        }
    }
}

fn read_stack<R: Read>(r: &mut R) -> Result<Option<ItemStack>> {
    if read_u8(r)? == 0 {
        return Ok(None);
    }
    let mut meta = [0u8; 6];
    r.read_exact(&mut meta)?;
    let item = decode_item(meta[3], meta[4], meta[5])
        .ok_or_else(|| Error::new(ErrorKind::InvalidData, "unknown item id in save"))?;
    Ok(Some(ItemStack {
        item,
        count: meta[0],
        durability: u16::from_le_bytes([meta[1], meta[2]]),
    }))
}

fn encode_item(item: Item) -> (u8, u8, u8) {
    match item {
        Item::Block(b) => (1, b.to_u8(), 0),
        Item::Stick => (2, 0, 0),
        Item::Coal => (3, 0, 0),
        Item::IronIngot => (4, 0, 0),
        Item::Diamond => (5, 0, 0),
        Item::Porkchop => (6, 0, 0),
        Item::CookedPorkchop => (7, 0, 0),
        Item::FlintAndSteel => (8, 0, 0),
        Item::Gunpowder => (9, 0, 0),
        Item::Bone => (10, 0, 0),
        Item::Feather => (11, 0, 0),
        Item::Tool(kind, tier) => {
            let k = match kind {
                ToolKind::Pickaxe => 0,
                ToolKind::Axe => 1,
                ToolKind::Shovel => 2,
                ToolKind::Sword => 3,
            };
            (12, k, tier.to_u8())
        }
        Item::Armor(slot, tier) => (13, slot as u8, tier.to_u8()),
    }
}

fn decode_item(tag: u8, a: u8, b: u8) -> Option<Item> {
    Some(match tag {
        1 => Item::Block(Block::from_u8(a)),
        2 => Item::Stick,
        3 => Item::Coal,
        4 => Item::IronIngot,
        5 => Item::Diamond,
        6 => Item::Porkchop,
        7 => Item::CookedPorkchop,
        8 => Item::FlintAndSteel,
        9 => Item::Gunpowder,
        10 => Item::Bone,
        11 => Item::Feather,
        12 => {
            let kind = match a {
                0 => ToolKind::Pickaxe,
                1 => ToolKind::Axe,
                2 => ToolKind::Shovel,
                _ => ToolKind::Sword,
            };
            Item::Tool(kind, ToolTier::from_u8(b))
        }
        13 => Item::Armor(ArmorSlot::from_u8(a), ToolTier::from_u8(b)),
        _ => return None,
    })
}

fn write_f32<W: Write>(w: &mut W, v: f32) -> Result<()> {
    w.write_all(&v.to_le_bytes())
}
fn read_u8<R: Read>(r: &mut R) -> Result<u8> {
    let mut b = [0u8; 1];
    r.read_exact(&mut b)?;
    Ok(b[0])
}
fn read_u32<R: Read>(r: &mut R) -> Result<u32> {
    let mut b = [0u8; 4];
    r.read_exact(&mut b)?;
    Ok(u32::from_le_bytes(b))
}
fn read_i32<R: Read>(r: &mut R) -> Result<i32> {
    let mut b = [0u8; 4];
    r.read_exact(&mut b)?;
    Ok(i32::from_le_bytes(b))
}
fn read_f32<R: Read>(r: &mut R) -> Result<f32> {
    let mut b = [0u8; 4];
    r.read_exact(&mut b)?;
    Ok(f32::from_le_bytes(b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_item_round_trips() {
        let mut items = vec![
            Item::Stick,
            Item::Coal,
            Item::IronIngot,
            Item::Diamond,
            Item::Porkchop,
            Item::CookedPorkchop,
            Item::FlintAndSteel,
            Item::Gunpowder,
            Item::Bone,
            Item::Feather,
        ];
        for b in 0..=26 {
            items.push(Item::Block(Block::from_u8(b)));
        }
        for k in [
            ToolKind::Pickaxe,
            ToolKind::Axe,
            ToolKind::Shovel,
            ToolKind::Sword,
        ] {
            for t in [
                ToolTier::Wood,
                ToolTier::Stone,
                ToolTier::Iron,
                ToolTier::Diamond,
            ] {
                items.push(Item::Tool(k, t));
            }
        }
        for s in 0..4 {
            for t in [ToolTier::Iron, ToolTier::Diamond] {
                items.push(Item::Armor(ArmorSlot::from_u8(s), t));
            }
        }
        for it in items {
            let (t, a, b) = encode_item(it);
            assert_eq!(decode_item(t, a, b), Some(it));
        }
    }
}

#[cfg(test)]
mod roundtrip {
    use super::*;

    #[test]
    fn save_and_load_world() {
        let dir = std::env::temp_dir().join(format!("blockhold_test_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("w.dat");
        let path = path.to_str().unwrap();

        let mut ow = World::new(5, Dimension::Overworld);
        ow.ensure_loaded_around(0, 0, 1);
        let mut un = World::new(6, Dimension::Underworld);
        un.ensure_loaded_around(0, 0, 0);
        ow.set_block(2, 40, 2, Block::Chest);
        ow.chests.get_mut(&(2, 40, 2)).unwrap()[3] = Some(ItemStack::new(Item::Diamond, 7));
        let mut p = Player::new(vec3(1.0, 50.0, 2.0));
        p.armor[1] = Some(ItemStack::new(
            Item::Armor(ArmorSlot::Chestplate, ToolTier::Iron),
            1,
        ));
        p.health = 13;
        save_game(path, Dimension::Underworld, 321.0, &p, &ow, &un).unwrap();

        let mut ow2 = World::new(5, Dimension::Overworld);
        let mut un2 = World::new(6, Dimension::Underworld);
        let mut p2 = Player::new(Vec3::ZERO);
        let (dim, t) = load_game(path, &mut p2, &mut ow2, &mut un2).unwrap();
        assert_eq!(dim, Dimension::Underworld);
        assert_eq!(t, 321.0);
        assert_eq!(p2.health, 13);
        assert_eq!(p2.pos, p.pos);
        assert_eq!(p2.armor, p.armor);
        assert_eq!(p2.inventory, p.inventory);
        assert_eq!(ow2.chunks.len(), 9);
        assert_eq!(ow2.get_block(2, 40, 2), Block::Chest);
        assert_eq!(ow2.chests[&(2, 40, 2)][3].unwrap().count, 7);
        for x in -16..32 {
            for z in -16..32 {
                for y in [0, 10, 30, 50] {
                    assert_eq!(ow.get_block(x, y, z), ow2.get_block(x, y, z));
                }
            }
        }
        std::fs::remove_dir_all(&dir).ok();
    }
}
