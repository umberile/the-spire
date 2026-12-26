//! Everything there is to read.
//!
//! A paragraph beginning with `~` is in another hand and is set in italic.
//! Things the game never answers are not answered here either.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Letter,
    Stone,
    Ledger,
}

#[derive(Clone, Copy, Debug)]
pub struct Doc {
    pub id: &'static str,
    pub title: &'static str,
    pub kind: Kind,
    pub text: &'static str,
}

const fn d(id: &'static str, title: &'static str, kind: Kind, text: &'static str) -> Doc {
    Doc { id, title, kind, text }
}

pub const DOCS: &[Doc] = &[
    // The test room.
    d("lab-bench", "On the bench", Kind::Letter,
"Things to try in here.

Pick up the candle and hold it to anything with a wick. Take it round the corner, where there is something to read and no light to read it by.

Walk through the arch. Take a crate with you. From behind, the arch is only an arch.

Stand on the dark strip and keep walking when it turns up the wall.

Stand in front of the arch and throw an ember through it at the brazier on the other side.

The tower outside the window is seventeen kilometres tall. You may look for the top."),
    d("lab-ceiling", "On the ceiling table", Kind::Letter,
"The candle up here has never dripped on anyone below.

I have checked twice."),
    d("lab-plaque", "The slate in the cell", Kind::Stone,
"WHAT IS READ BY BORROWED LIGHT IS STILL READ"),

    // The Approach.
    d("milestone", "The milestone", Kind::Stone,
"TO THE SPIRE, ONE HOUR

Somebody has scratched beneath it with a knife, a little at a time:

~Eleven days. T.

~Eleven days and a wife. T."),
    d("milestone-2", "The second milestone", Kind::Stone,
"TO THE SPIRE, ONE HOUR

~Same stone. I marked the corner. T."),
    d("milestone-3", "The last milestone", Kind::Stone,
"TO THE SPIRE, ONE HOUR

You could hit the steps from here with a thrown shoe. A number of people seem to have tried."),
    d("rule", "Rule of the Kneeling", Kind::Letter,
"Pinned to the tent pole with a hairpin.

Face the door. If you cannot see the door, you are facing the wrong way.

Knees by the first bell. The sick may lie down, facing the door.

Do not ask him for rain. We asked for rain in my mother's time and lost the lower tents.

Bread is shared. Anything left on the steps is his. If it is gone in the morning, he was pleased. If it is not gone, bring it back, and we will have it with the soup.

Nobody is to throw anything at the Ashen. Brother Lorn, this means you."),
    d("wages", "A list of what is owed", Kind::Ledger,
"Kept in a tin beside the Ashen fire. The writing is very neat.

Owed by the Provost of the Spire to the family Marrable:

One brother, Pell, aged nineteen. Went up to trim lamps, one season, at four marks.

~Received: sixteen marks, in a purse.

~Received: one coat, his, cleaned and mended.

~Received: a letter saying he is happy, in a hand that is not his, and spells his name with one L.

~Not received: Pell."),
    d("plinth", "The colossus's plinth", Kind::Stone,
"GIVEN IN GRATITUDE BY THE CITY OF

There is room after that for a long name. The stone there is as smooth as the day it was dressed. Nobody has cut anything away."),
    d("odile", "A letter in the giant's sleeve", Kind::Letter,
"Folded small, under a stone, where you would find it if you had slept here too.

Mother Aveline,

You will say I have gone in ahead of my turn. I have knelt nine years, and I have seen how turns go.

Everyone who ever went up those steps went because he sent for them. He had the bed made and the lamps lit, and he knew what they had come to ask. I should like to be the one who walks in while he is not looking.

I have left my blanket for Lorn, who is always cold and won't say so.

~Odile"),
    d("petition", "A petition, answered", Kind::Letter,
"Framed, under glass, screwed to the stone where nobody at the door could miss it.

We, three hundred and forty of your pilgrims, the snow having come early, humbly beg leave of the Provost to shelter in his porch until the thaw.

~Granted. The porch is deep enough for sixty.

~I leave it to you which sixty. C.V."),
    d("bell", "The chapel bell", Kind::Stone,
"TOBIAH CRANE MADE ME

I WAKE THE BAKER

I BURY THE REST"),
    d("sexton", "On the sexton's wall", Kind::Ledger,
"Written straight onto the plaster, in charcoal, by someone used to being brief.

Ninth of the month. Sat up with my back. A little after seven I saw the great door open.

It opened about the width of a person. I had not heard it. Those hinges are as thick as I am, and nobody has oiled them since they were hung.

Went up with a lamp. There is two hundred years of dust on our side of the sill and no mark in it. On his side the floor had been swept.

Told the Kneelers he has opened it. Told the Ashen it has rusted through. Both thanked me.

~I have started sleeping in the chapel again. I would like it noted that there is a perfectly good bed in the lodge."),
    d("register", "The register", Kind::Ledger,
"A visitors' book, ruled in four columns: name, of where, purpose, room.

Anselm Quay, of the Exchange. To discuss the sea. Not staying.

Hanne Corrow, of Harrowmere. Astronomy. Room 214.

~Give her the one with the window. C.V.

Pell Marable, of the valley. Lamps. Room, none; there is a cupboard.

Odile, of the steps. To look round. The room is left blank, and the ink has been blotted by somebody careful.

The next line is yours. No name yet, and nothing under purpose. Under room, in a hand you have seen before, it already says 712."),
    d("statue", "The card", Kind::Letter,
"THE PROVOST, FROM THE LIFE
Marble, with ironwork.

The sculptor was asked for a likeness. She said she went by what she had seen on the stairs, and she took eleven years over it.

On the first night it was left alone in here it got as far as the door.

The chains are my own addition. I am told they spoil the line of the arms. C.V."),
    d("primer-ignis", "A Primer of Ignis", Kind::Letter,
"For new arrivals. Do not take it out of the hall.

You are warm. I mean that as a measurement. You are the warmest thing in this room, and you have been spending it on the furniture.

Sit down in the ring and stop.

When enough has collected, let a little go, in one direction, at one thing. Decide on the thing first.

Wick burns, and wool, and paper, and tarred rope. Stone does not, and nobody has ever been allowed to try the statue.

Fire will also carry. If the thing you want is out of reach, look at what it hangs from.

~Sir, should there be a line about the east laboratory?

~There is no east laboratory. C.V.

~No, sir. That was the line."),
    d("property", "Lost property", Kind::Ledger,
"Articles are held for one year, and then held.

First row. Forty-four coats, left by people who said they would be ten minutes.

Second row. More coats. One has a child's mitten in each pocket, both for the left hand.

Third row. Hats. One umbrella, wet.

Fourth row. A walking stick, ebony, for a bad knee. ~Owner no longer needs it. I was right about the knee. C.V.

By the brazier. One pair of boots, small, valley mud. Not lost. She took them off at the gate and stood them side by side, and went on in her stockings so as not to mark the floor.

~Somebody brought her up properly. Leave them where they are. C.V."),
];

pub fn doc(id: &str) -> Option<&'static Doc> {
    DOCS.iter().find(|d| d.id == id)
}

/// People, and what they say when you stop to listen. The last line repeats.
pub const PRIOR: &[&str] = &[
    "\"You're in my light. No, stay. It's only light.\"",
    "\"Nine nights it's been open. We've sent down the valley for better singers.\"",
    "\"If you see him, say Wystan's been here since the year of the two-headed calf. He'll know which year.\"",
    "\"Go on in, then. Somebody ought to, and I've these knees.\"",
];
pub const NOVICE: &[&str] = &[
    "\"Forty days on bread, and on the last one I'm allowed to ask him for something.\"",
    "\"I had it all worked out. What I was going to ask.\"",
    "\"Don't tell the Prior I've forgotten it.\"",
];
pub const LORN: &[&str] = &[
    "\"She left me her blanket. She'll want it back. It's not cold in there, do you think?\"",
    "\"I only threw the one turnip.\"",
];
pub const MARRABLE: &[&str] = &[
    "\"They kneel because it's out of the wind down there. We stand because they kneel.\"",
    "\"My brother went up to trim lamps. The coat came home. Somebody had sewn the elbow, lovely work, tiny stitches.\"",
    "\"If you're going in, spit for me. I've run dry.\"",
];
pub const COUNTER: &[&str] = &[
    "\"I counted windows for a year. I got to four thousand, and the first one had moved.\"",
    "\"Don't look for the top. You'll stand there with your mouth open and it'll be Thursday.\"",
];
pub const SITTER: &[&str] = &[
    "\"Take a light if you want one. It's only fire. He doesn't own that.\"",
    "\"The sexton's writing is in the back of the chapel, if you can read. Black as a boot in there.\"",
];
