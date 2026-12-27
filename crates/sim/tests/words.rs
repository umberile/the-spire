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

/// The clerk gives two directions and they are all the player has to go on.
#[test]
fn the_clerk_knows_her_left_from_her_right() {
    let w = places::by_name("porch").unwrap();
    let street = &w.areas[0];
    let at = |board: &str| street.signs.iter().find(|s| s.text.starts_with(board)).unwrap_or_else(|| panic!("no board says {board}")).pose.p;
    let (harbour, hall) = (at("TIDES"), at("THE EXCHANGE"));
    let up = (hall - harbour).with_y(0.0);
    let said = |lines: &[&str], what: &str| lines.iter().find(|l| l.contains(what)).unwrap_or_else(|| panic!("she never mentions {what}")).to_string();
    for (board, lines, what) in [("BONDED STORE", words::CLERK_TWO, "His store"), ("CUSTOM HOUSE", words::CLERK_THREE, "Custom House")] {
        // Up the street is towards the hall; a wall's board faces across it.
        let on_right = up.cross(glam::Vec3::Y).dot(at(board) - (harbour + hall) * 0.5) > 0.0;
        let line = said(lines, what);
        let (side, other) = if on_right { ("on your right", "on your left") } else { ("on your left", "on your right") };
        assert!(line.contains(side) && !line.contains(other), "{what} is {side} going up, and she writes {line}");
    }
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
