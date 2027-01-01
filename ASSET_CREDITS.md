# Asset credits

Everything you see and hear is made by code in this repository, with these exceptions:

| What | Files | Author | Source | Licence |
|---|---|---|---|---|
| EB Garamond (Regular, Italic, Bold) | `assets/fonts/EBGaramond12-*.otf` | Georg Duffner, © 2010-2012 | <http://www.georgduffner.at/ebgaramond/>, from Ubuntu's `fonts-ebgaramond` package | SIL Open Font License 1.1, in `assets/fonts/OFL.txt` |
| Seven grown surfaces: rock, earth, litter (`grass`), rubble, leather, the carpet (`rug`) and the carved mouldings (`frieze`) | `crates/render/surfaces/*.spm` | Grown for this game with Matsynth, by xirtus; recoloured and finished here | <https://github.com/xirtus/Matsynth>, commit `43de6b6` | Matsynth's code is MPL-2.0. It is used only by the workshop tool in `tools/bake`; none of it is in the game. Its licence does not reach the pictures it makes. |
| Fallen leaves (`litter`) | `crates/render/surfaces/litter.spm` | "Dry Decay Leaves", photographed by Amal Kumar for Poly Haven; packed here | <https://polyhaven.com/a/dry_decay_leaves> | CC0 |
| Beech bark (`beech`) | `crates/render/surfaces/beech.spm` | "Japanese Hackberry Bark", photographed by Charlotte Baglioni for Poly Haven; made greyer and packed here | <https://polyhaven.com/a/japanese_hackberry_bark> | CC0 |
| Bedded rock (`cliff`) | `crates/render/surfaces/cliff.spm` | "Cliff Side", by James Ray Cock, Jenelle van Heerden and Dario Barresi for Poly Haven; made greyer and packed here | <https://polyhaven.com/a/cliff_side> | CC0 |

The other twenty-five surfaces come from recipes in `tools/bake/src/made.rs`, which also borrow Matsynth's noise functions while baking.

The fonts are used unmodified. They are built into the program, and the licence ships in the zip.

The open source libraries inside the program, and their licences, are gathered into `licences/Libraries.txt` in the zip by `tools/pack.py`.
