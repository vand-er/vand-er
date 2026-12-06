//! Everything a player can ask the game to do. UI clicks, key presses and the demo's scripted
//! hand all produce a `Command`, and `GameState::apply_command` routes it to the handler for its
//! domain (see `sim/commands/`). One door in: see docs/architecture.md, "Two doors in and out".

use crate::types::{CombatStyle, EquipSlot, ItemId, Prayer, Skill, TilePos};
use driftmoor_core::settings::ChatFilter;

/// What the bank's typed X amount is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BankX {
    /// Withdraw that many of a bank line.
    Withdraw(usize),
    /// Deposit that many of the item in an inventory slot.
    Deposit(usize),
    /// The X quantity button: left-clicks then move the last X.
    LeftClick,
}

#[derive(Debug, Clone)]
pub enum Command {
    TradeWithBot(usize),
    /// Keep walking after a bot until another click.
    FollowBot(usize),
    /// Offer up to this many of the item in an inventory slot.
    TradeOfferInvSlot(usize, u32),
    /// Take up to this many of an offered line back.
    TradeRemoveOffer(usize, u32),
    TradeAccept,
    /// Make one batch of a fletching recipe (an index into `rules::fletching::RECIPES`).
    Fletch(usize),
    /// Walk to a furnace or anvil (an object id) and make this there until the materials run out.
    /// Walk to a building plot and build `construction::PIECES[i]` on it.
    Build(usize, usize),
    Forge(usize, driftmoor_core::rules::smithing::Job),
    TradeDecline,
    ToggleLeaderboard,
    WalkHere(TilePos),
    InteractObject(usize),
    AttackNpc(usize),
    AttackBot(usize),
    TalkNpc(usize),
    /// Walk to the slayer master and open his rewards window.
    SlayerRewards(usize),
    /// Rewards window, Tasks tab: cancel the task, block it, or free a block slot.
    SlayerCancelTask,
    SlayerBlockTask,
    SlayerUnblock(usize),
    /// Unlock tab: buy an unlock, or switch a bought toggle off or on.
    SlayerUnlock(driftmoor_core::slayer_rewards::Unlock),
    /// Buy tab: buy line `i` of `slayer_rewards::BUY`.
    SlayerBuy(usize),
    CloseSlayerRewards,
    TakeGroundItem(usize),
    UseInventorySlot(usize),
    /// Pick the item in a slot for "Use" (None cancels).
    SelectUse(Option<usize>),
    /// Use the item in the first slot on the item in the second.
    UseItemOn(usize, usize),
    /// Use the item in a slot on a world object (walking there first).
    UseItemOnObject(usize, usize),
    /// Make this many of a product from the Make-X menu (0 makes as many as possible).
    Make(crate::sim::making::MakeJob, u32),
    /// Pick the Make-X amount without making anything yet.
    SetMakeAmount(u32),
    DropInventorySlot(usize),
    /// Drag the item in one inventory slot onto another: the two swap.
    SwapInventorySlots(usize, usize),
    UnequipSlot(EquipSlot),
    /// Deposit up to this many of the item in an inventory slot (`u32::MAX` for all).
    DepositInventorySlot(usize, u32),
    /// Withdraw up to this many of a bank line (`u32::MAX` for all).
    WithdrawBankIndex(usize, u32),
    /// Open the bank's amount prompt for a Withdraw-X, Deposit-X or the X button.
    BankAskX(BankX),
    /// The amount typed into the bank's prompt: remember it as the last X and use it.
    BankEnterX(BankX, u32),
    /// Withdraw all of a bank line and leave a placeholder in its slot.
    WithdrawPlaceholder(usize),
    /// Turn "always leave placeholders" on or off.
    ToggleBankPlaceholders,
    /// The world map's route guide: plan a walk to the tile, or (`None`) clear it.
    SetRoute(Option<TilePos>),
    /// The bank's Note/Item switch: withdraw as bank notes or as items.
    ToggleBankNoted,
    /// Sets (or with `None` resets) the left-click option on a target, by name.
    SetLeftClick(String, Option<String>),
    /// Remove one placeholder, or (None) all of them.
    ReleasePlaceholders(Option<usize>),
    /// Put an item in a bank tab (0 takes it out of its tab).
    SetBankTab(ItemId, u8),
    /// Save what is worn and carried as a new loadout.
    SaveLoadout,
    DeleteLoadout(usize),
    /// Show a loadout in the bank (its items only, mismatched pack slots outlined, what is
    /// missing listed), or none. Items are then withdrawn and worn by hand, as with OSRS's
    /// bank tag layouts; nothing comes out or goes on by itself.
    ShowLoadout(Option<usize>),
    DepositAll,
    /// Put everything worn into the bank.
    DepositWorn,
    CloseBank,
    /// Buy up to this many of a shop line.
    ShopBuyIndex(usize, u32),
    /// Sell up to this many of the item in an inventory slot.
    ShopSellSlot(usize, u32),
    CloseShop,
    /// Put in a buy offer: the item, how many and the price each in coins.
    MarketPlaceBuy(ItemId, u32, u32),
    MarketPlaceSell(ItemId),
    MarketCollectSlot(usize),
    /// Collect every offer: into the inventory, or (true) into the bank.
    MarketCollectAll(bool),
    /// Abort a Trading Post offer: collect what's ready and get the rest back.
    MarketAbortSlot(usize),
    /// Open the setup screen on an open Trading Post offer, to modify it.
    MarketOpenModify(usize),
    /// Modify an open Trading Post offer: the slot, how many more and the new price each.
    MarketModifySlot(usize, u32, u32),
    CloseGe,
    TogglePrayer(Prayer),
    SetCombatStyle(CombatStyle),
    CastHomeTeleport,
    /// Minigame Teleport to the `n`th of `rules::teleport::MINIGAMES`.
    CastMinigameTeleport(usize),
    ToggleSpecialAttack,
    /// Click on the Hitpoints orb: drink a carried antipoison if poisoned.
    CurePoison,
    /// Run on or off (it won't go on with under 1% energy).
    ToggleRun,
    /// Pick a combat spell to cast at the next thing clicked (None puts it away).
    ArmSpell(Option<driftmoor_core::spells::CombatSpell>),
    /// Cast a combat spell at an NPC, walking into range first.
    CastOn(driftmoor_core::spells::CombatSpell, usize),
    ToggleMuteMusic,
    /// Play a track from the music list (Manual mode), or `None` to follow the area again.
    PlayTrack(Option<driftmoor_core::music::TrackId>),
    ToggleAutoRetaliate,
    /// Step the monster Attack option to its next choice.
    CycleNpcAttackOption,
    ToggleShiftDrop,
    /// Type straight into the chat line, or only after Enter.
    ToggleDirectChat,
    /// Flip an automatic screenshot switch: 0 level-ups, 1 quests, 2 boss kills.
    ToggleAutoShot(u8),
    /// Bind a key name to an action id (`keybinds::ACTIONS`); "" unbinds it.
    BindKey(String, String),
    ResetKeys,
    ToggleWasdCamera,
    /// Mark or unmark a tile.
    MarkTile(TilePos),
    /// Step a marked tile to its next colour.
    RecolourTile(TilePos),
    /// Start typing a marked tile's label in the chat line.
    StartTileLabel(TilePos),
    /// Set a marked tile's label (empty clears it).
    LabelTile(TilePos, String),
    /// Mark or unmark the object on a tile.
    MarkObject(TilePos),
    /// Highlight a monster by name, or stop highlighting every pattern that matches it.
    TagNpc(String),
    /// Tag an inventory item with a colour, or untag it with None.
    TagItem(crate::types::ItemId, Option<u8>),
    /// Add or remove a monster name pattern ("gob*").
    TagNpcPattern(String),
    ToggleMaxHitTrim,
    ToggleOpponentInfo,
    ToggleXpDrops,
    /// Hide or show the spells the player can't cast yet.
    ToggleSpellFilter,
    /// Step the bot name labels: off, friends, all.
    CycleBotNames,
    ToggleBotChatter,
    /// Hide every bot that is not fighting the player.
    ToggleHideBots,
    /// Step the destination tile's colour.
    CycleDestinationColour,
    /// Draw the world this many steps further (positive) or nearer.
    ViewDistance(i8),
    /// Switch an alert on or off: 0 idle, 1 inventory full, 2 low Hitpoints.
    ToggleAlert(u8),
    /// Switch one of the Settings tab's Display options.
    ToggleDisplay(driftmoor_core::settings::DisplayToggle),
    /// Choose the game client layout: the fixed frame or a resizable view.
    SetClientLayout(driftmoor_core::settings::ClientLayout),
    /// Step the "Hide loot under" threshold up (+) or down (-).
    LootThreshold(i8),
    /// Turn the music (true) or the sound effects (false) up (+) or down (-).
    Volume(bool, i8),
    /// Camera options: invert the middle-mouse drag, allow far zoom, or step the zoom speed.
    ToggleInvertDrag,
    ToggleFarZoom,
    ZoomSpeed(i8),
    /// Put an item on (or take it off) the loot highlight list or the hide list.
    ToggleLootHighlight(ItemId),
    ToggleLootHidden(ItemId),
    /// Turn the camera to face a compass point (0 north, 1 east, 2 south, 3 west).
    LookDirection(u8),
    /// Wheel notches over the minimap (positive zooms in).
    ZoomMinimap(i8),
    ResetXpTracker,
    ResetLootTracker,
    /// The Prayer orb: turn the quick-prayers on, or every prayer off.
    ToggleQuickPrayers,
    /// Open the prayer book to choose the quick-prayers.
    SetupQuickPrayers,
    /// Add or remove a prayer from the quick-prayers, while choosing them.
    PickQuickPrayer(Prayer),
    /// Step the player Attack option to its next choice.
    CyclePlayerAttackOption,
    /// Which messages the chat box shows.
    SetChatFilter(ChatFilter),
    /// Step the game-message filter: on, filtered, off.
    CycleGameFilter,
    /// Step the public chat mode: on, friends, off, hide.
    CyclePublicFilter,
    /// Step the trade offer mode: on, friends, off.
    CycleTradeFilter,
    /// Add a name to the friends list, or take it off.
    ToggleFriend(String),
    ToggleChatTimestamps,
    SaveGame,
    LoadGame,
    /// Save and close the game.
    Logout,
    /// Take a transport network to the given stop (index into `World::stations`).
    Travel(usize),
    /// Walk to a station and go straight to the last stop taken on its network.
    TravelLast(usize),
    /// Walk to a staircase or ladder (object id) and climb one floor up.
    ClimbUp(usize),
    /// Walk to a staircase or ladder (object id) and climb one floor down.
    ClimbDown(usize),
    /// Dial a fairy ring code at the ring the dial window was opened from.
    DialFairyRing([u8; 3]),
    /// Cast a city teleport (index into `spells::TELEPORTS`).
    CastTeleport(usize),
    /// Print an examine text in the chat.
    Examine(String),
    /// Spend a lamp on this skill (the lamp's skill picker).
    RubLamp(Skill),
    CloseLamp,
    /// Take this look (the tailor's makeover window).
    SetAppearance(driftmoor_core::appearance::Appearance),
    CloseMakeover,
    /// Send a random-event visitor away.
    DismissNpc(usize),
}

impl Command {
    /// Commands that send the player walking somewhere (Ctrl on the click runs or walks
    /// that once, against the run setting).
    pub fn starts_walk(&self) -> bool {
        matches!(
            self,
            Command::WalkHere(_)
                | Command::InteractObject(_)
                | Command::Forge(..)
                | Command::Build(..)
                | Command::AttackNpc(_)
                | Command::AttackBot(_)
                | Command::TalkNpc(_)
                | Command::SlayerRewards(_)
                | Command::TakeGroundItem(_)
                | Command::TradeWithBot(_)
                | Command::FollowBot(_)
                | Command::CastOn(..)
        )
    }
}
