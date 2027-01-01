# The Greenwood: what is being built

**To be replaced.** The user found this floor dull and wants a different Greenwood. See
`docs/FLOOR_IDEAS.md`. What follows describes what is in the game until then.

Milestone 7, the second Bargained City. It sold its time, and it is always about four in the
afternoon. This is the working plan. Tick things off as they are done and tested.

## To beat

The Exchange takes the scripted player 5.7 minutes and has nine puzzles. This floor was to have at
least eight minutes and thirteen puzzles. It has 10.1 minutes and seventeen. The next one starts
from there.

## The one rule

**A garden believes its sundial, and a sundial believes the nearest light.** The sun has not
moved for nine hundred years, so every dial says four. Hold a flame near one and its shadow
swings away from the flame, the garden goes to whatever hour the shadow lies on, and the sky
over that garden goes with it. Take the flame away and it goes back to four.

What follows from it, each met once by itself before it is needed with something else:

1. A light that follows you turns the hour as you walk round the dial.
2. A light that was sent, or a lamp on a bracket, holds the hour while you are elsewhere.
3. The nearest flame wins.
4. A beam will do, from any distance.
5. A dial without its blade has no hour. Nothing in that garden moves at all.
6. The sun is only the largest light. Move that, and every dial in the city moves.

The end of the floor is the first lesson again, at full size.

## What happened here

Merel Aske, head of the city, had a son of nine who was not expected to live out the evening.
She sold the evening. The clause is his: *The boy shall not die this afternoon. Delivered.* He
had the sun stopped at four, and every evening the city has been owed since has gone to his own
account. The ledger of how he spent them is in the loft. Mostly he read. Some he slept through.

The town has voted on it since: 214 for having an evening, 1 against. The boy would like to see
the stars. Nobody says what follows from giving it back, and the game does not either: at the end
the bed is empty, the window is open, and two people a long way off are looking up.

Rules for the writing: always "Merel Aske" in full, never an initial (who M. is stays open). None of
the brief's open questions is touched. Nobody is met here; the tide clerk was one floor ago. The
townspeople sat down to tea so long ago that the hedge has grown over them, and someone still
clips it. They turn their heads when nobody is looking. When the evening comes the hedges are hollow.

## Places, in order

| | Place | What it is for | Puzzles |
|---|---|---|---|
| | High Water, and the crossing | The boat goes over by itself. Shore, ride, a lamp-post in the wood | |
| 1 | Porter's garden | The lesson. The town gate shuts at three. | Tell the dial it is earlier (1). Leave the light behind and get through (2). Lamp on an arm, pushed to five (3) |
| 2 | The Green | Hub. Timber houses, the Long Oak, a tea table, a clock with four small faces. Every shop says BACK AT FIVE. A dark square in the sky, with a ladder | |
| 3 | Water garden | A pond that is full at dawn and empty by five. Lilies open by day | Cross at nine, when the water is still high and the lilies are already open (4) |
| 4 | The mill, in the water garden | | Ride the wheel up by its plumb plate, stopping it by the hour (5). The miller's lamp, whose beam tells the dial five (6) |
| 5 | Orchard | No blade in its dial: peaches hang in the air half-way down | Find the blade, which is cutting cake on the Green (7). The bean that grows by night lifts whoever stands on it (8). Hang the lantern past the bees (9) |
| 6 | Night garden | He kept one corner at midnight for himself | A maze whose ways are open at different hours (10). Get a light nearer the blade than his is (11) |
| | Five o'clock | The four dials agree, the clock strikes, the shops open | |
| 7 | Lampman's, and the end house | Who looked after the sun. The boy's room | The crank, and what it fits (12) |
| 8 | The Long Oak | Walk up the trunk | Plates and limbs, up to the hatch (13) |
| 9 | The loft over the afternoon | The back of the sky: ropes, a moon under a dust sheet, night rolled up on a batten | Let down the night (14). Light the stars (15). Free the sun (16) |
| | The ride down | In a basket, with the evening coming on below | |
| 10 | The Green by night | Lamps, hollow hedges, the empty bed | |
| | The well | At the bottom, a street the wrong way up, with its lights on | |

## Easter eggs (recognisable, never named)

A street lamp alight among the trees, with snow round its foot and nowhere else. A lacquer box
on the shore, tied with cord. A hat with its price still on, and something asleep in a teapot. A
peach tree fenced off, due to fruit once in three thousand years, this afternoon; someone has
been at it. A tortoise with letters on its shell. A square of flattened grass the size of a
cottage, and the tracks of a very large hen.

## What the engine gained

`DEVELOPMENT.md` says how each of these works.

- [x] `Dial`: which light it believes, and the hour it says. Saved.
- [x] A place whose sky follows an hour: sun, moon, stars, colours, shadows.
- [x] `Drive::Hours`: a part that goes where the hour puts it.
- [x] Doorways not drawn from one side, for looking down out of the sky.
- [x] Leaves with holes in them, in groves and hedges, that move in the wind.
- [x] A boat that carries somebody from one place into another.
- [x] Birds, bees, crickets and an owl, each by a clock of its own.
