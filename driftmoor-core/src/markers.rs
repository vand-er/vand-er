//! Player-made markers: coloured tiles with an optional label, outlined objects and
//! highlighted monsters (by name, with `*` as a wildcard). Shift + right-click adds and
//! removes them; they are saved with the character.
//! https://github.com/runelite/runelite/wiki/Ground-Markers,
//! https://github.com/runelite/runelite/wiki/Object-Markers,
//! https://github.com/runelite/runelite/wiki/NPC-Indicators

use crate::types::TilePos;
use serde::{Deserialize, Serialize};

/// How many colours a tile marker steps through.
pub const TILE_COLOURS: u8 = 4;
/// The longest tile label.
pub const LABEL_LEN: usize = 24;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TileMarker {
    pub pos: TilePos,
    /// Index into the tile colours (0..TILE_COLOURS).
    pub colour: u8,
    /// Shown over the tile; empty for none.
    pub label: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Markers {
    pub tiles: Vec<TileMarker>,
    /// Marked objects, by the tile they stand on.
    pub objects: Vec<TilePos>,
    /// Monster name patterns, lower case; `*` matches any run of letters.
    pub npcs: Vec<String>,
    /// Inventory tags: an item and its colour (0..TILE_COLOURS).
    pub items: Vec<(crate::types::ItemId, u8)>,
}

impl Markers {
    pub fn tile(&self, pos: TilePos) -> Option<&TileMarker> {
        self.tiles.iter().find(|t| t.pos == pos)
    }

    /// Marks the tile, or unmarks it when it was marked.
    pub fn toggle_tile(&mut self, pos: TilePos) {
        if self.tile(pos).is_some() {
            self.tiles.retain(|t| t.pos != pos);
        } else {
            self.tiles.push(TileMarker {
                pos,
                colour: 0,
                label: String::new(),
            });
        }
    }

    /// Steps a marked tile to its next colour.
    pub fn recolour_tile(&mut self, pos: TilePos) {
        if let Some(t) = self.tiles.iter_mut().find(|t| t.pos == pos) {
            t.colour = (t.colour + 1) % TILE_COLOURS;
        }
    }

    /// Sets (or, with an empty text, clears) a marked tile's label.
    pub fn label_tile(&mut self, pos: TilePos, label: &str) {
        if let Some(t) = self.tiles.iter_mut().find(|t| t.pos == pos) {
            t.label = label.trim().chars().take(LABEL_LEN).collect();
        }
    }

    pub fn object_marked(&self, pos: TilePos) -> bool {
        self.objects.contains(&pos)
    }

    pub fn toggle_object(&mut self, pos: TilePos) {
        if self.object_marked(pos) {
            self.objects.retain(|&p| p != pos);
        } else {
            self.objects.push(pos);
        }
    }

    /// The colour an item is tagged with, if any.
    pub fn item_tag(&self, id: crate::types::ItemId) -> Option<u8> {
        self.items.iter().find(|t| t.0 == id).map(|t| t.1)
    }

    /// Tags an item with a colour, or untags it with None.
    pub fn tag_item(&mut self, id: crate::types::ItemId, colour: Option<u8>) {
        self.items.retain(|t| t.0 != id);
        if let Some(c) = colour {
            self.items.push((id, c % TILE_COLOURS));
        }
    }

    /// Whether a monster called `name` is highlighted by any pattern.
    pub fn npc_tagged(&self, name: &str) -> bool {
        let name = name.to_lowercase();
        self.npcs.iter().any(|p| wildcard(p, &name))
    }

    /// Adds a name pattern ("gob*"), or removes it when it is already on the list.
    /// Returns whether it is on the list now.
    pub fn toggle_npc_pattern(&mut self, pattern: &str) -> bool {
        let p = pattern.trim().to_lowercase();
        if p.is_empty() {
            return false;
        }
        if self.npcs.contains(&p) {
            self.npcs.retain(|q| *q != p);
            false
        } else {
            self.npcs.push(p);
            true
        }
    }

    /// Tags a monster by its name, or untags it: removes every pattern that matches it.
    pub fn toggle_npc(&mut self, name: &str) {
        if self.npc_tagged(name) {
            let name = name.to_lowercase();
            self.npcs.retain(|p| !wildcard(p, &name));
        } else {
            self.toggle_npc_pattern(name);
        }
    }
}

/// Does `pattern` (lower case, `*` for any run of characters) match all of `name`?
pub fn wildcard(pattern: &str, name: &str) -> bool {
    let parts: Vec<&str> = pattern.split('*').collect();
    if parts.len() == 1 {
        return pattern == name;
    }
    let (first, last) = (parts[0], parts[parts.len() - 1]);
    if !name.starts_with(first) || name.len() < first.len() + last.len() {
        return false;
    }
    let mut rest = &name[first.len()..name.len() - last.len()];
    if !name.ends_with(last) {
        return false;
    }
    for part in &parts[1..parts.len() - 1] {
        match rest.find(part) {
            Some(i) => rest = &rest[i + part.len()..],
            None => return false,
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wildcards_match_whole_names() {
        assert!(wildcard("gob*", "goblin"));
        assert!(wildcard("*demon", "lesser demon"));
        assert!(wildcard("*r*", "rat"));
        assert!(wildcard("cow", "cow"));
        assert!(!wildcard("cow", "cow calf"));
        assert!(!wildcard("gob*", "hobgoblin"));
        assert!(!wildcard("a*a", "a"));
    }

    #[test]
    fn tiles_toggle_recolour_and_label() {
        let mut m = Markers::default();
        let p = TilePos::new(3, 4);
        m.toggle_tile(p);
        m.recolour_tile(p);
        m.label_tile(p, "  safe spot  ");
        assert_eq!(
            m.tile(p).map(|t| (t.colour, t.label.as_str())),
            Some((1, "safe spot"))
        );
        for _ in 0..TILE_COLOURS {
            m.recolour_tile(p);
        }
        assert_eq!(m.tile(p).unwrap().colour, 1);
        m.toggle_tile(p);
        assert!(m.tile(p).is_none());
    }

    #[test]
    fn untagging_a_monster_drops_every_pattern_that_matches_it() {
        let mut m = Markers::default();
        m.toggle_npc_pattern("gob*");
        m.toggle_npc_pattern("*lin");
        assert!(m.npc_tagged("Goblin"));
        m.toggle_npc("Goblin");
        assert!(!m.npc_tagged("Goblin") && m.npcs.is_empty());
        m.toggle_npc("Cow");
        assert_eq!(m.npcs, vec!["cow".to_string()]);
    }
}
