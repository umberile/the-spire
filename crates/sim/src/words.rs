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
"AN ANGEL, FROM THE LIFE
Marble, with ironwork.

The sculptor said she could not carve what she had never seen, so I had her shown. She was eleven years over it, and in all that time asked for nothing except that the window be kept shut.

On the first night it was left alone in here it got as far as the door.

The chains are my own addition. I am told they spoil the line of the wings. C.V."),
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

Fourth row. A walking stick, ebony, for a bad knee.

~Owner no longer needs it. I was right about the knee. C.V.

Fifth row. One pair of footsteps, handed in from the stair. No trouble to anyone. They will see you as far as the door.

On the table. One ring, black, on a saucer. Please do not put it on. He gives advice.

By the brazier. One pair of boots, small, valley mud. Not lost. She took them off at the gate and stood them side by side, and went on in her stockings so as not to mark the floor.

~Somebody brought her up properly. Leave them where they are. C.V."),

    // The Scholar's Wing.
    d("readers", "To readers", Kind::Letter,
"Books may not leave the library. Several have tried.

Naked lights are permitted. The books do not burn. It was put to them.

A person on a ladder without a book will be asked what they were looking at.

The gallery is reached by way of the laboratory. The corner stair is kept bolted at the top end, since the business with the soup.

The door behind the lamps knows its own chart. Do not kick it.

~Silence, except for the purposes of Vox. C.V."),
    d("star-chart", "The star chart", Kind::Letter,
"THE TABLE
as it stands over this house at midwinter

Four along the top, two for the legs, and one that came late and sits below.

One of the four has been scratched out. It was done with a key, or a small knife, by someone who went on after the star was gone and stopped when they reached the board.

~Provost, the chart in the lower library has been spoiled.

~It has been corrected. C.V."),
    d("primer-manus", "A Primer of Manus", Kind::Letter,
"For those who have got through the fire without incident.

You have two hands. Most people leave it there.

Look at the weight. Now pick it up without going over to it. You will feel foolish. That is only your arm objecting, and it will stop.

Whatever you hold this way weighs nothing to you. It has kept all of it for the floor, so mind where you put it down.

You may also shove. It is rude, and it does very well for anything on a hinge or a pin.

~Do not lift one another. C.V.

~Do not lift the Provost."),
    d("lab-log", "Weights and measures", Kind::Ledger,
"Kept beside the balance, in several hands.

Fourteenth. The plate wants three of the irons on it before the gate will go up and stay up. Two irons and one of us does as well. We used Fenn, who was flattered.

Fifteenth. Nobody can carry an iron across the room. That is what they are for.

Nineteenth. Fenn asked whether the plate can tell the difference between Fenn and an iron. We said no. It was a joke.

Twenty-second. Has anyone seen Fenn?

Thirtieth. There used to be two irons. We have looked in the book, and it says two.

~The book is wrong. There are three. C.V."),
    d("primer-vox", "A Primer of Vox", Kind::Letter,
"Read this one standing here, where it carries.

Sing a note. It need not be a good one. The room will correct you.

Things made to answer will answer: bells, glasses, some doors. If you are too far off they will only be polite.

Things that were said in a room, and meant, go on being said there. You can hear them if you give them something to stand on.

Ink can be scrubbed out. What it said is harder to shift. It will show for a little, if you ask, and then it will go again.

~It gets into the curtains. I have had the east end re-hung twice. C.V."),
    d("lamp-note", "Pinned to the great lamp", Kind::Letter,
"To whoever has the gallery tonight.

Light the lamp. There is no handle on the shutter, because it came off in my hand. It was tuned by the man who did the bells, so ask it nicely, from close by, and it will drop.

Then it is three glasses and the door. The first is down this side. The second is over the way. The third hangs off the planets where nobody can reach, so you will have to shove it. They go round a notch at a time.

I wrote on the floor which way each of them should look. He had it scrubbed off the same afternoon. It is still there, if you know how to ask.

The door has only the one eye. Once it has seen the light it will let you by.

~Pell Marrable, lamps. Two Rs and two Ls, if anybody is writing this down."),

    // The Ascension Chamber and the First Landing.
    d("ascents", "The attendant's book", Kind::Ledger,
"Ruled for day, passenger, up, and down.

Second. Harrowmere people, five, up. Four down. The fifth is taking the stairs, which I have never found.

Ninth. The Provost, up.

Tenth. The Provost, up.

Eleventh. The Provost, up. Asked him if I had missed one. He said I had not.

~Up, up, up. Quite right. Do stop crossing it out. C.V.

Twentieth. Told to let the engine go cold. Fires drawn, stones off, cork in the horn. If anybody wants it again they can read the floor. It takes all three, and the horn will not listen until it has the other two.

Twenty-first. The needle is on nine and there is a good foot of dial after that. Nobody has ever said what for."),
    // For people who read a great deal.
    d("fallen-note", "Inside the lid", Kind::Letter,
"TO WHOEVER COMES DOWN NEXT

You will be young, and lately insulted, and you will have landed in the tree.

There was a manual in this box, and a sword, and a pill, and they were to be yours. A gentleman came down on a rope, years ago, and asked for all three by name.

I told him they were meant for somebody. He said yes, and told me who, and what a lot of noise you would have made with them.

He didn't want the turnip.

The cushion stays. I have only the one.

When you have finished vowing things, go round by the left of the big stone. There is a path up to the road. It has always been there, and he is the only one who asked.

~I used to get four or five of these a year at the door, all with the same look on them. Then one without it. I counted the spoons. C.V."),
    d("returns", "Returned this week", Kind::Ledger,
"The Body as a Furnace. Pages stuck together. It wasn't glue.

Nine Breaths for Beginners. There are eight. We would like to hear from whoever is holding the last one.

Thirty Years on the East Bank, and Thirty Years on the West Bank. Same borrower, one after the other. Mud on both.

On Being Struck by Lightning. Brought back by the family.

A Short Way to Live For Ever. Two thousand four hundred and eight pages.

Great Love, a Life. The author would like it known that everybody in it was extremely useful.

Against Heaven, volumes 1 to 211. Volume 212 is promised for Thursday.

~Every time the boy wins, there turns out to be another sky on top of that one, with ruder people in it. I have had to buy shelves. C.V."),
    d("improve", "A handbill", Kind::Letter,
"ARE YOU AS GOOD AS YOU COULD BE?

We weren't, either.

Evenings, in the lower hall. There is nothing to pay and nothing to learn. You will notice a slight cough, and then an interest in other people's opinions, and then that you agree.

Nobody has ever left. We asked, and he said he was very happy.

Leave your coat with the porter.

~I went, to see how it was done. Forty chairs, and the same gentleman in all of them. When I looked into him he was a scrap, the sort of thing one finds left over from a soul, and he had made it go round forty. I took notes. I have asked him to leave the kitchens alone. C.V."),
    d("exchanges", "Exchanges", Kind::Letter,
"LIKE FOR LIKE. THE STAFF DO NOT ARBITRATE.

Offered, the answers for Thursday. Wanted, anything about Dorrit.

Offered, an arm, left, my own. Wanted, the same, better.

Offered, two thirds of a spell. Wanted, your third. Let us each come alone, and each say so.

Offered, a skin, six yards, one owner. Wanted, a word with anybody else who has a snake in the family.

Offered, friendship. Wanted, which evenings you are out.

~One of these is mine. I put it up to see who would answer. C.V.

~It says the last one, sir."),
    d("reckoning", "A pocket book", Kind::Ledger,
"Strength, 2.1. Quickness, 2.6. Constitution, 2.2. Spirit, 3.4.

An ordinary porter comes to 1 all round. I measured some.

Ask it before doing anything. It is never wrong, only blunt.

Chance of the pills taking, 71 in the hundred. Chance of anybody counting the dish, 9.

Chance of Dorrit lending me ten marks, 31. If I bring up the business in the baths, 88.

Brought it up.

Slept eleven days on the warm pipe. Left a skin there. Matron was very civil.

Spirit, 3.9.

~Who is \"it\"? C.V.

~It says not to tell you, sir."),
    d("landing-card", "The card on the table", Kind::Letter,
"THE FIRST LANDING

Tea at seven. The pot is hot at all other times, and nobody has been able to say why.

Please don't lean out to look for the bottom. A gentleman did, and it upset the other guests.

The island with the washing is let.

We are often asked about the other one. We ask each other."),
    d("seven-twelve", "Room 712", Kind::Letter,
"The handle is warm, as if somebody had only just let go of it.

Inside, a sheet is being shaken out. A tap runs until it is hot. Quick steps go twice round the bed, tucking in, and a light comes on along the bottom of the door.

The handle gives a quarter of an inch and stops. There is a card on a loop of string round it.

YOUR ROOM IS BEING MADE UP

~You are early. Nobody minds."),

    // The Lodging.
    d("pillow-night", "The card on the pillow", Kind::Letter,
"Good night.

We have guessed at the pillows. If they are wrong, say so. Out loud is enough.

The soup will stay hot until you want it.

You will be called at twelve minutes past seven."),
    d("pillow-day", "The card on the pillow", Kind::Letter,
"Good morning. You slept very well.

You turned over twice, and said a name. We have not written it down.

It is twelve minutes past seven. The door gives on the corridor now, and the rest of the hotel is at the other end of it."),
    d("house-rules", "House rules", Kind::Letter,
"Breakfast is served when you wake.

Shoes left outside the door will be cleaned. Shoes not left outside the door will be cleaned.

Guests are asked not to put the furniture back.

There is a waltz on this floor. It is private.

Should you hear a bell, it is for us.

There is no charge. Please do not ask at the desk what is meant by this.

~Departures by arrangement."),
    d("paper-1", "The Seventh Floor, morning edition", Kind::Letter,
"GUEST ARRIVES. A guest has come to 712 by way of the hill, and has slept. The bed is understood to have given satisfaction.

WEATHER. Warm, with carpets.

LOST. One brass lamp, from the wall between 717 and 719. The management asks that nobody look for it."),
    d("paper-2", "The Seventh Floor, late morning", Kind::Letter,
"GUEST GOES OUT. The guest in 712 went out this morning at twelve minutes past seven, and was seen shortly afterwards passing 712.

LOST. The lamp is still missing. There is a bright patch on the paper where it hung. Two readers write that they have felt a draught there, and one that he has smelled ironing."),
    d("paper-3", "The Seventh Floor, noon", Kind::Letter,
"GUEST GOES OUT. The guest in 712 went out again this morning, again at twelve minutes past seven. Boots have been moved to give more room.

SITUATIONS. Maid wanted, seventh floor. The last one went in at the wall and is very happy.

LETTERS. A correspondent points out that the locks up here were made by the same man as the locks downstairs, and come to anybody who will sing at them."),
    d("paper-4", "The Seventh Floor, afternoon", Kind::Letter,
"THE LAMP: A LETTER.

Sir,

It is quite plain where the lamp was. I stood in front of the place and sang, and a piece of the wall came open, and I have passed a very pleasant hour among the pillowcases.

I do not see what all the walking is for.

~A resident, 718"),
    d("staff-notice", "To all floors", Kind::Letter,
"Beds are to be turned down before the guest is tired.

Soup goes up hot. If the guest has not come yet, it stays hot.

Do not correct a guest about the day.

If a guest asks how long they have been with us, say: as long as you like.

If a guest asks for the way out, say: of course, and bring them some tea.

712 has been ringing since before there was a 712. Whoever is passing, please.

~Smile at the bottom of the stair, not at the top. They can hear you starting."),
    d("pell-drafts", "A sheet of practice", Kind::Letter,
"One sentence, copied out nine times, by somebody learning another person's handwriting.

My dear Mother, I am well and very happy, and have been made a present of a coat.

~Too many loops. He does not loop.

My dear Mother, I am well and very happy, and my coat is mended, and I send it to show you.

~Better. Shorter. He is not a boy who writes much.

I am well and very happy. Here is my coat. Your loving Pell Marable.

~That will do. The name is as it stands in the register, and the register is correct. Put sixteen marks in with it. They stop asking after the money. C.V."),
    d("pell-letter", "Under the pillow", Kind::Letter,
"Wen,

I've got a cupboard. It's a good one, there's a bed in it. I do the lamps on seven, eight, and as much of nine as there is.

They took my coat to be mended. I said it was only the elbow, and they asked how long I had been worrying about the elbow.

Nobody stops you going home. I go down to the hall with my bag, and they're all so pleased to see me, and somebody's kept me a breakfast. Then it's time for the lamps.

I've taken the one off the wall by the staff door. If you do come, that's how you'll know which bit of wall.

Don't come, though.

~Pell. Two Rs and two Ls. If it's only got one, it isn't me."),
    d("exchange-gate", "Through the gate", Kind::Letter,
"A street, with sand for paving. The houses have steps in their gables and hoists over the lofts, and weed hanging from the sills. A ship lies across the way where she settled. Somebody has hung lamps so that nobody walks into her.

The sea is overhead. The light comes down through it and wanders about on the walls, and there are fish going round the masts.

A shutter has come loose on the third floor of the nearest house. You watch it swing out, and swing in, and hit the stone.

It takes you a moment to notice that you did not hear it.

You try the gate. It is chained. It does not rattle, either."),
    d("directory", "The Lodging: directory", Kind::Letter,
"UNDER YOUR FEET, the Well. Please do not.

EAST WALL, the chapel.

IN THE MIDDLE, dinner. Seven covers.

WEST WALL, the lounge. Papers, armchairs, and something to lean on.

NORTH WALL, dancing. The great stair goes up from there.

SOUTH WALL, closed for papering.

UNDER THE ROOF, doors to the cities.

Guests arriving at a wall are asked to treat it as a floor, and it will do the same by them.

~If you have not been shown how, see the chapel."),
    d("guest-ledger", "The register", Kind::Ledger,
"Ruled for guest, room, and remarks. There is no column for leaving.

One gentleman, who has taken forty rooms and signed for each in a different hand. They nod to one another at breakfast. We are not to say that we have noticed.

A scholar with a number of snakes. Asked for a very large bath, and then for privacy, and then for a thermometer.

A gentleman with a cicada pinned in his hat. Says he stopped here five hundred years ago and will take the good spoon again. He was right about the spoon.

Miss Corrow, of Harrowmere. Wanted a window with a sky in it. We have moved her up. She was very quiet about it.

Mr Marrable. Staff side.

712. Your name, today's date, and your own handwriting, down to the way you cross the sevens. The ink is dry.

You turn back a page. 712. You turn back ten.

~They always look. Do leave the pen where they can reach it. C.V."),
    d("dinner", "On the table", Kind::Letter,
"Six cards in one brown hand, and a menu leaning on the candlestick.

SOUP. It is hot.

FISH, from the Exchange. Anselm Quay has written the order down and passed it along, and would like it known that this is not rudeness.

GREENS, for Merel Aske. To be picked tomorrow.

Osric Fenn is to have the chair with the strap.

Ilse Varro is not to be put with her back to the candles. Nor is anybody to remark on it.

Tobiah Crane asks that no one strike a glass. He has only just got them off.

SALT, by way of Sabine Holt, who has passed it. Who has passed it.

SEVENTH COVER. Keep hot."),
    d("primer-gravitas", "A Primer of Gravitas", Kind::Letter,
"Stand in the ring and look up at the font. Take your time. It isn't going to fall on you.

Down is a habit. It is a good one and you should keep it for every day.

The slates are for other days. They were cut from under the hill and they have never quite agreed with it. Look at one and lean, as you would on a gate, and it will be your floor. You will drop to it. Mind what is in between.

Only the slates. Panelling will not have you, and carpet will only let you down.

When you have had enough, let go. The old down has been holding your coat. This is also what to do if you become frightened, or are over the Well.

Vergers are reminded that the pews are screwed to the walls and the congregation is not.

~I had the whole nave swing for Easter, with the choir still in it. Nobody was hurt who had been listening. C.V."),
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

/// What the tide clerk writes. The last line repeats.
pub const CLERK_ONE: &[&str] = &[
    "She writes: \"Ines Tarrow, tides. You'll have noticed the quiet. He bought it with the rest.\"",
    "She writes: \"Three bells. The market's has a net on it. The harbour's is locked in his store. The third is in the Custom House, over their heads.\"",
    "She writes: \"The tall ones aren't unkind. They'll take your arm and bring you back here. If one looks at you, sing. I can't hear it but THEY can.\"",
    "She rubs the slate with her cuff and writes: \"Nobody has rung anything in years. I only do tides.\"",
];
pub const CLERK_TWO: &[&str] = &[
    "She has her palm flat on the counter. She writes: \"That was a bell. Don't tell me it wasn't.\"",
    "She writes: \"His store is the brick one, left side. Barred on the INSIDE. There's a loading door upstairs and one of his plates beside it.\"",
    "She writes: \"Bring ours back to the frame and it will know what to do. It's lighter than it looks. Set it down if they turn round.\"",
];
pub const CLERK_THREE: &[&str] = &[
    "She writes: \"Two!\" and underlines it, and goes over the line again.",
    "She writes: \"Custom House, right side, his face over the door. They sit and count. In forty years I never saw one of them look at a ceiling.\"",
];
pub const CLERK_FOUR: &[&str] = &[
    "She writes: \"The vault's at the back of the Exchange. Anselm Quay signed it. I witnessed it. I thought it was about the fishing.\"",
    "She writes: \"If it says what I think it says, you've already done it.\"",
];
pub const CLERK_FIVE: &[&str] = &[
    "She opens her mouth, shuts it, and looks behind her to see who is listening. \"High,\" she says. \"Water.\" It comes out like a hinge.",
    "\"Forty years I've had something to say to that man,\" says the clerk, \"and now I've got the voice I can't think how it started.\"",
    "\"Mind the steps,\" says the clerk, to nobody, for the pleasure of it. \"Mind the steps. Mind the steps.\"",
];
pub const STORE_SHUT: &[&str] = &[
    "It gives a finger's width and stops against something solid on the other side. Whoever locked up here did it from within, and went out some other way.",
    "Still barred. There is another door, one floor up, and nobody has troubled to shut that.",
];

/// What stays with you after being shown out, a line for each time.
pub const COURTESIES: &[&str] = &[
    "A cold hand under your elbow, a great many streets, and the harbour. It bowed. There is a slip of paper in your pocket.",
    "The harbour again. It had kept to your pace the whole way.",
    "It remembered which arm you prefer.",
    "The harbour. It brushed something off your shoulder before it went.",
    "The harbour. You are getting to know the paving.",
];
pub const WARDROBE: &[&str] = &[
    "Fur coats. You push in between them, and then between some more, and there is something underfoot that crunches. You come out again with cold hands.",
    "At the back, a long way off, somebody has left a lamp on.",
];
pub const CRATE: &[&str] = &[
    "It is dark in there. It seems to be asleep.",
    "There is a small sound of chewing. You could swear there is; there are no sounds here.",
];
pub const TRUNK: &[&str] = &[
    "Fourteen bare feet. One of them moves a little to the left.",
    "You put the sheet back down. All the feet have turned to point at you.",
];
pub const SPARE_DOOR: &[&str] = &[
    "The pointer goes round to red. Nothing happens, except that the crack underneath now has daylight in it, and part of a street.",
    "Blue: rain. Yellow: a hillside, by the smell. You leave it on black for a moment and then you turn it back rather quickly.",
];
pub const NEEDLE: &[&str] = &[
    "You take hold of it between finger and thumb and lift. The table creaks. The building creaks. The needle stays where it is.",
    "It is a gold-tipped needle that weighs about as much as the ship. You wonder what it is like when it is not being a needle.",
];
