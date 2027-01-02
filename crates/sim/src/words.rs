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

    // The clearing in the Felling.
    d("felling-orders", "The foreman's orders", Kind::Letter,
"One. Keep your hands off anything that has stopped. It has not finished. It will if you touch it, and it will not look to see where you are standing.

Two. That means force as well, Pasco.

Three. Touch it again and it goes back. This is not a game. The same bough has been down in the lane eleven times since breakfast, and nobody is any further on with breakfast.

Four. NOBODY touches the big beech. He is to be sitting down for it.

D. Orrick, foreman"),
    d("felling-note", "Pinned up by the big beech", Kind::Letter,
"Not to be let go until I am seated.

I have waited nine hundred years for this tree to get out of the way, and I do not intend to be on the stairs.

~There are no stairs, sir. They are on order. D. O.

Then I shall wait for the stairs. Tie it to something."),
    d("felling-book", "The foreman's day book", Kind::Ledger,
"THURSDAY. Forty-one down by dinner and laid north, so that he can see the river. Wind getting up. Started the big one.

THURSDAY. Wind stopped. So did the big one, and so did everything else. Roped it back to the old beech in the glade, to be safe. It is tarred rope. Pasco is not to smoke near it.

THURSDAY. Counted the rooks. Fifty-two. There has been time to.

THURSDAY. The leaves will bear. Pasco found that out, going after his hat. You can walk up them like a stair until somebody touches them, and then you come down like anybody else.

THURSDAY. Let the big one down and was standing on it when Pasco sent it back up. It does not mind who is on it. I had my dinner up there. You can see the river already, if you lean.

THURSDAY. The men have gone home, to see whether it is Thursday there.

THURSDAY. They will be back for their tools."),
    d("felling-card", "The card on his table", Kind::Letter,
"RESERVED

On the back, in the same hand:

So you are in my chair, and you have had my tree.

I am told that it takes a second and a half. Nine hundred years, and then a second and a half. I should like to know whether it was a good view. I was going to look at it once, and then have the hill moved."),

    d("felling-wait", "A notice, facing a log", Kind::Letter,
"NOBODY GOES ON UP UNTIL I HAVE HAD MY VIEW.

This includes you.

~He is talking to the log, sir or madam. It was rolling, and he told it to stop, and then he told everything to stop. D. O."),

    // The Haul.
    d("haul-orders", "A second notice from the foreman", Kind::Letter,
"THE CARRIAGE

Rope parted at four o'clock on Thursday, which is to say now. The log that was on it went out by the hurdle. Nobody was hurt, because nobody was ever anywhere near it, and that is how it will be put in the book.

If you are in the lane and want to be in the yard: stand well back, and let it finish.

If you are in the yard and want to be on the bank: you have seen what it does when you touch it twice.

D. Orrick"),
    d("haul-loads", "Nailed up by the hoist", Kind::Letter,
"One rope, two loads. I have had both of them by the corner and heaved, and it is no use. Each one is waiting for the other.

Old Tam says that in his father's time they used to stop a runaway by SHOUTING at it. Everybody laughed. He shouted. They both went.

So did everything else between here and the top that was not tied down, and it is why the birch is where it is. Tam says to mind what you have left standing before you open your mouth.

D. O.

~It is not a birch."),
    d("haul-plank", "Beside the plank", Kind::Letter,
"This is NOT how we get up the last bank.

We get up the last bank by the ladder. The ladder is in two halves, and they are both at the top.

Pasco, I know those are your feet.

D. Orrick"),
    d("haul-jib", "On the crane", Kind::Letter,
"The jib stopped on its way down, straight up on end. It will go over if it is let. It reaches the other side and a yard to spare.

What it will not do is wait for anybody. Once it is down, the heel of it is as high up as a house, and there is no getting on.

There is a round slate let into the foot of it, with a brass flower. That is one of his. He had it put there so that he could stroll up and look at the sheave. He did it in his slippers. I have not been right since.

D. O."),
    d("haul-book", "The tally book", Kind::Ledger,
"THURSDAY. Sent down: 212 butts, 90 poles, 1 piano. I did not ask.

THURSDAY. He came by. He wished to know why there were still trees between him and the river. I said because it is a wood. He said it was a very good answer, and that he would think about it, and I was to have the rest down by tea.

THURSDAY. He says he has looked at a great many worlds from the top of them and that there is always something in the way. I said was he going to put them back after. He said put what back.

THURSDAY. We do not know how high this wood is. It is inside, so there must be a ceiling. Pasco threw an axe up, to hear it knock. We have moved dinner to the other side of the yard.

THURSDAY. Sword came up with the kindling. It is no use to anybody, but it splits."),
    d("haul-letter", "A letter, half written", Kind::Letter,
"Dear Hanne,

I am still at work. It is still four o'clock. I know how that sounds.

I have tried to reckon how long it has been by my beard, but it does not grow. By the boots, I should say six years. I have worn out two pair, and I had them mended in the town, and the cobbler said come back Thursday, and we both laughed until we had to sit down.

The men are off home, to see. I said I would stop and mind the tools. That is not why. If it is not Thursday at home then you have had all those years without me, and if it is then you have not missed me yet. I find that as long as I do not go and look it can be the second one.

There is stew in the blue pot. I had put it on low. I think about it a good deal.

~D."),

    // The Slip.
    d("slip-orders", "The quarry notice", Kind::Letter,
"SHOT-FIRING. STAND BACK TO THE TRUNK.

The third shot went on Thursday at four and has been going since. It is quite safe to look at. It is a very loud noise that has not got here.

If you let it go off there is a way through. If you send it back there is not, but there are a great many good flat stones in the air on the far side of it. They will bear. Think about which side you want to be on.

D. Orrick"),
    d("slip-rocks", "A notice by a large rock", Kind::Letter,
"Some things had FINISHED by four o'clock, and some had not. It makes no odds. They will all go back to where they were when it stopped.

That rock had landed. The other one had not.

They want this for a terrace. He is to have a terrace on a hill made of the hill. I said so to his face. He said, 'Yes, that is what I like about it.'

D. O."),
    d("slip-pile", "A notice by the doorway", Kind::Letter,
"These three came down one after another while I watched. Bang, bang, bang.

Pasco has been pulling at the bottom one since Thursday. I have told him and told him. Last in, first out. It is the same as getting four men into a small boat.

D. O."),
    d("slip-last", "The last notice", Kind::Letter,
"I am not going to tell you to ride on it.

Pasco rode on it. He says to bend the knees, to look where you are going, and that he would like to go again. He has been forty times.

It is the only way over. The bridge was going to be made out of the stone.

D. Orrick"),
    d("slip-book", "The shot-firer's book", Kind::Ledger,
"SHOT ONE. Half a box. A good crack. Forty ton.

SHOT TWO. Half a box. Turned up a stone head with a smile on it, which Mr Orrick has asked me to put facing the other way.

SHOT THREE. One box and a half. He was watching. He asked was that all. It is not the sort of thing you should ask a man who has a match in his hand.

Later. It has not come down yet.

Later. He came and stood in front of it with his hands behind him, as close as I am to this book, and looked at it as people look at paintings. He said the last time he had seen one that big it had been a city. Then he said it was a pity about the noise, and that somebody ought to do something about the noise.

Later. I have had my ears stopped with wax for what I make to be eleven years. I am not taking it out. It would be just my luck."),

    // The Bald Crown, and under it.
    d("crown-orders", "A notice on the way up", Kind::Letter,
"NOBODY IS WORKING UP HERE. He says leave it, he likes it bald.

The heath is on fire. It is not burning, mind, it is only on fire. You still cannot walk through it. Old Tam has shown us.

There is a cloud over it with about a pondful in it that has not come down. I have asked nicely.

D. Orrick"),
    d("crown-oak", "A notice near the oak", Kind::Letter,
"This is the tree he was most particular about. NOT TO BE FELLED. It has been hollow since my grandfather's day. You can get in at the back and there is no way in at the front, and we are all on this side.

There was some lightning on its way to it. The cloud was going that way too. I make it that if the one got over there the other would know what to do.

If you are going to stand under it while you find out, leave your boots.

D. O."),
    d("crown-kite", "A notice, in large letters", Kind::Letter,
"THIS KITE IS PRIVIT

It is tied on in TWO plases so dont think you can.

The iron thing was there alredy. It is only heavy, it is not for anything. The kite can lift it up if the wind is good and I let the peg go but I am not aloud because Mr Orrick says there is a hole.

I have to be home at five. I am going to let it out just ONCE more."),
    d("level-orders", "A paper on a board", Kind::Letter,
"TO WHOEVER COMES DOWN HERE AFTER US

There was a stone going down the shaft for a floor when the time stopped. There is also a plate on the far wall of the sort that he likes, so you can walk down. Then there is the stone in your way.

Well, tell it to get on with it. But not from on top. I have seen what happens, and it happened to a sandwich.

D. Orrick"),
    d("level-roof", "Another paper", Kind::Letter,
"The roof is coming in just past here. We have all been walking about on tiptoe since Thursday as if that would help.

Pasco's view is that it cannot fall on you twice.

D. O."),

    // The mill.
    d("mill-river", "A notice by the river", Kind::Letter,
"The bridge was going to be made out of the stone, and the stone is all in the air, so you will have to walk.

It is quite safe. It has stopped. Wipe your feet. Do NOT shout at it while you are on it.

It goes again if you ask it to, and then the mill goes, and so does the hoist, and there is a saw up at the back. But it is a river then and you cannot walk on it. You would think that did not need saying. Pasco.

D. Orrick"),
    d("mill-saw", "A notice by the saw", Kind::Letter,
"That log is ours. It was going to be the lintel over his new front door. It is across OUR gate because the saw stopped.

WANTED BEFORE SHE WILL CUT
1. the river
2. the belt, which Pasco had just thrown at the drum. It has not got there
3. the log not to be tied down. I tied it. That was before I knew.

D. O."),
    d("mill-lock", "A notice by the lock", Kind::Letter,
"Shut the gate when you are IN it and not before.

It fills from the top. It has to have something to fill with.

There were three of us in the punt the first time and nobody at the gate. I have thought about that day a good deal.

D. O."),
    d("mill-flume", "A notice by the flume", Kind::Letter,
"ALL TIMBER FOR THE TOWN GOES DOWN HERE. Not persons.

A piece fell out of the middle at about a quarter past three. That was before, so it has been and gone and fallen. It will go back up if it is asked. I do not pretend to follow it.

This is as far as I go. We are all going home now to see whether it is Thursday there. Keep your arms in.

D. Orrick, foreman
Pasco
Old Tam, his mark"),
    d("mill-book", "The miller's book", Kind::Ledger,
"MON. 14 sacks. TUES. 14 sacks. WEDS. 11, a mouse.

THURS. Nine before dinner. He came in himself at two, with his gloves on, and asked what I would want for the river. I said it was not mine. He said no, but what would I want for it. I said you might as well ask me for the wind. He wrote that down.

THURS. Later. No wheel. Water is there. You could stand a cup on it.

THURS. Mrs Aske's boy has been in for string. I gave him the end of the ball. He says he is going up for an hour, and that he told his mother, and that she was talking.

THURS. I have put Thursday all the way down the page to save time."),

    // The town.
    d("town-washing", "A card on a stick", Kind::Letter,
"PLEASE TAKE YOUR WASHING IN.

Third notice. The gate stuck shut at four with half of us outside of it, and I am seventy-one, and I have gone home over your sheets twice a day since. They bear very well while they are blown out. The pink one came down on Thursday and wants sending back up.

The white one is nothing to do with him. That is just how she does her sheets.

Mrs Tull, at the pump"),
    d("town-balloon", "A playbill", Kind::Letter,
"A S C E N T !

at Four o'Clock precisely
PROFESSOR AMBROSE PELL
will rise from this square to the height of the CLOCK
by means of common FIRE

Ladies may watch.

Under it, in pencil:

~He had not lit it yet. He had gone for a bun. It wants the pan lit, and then the cord burnt through, and you want to be IN it for the second part."),
    d("town-tree", "A large notice", Kind::Letter,
"STAND CLEAR. I mean it about this one.

This is the town beech. It was the last on the list. It was to go down along the square, and the gale got behind it, and it went for Mrs Aske's.

Then it stopped. I do not know what she gave him for it.

It will not stay stopped. He said 'this afternoon', I saw the paper. It is this afternoon until somebody lets go of it, and then it is her roof.

It wants turning. There is half a ton of clock on the end of a cord up there, and I threw a rope.

D. Orrick"),
    d("town-weight", "Under a dinner tin", Kind::Letter,
"Mr Orrick. I was up here to catch the rope and you threw it very well, but it stopped.

It is just there. It is about two feet away. I have been looking at it since Thursday. I did not like to touch it, because of the orders.

If it was on the weight and the weight was to go down the yard it would fetch the tree round like a door. I am sure of it. I have done it with a spoon and a bootlace.

Also there is a waggon in the road down there, of his things.

I am going home now, sir, to see. I would have liked to see it go.

Pasco"),

    // Mrs Aske's.
    d("house-sums", "His sums", Kind::Ledger,
"If a man has 9 apples and gives away 4 how many has he. *5*

If a tree is 60 feet high and falls over how far does it reach. *It depends who is in the way*

If it is 4 o'clock and you have to be home at 5 how long have you got.

~One hour. SEE ME.

Inside the cover:

THINGS TO TAKE UP THE HILL. Kite. String (mill). Bun. Not my coat. Do not say about the window."),
    d("house-tea", "Under the milk jug", Kind::Letter,
"Your tea is on the table. I have put jam.

I am only at the top of the green, where you can see all the way up. I shall see you before you see me.

You are not in trouble. You are in a little trouble.

It is not five yet."),
    d("house-book", "Merel Aske, her book", Kind::Ledger,
"THURSDAY. I heard it go, and I looked up, and it was coming down on the house, and him up in his room with his sums.

There was a gentleman at my elbow. I had not heard him knock. He said, 'Would you like it not to?'

I did not read it. You would not have either.

THURSDAY. It has stopped over the roof. I called up that it was all right. He did not answer. He is cross about the sums.

THURSDAY. I have let him be.

THURSDAY. I have let him be a good while. I took up some toast.

THURSDAY. There is a turnip in the bed.

THURSDAY. He has been out since three. He was never under it.

THURSDAY. I do not think the gentleman told me a lie. I have been through it, and I can not find one. I am taking my tea up the green."),
    d("house-deed", "An agreement", Kind::Stone,
"BETWEEN Merel Aske, householder, and C. Vael

MEREL ASKE GIVES
The rest of the day, and what would have been in it

C. VAEL GIVES
The tree shall not come down upon the house this afternoon

THE AFTERNOON
to last until Mrs Aske has finished her tea

Signed on the kitchen table, at four, in some haste.

~Delivered. C.V.

~The boy was not in. I had met him on the hill at ten past three, and he had asked me to hold the string. She did not ask. I do think people should ask. C.V."),
    d("house-gate", "A card on the gate", Kind::Letter,
"TO THE FAIR

On the green, Thursday, from four o'clock.
Wheel. Slide. Gallopers.
Children half price. Gentlemen with worlds, full price, and they can queue.

~She went up this way with a cup in her hand, sir or madam, and never looked round. If you see it, it is the blue one. D. O."),

    // The shore.
    d("shore-toll", "The toll keeper's notice", Kind::Letter,
"The bar was going UP when it stopped, which is a mercy, because I had been going to put it DOWN.

There is a cart on the road behind it with nobody on it. I do not know whose. It had been left at the top with a stone under the wheel and somebody wanted the stone.

I have worked it out and there is time for me to get out of the way. I have therefore got out of the way.

Would whoever moves the one please think about the other."),
    d("shore-snow", "The watchman's notice", Kind::Letter,
"ROAD CLOSED. SNOW.

It is not from here. There is a wardrobe up in the town with a door that does not shut, and it gets out.

I have laid a fire. I have not lit it, since it is September, and I will not be made a fool of."),
    d("shore-card", "A postcard, not sent", Kind::Letter,
"Dear Aunt,

Weather bracing. There is a wave here which has been about to come over the wall since we sat down, and Gerald will not move the chairs.

They say that if you touch a thing it goes, and that if you touch it again it comes back, and that it does not mind which. Gerald says it is not a toy.

A gentleman in a good coat has been up and down the front all afternoon choosing things. He asked if we were using the sunset."),

    // The fair.
    d("fair-bill", "The bill", Kind::Letter,
"THE FAIR

GALLOPERS. Get on at the front. Let it go round. Get off at the back. That is all there is to it, and they have been doing it for two hundred years.

THE WHEEL. Worked by steam, when there is any.

THE SLIDE. Mats are extra. It is the only way out on the far side, and was put there on purpose, so that people would have to pay for it.

THE BOATS. Up to the brow for the view.

He has been. He went on everything twice, and stood at the top of the wheel for some time with his arms folded, and told me that it was very nearly high enough."),
    d("fair-engine", "The engine driver's notice", Kind::Letter,
"The wheel is off.

It is off because the belt is off, and because the fire is out. The belt came off at four and has been coming off since. I let the fire go out myself. I did not see the sense in burning coal at it.

It only wants lighting, and the belt sent back, and it will run as sweet as a nut. I have gone to see about my wife.

There are PEOPLE who would have got in a car first and then wondered why it did not go."),
    d("fair-slide", "A notice by the bales", Kind::Letter,
"MIND OUT BELOW

A length came off the slide on Thursday and landed in the hay. Nobody was on it. There is a gap half-way down that you will not see until you are in it.

Would whoever is at the TOP kindly look over the side before they set off."),
    d("fair-swing", "A notice by the swing-boats", Kind::Letter,
"It had been at the top of its swing, and then it came down, like they do. So now it is down.

If it were to go back to where it was, and you were sitting in it at the time, you would be a good deal nearer the view.

Step OUT at the top. Do not wait to be asked."),
    d("fair-tally", "The showman's slate", Kind::Ledger,
"THURS. Gallopers, 11 rides. Wheel, 6. Slide, 30, and one boy 9 times without paying, over the back.

THURS. The gentleman wished to know what it would cost to keep it. I said keep what. He said this, the noise, all of it. I said you cannot keep a fair, sir, you can only have one.

He said he would see about that.

THURS. Quiet."),
    d("train-rules", "The rules of the ghost train", Kind::Letter,
"Arms IN. Legs IN. Heads are at your own discretion.

The ghosts are boards. The bats are leather. The gentleman on the piano is real but he is past minding.

Do not feed the spider. It is what opens the MOUTH, by its own weight, on the way down, and it will not do it if it has had its dinner.

If the car stops, the car has stopped."),
    d("train-fire", "In case of fire", Kind::Letter,
"IN CASE OF FIRE the doors will open by themselves. There is a cord, and a candle under the cord.

We have not had a fire.

It has been pointed out to me, by a gentleman going round for the second time, that the candle is not lit, and that in case of fire we should therefore all be burned. I said that if there were a fire the candle would be the least of it.

He laughed for some time. I did not care for it."),
    d("fair-bench", "A card, left on the bench", Kind::Letter,
"I sat with her for a little. She makes a good cup of tea and had forgotten she was holding it.

She asked me had I seen a boy. I said that I had. She asked me where, and I pointed, and she stood up.

It is a great pity about the cup. It was almost the whole of the arrangement.

~C. V."),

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

~Received: a letter saying he is happy, in a hand that is not his. It has one R in Marrable.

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

We, three hundred and fifteen of your pilgrims, the snow having come early, humbly beg leave of the Provost to shelter in his porch until the thaw.

~Granted. The porch is deep enough for sixty.

~I leave it to you which sixty. C.V."),
    d("bell", "The chapel bell", Kind::Stone,
"TOBIAH CRANE MADE ME

I WAKE THE BAKER

I BURY THE REST"),
    d("sexton", "On the sexton's wall", Kind::Ledger,
"Written straight on to the plaster, in charcoal, by someone used to being brief.

Ninth of the month. Sat up with my back. A little after seven I saw the great door open.

It opened about the width of a person. I had not heard it. Those hinges are as thick as I am, and nobody has oiled them since they were hung.

Went up with a lamp. There is dust on our side of the sill as deep as my thumb and no mark in it. On his side the floor had been swept.

Told the Kneelers he has opened it. Told the Ashen it has rusted through. Both thanked me.

~I have started sleeping in the chapel again. I would like it noted that there is a perfectly good bed in the lodge."),
    d("register", "The porter's register", Kind::Ledger,
"A visitors' book, ruled in four columns: name, of where, purpose, room.

Anselm Quay, of the Exchange. To discuss the sea. Not staying.

Hanne Corrow, of Harrowmere. Astronomy. Room 214.

~Give her the one with the window. C.V.

Pell Marable, of the valley. Lamps. Room, none; there is a cupboard.

Odile, of the steps. To look round. The room is left blank, and the ink has been blotted by somebody careful.

The next line is yours. No name yet, and nothing under purpose. Under room, in a hand you have seen before, it already says 712."),
    d("statue", "The card by the statue", Kind::Letter,
"AN ANGEL, FROM THE LIFE
Marble, with ironwork.

The sculptor said she could not carve what she had never seen, so I had her shown. She was fourteen years over it, and in all that time asked for nothing except that the window be kept shut.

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

First row. Fifty-three coats, left by people who said they would be ten minutes.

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

Fourteenth. The plate wants three of the irons on it before the gate will go up and stay up. Two irons and one of us does as well. We used Tibb, who was flattered.

Fifteenth. Nobody can carry an iron across the room. That is what they are for.

Nineteenth. Tibb asked whether the plate can tell the difference between Tibb and an iron. We said no. It was a joke.

Twenty-second. Has anyone seen Tibb?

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

Great Love, a Life. The author asks us to say that everybody in it was extremely useful.

Against Heaven, volumes 1 to 211. Volume 212 is promised for the spring.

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

Offered, the answers for Monday's paper. Wanted, anything about Dorrit.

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

Chance of Dorrit lending me ten marks, 31. If I bring up the baths, 88.

Brought it up.

Slept thirteen days on the warm pipe. Left a skin there. Matron was very civil.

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
    d("pillow-night", "The card on the pillow, evening", Kind::Letter,
"Good night.

We have guessed at the pillows. If they are wrong, say so. Out loud is enough.

The soup will stay hot until you want it.

You will be called at twelve minutes past seven."),
    d("pillow-day", "The card on the pillow, morning", Kind::Letter,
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
"One short letter, tried a dozen times over, by somebody learning another person's handwriting.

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

A shutter comes loose on the third floor of the nearest house. You watch it swing shut, and hit the stone, and stay there.

It takes you a moment to notice that you did not hear it.

You try the gate. The chain, when you look into it, goes twice round one leaf and not at all round the other. What holds the two together is a few turns of tarred cord, and a very good knot.

It does not rattle, either."),
    d("greenwood", "By water", Kind::Letter,
"You untie it yourself. There is nobody to pay.

The boat knows the way, or the water does. Behind you the tower gets smaller, which you had not seen it do before: one stone roof, a rail, a bench, standing in the sea as if somebody had put them down for a moment.

The bell goes again while you can still see the rail. It does not sound far off. A dog answers it, under the keel, and then a great many people all talking at once.

Ahead there are trees down to the water, and a gate, open. The light through them is thick and yellow and comes in from the side. It has been about to be evening the whole way over.

You can smell hay, and something baking."),
    d("inverted", "By the rail", Kind::Letter,
"You take hold. It is cold, and worn thin along the top, where everybody has had hold of it.

The gate is not locked. It is only heavy, and hung so that it falls shut upwards. Past it the street goes on, lamp after lamp, with the doorsteps scrubbed and the numbers polished, and under the lamps a great many stars.

You look back once. The well is a round hole in the road with a railing by it, like any other hole in any other road. A small piece of evening is lying at the bottom, and a leaf comes up out of it, and goes on up.

Somebody has chalked on the pavement, in capitals, where a person would see it who had just let go:

I DID SAY."),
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
    d("guest-ledger", "The hotel register", Kind::Ledger,
"Ruled for guest, room, and remarks. There is no column for leaving.

One gentleman, who has taken forty rooms and signed for each in a different hand. They nod to one another at breakfast. We are not to say that we have noticed.

A scholar with a number of snakes. Asked for a very large bath, and then for privacy, and then for a thermometer.

A gentleman with a cicada pinned in his hat. Says he stopped here five hundred years ago and will take the good spoon again. He was right about the spoon.

Miss Corrow, of Harrowmere. Wanted a window with a sky in it. We have moved her up. She was very quiet about it.

Mr Marrable. Staff side.

712. Your name, today's date, and your own handwriting, down to the way you cross the sevens. The ink is dry.

You turn back a page. 712. You turn back ten.

~They always look. Do leave the pen where they can reach it. C.V."),
    d("dinner", "The menu", Kind::Letter,
"Six cards, all in the one hand, and a menu leaning on the candlestick.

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
    // The Drowned Exchange.
    d("harbour-notice", "Pasted under the notice", Kind::Letter,
"BY ORDER OF THE CORPORATION

The sea having been put out of reach, harbour dues are suspended, and so are the ships.

Masters may collect their anchors from the sand on any weekday.

Children are not to throw things up at it.

Persons wishing to complain should do so aloud, at the Exchange, between the hours of nine and four.

~That last was not a joke when we printed it. I. Tarrow, for the Harbour."),
    d("tide-book", "The tide book", Kind::Ledger,
"High water, 6.12 in the morning. High water, 6.40 in the evening.

High water, 6.58. High water, 7.21.

High water.

High water. It hasn't come down since Tuesday. It hasn't come down on anybody, I mean. It is up there and we are down here and the boats are sitting in the street.

High water. Rang the bell for it as usual. Nothing. Thought it was my ears. Dropped the big inkwell to see.

High water. There is a man come to take the bell away, for its safety. He had a receipt. I signed the receipt. I've thought about that.

High water. High water. High water.

You turn to the end. It is today's date, twice, and the pen is still wet.

~I put it down every day regardless. If it ever does anything else there ought to be somebody who noticed. I.T."),
    d("ships-log", "The log of the Patient Margit", Kind::Ledger,
"Six days out with salt and lamp oil. Light airs. Raised the harbour light at dusk.

Took soundings at the bar. Twelve fathoms. Ten. Eight. Five. None.

I should like to be exact about this. We did not run aground. The ground was where it always was. It was the other thing that left.

We came down quite slowly, and upright, and lay over afterwards, between the chandler's and a public house. A gentleman on the second floor passed us in through his window.

Mate asks what to enter for our position. Have entered, Fish Street.

All hands paid off. The cook will not leave, as he has bread in.

~Hung lamps on her, bow and stern. She's still a hazard to shipping."),
    d("market-book", "The market porters' book", Kind::Ledger,
"MONDAY. Twenty-six stalls, twenty-four crying. You could hear us at the lighthouse.

TUESDAY. Twenty-six stalls. Everybody pointing.

WEDNESDAY. Pointing is no good for herring. You point at one and they give you the one next to it.

FRIDAY. Came in and found a net over the bell. Wet through, and a leak let in at the roof to keep it wet. Whoever did it was very thorough and left the place cleaner than he found it.

If the flap up top were shut it would dry in a minute, the lamps are that hot. It used to shut when you called up to it. Any note would do. Old Beck did it with a sneeze.

Well.

~Somebody asked me today, on her fingers, what I missed. I said being interrupted."),
    d("bond-book", "The bond book", Kind::Ledger,
"GOODS HELD FOR C.V., NOT TO BE OPENED, SHAKEN OR SPOKEN TO.

In, one bell, bronze, from the harbour. Weight as stated. Dropped it on the stairs to see. Nothing.

In, seventeen crates, various. One of them put out a note, asking for water.

In, one carpet. Will not stay down. Have tied it to the floor.

In, a needle. Six men and a cart.

Out, nothing. Nothing has ever gone out. I raised this with him and he seemed surprised that anybody would want to.

~The bell's cage goes up when the weight comes down, and the weight hangs on a cord, and the cord is in a tin box where nobody can get a knife to it. The lid is one of his. It opens for a song, he says, and then he looks round at us all, and laughs. J. Orrin, storeman."),
    d("box-memo", "About the tin box", Kind::Letter,
"To the storeman.

You ask what happens if the lid should stick. It will not stick. It listens for one note, and there is not a throat in this city that can give it.

You ask what happens if there should be a fire. There is a cord in there soaked in tar. I should have thought it was obvious what happens.

You ask whether you might have a chair.

C.V.

~No chair came. I bring a crate up from the back, the one that is always warm. J.O."),
    d("store-list", "What is up here", Kind::Ledger,
"In his own hand, very fast, with blots. There are no quantities.

The door from that untidy castle. It still thinks it goes somewhere.

The iron thing. Its owner put it down to sleep and I thought, he'll be so much lighter. He came after it for the best part of a month. I have never been so well chased.

Somebody's wardrobe. Do not put anything in it that you want warm.

The trunk. It followed me home.

The needle, from the bottom of a sea a good deal larger than this one. I asked the old king for something small.

A mortar, with the broom. She will have flown after it by now, in something else.

The stone. Everyone pulls at it. There was never anything in it but a slot; I had the other part out years ago, to slice a pie.

The box with the sheep. I have not looked. One mustn't.

~I had them all on plinths, once, with cards. It looked like boasting. Now it looks like a man who has not got round to unpacking, and I find people are much more frightened."),
    d("declarations", "The book of declarations", Kind::Ledger,
"HAVE YOU ANYTHING TO DECLARE?

A cheese. Duty paid.

Two finches in a cage. Assessed as finches. On inspection, not singing. Reassessed as ornaments.

One cough, brought in by a sailor. Seized.

A quantity of laughter, in a child, undeclared. The child was very polite about it. Seized.

One hundred and six footsteps, being those of the inspecting officer. Seized. He continues to use the feet.

A sneeze. Lost in the post.

~The tall gentlemen came on a Thursday with their own pens. They don't take lunch. They have never once made a mistake, and I've begun leaving them small ones to find, as you would put out crumbs. Under-clerk Moll Pavey."),
    d("waiting-ticket", "Left on the bench", Kind::Letter,
"A ticket, number 4,118. On the back, in pencil, small, and going round the edges when it ran out of room:

They're on 9.

I've been watching. When one looks up it's slow. The head comes first and then it just looks for a bit, like somebody trying to remember your name. There's time to get behind something. There's time to finish your sandwich.

They don't hurt you. My sister's been walked to the harbour six times. She says it's quite nice to be taken by the arm.

Noise puts them off. Not that anybody has any. A dog barked in here the first day, one that had only just come ashore, and all three of them sat down and went straight back to page one.

There's a slate on the ceiling. I expect it's damp.

~They're on 10."),
    d("moon-ledger", "The moon ledger", Kind::Ledger,
"MOONS, SMALL. To be weighed dry.

One, silver, from over a lake. Four pounds two ounces. A gentleman had written to it every night for thirty years. Letters enclosed. Not weighed.

One, red, from a place with two. They manage.

One, paper, from a theatre. I could not tell until I had it home. Beautiful work. Four ounces.

One, full, stolen by request. The young lady said that nobody could. Ten pounds, and she had gone to bed.

One, cracked. It was like that.

HARROWMERE, whole sky. See under Harrowmere. The scales were not up to it.

~Whoever is doing these sums, a moon weighs less when it is looked at. Have it done again with their eyes shut. C.V."),
    d("escort-slip", "A slip of paper", Kind::Letter,
"It is printed. The gaps have been filled in, in a beautiful hand.

THE AUDITORS PRESENT THEIR COMPLIMENTS

and regret that you were found

in: the city

during: hours

carrying on: walking

You have been returned to the harbour. No charge is made for this. Your visit has been entered under Miscellaneous, and the page has been balanced.

Kindly do not do it again until you do it again."),
    d("quay-letter", "On Anselm Quay's desk", Kind::Letter,
"My dear Vael,

I write because I must; you'll appreciate that.

It is all just as you said. The sea has not come over the wall. Nobody has gone out on it and not come back. I had twenty-two names in the chapel from the winter before, and I have not had to add one.

You asked what I would give, and I said, anything, we shall hardly need a bell if there is no flood to ring it for. You laughed and said you would take the bell, then, and whatever it was attached to.

I thought you meant the rope.

My granddaughter was born on Sunday. She is well. She opened her mouth, and we all waited.

I am told there is a clause. I have read it so often that I could recite it.

A. Quay

~Not sent. It was on the desk when I called, so I read it. He writes a good plain letter. C.V."),
    d("jar-labels", "The labels", Kind::Letter,
"They are all in the one hand. The jars are not quite empty, if you hold one to the lamp.

Rain on the Corn Hall roof.

Bells, eleven o'clock, late.

Fish Street, entire, a Saturday.

A man trying not to laugh in church.

The door of number 9.

Gulls. Can't think why I kept these.

Two people who believed the wall was thicker.

Somebody calling a child in, from a long way off, not worried yet.

~One label is newer than the rest and the ink has run. It says, Quay, A. He tried to take it back. It was mostly breath."),
    d("charter", "The Charter of Sale", Kind::Ledger,
"BETWEEN the City of the Exchange, by its Master, Anselm Quay, for the one part, AND Casimir Vael, gentleman, for the other.

THE CITY SELLS its voice: to wit, all bells, cries, songs, quarrels, footfalls, shutters, weather, and the sound of its own name; the same to be delivered at once and kept quiet for ever.

THE GENTLEMAN PAYS safety from the sea, in perpetuity.

IN WITNESS, A. Quay. I. Tarrow, for the Harbour.

~Safety from the sea in perpetuity: delivered. They are quite safe. Nothing will ever drown here again. C.V.

You turn it over. There is a clause on the back, in smaller writing, where anybody might have looked.

PROVIDED THAT the silence be kept by the vendor. Should the City be heard three times in one day, by means of its own bells, then it was never properly sold, and the goods revert.

~He asked for that himself, poor man. He wanted there to be a way. I said by all means, put it in; and then I went round and saw to the bells."),
    d("lookout-book", "The lookout's book", Kind::Ledger,
"Kept on the bench, for whoever has the watch.

Nothing to report. The sea is where it was put.

Nothing to report. Saw the Greenwood, across the water. Sun low, about four o'clock.

Nothing. Greenwood. About four o'clock.

Came up at midnight, to be sure. Stars on our side. Over there, about four o'clock, and somebody cutting hay.

Took a boat over, for the interest of it. A very nice woman gave me tea and asked if I would be staying until tomorrow, and all the others looked at her.

~Back in time for supper, though I'd had tea five times. If you go, take a watch, and don't show it to them."),
    d("quay-card", "The back of a place card", Kind::Letter,
"It is the usual hand on the front. On the back it is a different one, large and rather shaken.

I have asked for the salt. Out loud. I should like it known that I said please, and that the whole table put down its forks.

Then I asked for it again, because I could.

Mrs Holt has passed it.

If you are the person who has been ringing our bells: there is a small girl on Fish Street, four months old, and I am told that nobody has had any sleep since. I cannot tell you how well they all look.

A. Quay

~Well, well. Third clause, reverse side. Somebody turned it over. C.V."),
    // The Greenwood.
    d("ferry-book", "The ferry book", Kind::Ledger,
"One line to a crossing. That is the rule, and I did not make it.

OUT. Two sisters, for the herring market.

BACK. Two sisters. No herring. They say there is no market there now, only water, and that you can hear it.

OUT. Mr Vael, with a small case. Tipped.

BACK. Mr Vael, with the same case, carrying it as though it were full. Asked for the tip.

OUT. Nobody. It went without me.

BACK. Nobody, and lower in the water.

BACK. A young man with a box, who says he has been away three days. He gave me his mother's name and I had to tell him I did not know the street. He is sitting on the shore.

OUT. Nobody.

BACK. Nobody.

~The young man has gone. He has left the box. I have not touched it, and I should not think you need telling.

~I used to put the hour as well. It is the same hour all the way down."),
    d("gate-book", "The gate book", Kind::Ledger,
"MONDAY. Opened at sunrise, twenty to six. Shut at three, so that everybody is home for their tea.

TUESDAY. Opened. Shut.

WEDNESDAY. Opened. A gentleman came in by the wood gate about two, admired my pears, and asked what time I made it. I said he could see for himself. He looked at the dial for a good while. He said it was the most trusting thing he had ever met.

WEDNESDAY. Gone three. Shut.

WEDNESDAY. Still gone three.

WEDNESDAY. Lit the lamp to do my books by and stood it by the dial to have both hands. The gate flew open and nearly had Mrs Pell off her bicycle. Moved the lamp. Gate shut. Moved it back. Open. Told the Council, who have put theirs under glass.

~It goes by the nearest light and always did. There was only ever the one to go by. The shadow falls away from the light, and wherever it falls, that is what time it is.

~If you want it to stay so, it is the lamp that has to stay. You can go where you like."),
    d("green-vote", "Result of the vote", Kind::Letter,
"THE QUESTION BEING, That this town have an evening.

For, 214.
Against, 1.

The terms call for all of us. The vote will be taken again tomorrow.

~For, 214. Against, 1.

~For, 214. Against, 1.

It goes on like that to the foot of the sheet, and there are a good many sheets under it.

~Corin says to put down that he is not old enough to vote, and that he has asked twice."),
    d("green-fete", "The bill", Kind::Letter,
"MIDSUMMER EVENING, on the Green

at five o'clock

TEA. RACES. THE BAND, if Mr Hob can be got away from the shop.

LANTERNS, to be lit at dusk by the Lampman.

FIREWORKS when it is dark enough. Please be patient.

~We are being patient."),
    d("green-lost", "Lost and found", Kind::Letter,
"LOST. The blade off the orchard sundial. Bronze, shaped like half a leaf, and about as long as your hand. Last seen making itself useful at a tea party. Nothing in the orchard has moved since and the bees are beside themselves. Look in your cutlery. A. Pell.

LOST. The mill ladder.

FOUND. One crank handle, iron, with a square socket. The owner may have it back by saying what it winds. Apply to the Lampman. Back at five.

LOST. One evening. Sentimental value."),
    d("green-card", "The card by the empty place", Kind::Letter,
"Corin

~If he is well enough to come down. Keep him the piece in the middle. Merel Aske"),
    d("orchard-book", "The orchard book", Kind::Ledger,
"BEES. Up at six, abed by eight, and nobody goes in to them in between. They know very well whose orchard it is.

THE HOOK in with the bees is for the lantern. Lit and hung there it calls the dial five, and that calls the pickers in. It only wants doing the once, so I do it before they are up. Or after they are down.

THE LANTERN. Lent to Corin for his lookout. He says he has need of it for reading. He can read by the window like other people.

THE NIGHT BEAN. Planted at the foot of the lookout for him, when his ladder was sent for. It is up as soon as it is properly dark, and gone back down by breakfast. I said, then you can only get up there at night. He said, yes.

THE BLADE. Lent to the Green for the tea, as they had a cake and nothing to cut it with. It was only going to be for the afternoon.

~Everything has stopped. I came back in for my hat and it was on its way to the ground."),
    d("corin-list", "A list", Kind::Letter,
"THINGS TO SEE WHEN IT GETS DARK
by Corin Aske, nine

1. A star.
2. Another one, to compare.
3. Bats.
4. If the moon goes all the way round.
5. The lamps from up here with everybody under them.
6. An owl that is not in a book.
7. What I look like in the window.
8. What everybody does.

~I have done all the Latin names. I could say good evening to any of them."),
    d("corin-letter", "A letter, in a round hand", Kind::Letter,
"Dear Mr Tallow,

Is it true you have been behind the sky. Pim says you have but Pim says things.

If it is true please could you do the stars one time. It would not have to be all of them. I would be very quick. I am awake anyway, I have been awake since dinner.

I made some with a pin but they do not go anywhere.

Yours faithfully
Corin Aske (9)

~Not allowed. Asked twice. J.T."),
    d("lamp-rules", "To put the day away", Kind::Stone,
"1. NIGHT first. It is in two halves. The left-hand half is tied up with a cord, and there has never been a knot in it that would undo. The right-hand half only wants weight on it.

2. STARS. They are lit already and only want uncovering. Ring the rail, and give it back the note it gave you. Do not use a stick.

3. SUN. Take the chock from under her. Never before 1 and 2, or there is nothing up there at all, and people notice.

4. She will not go down by herself. She hangs against the basket. Get in the basket.

5. Kettle.

~Not since he came. J. Tallow, Lampman"),
    d("lamp-log", "The Lampman's day book", Kind::Ledger,
"Sun up five and twenty past. Wiped the glass. Sun down quarter to nine. Stars all right but for the hen, which wants a new tin.

Sun up five and twenty past. Down quarter to nine. Moon left out by mistake.

Gentleman came about the sun. I said she goes down at quarter to nine. He said not today.

He has sent a man up with a wedge. It has his letters on. I said when do I take it out. The man said you will be told.

Four o'clock. People very pleased. Bowls till they were tired of it.

Four o'clock.

Four o'clock. Went up to dust her.

The boys have had the ladder. They wanted to see was there anything behind. I have wound the stair up and brought the crank home. I am the only one can get to it here, unless they have learned to walk up a wall.

She could do with a rest. You can see it if you look at her sideways.

~If anybody has got up here for the crank: it is five o'clock at last, and I have gone to see about some tea."),
    d("evenings-book", "Evenings, received", Kind::Ledger,
"GREENWOOD. Evenings, one daily, delivered to the back door. C.V.

1st. Read.

2nd. Read.

3rd. Sat in the window with it open. They come with everything still in. This one had swifts, and two people being called in to supper, who did not want to come.

4th. Read.

9th. Slept through it. They are very good for that.

10th. The same.

31st. Had three at once, to see. It does not last any longer. It is only thicker.

40th. Rain. Sent it back. They sent it again.

112th. I find I have not been opening them. They stack.

~They are in the long cellar, on the left, behind the harvests. Must remember to use some.

~Sir, that is the whole of my working life you have got down there. J. Tallow

~So it is. You may have the 40th. C.V."),
    d("aske-book", "An exercise book", Kind::Ledger,
"It is still this afternoon, and he is still here. I put that first every time.

He asks is it bedtime. I say not yet. He used to be pleased.

He has read all the books. He has beaten me at draughts nine thousand times. I stopped letting him win some while ago.

He is no better. I had thought that would come with it. It turns out to be a separate thing, and I did not ask for it.

He wanted to know what stars are for. I said, for finding the way home in the dark. He said he had never been out in the dark, so how would he know which way that was.

They were very good about the vote. It was meant to be secret. There are two hundred and fifteen of us, and every one of them still wishes me good afternoon."),
    d("aske-deed", "An agreement", Kind::Stone,
"BETWEEN the Town of the Greenwood, by its head, Merel Aske, and C. Vael

THE TOWN GIVES
its evenings, and all that commonly comes after them, for good

C. VAEL GIVES
The boy shall not die this afternoon

Signed in the kitchen, at four. One witness, asleep.

~Delivered. C.V.

~I wish it noted that I was asked for this afternoon. I had come prepared to go to a week. C.V."),
    d("night-book", "What is written in the book", Kind::Ledger,
"I have kept this corner back. It is in the terms, for anybody who reads to the end of terms: *the whole of the afternoon, excepting so much as lies west of the Green and has a hedge round it.*

One does want a night now and then. I have them from all over. There is one where the stars are sewn on and you can see the stitches. There is one with three moons, who are not on speaking terms. There is one I had to give back, as something in it was still using it.

This is the plainest I own. It has the one moon, and some owls. They had it lying about at the end of every day, for nothing, and went indoors and drew the curtains.

I would not call it a bargain. I would say nobody had thought to put a price on it, so I put a low one.

~The lamp stays where it is. The hedges go by it. C.V."),
    d("night-letter", "A letter, used to keep the place", Kind::Letter,
"Sir,

I am told there is a part of the garden where it still gets dark.

My son would like to see it. He is nine and does as he is asked. It need not be a whole night. He would stand where you told him, and I would bring him straight home again.

I have asked for very little since we signed.

Merel Aske

~Certainly. Any evening. C.V."),
    d("mill-book", "The miller's day book", Kind::Ledger,
"Ground eleven sacks. Pond down to the sill by half past ten, the same as every day, and she stopped, the same as every day. Ate my bread.

The boy has been up on the wheel again. There is a plumb stone on either side of it, from when my father had the greasing to do, and he stands on one and lets her carry him up to the loft door as cool as a bishop. I said I would tell his mother. He said it was her who showed him.

The Lampman has brought me an old lamp of his, on a stand. He says a good lamp is a piece of the sun that does as it is told. He set it at the front window to show me. Shutters open, lamp on the garden dial, and it was five o'clock down there, from up here, and the lilies were thinking about it.

I said that would be handy, if ever I wanted to knock off.

~Swung it to the wall after, so that nobody does it by accident.

The shutters have lost their catch and stay shut out of habit. You have to sing out to them, and then they go off like pigeons.

Four o'clock. No water.

Four o'clock. I have turned over, but it is the same page."),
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
    "She writes: \"The tall ones aren't unkind. They'll take your arm and bring you back here. Don't run, they notice running. If one looks at you, sing. I can't hear it but THEY can.\"",
    "She rubs the slate with her cuff and writes: \"Nobody has rung anything since. I only do tides.\"",
];
pub const CLERK_TWO: &[&str] = &[
    "She has her palm flat on the counter. She writes: \"That was a bell. Don't tell me it wasn't.\"",
    "She writes: \"His store is the brick one, on your right going up. Barred on the INSIDE. There's a loading door upstairs and one of his plates beside it.\"",
    "She writes: \"Bring ours back to the frame and it will know what to do. It's lighter than it looks. Set it down if they turn round.\"",
];
pub const CLERK_THREE: &[&str] = &[
    "She writes: \"Two!\" and underlines it, and goes over the line again.",
    "She writes: \"Custom House, on your left going up, his face over the door. They sit and count. I have never once seen one of them look at a ceiling.\"",
];
/// The same, for whoever went about it in some other order.
pub const CLERK_OURS_FIRST: &[&str] = &[
    "She has both hands flat on the counter. She writes: \"That was OURS. Right in front of me. Don't tell me it wasn't.\"",
    "She writes: \"Two more. The market's has a net on it, on your left going up, under the big roof. They keep the net wet. You'd only do that if you were afraid of somebody with a match.\"",
    "She writes: \"The other's in the Custom House, his face over the door. They sit and count. I have never once seen one of them look at a ceiling.\"",
];
pub const CLERK_CUSTOM_FIRST: &[&str] = &[
    "She writes: \"That was the Custom House.\" She looks at it, and adds: \"You were meant to leave that one till last. It's the hard one.\"",
    "She writes: \"The market's has a net on it, on your left going up, under the big roof. They keep the net wet. You'd only do that if you were afraid of somebody with a match.\"",
    "She writes: \"Ours is in his store, the brick one, on your right going up. Barred on the INSIDE. There's a loading door upstairs and one of his plates beside it. Bring it back to the frame and it will know what to do.\"",
];
pub const CLERK_OURS_LEFT: &[&str] = &[
    "She writes: \"Two!\" and underlines it, and goes over the line again.",
    "She writes: \"That leaves ours. His store is the brick one, on your right going up. Barred on the INSIDE. There's a loading door upstairs and one of his plates beside it.\"",
    "She writes: \"Bring ours back to the frame and it will know what to do. It's lighter than it looks. Set it down if they turn round.\"",
];
pub const CLERK_MARKET_LEFT: &[&str] = &[
    "She writes: \"Two!\" and underlines it, and goes over the line again.",
    "She writes: \"That leaves the market's, on your left going up, under the big roof. It has a net on it, and they keep the net wet. You'd only do that if you were afraid of somebody with a match.\"",
];
pub const CLERK_HUNG: &[&str] = &[
    "She points past your shoulder with the chalk. She writes: \"I had to sign for that. Go and lean on it.\"",
    "She writes: \"I'd do it myself, but then there'd be nobody at the counter.\"",
];
pub const CLERK_FOUR: &[&str] = &[
    "She writes: \"The vault's at the back of the Exchange. Anselm Quay signed it. I witnessed it. I thought it was about the fishing.\"",
    "She writes: \"If it says what I think it says, you've already done it.\"",
];
pub const CLERK_FIVE: &[&str] = &[
    "She opens her mouth, shuts it, and looks behind her to see who is listening. \"High,\" she says. \"Water.\" It comes out like a hinge.",
    "\"Forty years I've had something to say to that man,\" says the clerk, \"and now I've got the voice I can't think how it started.\"",
    "\"Mind the steps,\" says the clerk, to nobody, for the pleasure of it. \"Mind the steps. Mind the steps.\"",
    "\"Master Quay's still up at that hotel, at his dinner,\" says the clerk. \"He's sent down to say so. He sent it by shouting.\"",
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
    "Something in there is chewing. You can feel it through the boards.",
];
/// The same crate, once there are sounds again.
pub const CRATE_HEARD: &[&str] = &["There is a small sound of chewing. It stops when you listen."];
pub const TRUNK: &[&str] = &[
    "Fourteen bare feet. One of them moves a little to the left.",
    "You put the sheet back down. All the feet have turned to point at you.",
];
pub const SPARE_DOOR: &[&str] = &[
    "The pointer goes round to red. Nothing happens, except that the crack underneath now has daylight in it, and part of a street.",
    "Blue: rain. Yellow: a hillside, by the smell. You leave it on black for a moment and then you turn it back rather quickly.",
];
pub const NEEDLE: &[&str] = &[
    "You take hold of it between finger and thumb and lift. The table bows. A plank in the floor bows. The needle stays where it is.",
    "It is a gold-tipped needle that weighs about as much as the ship. You wonder what it is like when it is not being a needle.",
];
pub const SLATS: &[&str] = &["Oak slats, shut tight, and bronze behind them. You rap one with a knuckle, and all six of them shiver."];
pub const VAULT_SHUT: &[&str] = &[
    "Three bolts, each as thick as your wrist, each with the name of a bell on it. There is no keyhole. There is nowhere there has ever been a keyhole.",
    "You turn the wheel. It turns very easily and does nothing, like most of the things he leaves out for people.",
];
