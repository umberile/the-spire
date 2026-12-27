//! What is written down agrees with itself, and with the place it is about.

use spire_sim::places;
use spire_sim::words::{self, DOCS};
use std::collections::BTreeMap;

/// The journal shows a title and nothing else.
#[test]
fn no_two_papers_share_a_title() {
    let mut seen: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for d in DOCS {
        seen.entry(d.title).or_default().push(d.id);
    }
    seen.retain(|_, ids| ids.len() > 1);
    assert!(seen.is_empty(), "papers that cannot be told apart in the journal: {seen:?}");
}

/// The clerk's directions are all the player has to go on, and she gives them in
/// whatever order the bells were rung.
#[test]
fn the_clerk_knows_her_left_from_her_right() {
    let w = places::by_name("porch").unwrap();
    let street = &w.areas[0];
    let at = |board: &str| street.signs.iter().find(|s| s.text.starts_with(board)).unwrap_or_else(|| panic!("no board says {board}")).pose.p;
    let (harbour, hall) = (at("TIDES"), at("THE EXCHANGE"));
    let up = (hall - harbour).with_y(0.0);
    // Up the street is towards the hall; a wall's board faces across it.
    let on_right = |p: glam::Vec3| up.cross(glam::Vec3::Y).dot(p - (harbour + hall) * 0.5) > 0.0;
    let places = [("store", at("BONDED STORE")), ("Custom House", at("CUSTOM HOUSE")), ("market's", places::exchange::street::MARKET)];
    let all = [words::CLERK_ONE, words::CLERK_TWO, words::CLERK_THREE, words::CLERK_OURS_FIRST, words::CLERK_CUSTOM_FIRST, words::CLERK_OURS_LEFT, words::CLERK_MARKET_LEFT];
    let mut given = std::collections::BTreeSet::new();
    for line in all.into_iter().flatten() {
        assert!(!line.contains("left side") && !line.contains("right side"), "whose? {line}");
        let sides: Vec<bool> = [("on your right going up", true), ("on your left going up", false)].into_iter().filter(|s| line.contains(s.0)).map(|s| s.1).collect();
        let Some(side) = sides.first() else { continue };
        let meant: Vec<_> = places.iter().filter(|p| line.contains(p.0)).collect();
        assert!(sides.len() == 1 && meant.len() == 1, "one place and one side to a line: {line}");
        assert_eq!(*side, on_right(meant[0].1), "{line}");
        given.insert(meant[0].0);
    }
    assert_eq!(given.len(), 3, "she only ever says where to find {given:?}");
}

/// Pell counts the letters in his name so that a forgery can be told by them.
/// The hall's book has it wrong, and whoever copied the book has it wrong too.
#[test]
fn only_the_register_and_the_forgery_misspell_him() {
    let wrong: Vec<&str> = DOCS.iter().filter(|d| d.text.contains("Marable")).map(|d| d.id).collect();
    assert_eq!(wrong, ["register", "pell-drafts"]);
    let owed = words::doc("wages").unwrap().text;
    assert!(owed.contains("Marrable") && owed.contains("one R"), "the list at the Ashen fire no longer says what is wrong with the letter");
}
