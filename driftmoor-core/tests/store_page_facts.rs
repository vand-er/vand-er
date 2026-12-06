//! The store page and README state game facts as numbers ("23 skills", "7 quests"). This test
//! counts the real thing in the code and fails when either page says something else, so a new
//! skill, quest or prayer can't ship with a stale store page.

use driftmoor_core::quests::QuestId;
use driftmoor_core::spells::TELEPORTS;
use driftmoor_core::types::{Prayer, Skill};

const PAGES: &[&str] = &["../driftmoor/README.md", "../driftmoor/itch/DESCRIPTION.md"];

/// Every number written directly before `phrase` (e.g. "**7 quests**", "23 skills to 99").
fn stated_counts(text: &str, phrase: &str) -> Vec<u32> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let want: Vec<&str> = phrase.split(' ').collect();
    let clean = |w: &str| {
        w.trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase()
    };
    let mut found = Vec::new();
    for i in 1..words.len() {
        if i + want.len() > words.len() {
            break;
        }
        if (0..want.len()).all(|k| clean(words[i + k]) == want[k]) {
            if let Ok(n) = clean(words[i - 1]).parse::<u32>() {
                found.push(n);
            }
        }
    }
    found
}

#[test]
fn store_page_counts_match_the_code() {
    let quest_points: u32 = QuestId::ALL.iter().map(|q| q.quest_points()).sum();
    let facts: &[(&str, u32)] = &[
        ("skills", Skill::ALL.len() as u32),
        ("quests", QuestId::ALL.len() as u32),
        ("quest points", quest_points),
        ("prayers", Prayer::ALL.len() as u32),
        ("city teleports", TELEPORTS.len() as u32),
    ];
    let mut wrong = Vec::new();
    for page in PAGES {
        let path = format!("{}/{}", env!("CARGO_MANIFEST_DIR"), page);
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
        for (phrase, real) in facts {
            for stated in stated_counts(&text, phrase) {
                if stated != *real {
                    wrong.push(format!(
                        "{page}: says {stated} {phrase}, the code has {real}"
                    ));
                }
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "store page is out of date:\n{}",
        wrong.join("\n")
    );
}
