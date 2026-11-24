# Overshot, block and tied weave drafts (public-domain transcription and generation rules)

## Which traditional overshot patterns are available with exact threading from public-domain sources?

### Takeaway
Atwater, *The Shuttle-Craft Book of American Hand-Weaving* (Macmillan, New York, 1928), supplies a very large set. 119 four-shaft drafts were read mechanically from its page scans and pass every structural check below; they cover almost all the classics requested. Two 8-shaft drafts and a set of profile drafts come from the same book.

### Cited Findings
- Status: published 1928, so it is in the US public domain by age (the pre-1931 rule given in the assignment; imprint "The Macmillan Company 1928" is on the scanned title page). Page scans and text: [Atwater 1928](https://archive.org/details/shuttlecraftbook028554mbp). Later revised editions (1951 and after) were NOT used.
- The book states that a draft "is read from right to left", its rows are harnesses 1 (bottom) to 4 (top), and that tabby is 1-3 against 2-4 — [Atwater 1928, pp. 106, 149](https://archive.org/details/shuttlecraftbook028554mbp).
- Six-treadle standard: treadle 1 pulls down 1&2, 2 pulls down 2&3, 3 pulls down 3&4, 4 pulls down 1&4, A pulls down 2&4, B pulls down 1&3. These are SINKING sheds; the pattern weft covers the block whose shafts sink — [Atwater 1928, pp. 95-96](https://archive.org/details/shuttlecraftbook028554mbp).
- Treadling directions list pattern shots only; a tabby shot alternates with each — [Atwater 1928, p. 115](https://archive.org/details/shuttlecraftbook028554mbp).
- Most drafts are woven "as drawn in" (tromp as writ). In drafts partly or wholly "on opposites", the small two-thread accidental blocks are omitted in the treadling — [Atwater 1928, pp. 157-198](https://archive.org/details/shuttlecraftbook028554mbp).
- Other public-domain books located: [Worst, Foot-Power Loom Weaving, 1918](https://archive.org/details/loomweafootpower00worsrich) has graphic drafts for Big Diamond, Double Snowball, Block Work, Chariot Wheel, Orange Peel, Governor's Garden, Bonaparte's March, Snail's Trail and Cat's Paw, Blooming Flower, Pine Knot, Federal Knot, Wheel of Fortune (262 threads), Irish Chain (288 threads), Rings and Chains, Old Quilt Pattern, plus Danish and Swedish chapters (located, not transcribed); [1924 edition](https://archive.org/details/foorpowerloomwea0000edwa); [Hall 1912](https://archive.org/details/bookofhandwovenc00hall) (names and photographs; not examined for drafts here); [Atwater course booklet 1922](https://archive.org/details/cu31924059796890).
- Western Carolina University hosts Frances Goodrich's draft images (e.g. four Double Bowknot drafts); the collection images were not transcribed and their rights status was not established — [WCU Double Bowknot](https://www.wcu.edu/library/DigitalCollections/CraftRevival/crafts/draftindex/DoubleBowknot.html).

### Inferences
- Rising-shed conversion used for every overshot draft below (DERIVED by complement): tie-up `3+4, 1+4, 1+2, 2+3, 1+3, 2+4`; treadles 1-4 = Atwater treadles 1-4, 5 = tabby A, 6 = tabby B. Treadle 1 covers block 1-2, treadle 2 block 2-3, treadle 3 block 3-4, treadle 4 block 4-1.
- Generating tromp as writ (DERIVED): take every adjacent pair of ends cyclically, map {1,2}->1, {2,3}->2, {3,4}->3, {1,4}->4, and throw one pattern pick per pair with alternating tabby: 5, p, 6, p, 5, p, 6, p ... This squares the diagonal exactly and gives one pattern pick per end. The assertion that this "n-1 picks per n-end block" reading is what Atwater intended is an inference from blocks sharing their boundary thread.
- Generating rose fashion (DERIVED; rule sourced in the star-and-rose section): swap treadles within a pair at each motif, e.g. 1<->2 and 3<->4.
- Generating new overshot: choose blocks A={1,2}, B={2,3}, C={3,4}, D={4,1}; adjacent blocks share an end; a block that both precedes and follows the same neighbour (turning block) has an odd number of ends, others even; odd/even alternation must never break. Opposite-block jumps (A-C, B-D) need a two-thread accidental of the skipped block.
- Float rule (measured): maximum pattern weft float = longest block + 1 when the neighbours contribute a shared end. Warp floats are always 3 or less with alternating tabby.

Reading order: end 1 is the rightmost end of the plate (Atwater reads right to left). To use the list left to right simply mirrors the cloth.

#### Method and confidence
- High-resolution bilevel (3617 x 4773) page scans were segmented by a Python script: grid cells located, darkest cell of each column taken as the shaft. Each strip was checked for (a) end count equal to the handwritten total on the diagram, (b) odd/even alternation through the whole repeat and around the repeat join, (c) mirror symmetry. No draft below has any parity violation. The Honeysuckle reading matches Atwater's own printed verbal threading (4,3,2,1 / 4,3,4,3 / 2,3 / 2,1,2,1,2,1 ...) and heddle count (5, 8, 8, 5 on shafts 1-4) exactly.
- `sym=0` means the threading is a perfect mirror, which is strong independent evidence against single-cell misreads; nonzero values are usually because the draft is directional or on opposites, but a few could be typographical slips in the original. `check ends` lists positions where the scan cell was less clear (parity still correct; a 1/3 or 2/4 confusion is the only residual risk). Titles were read from handwriting and cross-checked against the printed index.
- Label on every draft: threading VERBATIM (machine-transcribed from the plate), tie-up DERIVED (complemented), treadling tromp as writ with tabby VERBATIM as instruction unless a special treadling is given. Float = longest pattern-weft float over or under, in ends, all four pattern sheds, repeat cyclic; tabby used.

#### Drafts (all 4 shafts; status: public domain, Atwater 1928; URL as above)

##### No. 1 Russian Diaper (p. 158, diagram 6) VERBATIM
- Ends 26; longest weft float 5; longest warp float 3; parity OK; sym=0.
- Threading: `1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4, 1, 2, 1, 2, 1, 4, 1, 4, 3, 4, 3, 2, 3, 2`
- Tie-up: standard; treadling: tromp as writ with tabby
- As-drawn pattern picks (DERIVED): `1, 1, 1, 2, 2, 2, 3, 3, 3, 4, 4, 4, 1, 1, 1, 1, 4, 4, 4, 3, 3, 3, 2, 2, 2, 1`
##### No. 2 Diamond (p. 158, diagram 6) VERBATIM
- Ends 20; longest weft float 5; longest warp float 3; parity OK; sym=0.
- Threading: `1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4, 1, 4, 3, 4, 3, 2, 3, 2`
- Tie-up: standard; treadling: tromp as writ with tabby
- As-drawn pattern picks (DERIVED): `1, 1, 1, 2, 2, 2, 3, 3, 3, 4, 4, 4, 4, 3, 3, 3, 2, 2, 2, 1`
##### No. 3 Turkey Foot (p. 158, diagram 6) VERBATIM
- Ends 24; longest weft float 7; longest warp float 3; parity OK; sym=4.
- Threading: `3x(1, 2), 3x(3, 4), 3x(3, 2), 3x(1, 4)`
- Tie-up: standard; treadling: (pattern picks, tabby between) `6x(1), 6x(3), 6x(2), 6x(4)`; VERBATIM from pp. 115-186
- As-drawn pattern picks (DERIVED): `1, 1, 1, 1, 1, 2, 3x(3, 3), 2, 2, 2, 2, 2, 1, 3x(4, 4)`
##### No. 4 Small All-Over (p. 158, diagram 6) VERBATIM
- Ends 24; longest weft float 5; longest warp float 3; parity OK; sym=2.
- Threading: `1, 2, 1, 2, 3, 2, 3, 2, 1, 2, 1, 2, 3, 4, 3, 4, 1, 4, 1, 4, 3, 4, 3, 4`
- Tie-up: standard; treadling: tromp as writ with tabby (Atwater prints a special treadling on the facing text page, not transcribed here)
- As-drawn pattern picks (DERIVED): `1, 1, 1, 2, 2, 2, 2, 1, 1, 1, 1, 2, 3, 3, 3, 4, 4, 4, 4, 3, 3, 3, 3, 4`
##### No. 5 Diamond on Opposites (p. 158, diagram 6) VERBATIM
- Ends 48; longest weft float 9; longest warp float 3; parity OK; sym=0.
- Threading: `4x(1, 2), 4x(3, 4), 3, 4x(2, 1), 3x(4, 1), 4, 4x(3, 2), 3, 3x(4, 1), 4`
- Tie-up: standard; treadling: tromp as writ with tabby, omit two-thread accidentals in treadling
- As-drawn pattern picks (DERIVED): `3x(1, 1), 1, 2, 4x(3, 3), 2, 3x(1, 1), 1, 3x(4, 4), 4, 3, 4x(2, 2), 3, 3x(4, 4), 4`
##### No. 6 Honeysuckle (p. 158, diagram 6) VERBATIM
- Ends 26; longest weft float 7; longest warp float 3; parity OK; sym=0.
- Threading: `4, 3, 2, 1, 4, 3, 4, 3, 2, 3, 3x(2, 1), 2, 3, 2, 3, 4, 3, 4, 1, 2, 3`
- Tie-up: standard; treadling: (pattern picks, tabby between) `2x(3), 2, 1, 4, 3x(3), 3x(2), 6x(1), 3x(2), 3x(3), 4, 1, 2`; VERBATIM from pp. 115-186
- As-drawn pattern picks (DERIVED): `3, 2, 1, 4, 3, 3, 3, 2, 2, 2, 3x(1, 1), 2, 2, 2, 3, 3, 3, 4, 1, 2, 3`
##### No. 7 Diamond Squares (p. 158, diagram 6) VERBATIM
- Ends 106; longest weft float 5; longest warp float 3; parity OK; sym=0.
- Threading: `1, 2, 1, 2, 3, 2, 3, 2, 1, 2, 1, 4, 1, 4, 3, 4, 3, 4, 1, 4, 1, 2, 1, 2, 3, 2, 3, 2, 1, 2, 1, 4, 1, 4, 3, 4, 3, 4, 1, 4, 1, 2, 1, 2, 3, 2, 3, 2, 1, 2, 1, 4, 1, 4, 3, 4, 3, 2, 3, 2, 3, 4, 3, 4, 1, 4, 1, 2, 1, 2, 1, 4, 1, 4, 3, 4, 3, 2, 3, 2, 3, 4, 3, 4, 1, 4, 1, 2, 1, 2, 1, 4, 1, 4, 3, 4, 3, 2, 3, 2, 3, 4, 3, 4, 1, 4`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 8 Butternut (p. 158, diagram 6) VERBATIM
- Ends 36; longest weft float 5; longest warp float 3; parity OK; sym=0.
- Threading: `1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 4x(1, 4, 1, 2), 1, 4, 1, 4, 3, 4, 3, 2, 3, 2`
- Tie-up: standard; treadling: tromp as writ with tabby
- As-drawn pattern picks (DERIVED): `1, 1, 1, 2, 2, 2, 3, 3, 3, 4, 4x(4, 4, 1, 1), 4, 4, 4, 3, 3, 3, 2, 2, 2, 1`
##### No. 9 Pennsylvania Cross and Table (p. 158, diagram 6) VERBATIM
- Ends 84; longest weft float 11; longest warp float 3; parity OK; sym=0.
- Threading: `5x(1, 2), 5x(3, 2), 4x(1, 2), 5x(1, 4), 3, 5x(4, 1), 4, 3, 5x(4, 1), 4, 3, 5x(4, 1), 4, 3, 4x(4, 1), 4`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 10 Double Orange Peel (ends 1-88 = single Orange Peel) (p. 158, diagram 6) VERBATIM
- Ends 112; longest weft float 8; longest warp float 3; parity OK; sym=0.
- Threading: `3x(1, 2), 3, 2, 3, 4, 3, 4, 1, 4, 1, 2, 1, 3x(2, 3), 4, 3, 4, 3, 4x(4, 1), 2, 1, 2, 3x(1, 4), 1, 2, 1, 2, 3x(1, 4), 1, 2, 1, 2, 4x(1, 4), 3, 4, 3, 4, 3x(3, 2), 1, 2, 1, 4, 1, 4, 3, 4, 3, 2, 3, 3x(2, 1), 2, 3, 2, 3, 4, 3, 3x(4, 1), 4, 3, 4, 3, 2, 3, 2`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 11 Cross of Tennessee (p. 158, diagram 6) VERBATIM
- Ends 164; longest weft float 14; longest warp float 3; parity OK; sym=0.
- Threading: `8x(2, 1, 2, 1, 2, 3, 2, 3), 2, 1, 2, 1, 2, 6x(3, 4), 6x(1, 4), 1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4, 1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4, 1, 4, 3, 4, 3, 2, 3, 2, 1, 2, 1, 4, 1, 4, 3, 4, 3, 2, 3, 2, 1, 2, 7x(1, 4), 5x(3, 4), 3`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 12 Cross and Table partly on Opposites (p. 158, diagram 6) VERBATIM
- Ends 168; longest weft float 13; longest warp float 3; parity OK; sym=0.
- Threading: `6x(1, 2), 6x(3, 4), 3, 2, 3, 2, 6x(3, 4), 3, 6x(2, 1), 2, 3, 6x(4, 1), 6x(2, 3), 2, 6x(1, 4), 3, 5x(2, 1), 2, 3, 5x(2, 1), 2, 3, 5x(2, 1), 2, 3, 6x(4, 1), 6x(2, 3), 2, 6x(1, 4), 3, 2`
- Tie-up: standard; treadling: tromp as writ with tabby, omit two-thread accidentals in treadling
##### No. 13 Pattern on Opposites from Pennsylvania (p. 158, diagram 6) VERBATIM
- Ends 172; longest weft float 9; longest warp float 3; parity OK; sym=28.
- Threading: `4x(1, 2), 10x(3, 4, 3, 4, 3, 4, 1, 2), 3x(1, 2), 4x(3, 2), 4x(1, 4), 4x(3, 4), 4x(1, 2, 1, 2, 1, 2, 3, 4), 3x(3, 4), 3x(1, 4), 1, 4x(2, 3), 2`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 14 Perry's Victory (p. 161, diagram 7) UNCERTAIN-MINOR
- Ends 206; longest weft float 7; longest warp float 3; parity OK; sym=0. check ends 1, 2
- Threading: `3x(1, 2), 3, 2, 3, 2, 3x(3, 4), 3x(1, 4), 3, 4, 3, 4, 3x(3, 2), 1, 2, 1, 2, 3x(1, 4), 4x(3, 4, 3, 4, 1, 4, 1, 4), 3x(1, 2), 3, 2, 3, 2, 3x(3, 4), 3x(1, 4), 3, 4, 3, 4, 3x(3, 2), 1, 2, 1, 2, 3x(1, 4), 1, 5x(2, 1, 2, 3), 2, 1, 2, 3x(1, 4), 1, 5x(2, 1, 2, 3), 2, 1, 2, 3x(1, 4), 1, 5x(2, 1, 2, 3), 2, 1, 2, 3x(1, 4)`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 15 King's Delight (p. 161, diagram 7) VERBATIM
- Ends 132; longest weft float 13; longest warp float 3; parity OK; sym=0.
- Threading: `6x(1, 2), 3, 2, 3x(3, 4), 1, 4, 6x(1, 2), 1, 4, 1, 3x(4, 3), 2, 3, 6x(2, 1), 9x(2, 3, 2, 3, 4, 3, 4, 3), 2, 3, 2`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 17 John Walker (p. 161, diagram 7) VERBATIM
- Ends 188; longest weft float 6; longest warp float 3; parity OK; sym=0.
- Threading: `3x(1, 2), 3, 2, 3, 2, 3, 4, 3, 4, 3x(3, 2), 8x(1, 2, 1, 2, 3, 2, 3, 2), 3, 4, 3, 4, 3x(3, 2), 1, 2, 1, 2, 3x(1, 4), 3, 4, 3, 3x(4, 1), 2, 1, 2, 1, 3x(2, 3), 4, 3, 4, 3x(3, 2), 1, 2, 1, 2, 3x(1, 4), 3, 4, 3, 3x(4, 1), 2, 1, 2, 1, 3x(2, 3), 4, 3, 4, 3x(3, 2), 1, 2, 1, 2, 3x(1, 4), 3, 4, 3, 4, 1, 4, 1, 4`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 18 Diamond and Table (name unknown) (p. 161, diagram 7) VERBATIM
- Ends 134; longest weft float 13; longest warp float 3; parity OK; sym=8.
- Threading: `1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 3, 2, 3, 2, 1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 3, 2, 3, 2, 1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 3, 2, 3, 2, 1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 3, 2, 3, 2, 1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 3, 2, 3, 2, 1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 3, 2, 3, 2, 1, 2, 6x(1, 4), 2x(1, 2, 3, 4), 5x(1, 4), 2x(1, 2, 3, 4), 5x(1, 4)`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 21 Everybody's Beauty (p. 163, diagram 8) UNCERTAIN-MINOR
- Ends 256; longest weft float 7; longest warp float 3; parity OK; sym=14. check ends 6
- Threading: `3x(1, 2), 15x(3, 2, 1, 2), 1, 2, 1, 3x(2, 3), 3x(4, 1), 3x(4, 3), 3x(2, 1), 3x(2, 3), 2, 3x(1, 4), 1, 3x(2, 3), 3x(2, 1), 2, 3x(3, 4), 3x(1, 4), 3x(3, 2), 3x(3, 4), 3x(1, 4), 3, 4, 3, 4, 3x(3, 2), 3x(1, 4), 1, 3x(2, 3), 4, 3, 4, 3, 3x(4, 1), 3x(4, 3), 2, 3, 2, 3, 2, 3x(1, 4), 3, 4, 3, 4, 3, 3x(2, 1), 3x(2, 3), 2, 3x(1, 4), 1, 3x(2, 3), 3x(2, 1), 2, 3x(3, 4), 3x(1, 4), 3x(3, 2)`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 22 Rose of Sharon (Indian War) (p. 163, diagram 8) UNCERTAIN-MINOR
- Ends 268; longest weft float 9; longest warp float 3; parity OK; sym=20. check ends 267
- Threading: `4x(1, 2), 3x(3, 2), 4x(3, 4), 1, 4x(4, 3), 3x(2, 3), 4x(2, 1), 4x(4, 1), 2, 1, 2, 3, 4, 3, 4x(4, 1, 2, 1), 10x(4, 3, 2, 3), 4x(4, 1, 2, 1), 4, 3, 4, 3, 2, 1, 2, 4x(1, 4), 4x(1, 2), 3x(3, 2), 4x(3, 4), 1, 4x(4, 3), 3x(2, 3), 4x(2, 1), 4x(4, 1), 2x(2, 3, 4, 1), 3x(4, 1), 2x(2, 3, 4, 1), 3x(4, 1), 2x(2, 3, 4, 1), 3x(4, 1), 2x(2, 3, 4, 1), 3x(4, 1), 2x(2, 3, 4, 1), 4, 1, 4, 1, 4`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 23 Governor's Garden (Mountain Cucumber, St Ann's Robe) (p. 163, diagram 8) UNCERTAIN-MINOR
- Ends 376; longest weft float 10; longest warp float 3; parity OK; sym=0. check ends 81
- Threading: `4x(1, 2), 3x(3, 2), 15x(1, 2, 3, 2), 3, 2, 3, 4x(2, 1), 4x(4, 1), 5x(4, 3), 4x(2, 3), 5x(2, 1), 4, 1, 4, 5x(1, 2), 4x(3, 2), 5x(3, 4), 4x(1, 4), 3, 4, 3, 2, 1, 2, 4x(1, 4), 1, 2, 1, 2, 3, 4, 3, 4x(4, 1), 4, 3, 4, 3, 2, 1, 2, 4x(1, 4), 1, 2, 1, 2, 3, 4, 3, 4x(4, 1), 4, 3, 4, 3, 2, 1, 2, 4x(1, 4), 1, 2, 1, 2, 3, 4, 3, 4x(4, 1), 4, 3, 4, 3, 2, 1, 2, 4x(1, 4), 1, 2, 1, 2, 3, 4, 3, 4x(4, 1), 4, 3, 4, 3, 2, 1, 2, 4x(1, 4), 1, 2, 1, 2, 3, 4, 3, 4x(4, 1), 5x(4, 3), 4x(2, 3), 5x(2, 1), 4, 1, 4, 5x(1, 2), 4x(3, 2), 5x(3, 4), 4x(1, 4)`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 24 Miss Cobb No. 1 (p. 163, diagram 8) VERBATIM
- Ends 324; longest weft float 11; longest warp float 3; parity OK; sym=6.
- Threading: `4x(1, 2), 15x(3, 4, 3, 2), 3x(1, 2), 4x(1, 4), 4x(1, 2), 15x(3, 4, 3, 2), 3x(1, 2), 4x(1, 4), 4x(1, 2), 3x(3, 2), 4x(3, 4), 4x(1, 4), 3x(3, 4), 4x(3, 2), 3x(1, 2), 5x(1, 4), 1, 2, 3, 2, 3, 5x(4, 1), 2, 3, 2, 3, 5x(4, 1), 2, 3, 2, 3, 5x(4, 1), 3x(2, 1), 4x(2, 3), 3x(4, 3), 4x(4, 1), 4x(4, 3), 3x(2, 3), 4x(2, 1), 3x(4, 1), 4`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 26 Pine Bloom (Pine Burr, Isle of Patmos, Star of the Sea) (p. 165, diagram 9) VERBATIM
- Ends 330; longest weft float 17; longest warp float 3; parity OK; sym=18.
- Threading: `8x(1, 2), 3, 4, 3, 4, 6x(1, 2), 3, 4, 3, 4, 6x(1, 2), 3, 4, 3, 4, 6x(1, 2), 3, 4, 3, 4, 6x(1, 2), 3, 4, 3, 4, 6x(1, 2), 3, 4, 3, 4, 8x(1, 2), 7x(3, 2), 8x(3, 4), 8x(1, 4), 3, 4, 3, 4, 3x(3, 2), 1, 2, 1, 2, 3, 4, 3, 4, 3x(1, 2), 3, 2, 3, 2, 3x(3, 4), 5x(1, 4), 3, 4, 3, 4, 3x(3, 2), 1, 2, 1, 2, 3, 4, 3, 4, 3x(1, 2), 3, 2, 3, 2, 3x(3, 4), 5x(1, 4), 3, 4, 3, 4, 3x(3, 2), 1, 2, 1, 2, 3, 4, 3, 4, 3x(1, 2), 3, 2, 3, 2, 3x(3, 4), 8x(1, 4), 7x(3, 4), 8x(3, 2)`
- Tie-up: standard; treadling: tromp as writ with tabby, omit two-thread accidentals in treadling
##### No. 27 Gentleman's Fancy (p. 165, diagram 9) UNCERTAIN-MINOR
- Ends 456; longest weft float 13; longest warp float 3; parity OK; sym=32. check ends 325, 379, 396, 399
- Threading: `6x(1, 2), 5x(3, 4), 6x(1, 2), 3, 4, 3, 4, 6x(1, 2), 3, 4, 3, 4, 6x(1, 2), 3, 4, 3, 4, 6x(1, 2), 3, 4, 3, 4, 6x(1, 2), 3, 4, 3, 4, 6x(1, 2), 3, 4, 3, 4, 6x(1, 2), 3, 4, 3, 4, 6x(1, 2), 3, 4, 3, 4, 6x(1, 2), 3, 4, 3, 4, 6x(1, 2), 3, 4, 3, 4, 6x(1, 2), 5x(3, 4), 6x(1, 2), 5x(3, 2), 6x(3, 4), 6x(1, 4), 3, 4, 3, 6x(4, 1), 4, 3, 4, 3x(3, 2), 1, 2, 1, 2, 3, 4, 3, 4, 1, 2, 1, 3x(2, 3), 4, 3, 6x(4, 1), 4, 3, 4, 3, 6x(4, 1), 4, 3, 4, 3x(3, 2), 1, 2, 1, 2, 3, 4, 3, 4, 1, 2, 1, 3x(2, 3), 4, 3, 6x(4, 1), 4, 3, 4, 3, 6x(4, 1), 4, 3, 4, 3x(3, 2), 1, 2, 1, 2, 3, 4, 3, 4, 3x(1, 2), 3, 2, 3, 4, 3, 6x(4, 1), 4, 3, 4, 3, 6x(4, 1), 6x(4, 3), 5x(2, 3), 2`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 28 Arlington Coverlet (p. 165, diagram 9) VERBATIM
- Ends 476; longest weft float 15; longest warp float 3; parity OK; sym=0.
- Threading: `5x(1, 2), 4x(3, 2), 5x(3, 4), 4x(1, 4), 1, 2, 1, 2, 5x(1, 4), 4x(3, 4), 5x(3, 2), 4x(1, 2), 5x(1, 4), 5x(1, 2), 4x(3, 2), 5x(3, 4), 4x(1, 4), 1, 2, 1, 2, 5x(1, 4), 4x(3, 4), 5x(3, 2), 4x(1, 2), 5x(1, 4), 5x(1, 2), 4x(3, 2), 5x(3, 4), 4x(1, 4), 1, 2, 1, 2, 5x(1, 4), 4x(3, 4), 5x(3, 2), 5x(1, 2), 3, 2, 3, 4, 3, 4, 3, 2, 3, 7x(2, 1), 2, 3, 2, 3, 4, 3, 4, 3, 2, 3, 7x(2, 1), 2, 3, 2, 3, 4, 3, 4, 3, 2, 3, 7x(2, 1), 2, 3, 2, 3, 4, 3, 4, 3, 2, 3, 7x(2, 1), 2, 3, 2, 3, 4, 3, 4, 3, 2, 3, 7x(2, 1), 2, 3, 2, 3, 4, 3, 4, 3, 2, 3, 7x(2, 1), 2, 3, 2, 3, 4, 3, 4, 3, 2, 3, 7x(2, 1), 2, 3, 2, 3, 4, 3, 4, 3, 2, 3, 7x(2, 1), 2, 3, 2, 3, 4, 3, 4, 3, 2, 3, 7x(2, 1), 2, 3, 2, 3, 4, 3, 4, 3, 2, 3, 2`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 29 Old South County (p. 165, diagram 9) VERBATIM
- Ends 214; longest weft float 7; longest warp float 3; parity OK; sym=38.
- Threading: `7x(1, 2, 1, 2, 3, 4, 3, 4), 1, 2, 1, 2, 3x(1, 4), 2x(3, 2, 3, 2, 1, 4, 1, 4), 1, 4, 3x(1, 2), 3x(3, 4), 3x(3, 2), 3x(1, 4), 1, 2, 1, 2, 3x(1, 4), 1, 3x(2, 3), 4, 3, 4, 3, 4, 3x(1, 2), 1, 4, 1, 4, 3x(1, 2), 1, 3x(4, 3), 2, 3, 2, 3, 2, 3x(1, 4), 1, 2, 1, 2, 3x(1, 4), 1, 3x(2, 3), 4, 3, 4, 3, 4, 1, 2, 1, 2, 3x(1, 4), 2x(1, 2, 3, 2, 3, 4, 1, 4), 1, 4`
- Tie-up: standard; treadling: tromp as writ with tabby, omit two-thread accidentals in treadling
##### No. 32 Cleveland Web (p. 167, diagram 10) VERBATIM
- Ends 58; longest weft float 8; longest warp float 3; parity OK; sym=0.
- Threading: `4x(1, 2), 2x(3, 2, 3, 2, 3, 2, 1, 2), 1, 2, 1, 2, 1, 4, 3, 4, 3, 4, 1, 4, 1, 2, 3, 2, 3, 2, 1, 2, 1, 2, 3, 2, 3, 2, 1, 4, 1, 4, 3, 4, 3, 4`
- Tie-up: standard; treadling: tromp as writ with tabby, omit two-thread accidentals in treadling
- As-drawn pattern picks (DERIVED): `3x(1, 1), 2x(1, 2, 2, 2, 2, 2, 2, 1), 3x(1, 1), 4, 3, 3, 3, 3, 4, 4, 4, 1, 2, 2, 2, 2, 1, 1, 1, 1, 2, 2, 2, 2, 1, 4, 4, 4, 3, 3, 3, 3, 4`
##### No. 33 Cleveland Web variation (p. 167, diagram 10) VERBATIM
- Ends 46; longest weft float 7; longest warp float 3; parity OK; sym=0.
- Threading: `3x(1, 2), 2x(3, 2, 3, 2, 3, 2, 1, 2), 1, 2, 1, 4, 3, 4, 3, 4, 1, 4, 1, 2, 3, 2, 3, 2, 1, 4, 1, 4, 3, 4, 3, 4`
- Tie-up: standard; treadling: tromp as writ with tabby, omit two-thread accidentals in treadling
- As-drawn pattern picks (DERIVED): `1, 1, 1, 2x(1, 1, 2, 2, 2, 2, 2, 2), 1, 1, 1, 1, 1, 4, 3, 3, 3, 3, 4, 4, 4, 1, 2, 2, 2, 2, 1, 4, 4, 4, 3, 3, 3, 3, 4`
##### No. 34 Solomon's Delight (p. 167, diagram 10) VERBATIM
- Ends 40; longest weft float 5; longest warp float 3; parity OK; sym=0.
- Threading: `1, 2, 1, 2, 3, 2, 2x(3, 4, 3, 4, 1, 4), 3, 4, 3, 2, 3, 2, 1, 2, 2x(1, 4, 1, 4, 3, 4), 1, 4`
- Tie-up: standard; treadling: tromp as writ with tabby
- As-drawn pattern picks (DERIVED): `1, 1, 1, 2, 2, 2, 2x(3, 3, 3, 4, 4, 3), 3, 3, 2, 2, 2, 1, 1, 1, 2x(4, 4, 4, 3, 3, 4), 4, 4`
##### No. 35 Solomon's Seal (p. 167, diagram 10) VERBATIM
- Ends 68; longest weft float 7; longest warp float 3; parity OK; sym=0.
- Threading: `3x(2, 1), 3x(2, 3), 2, 3x(1, 4), 3x(3, 4, 1, 4), 1, 4, 1, 3x(2, 3), 3x(2, 1), 2, 3x(3, 4), 3x(1, 4, 3, 4), 3, 4, 3`
- Tie-up: standard; treadling: tromp as writ with tabby, omit two-thread accidentals in treadling
##### No. 36 Sea Star (p. 167, diagram 10) VERBATIM
- Ends 96; longest weft float 11; longest warp float 3; parity OK; sym=0.
- Threading: `5x(1, 2), 4x(3, 2), 5x(3, 4), 3, 2, 3, 2, 1, 2, 1, 2, 3, 2, 5x(3, 4), 5x(3, 2), 4x(1, 2), 5x(1, 4), 1, 2, 1, 2, 3, 2, 3, 2, 1, 2, 5x(1, 4)`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 37 Dog Tracks (p. 167, diagram 10) VERBATIM
- Ends 56; longest weft float 7; longest warp float 3; parity OK; sym=0.
- Threading: `3x(1, 2), 3x(3, 2), 3x(1, 2), 3x(3, 2), 1, 2, 1, 2, 3x(1, 4), 3x(3, 4), 3x(1, 4), 3x(3, 4), 1, 4, 1, 4`
- Tie-up: standard; treadling: tromp as writ with tabby
- As-drawn pattern picks (DERIVED): `1, 1, 1, 1, 1, 3x(2, 2), 3x(1, 1), 3x(2, 2), 1, 1, 1, 1, 1, 4, 4, 4, 4, 4, 3x(3, 3), 3x(4, 4), 3x(3, 3), 4, 4, 4, 4, 4`
##### No. 38 Cat Track and Snail Trail (Snow Trail) (p. 167, diagram 10) VERBATIM
- Ends 92; longest weft float 8; longest warp float 3; parity OK; sym=26.
- Threading: `4x(1, 2), 2x(3, 2, 3, 2, 3, 2, 1, 2), 1, 2, 1, 2, 4x(1, 4), 2x(3, 4, 3, 4, 3, 4, 1, 4), 1, 4, 1, 4, 1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4, 1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4, 1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 39 Rattlesnake / Winding Vine (p. 167, diagram 10) VERBATIM
- Ends 96; longest weft float 8; longest warp float 3; parity OK; sym=26.
- Threading: `4x(1, 2), 2x(3, 2, 3, 2, 3, 2, 1, 2), 1, 2, 1, 2, 4x(1, 4), 2x(3, 4, 3, 4, 3, 4, 1, 4), 1, 4, 1, 4, 1, 2, 1, 2, 3, 2, 3, 2, 1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4, 1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4, 1, 4, 3, 4, 3, 4, 1, 4`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 40 Dogwood Blossom (p. 169, diagram 11) VERBATIM
- Ends 218; longest weft float 8; longest warp float 3; parity OK; sym=0.
- Threading: `4x(1, 2), 2x(3, 2, 3, 2, 3, 2, 1, 2), 1, 2, 1, 2, 4x(1, 4), 2x(3, 4, 3, 4, 3, 4, 1, 4), 1, 4, 1, 4, 1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4, 1, 2, 1, 3x(2, 3), 2, 1, 2, 1, 4, 1, 4, 3, 4, 3, 2, 3, 2, 1, 2, 4x(1, 4), 2x(3, 4, 3, 4, 3, 4, 1, 4), 1, 4, 1, 4, 4x(1, 2), 2x(3, 2, 3, 2, 3, 2, 1, 2), 1, 2, 1, 2, 1, 4, 1, 4, 3, 4, 3, 2, 3, 2, 1, 2, 3x(1, 4), 5x(3, 4, 3, 4, 1, 4, 1, 4), 1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 41 Old Roads (p. 169, diagram 11) VERBATIM
- Ends 320; longest weft float 8; longest warp float 3; parity OK; sym=76.
- Threading: `4x(1, 2), 2x(3, 2, 3, 2, 3, 2, 1, 2), 1, 2, 1, 2, 4x(1, 4), 2x(3, 4, 3, 4, 3, 4, 1, 4), 1, 4, 1, 4, 4x(1, 2), 2x(3, 2, 3, 2, 3, 2, 1, 2), 1, 2, 1, 2, 4x(1, 4), 2x(3, 4, 3, 4, 3, 4, 1, 4), 1, 4, 1, 4, 1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4, 1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4, 1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4, 1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4, 1, 3x(2, 3), 2x(2, 1, 2, 1, 2, 1, 2, 3), 3x(2, 3), 3x(4, 3), 2x(4, 1, 4, 1, 4, 1, 4, 3), 3x(4, 3), 3x(2, 3), 2x(2, 1, 2, 1, 2, 1, 2, 3), 3x(2, 3), 3x(4, 3), 2x(4, 1, 4, 1, 4, 1, 4, 3), 4, 3, 4, 3, 4, 1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4, 1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4, 1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4, 1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 42 Double Snow-Flake (p. 169, diagram 11) VERBATIM
- Ends 212; longest weft float 9; longest warp float 3; parity OK; sym=0.
- Threading: `3x(1, 2), 7x(3, 2, 3, 2, 1, 2, 1, 2), 4x(1, 4), 1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4, 1, 2, 1, 2, 3, 2, 4x(3, 4), 4x(1, 4), 3, 4x(4, 1), 4x(4, 3), 2, 3, 2, 1, 2, 1, 4, 1, 4, 3, 4, 3, 2, 3, 2, 1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4, 1, 2, 1, 2, 3, 2, 4x(3, 4), 4x(1, 4), 3, 4x(4, 1), 4x(4, 3), 2, 3, 2, 1, 2, 1, 4, 1, 4, 3, 4, 3, 2, 3, 2, 1, 2, 4x(1, 4)`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 43 Flag of Our Union (p. 169, diagram 11) VERBATIM
- Ends 180; longest weft float 9; longest warp float 3; parity OK; sym=0.
- Threading: `1, 15x(2, 1, 2, 3), 2x(2, 1, 2, 1, 4, 1, 4, 1), 2, 1, 4x(2, 3), 4x(4, 3), 2, 3, 2, 4x(3, 4), 4x(3, 2), 2x(1, 2, 1, 4, 1, 4, 1, 2), 1, 4x(2, 3), 4x(4, 3), 2, 3, 2, 4x(3, 4), 4x(3, 2), 1, 2, 1, 4, 1, 4, 1, 2, 1, 2, 1, 4, 1, 4`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 44 Virginia Snow-Ball (p. 169, diagram 11) VERBATIM
- Ends 270; longest weft float 8; longest warp float 3; parity OK; sym=0.
- Threading: `8x(2, 1, 2, 1, 2, 3), 3x(4, 3), 3x(4, 1), 2, 3, 2, 3, 2, 3x(1, 4), 3x(3, 4), 8x(3, 2, 1, 2, 1, 2), 4x(3, 4), 1, 4, 1, 4, 1, 2, 3, 2, 3, 2, 3x(1, 4), 3x(3, 4), 2x(3, 2, 3, 4, 3, 4), 3, 4, 3, 3x(4, 1), 2, 3, 2, 3, 2, 3x(1, 4), 3x(3, 4), 2x(3, 2, 3, 4, 3, 4), 3, 4, 3, 3x(4, 1), 2, 3, 2, 3, 2, 3x(1, 4), 3x(3, 4), 2x(3, 2, 3, 4, 3, 4), 3, 4, 3, 3x(4, 1), 2, 3, 2, 3, 2, 3x(1, 4), 3x(3, 4), 3`
- Tie-up: standard; treadling: tromp as writ with tabby, omit two-thread accidentals in treadling
##### No. 46 Trellis (after John Landes) (p. 170, diagram 12) UNCERTAIN-MINOR
- Ends 158; longest weft float 13; longest warp float 3; parity OK; sym=0. check ends 110
- Threading: `3x(1, 2), 2x(3, 2, 3, 2, 3, 2, 1, 2), 1, 2, 1, 2x(4, 1, 4, 3), 4, 1, 4, 3x(1, 2), 2x(3, 2, 3, 2, 3, 2, 1, 2), 1, 2, 1, 2x(4, 1, 4, 3), 4, 1, 4, 3x(1, 2), 2x(3, 2, 3, 2, 3, 2, 1, 2), 1, 2, 3x(1, 4), 3, 2x(4, 3, 4, 1), 4, 1, 6x(4, 3), 4, 1, 4, 1, 6x(4, 3), 4, 1, 2x(4, 1, 4, 3), 4, 3, 4, 1, 4, 1, 4`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 47 Queen's Fancy (p. 170, diagram 12) VERBATIM
- Ends 192; longest weft float 9; longest warp float 3; parity OK; sym=2.
- Threading: `4x(1, 2), 3, 4x(2, 1), 2, 3, 4x(2, 1), 2, 3, 4x(2, 1), 2, 3, 4x(2, 1), 2, 3, 4x(2, 1), 2, 3, 4x(2, 1), 2, 3, 4x(2, 1), 2, 3, 4x(2, 1), 3x(2, 3), 3x(4, 1), 3x(4, 3), 3x(2, 3, 4, 3), 4, 3, 3x(4, 1), 3x(2, 3), 3x(2, 1), 2, 3, 2, 3, 3x(2, 1), 3x(2, 3), 3x(4, 1), 3x(4, 3), 3x(2, 3, 4, 3), 4, 3, 3x(4, 1), 4, 3x(3, 2)`
- Tie-up: standard; treadling: tromp as writ with tabby, omit two-thread accidentals in treadling
##### No. 48 King's Flower (p. 170, diagram 12) VERBATIM
- Ends 212; longest weft float 10; longest warp float 3; parity OK; sym=12.
- Threading: `5x(1, 2), 3x(3, 2), 3x(1, 2), 3x(3, 2), 3x(1, 2), 3x(3, 2), 3x(1, 2), 3x(3, 2), 3x(1, 2), 3x(3, 2), 4x(1, 2), 5x(1, 4), 3x(3, 4), 3x(3, 2, 1, 2, 1, 4, 3, 4), 3x(3, 4), 4x(1, 4), 4x(1, 2), 3x(3, 2), 3x(1, 2), 3x(3, 2), 3x(1, 2), 5x(1, 4), 3x(3, 4), 3x(3, 2, 1, 2, 1, 4, 3, 4), 3x(3, 4), 4x(1, 4)`
- Tie-up: standard; treadling: tromp as writ with tabby, omit two-thread accidentals in treadling
##### No. 49 Eliza Ray Coverlet (p. 170, diagram 12) VERBATIM
- Ends 144; longest weft float 10; longest warp float 3; parity OK; sym=0.
- Threading: `4x(1, 2), 3, 4x(2, 1), 2, 3, 4x(2, 1), 2, 3, 4x(2, 1), 2, 3, 4x(2, 1), 2, 3, 4x(2, 1), 3x(2, 3), 3x(4, 3), 2, 3, 2, 3x(3, 4), 3x(3, 2), 4x(1, 2), 1, 4, 3, 4, 3, 4, 1, 2, 1, 2, 1, 4, 3, 4, 3, 4, 5x(1, 2), 3, 2, 3, 2, 3x(3, 4), 3, 2, 3, 2, 3x(3, 4), 3x(3, 2)`
- Tie-up: standard; treadling: tromp as writ with tabby; omit treadle 4
##### No. 50 The Bachelor (p. 170, diagram 12) VERBATIM
- Ends 240; longest weft float 9; longest warp float 3; parity OK; sym=0.
- Threading: `4x(1, 2), 3, 4x(2, 1), 2, 3, 4x(2, 1), 4x(2, 3), 4x(4, 1), 4, 3, 2, 3, 4x(4, 1), 4, 3, 2, 3, 4x(4, 1), 4, 3, 2, 3, 4x(4, 1), 4, 3, 2, 3, 4x(4, 1), 4, 4x(3, 2), 4x(1, 2), 3, 4x(2, 1), 2, 3, 4x(2, 1), 4x(2, 3), 4x(4, 3), 2, 4x(3, 4), 4x(3, 2), 4x(1, 2), 3x(3, 2), 4x(3, 4), 3, 2, 4x(3, 4), 4x(3, 2), 4x(1, 2), 3x(3, 2), 4x(3, 4), 3, 2, 4x(3, 4), 4x(3, 2)`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 51 Compound Star and Table (p. 170, diagram 12) VERBATIM
- Ends 324; longest weft float 9; longest warp float 3; parity OK; sym=6.
- Threading: `4x(1, 2), 4x(3, 2, 1, 2, 1, 2, 1, 2), 1, 4x(4, 3), 3x(2, 3), 2x(2, 1, 4, 1, 4, 3, 2, 3), 3x(2, 3), 3x(4, 3), 4, 4x(1, 2), 4x(1, 4), 2x(3, 2, 3, 2, 3, 4, 3, 4), 3, 2, 3, 2, 3, 4x(4, 1), 4x(2, 1), 4x(4, 3), 4x(2, 3), 2x(4, 1, 4, 1, 2, 3, 2, 3), 2, 3, 2, 4x(3, 4), 4x(1, 2), 4x(3, 2, 1, 2, 1, 2, 1, 2), 1, 4x(4, 3), 3x(2, 3), 2, 4x(1, 4), 4x(3, 2), 4x(3, 4), 4x(3, 2), 4x(1, 4), 4x(3, 2), 4x(3, 4), 4x(3, 2), 4x(1, 4), 4x(3, 2), 4x(3, 4)`
- Tie-up: standard; treadling: tromp as writ with tabby, omit two-thread accidentals in treadling
##### No. 52 Minnesota Pattern (p. 170, diagram 12) VERBATIM
- Ends 98; longest weft float 9; longest warp float 3; parity OK; sym=0.
- Threading: `4x(1, 2), 5x(3, 2, 1, 2, 1, 2), 1, 2, 1, 4x(4, 3), 4x(2, 3), 4x(4, 1), 4x(2, 3), 2, 4x(1, 4), 4x(3, 2), 4x(3, 4)`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 54 Tennessee Trouble (ends 1-308 = Missouri Trouble / Spectacles) (p. 172, diagram 13) VERBATIM
- Ends 400; longest weft float 10; longest warp float 3; parity OK; sym=0.
- Threading: `1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4, 1, 4, 3, 4, 3, 2, 3, 2, 1, 2, 1, 4, 1, 5x(4, 3), 4x(2, 3), 5x(2, 1), 4, 5x(1, 2), 4x(3, 2), 5x(3, 4), 3x(1, 4, 3, 4), 3x(3, 4), 5x(3, 2), 4x(1, 2), 1, 4, 5x(1, 2), 4x(3, 2), 5x(3, 4), 3x(1, 4, 3, 4), 3x(3, 4), 5x(3, 2), 4x(1, 2), 1, 4, 5x(1, 2), 4x(3, 2), 5x(3, 4), 1, 4, 1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4, 1, 4, 3, 4, 3, 2, 3, 2, 9x(1, 2, 1, 4, 1, 4, 1, 4), 1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4, 1, 4, 3, 4, 3, 2, 3, 2, 9x(1, 2, 1, 4, 1, 4, 1, 4)`
- Tie-up: standard; treadling: tromp as writ with tabby. Text says the repeat is 408 threads; the plate ends at 400 and is a perfect mirror at 400
##### No. 55 Federal Knot (p. 172, diagram 13) VERBATIM
- Ends 242; longest weft float 11; longest warp float 3; parity OK; sym=0.
- Threading: `5x(1, 2), 2x(3, 2, 3, 2, 1, 2, 1, 2), 1, 2, 1, 2, 5x(1, 4), 2x(3, 4, 3, 4, 1, 4, 1, 4), 3x(1, 4), 11x(3, 4, 1, 4), 4x(1, 4), 2x(3, 4, 3, 4, 1, 4, 1, 4), 1, 4, 1, 4, 5x(1, 2), 2x(3, 2, 3, 2, 1, 2, 1, 2), 1, 2, 1, 2, 1, 4, 1, 4, 3, 4, 3, 2, 3, 2, 1, 2, 1, 2, 3, 2, 3, 4, 3, 3x(4, 1), 8x(2, 1, 4, 1), 4, 1, 4, 3, 4, 3, 2, 3, 2, 1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 56 Granite State (p. 172, diagram 13) UNCERTAIN-MINOR
- Ends 320; longest weft float 10; longest warp float 3; parity OK; sym=0. check ends 265
- Threading: `5x(1, 2), 3, 2, 3, 4x(2, 1), 2, 3, 2, 3, 4x(2, 1), 2, 3, 2, 3, 4x(2, 1), 2, 3, 2, 3, 4x(2, 1), 2, 3, 2, 3, 4x(2, 1), 2, 3, 2, 3, 4x(2, 1), 2, 3, 2, 3, 4x(2, 1), 2, 3, 2, 3, 4x(2, 1), 2, 3, 2, 3, 4x(2, 1), 2, 3, 2, 3, 4x(2, 1), 2, 3, 2, 3, 5x(2, 1), 4, 1, 4, 1, 2, 1, 2, 3, 2, 3, 4, 3, 4x(4, 1), 4x(4, 3), 4, 1, 4, 1, 4x(4, 3), 4x(4, 1), 4, 3, 4, 3, 2, 3, 2, 1, 2, 1, 4, 1, 4, 1, 2, 1, 2, 3, 2, 3, 4, 3, 4x(4, 1), 4x(4, 3), 4, 1, 4, 1, 4x(4, 3), 4x(4, 1), 4, 3, 4, 3, 2, 3, 2, 1, 2, 1, 4, 1, 4, 1, 2, 1, 2, 3, 2, 3, 4, 3, 4x(4, 1), 4x(4, 3), 4, 1, 4, 1, 4x(4, 3), 4x(4, 1), 4, 3, 4, 3, 2, 3, 2, 1, 2, 1, 4, 1, 4`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 58 Forty-Nine Snow-Balls (ends 1-182 = Scarlet Balls of Alabama) (p. 172, diagram 13) VERBATIM
- Ends 464; longest weft float 9; longest warp float 3; parity OK; sym=0.
- Threading: `13x(1, 2, 3, 2), 4x(1, 4), 4x(3, 4), 1, 4, 1, 4x(4, 3), 4x(4, 1), 2, 1, 2, 1, 2, 3, 2, 3, 3x(2, 1), 3x(4, 1), 4x(4, 3), 4, 1, 4, 1, 4x(4, 3), 4x(4, 1), 2, 1, 2, 1, 2, 3, 2, 3, 3x(2, 1), 3x(4, 1), 4x(4, 3), 4, 1, 4, 1, 4x(4, 3), 4x(4, 1), 2, 1, 2, 1, 2, 3, 2, 3, 3x(2, 1), 3x(4, 1), 4x(4, 3), 4, 1, 4, 1, 4x(4, 3), 4x(4, 1), 2, 1, 2, 1, 2, 3, 2, 3, 3x(2, 1), 3x(4, 1), 4x(4, 3), 4, 1, 4, 1, 4x(4, 3), 4x(4, 1), 2, 1, 2, 1, 2, 3, 2, 3, 3x(2, 1), 3x(4, 1), 4x(4, 3), 4, 1, 4, 1, 4x(4, 3), 4x(4, 1), 2, 1, 2, 1, 2, 3, 2, 3, 3x(2, 1), 3x(4, 1), 4x(4, 3), 4, 1, 4, 1, 4x(4, 3), 4x(4, 1), 13x(2, 3, 2, 1), 4x(4, 1), 3x(2, 1), 4x(2, 3), 4x(2, 1), 3x(4, 1), 4`
- Tie-up: standard; treadling: (Scarlet Balls, VERBATIM p. 171) table 13x(2x(2), 2x(1)), 2x(2); rose 7x(3), 7x(4), 4x(3), 7x(4), 7x(3); star 5x(1), 4x(2), 5x(1); rose, star, rose; repeat. Tabby between
##### No. 59 Morning Glory (p. 172, diagram 13) VERBATIM
- Ends 98; longest weft float 9; longest warp float 3; parity OK; sym=8.
- Threading: `4x(1, 2), 3x(3, 2), 3x(3, 4), 2x(3, 2, 1, 2, 3, 4), 3, 4, 3, 4, 4x(3, 2), 3x(1, 2), 4x(1, 4), 3, 2, 4x(1, 4), 3, 2, 4x(1, 4), 3, 2, 4x(1, 4), 3, 2, 4x(1, 4)`
- Tie-up: standard; treadling: tromp as writ with tabby (Atwater prints a special treadling on the facing text page, not transcribed here)
##### No. 60 Weaver's Choice (Dutchman's Fancy, Box in a Bush) (p. 174, diagram 14) VERBATIM
- Ends 244; longest weft float 8; longest warp float 3; parity OK; sym=0.
- Threading: `4x(1, 2), 10x(3, 2, 1, 2, 1, 2, 1, 2), 4x(1, 4), 3x(3, 4), 4x(3, 2), 3x(1, 2), 4x(1, 4), 2x(3, 4, 3, 4, 3, 4, 1, 4), 1, 4, 1, 4, 4x(1, 2), 3x(3, 2), 4x(3, 4), 1, 4x(4, 3), 3x(2, 3), 4x(2, 1), 3x(4, 1), 2x(4, 3, 4, 3, 4, 3, 4, 1), 3x(4, 1), 3x(2, 1), 4x(2, 3), 3x(4, 3), 3x(4, 1), 4`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 61 Queen's Delight (Mary Simmons) (p. 174, diagram 14) UNCERTAIN-MINOR
- Ends 214; longest weft float 7; longest warp float 3; parity OK; sym=0. check ends 130, 131, 191
- Threading: `3x(1, 2), 8x(3, 2, 3, 2, 1, 2, 1, 2), 3x(1, 4), 2x(3, 4, 3, 4, 3, 4, 1, 4), 1, 4, 1, 2, 1, 2, 3, 2, 3x(3, 4), 2x(1, 4, 1, 4, 1, 4, 3, 4), 3, 4, 3, 2, 3, 2, 1, 2, 3x(1, 4), 2x(3, 4, 3, 4, 3, 4, 1, 4), 1, 4, 1, 2, 1, 2, 3, 2, 3x(3, 4), 2x(1, 4, 1, 4, 1, 4, 3, 4), 3, 4, 3, 2, 3, 2, 1, 2, 3x(1, 4), 2x(3, 4, 3, 4, 3, 4, 1, 4), 1, 4`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 62 English Flowers (p. 174, diagram 14) VERBATIM
- Ends 418; longest weft float 6; longest warp float 3; parity OK; sym=0.
- Threading: `15x(1, 2, 1, 4), 1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4, 3x(1, 2), 3x(3, 2, 1, 2), 1, 2, 1, 4, 1, 4, 3, 4, 3, 2, 3, 2, 3, 4, 3, 4, 1, 4, 3x(1, 2), 3x(3, 2, 1, 2), 1, 2, 1, 4, 1, 4, 3, 4, 3, 2, 3, 2, 1, 2, 1, 4, 1, 3x(4, 3), 3x(2, 3, 4, 3), 4, 3, 4, 1, 4, 1, 2, 1, 2, 3, 2, 3, 2, 1, 2, 1, 4, 1, 3x(4, 3), 3x(2, 3, 4, 3), 4, 3, 4, 1, 4, 1, 2, 1, 2, 3, 2, 3, 15x(4, 3, 4, 1), 4, 3, 4, 3, 2, 3, 2, 1, 2, 1, 4, 1, 3x(4, 3), 3x(2, 3, 4, 3), 4, 3, 4, 1, 4, 1, 2, 1, 2, 3, 2, 3, 2, 1, 2, 1, 4, 1, 3x(4, 3), 3x(2, 3, 4, 3), 4, 3, 4, 1, 4, 1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4, 3x(1, 2), 3x(3, 2, 1, 2), 1, 2, 1, 4, 1, 4, 3, 4, 3, 2, 3, 2, 3, 4, 3, 4, 1, 4, 3x(1, 2), 3x(3, 2, 1, 2), 1, 2, 1, 4, 1, 4, 3, 4, 3, 2, 3, 2`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 63 Four Leaved Clover (p. 174, diagram 14) VERBATIM
- Ends 200; longest weft float 10; longest warp float 3; parity OK; sym=0.
- Threading: `3x(1, 2), 4x(3, 2, 3, 2, 1, 2, 1, 2), 3x(1, 4), 3, 4, 3, 4, 3x(3, 2), 2x(1, 2, 1, 2, 3, 2, 3, 2), 5x(3, 4), 4x(1, 4), 2x(3, 4, 1, 4, 1, 4), 1, 4, 1, 5x(4, 3), 2, 3, 2, 3, 2, 1, 2, 1, 3x(2, 3), 4x(4, 3), 4x(4, 1), 2x(4, 3, 4, 1, 4, 1), 4, 1, 4, 1, 5x(4, 3), 2x(2, 3, 2, 3, 2, 1, 2, 1), 3x(2, 3), 4, 3, 4, 3, 4, 1, 4, 1, 4`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 64 Four Leaved Clover on Opposites (p. 174, diagram 14) VERBATIM
- Ends 200; longest weft float 13; longest warp float 3; parity OK; sym=2.
- Threading: `3x(1, 2), 3x(3, 4), 1, 4, 1, 4, 1, 3x(2, 3), 3x(2, 1), 3x(4, 3), 3x(2, 1), 6x(2, 3), 6x(4, 1), 2, 3, 2, 3, 6x(4, 1), 6x(2, 3), 3x(2, 1), 2, 3x(3, 4), 3x(1, 2), 6x(3, 2), 6x(1, 4), 3, 2, 3, 2, 6x(1, 4), 6x(3, 2), 3x(1, 2), 3x(3, 4), 3x(1, 2), 3x(3, 2), 3x(1, 4), 3, 4, 3, 4, 3, 2`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 65 Single Chariot Wheels, small (p. 175, diagram 15) UNCERTAIN-MINOR
- Ends 74; longest weft float 9; longest warp float 3; parity OK; sym=0. check ends 62
- Threading: `1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4, 1, 2, 1, 2, 3, 2, 3, 2, 1, 2, 4x(1, 4), 4x(3, 4), 1, 4x(4, 3), 4x(4, 1), 2, 1, 2, 3, 2, 3, 2, 1, 2, 1, 4, 1, 4, 3, 4, 3, 2, 3, 2`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 66 Guess Me (p. 175, diagram 15) VERBATIM
- Ends 74; longest weft float 6; longest warp float 3; parity OK; sym=0.
- Threading: `1, 2, 3, 2, 3x(3, 4), 1, 4, 1, 4, 1, 2, 3, 2, 3, 2, 1, 2, 1, 2, 3, 2, 3, 2, 2x(1, 4, 1, 4, 3, 4, 3, 4), 1, 4, 1, 2, 3, 2, 3, 2, 1, 2, 1, 2, 3, 2, 3, 2, 3x(1, 4), 3, 4, 3, 4, 3, 2, 3, 2`
- Tie-up: standard; treadling: tromp as writ with tabby (Atwater prints a special treadling on the facing text page, not transcribed here)
##### No. 67 World's Wonder (p. 175, diagram 15) VERBATIM
- Ends 90; longest weft float 11; longest warp float 3; parity OK; sym=0.
- Threading: `3x(1, 2), 4x(3, 2), 1, 2, 1, 4x(2, 3), 3x(2, 1), 4, 1, 4, 1, 5x(4, 3), 5x(4, 1), 2x(2, 1, 2, 1, 4, 1, 4, 1), 4, 1, 4, 1, 5x(4, 3), 4, 1, 4, 1, 4`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 68 Washington's Diamond Ring (p. 175, diagram 15) VERBATIM
- Ends 172; longest weft float 12; longest warp float 3; parity OK; sym=0.
- Threading: `1, 4x(2, 3), 5x(2, 1), 5x(4, 3), 4x(2, 3), 4x(2, 1), 2, 3, 4, 5x(1, 2), 4x(3, 2), 6x(3, 4), 5x(1, 4, 3, 4), 4x(3, 4), 5x(3, 2), 4x(1, 2), 1, 4, 3, 4x(2, 1), 5x(2, 3), 4x(4, 3), 4, 5x(1, 2), 4x(3, 2)`
- Tie-up: standard; treadling: tromp as writ with tabby (Atwater prints a special treadling on the facing text page, not transcribed here)
##### No. 69 Rebecca Garrison Coverlet (Lover's Knot) (p. 175, diagram 15) VERBATIM
- Ends 136; longest weft float 12; longest warp float 3; parity OK; sym=0.
- Threading: `1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4, 4x(1, 2), 3x(3, 2), 1, 2, 1, 3x(2, 3), 4x(2, 1), 5x(4, 1), 5x(4, 3), 2x(4, 1, 4, 1, 4, 3, 4, 3), 3x(4, 3), 6x(4, 1), 3x(2, 1), 3x(2, 3), 2, 1, 2, 1, 3x(2, 3), 4x(2, 1), 4, 1, 4, 3, 4, 3, 2, 3, 2`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 70 Lover's Knot on Opposites (p. 175, diagram 15) VERBATIM
- Ends 130; longest weft float 11; longest warp float 3; parity OK; sym=14.
- Threading: `1, 2, 1, 2, 3, 4, 3, 4, 1, 4, 1, 2, 3, 2, 3x(3, 4), 2x(1, 2, 1, 2, 1, 2, 3, 4), 3, 4, 3, 4, 5x(3, 2), 5x(1, 4), 2x(3, 2, 3, 2, 1, 4, 1, 4), 3x(1, 4), 5x(3, 2), 3x(3, 4), 2x(1, 2, 1, 2, 1, 2, 3, 4), 3, 4, 3, 4, 3, 2, 3, 2, 1, 4, 1, 4, 3, 4, 3, 2`
- Tie-up: standard; treadling: tromp as writ with tabby, omit two-thread accidentals in treadling
##### No. 71 Cross Compass (p. 175, diagram 15) VERBATIM
- Ends 100; longest weft float 6; longest warp float 3; parity OK; sym=0.
- Threading: `1, 2, 1, 3x(2, 3), 4, 3, 4, 3, 3x(4, 1), 2x(2, 1, 2, 1, 2, 3, 2, 3), 3x(2, 1), 2x(4, 1, 4, 1, 4, 3, 4, 3), 3x(4, 1), 2x(2, 1, 2, 1, 2, 3, 2, 3), 3x(2, 1), 4, 1, 4, 1, 3x(4, 3), 2, 3, 2, 3, 2`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 72 Wheel Draft from North Carolina (p. 177, diagram 16) VERBATIM
- Ends 142; longest weft float 11; longest warp float 3; parity OK; sym=6.
- Threading: `4x(1, 2), 4x(3, 4), 1, 2, 4x(3, 4), 4x(1, 2), 3, 2, 3, 4, 1, 4, 3, 4, 3, 4x(2, 1), 2, 3, 4, 3, 4, 1, 4, 3, 2, 3, 4x(2, 1), 4x(4, 3), 2, 1, 4x(4, 3), 4x(2, 1), 5x(2, 3), 5x(4, 1), 2x(2, 3, 4, 1), 4x(4, 1), 5x(2, 3), 2`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 73 Old Brown and Tan Coverlet (p. 177, diagram 16) VERBATIM
- Ends 142; longest weft float 10; longest warp float 3; parity OK; sym=0.
- Threading: `1, 3x(2, 3), 4, 3, 4, 3, 3x(4, 1), 3x(2, 1), 4x(4, 1), 5x(4, 3), 4x(2, 3), 6x(2, 1, 2, 1, 2, 3, 2, 3), 3x(2, 3), 4x(4, 3), 5x(4, 1), 3x(2, 1), 4, 1, 4, 1, 3x(4, 3), 2, 3, 2, 3, 2`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 74 Sun, Moon and Stars (p. 177, diagram 16) VERBATIM
- Ends 126; longest weft float 10; longest warp float 3; parity OK; sym=0.
- Threading: `1, 2, 1, 2, 3, 2, 3, 4, 3, 3x(4, 1), 2x(2, 1, 2, 1, 4, 1, 4, 1), 5x(4, 3), 4x(2, 3), 4, 4x(3, 2), 3, 4, 4x(3, 2), 3, 4, 4x(3, 2), 3, 4, 4x(3, 2), 5x(3, 4), 2x(1, 4, 1, 4, 1, 2, 1, 2), 3x(1, 4), 3, 4, 3, 2, 3, 2`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 75 American Beauty (p. 177, diagram 16) VERBATIM
- Ends 146; longest weft float 7; longest warp float 3; parity OK; sym=0.
- Threading: `1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4, 1, 2, 1, 2, 3, 2, 3, 2, 1, 2, 1, 4, 1, 4, 3, 4, 3, 2, 3, 3x(2, 1), 3x(2, 3), 4, 3, 4, 3, 3x(4, 1), 6x(2, 1, 2, 1, 4, 1, 4, 1), 3x(4, 3), 2, 3, 2, 3, 3x(2, 1), 2, 3, 2, 3, 4, 3, 4, 1, 4, 1, 2, 1, 2, 3, 2, 3, 2, 1, 2, 1, 4, 1, 4, 3, 4, 3, 2, 3, 2`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 76 Lace and Compass (p. 177, diagram 16) VERBATIM
- Ends 146; longest weft float 9; longest warp float 3; parity OK; sym=0.
- Threading: `4x(1, 2, 3, 4), 3, 4, 1, 4, 1, 4, 3, 4, 3, 2, 3, 2, 1, 2, 3x(1, 4), 3x(3, 4), 1, 4, 1, 3x(4, 3), 3x(4, 1), 3x(2, 1), 4x(2, 3), 2, 1, 2, 1, 4x(2, 3), 4x(2, 1), 4, 1, 4, 1, 3x(4, 3), 4, 1, 4, 1, 3x(4, 3), 3x(4, 1), 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4, 1, 4, 3, 3x(4, 3, 2, 1), 4, 3, 2`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 77 Weaver Rose's Single Chariot Wheel (p. 177, diagram 16) VERBATIM
- Ends 210; longest weft float 9; longest warp float 3; parity OK; sym=0.
- Threading: `1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4, 1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4, 1, 2, 1, 2, 1, 4, 1, 4, 3, 4, 3, 2, 3, 2, 1, 2, 1, 4, 1, 4, 3, 4, 3, 2, 3, 2, 1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4, 1, 2, 1, 4x(2, 3), 3x(4, 3), 4x(4, 1), 4x(2, 1), 4x(4, 1), 4x(2, 1), 4x(4, 1), 4x(2, 1), 3x(4, 1), 4x(4, 3), 3x(2, 3), 2, 1, 2, 1, 4, 1, 4, 3, 4, 3, 2, 3, 2, 1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4, 1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4, 1, 2, 1, 2, 1, 4, 1, 4, 3, 4, 3, 2, 3, 2, 1, 2, 1, 4, 1, 4, 3, 4, 3, 2, 3, 2`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 78 Wheel with Diamond Square (p. 177, diagram 16) VERBATIM
- Ends 166; longest weft float 9; longest warp float 3; parity OK; sym=0.
- Threading: `1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4, 1, 2, 1, 2, 1, 4, 1, 4, 3, 4, 3, 2, 3, 2, 1, 2, 1, 2, 3, 2, 3, 4, 3, 4x(4, 1), 4x(2, 1), 4, 1, 4, 4x(1, 2), 4x(1, 4), 3x(3, 4, 3, 4, 3, 2, 3, 2), 3x(3, 4), 3x(1, 4), 4x(1, 2), 1, 4, 1, 4, 4x(1, 2), 4x(1, 4), 3, 4, 3, 2, 3, 2, 1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4, 1, 2, 1, 2, 1, 4, 1, 4, 3, 4, 3, 2, 3, 2`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 79 Lover's Knot from Pennsylvania (p. 179, diagram 17) VERBATIM
- Ends 140; longest weft float 9; longest warp float 3; parity OK; sym=0.
- Threading: `1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4, 1, 2, 1, 2, 3, 2, 3, 2, 1, 2, 1, 4, 1, 4, 3, 4, 3x(3, 2), 2x(1, 2, 1, 2, 3, 2, 3, 2), 4x(3, 4), 4x(1, 4), 2x(3, 4, 3, 4, 1, 4, 1, 4), 1, 4, 1, 4x(4, 3), 2x(2, 3, 2, 3, 2, 1, 2, 1), 3x(2, 3), 4, 3, 4, 1, 4, 1, 2, 1, 2, 3, 2, 3, 2, 1, 2, 1, 4, 1, 4, 3, 4, 3, 2, 3, 2`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 80A Chariot Wheel large (Christian Ring), Table A (p. 179, diagram 17) VERBATIM
- Ends 214; longest weft float 9; longest warp float 3; parity OK; sym=0.
- Threading: `1, 2, 1, 2, 3, 2, 3x(3, 4), 3x(1, 4), 1, 2, 1, 2, 4x(1, 4), 3x(3, 4), 4x(3, 2), 3x(1, 2), 4x(1, 4), 1, 2, 1, 2, 4x(1, 4), 4x(1, 2), 3x(3, 2), 4x(3, 4), 3x(1, 4), 1, 2, 1, 2, 4x(1, 4), 3, 4, 3, 4, 3, 2, 3, 2, 1, 2, 1, 2, 6x(3, 2, 3, 4), 3, 2, 3, 2, 1, 2, 1, 2, 6x(3, 2, 3, 4), 3, 2, 3, 2, 1, 2, 1, 2, 6x(3, 2, 3, 4), 3, 2, 3, 2`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 81 Wheel on Opposites (p. 179, diagram 17) VERBATIM
- Ends 216; longest weft float 9; longest warp float 3; parity OK; sym=16.
- Threading: `4x(1, 2), 3, 4x(2, 1), 2, 3, 4x(2, 1), 2, 3, 4x(2, 1), 2, 3, 4x(2, 1), 2, 3, 4x(2, 1), 2, 3, 4x(2, 1), 2, 3, 4x(2, 1), 2, 3, 4x(2, 1), 3x(2, 3), 4, 1, 4, 1, 4x(4, 3), 4, 1, 2, 4x(3, 4), 4x(1, 4), 2x(3, 2, 1, 4), 4x(3, 2), 1, 4, 4x(3, 2), 1, 4, 1, 4, 4x(3, 2), 1, 4, 4x(3, 2), 2x(1, 4, 3, 2), 4x(1, 4), 3x(3, 4), 3, 2, 1, 4x(4, 3), 4, 1, 4, 1, 4, 3x(3, 2)`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 82 The Arrow (p. 179, diagram 17) UNCERTAIN-MINOR
- Ends 204; longest weft float 11; longest warp float 3; parity OK; sym=0. check ends 1, 2, 3, 4
- Threading: `5x(1, 2), 4x(3, 2), 3, 4, 3, 5x(4, 1), 4, 3, 4, 5x(3, 2), 4x(1, 2), 1, 4, 1, 4, 5x(1, 2), 1, 4, 1, 4, 5x(1, 2), 4x(3, 2), 3, 4, 3, 5x(4, 1), 4, 3, 4, 5x(3, 2), 4x(1, 2), 1, 5x(4, 3), 4, 1, 4, 1, 5x(4, 3), 4, 1, 4, 1, 5x(4, 3), 4, 1, 4, 1, 5x(4, 3), 4, 1, 4, 1, 5x(4, 3), 4, 1, 4, 1, 5x(4, 3), 4`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 84 Double Chariot Wheels (Church Windows) (p. 181, diagram 18) VERBATIM
- Ends 188; longest weft float 11; longest warp float 3; parity OK; sym=0.
- Threading: `1, 2, 1, 4x(2, 3), 2, 1, 2, 1, 4x(2, 3), 2, 1, 2, 1, 4x(2, 3), 2, 1, 2, 1, 4x(2, 3), 2, 1, 2, 1, 4x(2, 3), 2, 1, 2, 1, 4x(2, 3), 2, 1, 2, 1, 4, 1, 5x(4, 3), 5x(4, 1), 2, 1, 2, 5x(1, 4), 5x(3, 4), 1, 4, 2x(1, 2, 1, 2, 3, 2, 3, 2), 1, 2, 1, 4, 1, 5x(4, 3), 5x(4, 1), 2, 1, 2, 5x(1, 4), 5x(3, 4), 1, 4`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 85 Double Chariot Wheels B (p. 181, diagram 18) VERBATIM
- Ends 112; longest weft float 9; longest warp float 3; parity OK; sym=0.
- Threading: `4x(1, 2), 3, 2, 3, 4x(2, 1), 2, 3, 2, 3, 4x(2, 1), 2, 3, 2, 3, 4, 3, 4, 1, 4, 1, 2x(4, 3, 4, 3, 2, 3, 2, 3), 4, 3, 4, 1, 4, 1, 4, 3, 4, 3, 2, 3, 2, 1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4, 1, 2x(4, 3, 4, 3, 2, 3, 2, 3), 4, 3, 4, 1, 4, 1, 4, 3, 4, 3, 2, 3, 2`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 87 Double Chariot Wheels D on Opposites (p. 181, diagram 18) VERBATIM
- Ends 186; longest weft float 11; longest warp float 3; parity OK; sym=14.
- Threading: `4x(1, 2), 3, 4, 4x(1, 2), 3, 4, 4x(1, 2), 3, 4, 4x(1, 2), 3, 4, 4x(1, 2), 3, 4, 4x(1, 2), 3, 4, 3, 4, 1, 4, 1, 4, 5x(3, 2), 5x(1, 4), 3, 4, 3, 5x(4, 1), 5x(2, 3), 4, 1, 4, 1, 4, 3, 4, 3, 4x(2, 1), 4, 3, 4, 3, 4, 1, 4, 1, 5x(2, 3), 2, 5x(1, 4), 3, 4, 3, 5x(4, 1), 5x(2, 3), 4, 1, 4, 1, 4, 3, 4, 3, 2`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 88 Double Lover's Knot (p. 181, diagram 18) VERBATIM
- Ends 424; longest weft float 10; longest warp float 3; parity OK; sym=0.
- Threading: `5x(1, 2), 3, 2, 3, 4x(2, 1), 2, 3, 2, 3, 4x(2, 1), 2, 3, 2, 3, 4x(2, 1), 2, 3, 2, 3, 4x(2, 1), 2, 3, 2, 3, 4x(2, 1), 2, 3, 2, 3, 4x(2, 1), 2, 3, 2, 3, 4x(2, 1), 2, 3, 2, 3, 4x(2, 1), 2, 3, 2, 3, 5x(2, 1), 2x(4, 1, 4, 1, 4, 3, 4, 3), 3x(4, 1), 2x(2, 1, 2, 3), 2, 3, 4, 3, 4, 1, 4, 1, 4, 3, 4, 3, 2x(2, 3, 2, 1), 2, 3x(1, 4), 2x(3, 4, 3, 4, 1, 4, 1, 4), 5x(1, 2), 4x(3, 2), 2x(1, 2, 3, 2, 3, 2), 3, 2, 3, 5x(2, 1), 2x(4, 1, 4, 1, 4, 3, 4, 3), 3x(4, 1), 2x(2, 1, 2, 3), 2, 3, 4, 3, 4, 1, 4, 1, 4, 3, 4, 3, 2x(2, 3, 2, 1), 2, 3x(1, 4), 2x(3, 4, 3, 4, 1, 4, 1, 4), 5x(1, 2), 4x(3, 2), 2x(1, 2, 3, 2, 3, 2), 3, 2, 3, 5x(2, 1), 2x(4, 1, 4, 1, 4, 3, 4, 3), 3x(4, 1), 2x(2, 1, 2, 3), 2, 3, 4, 3, 4, 1, 4, 1, 4, 3, 4, 3, 2x(2, 3, 2, 1), 2, 3x(1, 4), 2x(3, 4, 3, 4, 1, 4, 1, 4)`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 89 Irish Chain (p. 182, diagram 19) VERBATIM
- Ends 268; longest weft float 8; longest warp float 3; parity OK; sym=0.
- Threading: `4x(1, 2), 6x(3, 2, 1, 2, 1, 2, 1, 2), 1, 5x(4, 1, 4, 3), 4, 1, 4, 4x(1, 2), 6x(3, 2, 1, 2, 1, 2, 1, 2), 1, 4, 1, 4, 3, 4, 3, 2, 3, 2, 3, 2x(4, 3, 4, 1, 4, 1), 4, 3, 4, 3, 2, 3, 2, 3, 4, 3, 2x(4, 1, 4, 1, 2, 1, 2, 1), 4, 1, 4, 3, 4, 3, 2, 3, 2, 3, 2x(4, 3, 4, 1, 4, 1), 4, 3, 4, 3, 2, 3, 2, 3, 4, 3, 2x(4, 1, 4, 1, 2, 1, 2, 1), 4, 1, 4, 3, 4, 3, 2, 3, 2, 3, 2x(4, 3, 4, 1, 4, 1), 4, 3, 4, 3, 2, 3, 2, 3, 4, 3, 4, 1, 4`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 90 Wheel Pattern from Arkansas (p. 182, diagram 19) VERBATIM
- Ends 266; longest weft float 8; longest warp float 3; parity OK; sym=0.
- Threading: `12x(2, 1, 2, 1, 2, 1, 2, 3), 2, 3, 4, 1, 4, 1, 3x(4, 3), 4x(4, 1), 2, 3, 2, 3, 2, 4x(1, 4), 3x(3, 4), 1, 4, 1, 4, 3, 2x(2, 3, 2, 1, 2, 1, 2, 1), 2, 3, 2, 3, 4, 1, 4, 1, 3x(4, 3), 4x(4, 1), 2, 3, 2, 3, 2, 4x(1, 4), 3x(3, 4), 1, 4, 1, 4, 3, 2x(2, 3, 2, 1, 2, 1, 2, 1), 2, 3, 2, 3, 4, 1, 4, 1, 3x(4, 3), 4x(4, 1), 2, 3, 2, 3, 2, 4x(1, 4), 3x(3, 4), 1, 4, 1, 4, 3, 2, 3`
- Tie-up: standard; treadling: tromp as writ with tabby, omit two-thread accidentals in treadling
##### No. 91 Whig Rose (Methodist Wheel) (p. 182, diagram 19) VERBATIM
- Ends 102; longest weft float 10; longest warp float 3; parity OK; sym=0.
- Threading: `1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4, 3x(1, 2), 2x(3, 2, 3, 2, 1, 2), 1, 2, 5x(1, 4), 4x(3, 4), 2x(1, 4, 3, 4), 3x(3, 4), 4x(1, 4), 3x(1, 2), 2x(3, 2, 3, 2, 1, 2), 1, 2, 1, 4, 1, 4, 3, 4, 3, 2, 3, 2`
- Tie-up: standard; treadling: (pattern picks, tabby between) `3x(2), 3x(1), 3x(1) [sic, printed twice], 3x(4), 3x(3) | small rose 5x(2), 5x(1), 2x(2), 5x(1), 5x(2) | large rose 9x(3), 9x(4), 2x(3), 2x(4), 2x(3), 9x(4), 9x(3) | repeat small rose | 3x(3), 3x(4), 3x(1)`; VERBATIM from pp. 115-186; also woven as drawn in
##### No. 92 Whig Rose on Opposites (p. 182, diagram 19) UNCERTAIN-MINOR
- Ends 134; longest weft float 13; longest warp float 3; parity OK; sym=16. check ends 123
- Threading: `1, 2, 1, 2, 3, 4, 3, 4, 1, 4, 1, 4, 3, 2, 3, 3x(2, 1), 2x(2, 3, 4, 3, 4, 3, 4, 1), 2, 1, 2, 1, 6x(2, 3), 6x(4, 1), 2x(2, 3, 4, 1), 5x(4, 1), 6x(2, 3), 3x(2, 1), 2x(2, 3, 4, 3, 4, 3, 4, 1), 2, 1, 2, 1, 2, 3, 2, 3, 4, 1, 4, 1, 4, 3, 4, 3, 4`
- Tie-up: standard; treadling: (pattern picks, tabby between) `4x(3), 4x(1), 4x(2), 4x(4) | small rose 6x(3), 6x(1), 2x(3), 6x(1), 6x(3) | large rose 9x(3), 12x(2), 2x(4), 2x(2), 2x(4), 12x(2), 12x(4) [the asymmetric 9 and 12 are as printed] | repeat small rose | 4x(4), 4x(2), 4x(1)`; VERBATIM from pp. 115-186
##### No. 93 Wreath Rose (p. 182, diagram 19) VERBATIM
- Ends 198; longest weft float 13; longest warp float 3; parity OK; sym=0.
- Threading: `1, 2, 3, 2, 1, 4, 1, 4, 3, 4, 4x(3, 2), 2x(1, 2, 1, 2, 1, 2, 3, 2), 3, 2, 3, 2, 6x(3, 4), 1, 4, 1, 4, 3, 4, 3, 6x(4, 1), 2x(4, 3, 4, 3, 4, 1, 4, 1), 4x(4, 1), 4, 3, 4, 3, 4, 1, 4, 1, 6x(4, 3), 3x(2, 3), 2x(2, 1, 2, 1, 2, 1, 2, 3), 3x(2, 3), 4, 3, 4, 1, 4, 2x(1, 2, 3, 2), 1, 4, 1, 4, 3, 4, 4x(3, 2), 2x(1, 2, 1, 2, 1, 2, 3, 2), 3, 2, 3, 2, 3, 4, 3, 4, 1, 4, 1, 2, 3, 2`
- Tie-up: standard; treadling: tromp as writ with tabby; also woven as drawn in (Atwater prints a special treadling on the facing text page, not transcribed here)
##### No. 94 Indiana Rose (p. 182, diagram 19) UNCERTAIN-MINOR
- Ends 180; longest weft float 13; longest warp float 3; parity OK; sym=0. check ends 124
- Threading: `10x(1, 2, 1, 2, 3, 2, 3, 2), 1, 2, 3x(1, 4), 3, 4, 3, 4, 3x(3, 2), 1, 2, 1, 2, 6x(1, 4), 6x(3, 4), 2x(1, 4, 1, 4, 3, 4, 3, 4), 4x(3, 4), 5x(1, 4), 3x(1, 2), 3, 2, 3, 2, 3x(3, 4), 1, 4, 1, 4`
- Tie-up: standard; treadling: (pattern picks, tabby between) `10x(4x(2), 4x(1)) | 4x(2), 5x(3), 5x(4), 5x(1), 5x(2), 12x(3), 12x(4), 4x(3), 4x(4), 4x(3), 12x(4), 12x(3), 5x(2), 5x(1), 5x(4), 5x(3)`; VERBATIM from pp. 115-186
##### No. 95 Pond Lily (p. 185, diagram 20) UNCERTAIN-MINOR
- Ends 98; longest weft float 11; longest warp float 3; parity OK; sym=0. check ends 1, 2, 3, 4, 5, 6, 7
- Threading: `1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4, 5x(1, 2), 5x(3, 2), 2x(1, 2, 1, 2, 3, 2, 3, 2), 3x(3, 2), 4x(1, 2), 1, 4, 1, 4, 3, 4, 3, 2, 3, 2, 1, 2, 3x(1, 4), 2x(3, 4, 3, 4, 3, 4, 1, 4), 1, 4`
- Tie-up: standard; treadling: (pattern picks, tabby between) `3x(2), 3x(1), 3x(4), 3x(3) | large rose 10x(2), 10x(1), 4x(2), 4x(1), 4x(2), 10x(1), 10x(2) | 3x(3), 3x(4), 3x(1), 3x(2) | small rose 6x(3), 6x(4), 2x(3), 6x(4), 6x(3)`; VERBATIM from pp. 115-186; also woven as drawn in
##### No. 96 Maltese Cross (p. 185, diagram 20) VERBATIM
- Ends 78; longest weft float 7; longest warp float 3; parity OK; sym=0.
- Threading: `1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 3, 2, 3, 2, 1, 2, 1, 4, 1, 3x(4, 3), 2, 3, 3x(2, 3, 2, 1, 2, 1, 2, 1), 3x(2, 3), 4, 3, 4, 3, 4, 1, 4, 1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 3, 2, 3, 2`
- Tie-up: standard; treadling: (pattern picks, tabby between) `4x(1), 3x(2), 3x(3), 3x(4), 6x(1), 6x(2), 6x(3), 2x(2), 6x(3), 2x(2), 6x(3), 6x(2), 6x(1), 3x(4), 3x(3), 3x(2), 4x(1), 3x(2), 4x(3), 3x(2)`; VERBATIM from pp. 115-186; also woven as drawn in
##### No. 97 Large Maltese Cross (Daggett House) (p. 185, diagram 20) VERBATIM
- Ends 102; longest weft float 8; longest warp float 3; parity OK; sym=0.
- Threading: `1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4, 1, 2, 1, 2, 4x(1, 4), 3x(3, 4), 4x(3, 2), 3x(1, 2), 3x(1, 4), 1, 2, 1, 2, 3x(1, 4), 4x(1, 2), 3x(3, 2), 4x(3, 4), 3x(1, 4), 1, 2, 1, 2, 1, 4, 1, 4, 3, 4, 3, 2, 3, 2`
- Tie-up: standard; treadling: (pattern picks, tabby between) `4x(1), 3x(4), 3x(3), 3x(2), 4x(1), 7x(2), 7x(3), 7x(4), 7x(1), 7x(2), 4x(1), 7x(2), 7x(1), 7x(4), 7x(3), 7x(2), 4x(1), 3x(2), 3x(3), 3x(4)`; VERBATIM from pp. 115-186
##### No. 98 Whig Rose and Lover's Knot (p. 185, diagram 20) UNCERTAIN-MINOR
- Ends 260; longest weft float 13; longest warp float 3; parity OK; sym=0. check ends 51, 113
- Threading: `1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4, 1, 2, 1, 2, 3, 2, 3, 2, 1, 2, 1, 4, 1, 4, 3, 4, 3x(3, 2), 2x(1, 2, 1, 2, 3, 2), 3, 2, 6x(3, 4), 6x(1, 4), 2x(3, 4, 1, 4), 5x(1, 4), 5x(3, 4), 3x(3, 2), 2x(1, 2, 1, 2, 3, 2), 3, 2, 3, 4, 3, 4, 1, 4, 1, 2, 1, 2, 3, 2, 3, 2, 1, 2, 1, 4, 1, 4, 3, 4, 3, 2, 3, 2, 1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4, 3x(1, 2), 2x(3, 2, 3, 2, 1, 2), 1, 2, 6x(1, 4), 6x(3, 4), 2x(1, 4, 3, 4), 5x(3, 4), 5x(1, 4), 3x(1, 2), 2x(3, 2, 3, 2, 1, 2), 1, 2, 1, 4, 1, 4, 3, 4, 3, 2, 3, 2`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 99 Small Pattern on Opposites (p. 185, diagram 20) VERBATIM
- Ends 172; longest weft float 11; longest warp float 3; parity OK; sym=10.
- Threading: `1, 2, 1, 2, 5x(3, 4), 5x(1, 2), 3, 2, 3, 5x(4, 1), 2, 3, 2, 3, 4, 3, 4, 1, 2, 1, 2, 1, 4, 1, 4, 5x(3, 2), 1, 4, 1, 5x(4, 3), 5x(2, 1), 4, 3, 4, 3, 5x(2, 1), 5x(4, 3), 4, 1, 4, 1, 5x(2, 3), 4, 1, 4, 1, 2, 1, 2, 3, 4, 3, 4, 3, 2, 3, 2, 5x(1, 4), 3, 2, 3, 5x(2, 1), 2, 5x(3, 4)`
- Tie-up: standard; treadling: tromp as writ with tabby, omit two-thread accidentals in treadling
##### No. 100 Wheel of Fortune (Cup and Saucer) (p. 185, diagram 20) VERBATIM
- Ends 196; longest weft float 10; longest warp float 3; parity OK; sym=0.
- Threading: `1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4, 1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4, 3x(1, 2), 3x(3, 2), 5x(3, 4), 4x(1, 4), 4x(1, 2, 1, 4), 4x(1, 4), 4x(3, 4), 4x(3, 2), 1, 2, 1, 2, 1, 4, 1, 4, 3, 4, 3, 2, 3, 2, 1, 2, 1, 4, 1, 4, 3, 4, 3, 2, 3, 2, 1, 2, 3x(1, 4), 3x(3, 4), 5x(3, 2), 4x(1, 2), 4x(1, 4, 1, 2), 4x(1, 2), 4x(3, 2), 4x(3, 4), 1, 4, 1, 4`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 101 Wheels of Time (p. 185, diagram 20) VERBATIM
- Ends 212; longest weft float 13; longest warp float 3; parity OK; sym=12.
- Threading: `2, 1, 2, 3, 2, 3, 4, 1, 4, 3, 4, 3, 2, 1, 2, 3, 2, 3, 4, 1, 4, 3, 4, 3, 3x(2, 1), 4x(2, 3), 5x(4, 1), 6x(4, 3), 3x(4, 1, 2, 3), 5x(4, 3), 5x(4, 1), 4, 4x(3, 2), 3x(1, 2), 3, 4, 3, 4, 1, 4, 3, 2, 3, 2, 1, 2, 3, 4, 3, 4, 1, 4, 3, 2, 3, 2, 1, 2, 3x(3, 4), 3x(1, 4), 1, 5x(2, 3), 6x(2, 1), 3x(2, 3, 4, 1), 5x(2, 1), 5x(2, 3), 2, 4x(1, 4), 3, 4, 3, 4, 3`
- Tie-up: standard; treadling: tromp as writ with tabby (Atwater prints a special treadling on the facing text page, not transcribed here)
##### No. 105 Sunrise with Small Crosses (p. 188, diagram 21) VERBATIM
- Ends 344; longest weft float 11; longest warp float 3; parity OK; sym=4.
- Threading: `5x(1, 2), 5x(3, 4, 1, 2), 3, 2, 3, 4, 3, 4, 1, 4, 4x(1, 2), 1, 4, 1, 4, 3, 4, 3, 2, 5x(3, 2, 1, 4), 4x(3, 4), 5x(3, 2), 4x(1, 2), 5x(1, 4), 3x(3, 4), 4x(3, 2), 3x(1, 2), 4x(1, 4), 3, 4, 3, 4, 3x(3, 2), 1, 2, 1, 2, 3x(1, 4), 3, 4, 3, 2, 3, 2, 1, 2, 1, 4, 1, 4, 3, 2, 1, 5x(4, 3), 4, 1, 2, 3, 4, 1, 4, 1, 2, 1, 2, 3, 2, 3, 4, 3, 3x(4, 1), 2, 1, 2, 1, 3x(2, 3), 4, 3, 4, 3, 4x(4, 1), 3x(2, 1), 4x(2, 3), 3x(4, 3), 5x(4, 1), 4x(2, 1), 5x(2, 3), 4x(4, 3), 5x(4, 1, 2, 3), 2, 3, 4, 3, 4, 1, 4, 4x(1, 2), 1, 4, 1, 4, 3, 4, 3, 2, 4x(3, 2, 1, 4), 3, 2`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 106 Sunrise on the Walls of Troy (p. 188, diagram 21) VERBATIM
- Ends 202; longest weft float 11; longest warp float 3; parity OK; sym=0.
- Threading: `5x(1, 2), 6x(1, 4, 3, 4), 5x(1, 2), 2x(3, 4, 1, 2), 4x(1, 2), 2x(1, 4, 3, 2), 4x(1, 2), 6x(1, 4, 3, 4), 5x(1, 2), 1, 4x(4, 3), 3x(2, 3), 4x(2, 1), 4, 1, 4, 1, 3x(4, 3), 2, 3, 2, 1, 2, 1, 4, 3, 5x(2, 1), 2, 3, 4, 1, 2, 1, 2, 3, 2, 3x(3, 4), 1, 4, 1, 4, 4x(1, 2), 3x(3, 2), 4x(3, 4)`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 108 Sunrise and Dog Tracks (p. 190, diagram 22) VERBATIM
- Ends 464; longest weft float 9; longest warp float 3; parity OK; sym=138.
- Threading: `3x(1, 2, 3, 4), 4x(1, 2), 4x(1, 4), 3x(3, 4), 3x(3, 2), 1, 2, 1, 2, 3x(1, 4), 3, 4, 3, 4, 3, 2, 3, 2, 1, 2, 1, 4, 1, 4, 3, 4, 3, 2, 3, 2, 3, 4, 3, 4, 1, 4, 1, 2, 1, 2, 1, 4, 1, 4, 3, 4, 3, 2, 3, 2, 3, 4, 3, 4, 1, 4, 1, 2, 1, 2, 3, 2, 3x(3, 4), 1, 4, 1, 4, 3x(1, 2), 3, 2, 3, 2, 4x(3, 4), 3x(1, 4), 4x(1, 2), 3x(1, 4, 3, 2), 1, 4x(4, 3), 3x(2, 3), 3x(4, 3), 3x(2, 3), 3x(4, 3), 3x(2, 3), 3x(4, 3), 2x(4, 1, 2, 3), 4, 3, 4, 3, 4x(4, 1), 3x(2, 1), 3x(4, 1), 3x(4, 3), 2x(2, 1, 4, 3), 3x(4, 3), 3x(2, 3), 3x(4, 3), 3x(2, 3), 3x(4, 3), 3x(2, 3), 3x(4, 3), 2x(4, 1, 2, 3), 3x(2, 3), 8x(2, 1, 4, 1), 4x(2, 3), 2x(2, 1, 4, 3), 4x(2, 3), 2x(4, 1, 2, 3), 3x(2, 3), 8x(2, 1, 4, 1), 4x(2, 3), 2x(2, 1, 4, 3), 2x(4, 3, 4, 3, 2, 3, 2, 3), 4, 3, 4, 3, 3x(4, 1), 2x(2, 1, 2, 1, 4, 1, 4, 1), 4`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 109 Elaborate Composite Pattern, New York (p. 190, diagram 22) VERBATIM
- Ends 408; longest weft float 10; longest warp float 3; parity OK; sym=0.
- Threading: `5x(1, 2), 3x(3, 2), 4x(3, 4), 3x(1, 4), 4x(1, 2), 3, 2, 3, 2, 3x(3, 4), 1, 4, 1, 4, 3x(1, 2), 3, 2, 3, 4, 3, 4, 1, 4, 1, 2, 2x(1, 2, 3, 4), 3x(3, 4), 3, 2, 1, 4, 3, 2, 1, 2, 1, 4, 1, 4, 3, 4, 3, 2, 3, 3x(2, 1), 4, 1, 4, 1, 3x(4, 3), 2, 3, 2, 3, 4x(2, 1), 3x(4, 1), 4x(4, 3), 3x(2, 3), 5x(2, 1), 4, 1, 4, 4x(1, 2), 1, 4, 1, 4, 4x(1, 2), 1, 4, 1, 4, 5x(1, 2), 4x(3, 2), 1, 4x(2, 3), 2, 1, 4x(2, 3), 2, 1, 5x(2, 3), 3x(4, 3), 2x(4, 1, 4, 1, 4, 1, 4, 3), 3x(4, 3), 2, 3, 2, 1, 2, 3, 2, 4x(3, 4), 2x(1, 4, 1, 4, 1, 4, 3, 4), 3, 4, 3, 4, 3, 2, 3, 2, 1, 2, 3, 2, 4x(3, 4), 2x(1, 4, 1, 4, 1, 4, 3, 4), 3, 4, 3, 4, 5x(3, 2), 1, 4x(2, 3), 2, 1, 4x(2, 3), 2, 1, 4x(2, 3), 5x(2, 1), 4, 1, 4, 4x(1, 2), 1, 4, 1, 4, 4x(1, 2), 1, 4, 1, 4`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 110 Star of Bethlehem (p. 190, diagram 22) VERBATIM
- Ends 116; longest weft float 10; longest warp float 3; parity OK; sym=0.
- Threading: `1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4, 5x(1, 2), 4x(3, 2), 5x(3, 4), 4x(1, 4), 1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4, 1, 4, 3, 4, 3, 2, 3, 2, 1, 2, 5x(1, 4), 4x(3, 4), 5x(3, 2), 4x(1, 2), 1, 4, 1, 4, 3, 4, 3, 2, 3, 2`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 112 Blooming Leaf (p. 191, diagram 23) UNCERTAIN-MINOR
- Ends 336; longest weft float 12; longest warp float 3; parity OK; sym=0. check ends 1, 2, 3, 4, 5
- Threading: `3x(1, 2), 3x(3, 2), 3x(1, 2), 3x(3, 2), 3x(1, 2), 3x(3, 2), 3x(1, 2), 3x(3, 2), 3x(1, 2), 3x(3, 2), 3x(1, 2), 3x(3, 2), 3x(1, 2), 3x(3, 2), 3x(1, 2), 3x(3, 2), 1, 2, 1, 2, 1, 4, 1, 4, 3, 4, 3, 2, 3, 2, 1, 2, 1, 4, 1, 4, 3, 4, 3x(3, 2), 3x(1, 2), 6x(1, 4), 5x(3, 4), 5x(1, 4), 5x(3, 4), 6x(3, 2), 3x(1, 2), 3x(1, 4), 3, 4, 3, 2, 3, 2, 1, 2, 1, 4, 1, 4, 3, 4, 3, 2, 3, 5x(2, 1), 2, 3, 2, 3, 4, 3, 4, 1, 4, 1, 2, 1, 2, 3, 2, 3, 4, 3, 3x(4, 1), 3x(2, 1), 6x(2, 3), 5x(4, 3), 5x(4, 1), 5x(4, 3), 6x(4, 1), 3x(2, 1), 3x(2, 3), 4, 3, 4, 1, 4, 1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 113 Blooming Leaf from Arkansas (p. 191, diagram 23) VERBATIM
- Ends 284; longest weft float 12; longest warp float 3; parity OK; sym=0.
- Threading: `4x(1, 2), 1, 4, 1, 4, 4x(1, 2), 1, 4, 3, 2, 1, 2, 3, 4, 4x(1, 2), 1, 4, 1, 4, 4x(1, 2), 1, 4, 3, 2, 1, 2, 3, 4, 4x(1, 2), 1, 4, 1, 4, 4x(1, 2), 1, 4, 3, 2, 1, 4, 1, 4, 3, 4, 3x(3, 2), 1, 2, 1, 2, 4x(1, 4), 3x(3, 4), 5x(3, 2), 6x(3, 4), 5x(1, 4), 3x(3, 4), 4x(3, 2), 1, 2, 1, 2, 3x(1, 4), 3, 4, 3, 2, 3, 2, 1, 4, 3, 5x(2, 1), 2, 3, 4, 1, 2, 3, 2, 3, 4, 3, 3x(4, 1), 2, 1, 2, 1, 4x(2, 3), 3x(4, 3), 5x(4, 1), 6x(4, 3), 5x(2, 3), 3x(4, 3), 4x(4, 1), 2, 1, 2, 1, 3x(2, 3), 4, 3, 4, 1, 4, 1, 2, 3, 4`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 114 North Carolina Beauty (p. 191, diagram 23) UNCERTAIN-MINOR
- Ends 124; longest weft float 9; longest warp float 3; parity OK; sym=0. check ends 47
- Threading: `1, 2, 1, 2, 3, 2, 2x(3, 4, 3, 4, 1, 4), 1, 4, 1, 4, 1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4, 1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4, 4x(1, 2), 4x(3, 2), 1, 2, 1, 4x(2, 3), 4x(2, 1), 4, 1, 4, 3, 4, 3, 2, 3, 2, 1, 2, 1, 4, 1, 4, 3, 4, 3, 2, 3, 2, 1, 2, 4x(1, 4), 3, 4, 3, 4, 1, 4, 3, 4, 3, 2, 3, 2`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 115 Double Bow-Knot (Maple Leaf, Reed Leaf, Muscadine Hulls) (p. 191, diagram 23) VERBATIM
- Ends 240; longest weft float 11; longest warp float 3; parity OK; sym=0.
- Threading: `2x(1, 2, 3, 4), 1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4, 3x(1, 2), 3, 2, 3, 2, 4x(3, 4), 3x(1, 4), 4x(1, 2), 3, 2, 3, 2, 3x(3, 4), 1, 4, 1, 2, 1, 2, 3, 2, 3, 4, 2x(3, 4, 1, 2), 3, 5x(4, 1), 2x(4, 3, 2, 1), 4, 3, 4, 3, 2, 3, 2, 1, 2, 1, 4, 1, 3x(4, 3), 2, 3, 2, 3, 4x(2, 1), 3x(4, 1), 4x(4, 3), 2, 3, 2, 3, 3x(2, 1), 4, 1, 4, 3, 4, 3, 2, 3, 2, 1, 2x(2, 1, 4, 3), 8x(2, 1, 4, 1, 4, 1, 2, 1), 2, 1, 4, 1, 4`
- Tie-up: standard; treadling: tromp as writ with tabby; or Blazing-Star fashion: treadles 1, 2, 3, 4 in succession, equal picks
##### No. 116 Snow-Ball and Leaf (p. 191, diagram 23) VERBATIM
- Ends 320; longest weft float 8; longest warp float 3; parity OK; sym=14.
- Threading: `3x(1, 2), 2x(3, 2, 3, 2, 3, 2, 1, 2), 1, 2, 1, 4, 1, 4, 3, 4, 1, 4, 3x(1, 2), 2x(3, 2, 3, 2, 3, 2, 1, 2), 1, 2, 1, 4, 1, 4, 3, 4, 1, 4, 3x(1, 2), 2x(3, 2, 3, 2, 3, 2, 1, 2), 1, 2, 1, 4, 1, 4, 3, 4, 1, 4, 3x(1, 2), 2x(3, 2, 3, 2, 3, 2, 1, 2), 1, 2, 1, 4, 1, 4, 3, 4, 1, 4, 3x(1, 2), 2x(3, 2, 3, 2, 3, 2, 1, 2), 1, 2, 1, 4, 1, 4, 3x(3, 4, 1, 4, 1, 2, 3, 2), 3, 2, 1, 2, 1, 4, 1, 4, 3, 4, 3, 2, 3, 4x(2, 1), 3x(4, 1), 4x(4, 3), 2, 3, 2, 1, 2, 1, 4, 1, 4, 3, 4, 3, 2x(2, 3, 2, 3, 4, 1, 4, 1), 2, 3, 2, 3, 4, 3, 4, 1, 4, 1, 2, 1, 2, 3, 2, 4x(3, 4), 3x(1, 4), 4x(1, 2), 3, 2, 3, 4, 3, 4, 1, 4, 1, 2, 3x(1, 2, 3, 2, 3, 4, 1, 4), 1, 4, 3, 4, 1, 4`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 117 Fig Leaf (Wandering Star) (p. 193, diagram 24) VERBATIM
- Ends 426; longest weft float 12; longest warp float 3; parity OK; sym=0.
- Threading: `3x(1, 2), 7x(3, 2, 3, 2, 1, 2, 1, 2), 1, 4, 3, 2, 1, 2, 1, 4, 1, 4, 3, 4, 3, 2, 3, 3x(2, 1), 3x(4, 1), 5x(4, 3), 4x(2, 3), 6x(2, 1), 4x(4, 1), 5x(4, 3), 3x(2, 3), 3x(2, 1), 4, 1, 4, 3, 4, 3, 2, 3, 2, 1, 2, 1, 4, 3, 4x(2, 1), 4x(2, 3), 2, 1, 2, 1, 4x(2, 3), 4x(2, 1), 4, 1, 4, 3, 4, 1, 4, 4x(1, 2), 4x(3, 2), 1, 2, 1, 4x(2, 3), 4x(2, 1), 4, 1, 4, 3, 4, 1, 4, 4x(1, 2), 4x(3, 2), 1, 2, 1, 4x(2, 3), 4x(2, 1), 4, 1, 4, 3, 4, 1, 4, 4x(1, 2), 4x(3, 2), 1, 2, 1, 4x(2, 3), 4x(2, 1), 2, 3, 4, 1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4, 3x(1, 2), 3x(3, 2), 5x(3, 4), 4x(1, 4), 6x(1, 2), 4x(3, 2), 5x(3, 4), 3x(1, 4), 3x(1, 2), 3, 2, 3, 4, 3, 4, 1, 4, 1, 2, 1, 2, 3, 4`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 120 The Pomegranate (p. 193, diagram 24) VERBATIM
- Ends 210; longest weft float 10; longest warp float 3; parity OK; sym=0.
- Threading: `4x(1, 2), 1, 4, 3, 4x(2, 1), 2, 3, 4, 4x(1, 2), 1, 4, 3, 4x(2, 1), 2, 3, 4, 4x(1, 2), 1, 4, 3, 2, 1, 2, 1, 4, 1, 4, 3, 4, 3, 2, 3, 3x(2, 1), 4, 1, 4, 1, 4x(4, 3), 3x(2, 3), 5x(2, 1), 4x(4, 1), 5x(4, 3), 4x(2, 3), 4x(2, 1), 5x(2, 3), 4x(4, 3), 5x(4, 1), 4x(2, 1), 4x(2, 3), 3x(4, 3), 3x(4, 1), 2, 1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4, 1, 2, 1, 2, 3, 4`
- Tie-up: standard; treadling: tromp as writ with tabby (Atwater prints a special treadling on the facing text page, not transcribed here)
##### No. 121 Monk's Belt (p. 195, diagram 25) VERBATIM
- Ends 44; longest weft float 8; longest warp float 3; parity OK; sym=10.
- Threading: `2x(1, 2, 3, 4), 4x(1, 2), 4x(3, 4), 1, 2, 4x(3, 4), 4x(1, 2), 3, 4`
- Tie-up: standard; treadling: any sequence of treadles 1 and 3 only, with tabby (two-block)
- As-drawn pattern picks (DERIVED): `2x(1, 2, 3, 4), 3x(1, 1), 1, 2, 3x(3, 3), 3, 4, 1, 2, 3x(3, 3), 3, 4, 3x(1, 1), 1, 2, 3, 4`
##### No. 122 Lasting Beauty (p. 195, diagram 25) VERBATIM
- Ends 184; longest weft float 16; longest warp float 3; parity OK; sym=34.
- Threading: `8x(1, 2), 8x(3, 4), 2x(1, 2, 1, 2, 3, 4, 3, 4), 6x(3, 4), 8x(1, 2), 13x(3, 4, 3, 4, 1, 2, 1, 2), 3, 4, 3, 4`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 123 Queen's Patch (Queen's Victory) (p. 195, diagram 25) VERBATIM
- Ends 234; longest weft float 10; longest warp float 3; parity OK; sym=48.
- Threading: `5x(1, 2), 3, 4, 5x(1, 2), 3, 4, 5x(1, 2), 4x(3, 4), 5x(1, 2), 3, 4, 5x(1, 2), 3, 4, 5x(1, 2), 4x(3, 4), 5x(1, 2), 3, 4, 5x(1, 2), 3, 4, 5x(1, 2), 4x(3, 4), 5x(1, 2), 3, 4, 5x(1, 2), 3, 4, 5x(1, 2), 4x(3, 4), 1, 2, 4x(3, 4), 10x(1, 2, 3, 4), 3x(3, 4), 1, 2, 4x(3, 4)`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 124 Sugar Loaf (Window Sash) (p. 195, diagram 25) VERBATIM
- Ends 88; longest weft float 8; longest warp float 3; parity OK; sym=18.
- Threading: `4x(1, 2), 3, 4, 4x(1, 2), 3, 4, 4x(1, 2), 3, 4, 4x(1, 2), 3, 4, 4x(1, 2), 3, 4, 4x(1, 2), 3x(3, 4, 3, 4, 3, 4, 1, 2), 3x(3, 4)`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 125 Four O'Clock (p. 195, diagram 25) VERBATIM
- Ends 132; longest weft float 14; longest warp float 3; parity OK; sym=30.
- Threading: `1, 2, 1, 2, 3x(3, 4), 4x(1, 2), 7x(3, 4), 4x(1, 2), 3x(3, 4), 1, 2, 5x(1, 2, 3, 4), 3, 4, 3x(1, 2), 4x(3, 4), 7x(1, 2), 4x(3, 4), 3x(1, 2), 3, 4, 4x(3, 4, 1, 2), 3, 4`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 127 Cloudless Beauty (Richmond Beauty) (p. 195, diagram 25) VERBATIM
- Ends 184; longest weft float 9; longest warp float 3; parity OK; sym=0.
- Threading: `4x(1, 2), 3, 4x(2, 1), 2, 3, 4x(2, 1), 2, 3, 4x(2, 1), 2, 4x(3, 4), 3, 2, 4x(3, 4), 3, 4x(2, 1), 2, 4x(3, 4), 3, 2, 4x(3, 4), 3, 2, 4x(3, 4), 3, 2, 4x(3, 4), 3, 2, 4x(3, 4), 3, 2, 4x(3, 4), 3, 2, 4x(3, 4), 3, 2, 4x(3, 4), 3, 2, 4x(3, 4), 3, 4x(2, 1), 2, 4x(3, 4), 3, 2, 4x(3, 4), 3, 2`
- Tie-up: standard; treadling: tromp as writ with tabby; do not use treadle 4
##### No. 128 Leopard Skin (p. 197, diagram 26) VERBATIM
- Ends 154; longest weft float 13; longest warp float 3; parity OK; sym=0.
- Threading: `2, 1, 2, 1, 2, 3, 4, 3, 4, 3, 2, 1, 2, 1, 2, 3, 4, 3, 4, 3, 2, 1, 2, 1, 2, 3, 4, 3, 4, 3, 2, 1, 2, 1, 2, 3, 4, 3, 4, 3, 2, 1, 2, 1, 2, 3, 4, 3, 4, 3, 2, 1, 2, 1, 2, 3, 4, 3, 4, 3, 2, 1, 2, 1, 2, 3, 4, 3, 4, 3, 2, 1, 2, 1, 2, 3, 4, 3, 4, 3, 3x(2, 1), 6x(4, 1), 2, 1, 2, 1, 2, 3, 4, 3, 4, 3, 3x(2, 1), 6x(4, 1), 2, 1, 2, 1, 2, 3, 4, 3, 4, 3, 3x(2, 1), 6x(4, 1)`
- Tie-up: standard; treadling: tromp as writ with tabby, omit two-thread accidentals in treadling; omit treadle 2 (49: omit treadle 4)
##### No. 129 The Waterfall (p. 197, diagram 26) VERBATIM
- Ends 324; longest weft float 11; longest warp float 3; parity OK; sym=0.
- Threading: `4x(1, 2), 3, 4, 3, 4x(2, 1), 2, 3, 4, 1, 4, 1, 4, 3, 4x(2, 1), 2, 3, 4, 3, 4x(2, 1), 2, 3, 4, 3, 4x(2, 1), 2, 3, 4, 3, 4x(2, 1), 2, 3, 4, 3, 4x(2, 1), 2, 3, 4, 3, 4x(2, 1), 2, 3, 4, 3, 4x(2, 1), 2, 3, 4, 3, 4x(2, 1), 2, 3, 4, 1, 4, 1, 4, 3, 4x(2, 1), 2, 3, 4, 3, 4x(2, 1), 2, 3, 5x(4, 1), 4, 3, 5x(4, 1), 4, 3, 5x(4, 1), 4, 3, 5x(4, 1), 4, 3, 4x(2, 1), 2, 3, 4, 3, 4x(2, 1), 2, 3, 4, 1, 4, 1, 4, 3, 4x(2, 1), 2, 3, 4, 3, 4x(2, 1), 2, 3, 4, 1, 4, 1, 4, 3, 4x(2, 1), 2, 3, 4, 3, 4x(2, 1), 2, 3, 5x(4, 1), 4, 3, 5x(4, 1), 4, 3, 5x(4, 1), 4, 3, 5x(4, 1), 4, 3, 2`
- Tie-up: standard; treadling: tromp as writ with tabby; omit treadle 2 (49: omit treadle 4)
##### No. 130 Missouri Check (Missouri Patch) (p. 197, diagram 26) VERBATIM
- Ends 310; longest weft float 9; longest warp float 3; parity OK; sym=0.
- Threading: `4x(1, 2), 3, 4x(2, 1), 4, 3, 4, 3, 4, 4x(1, 2), 3, 4x(2, 1), 2, 3, 4x(2, 1), 2, 3, 4x(2, 1), 2, 3, 4x(2, 1), 2, 3, 4x(2, 1), 2, 3, 4x(2, 1), 2, 3, 4x(2, 1), 2, 3, 4x(2, 1), 2, 3, 4x(2, 1), 2, 3, 4x(2, 1), 2, 3, 4x(2, 1), 2, 3, 4x(2, 1), 4, 3, 4, 3, 4, 4x(1, 2), 3, 4x(2, 1), 4x(4, 3), 4, 1, 4x(4, 3), 4, 1, 4x(4, 3), 4, 1, 4x(4, 3), 4, 4x(1, 2), 3, 4x(2, 1), 4, 3, 4, 3, 4, 4x(1, 2), 3, 4x(2, 1), 4, 3, 4, 3, 4, 4x(1, 2), 3, 4x(2, 1), 4x(4, 3), 4, 1, 4x(4, 3), 4, 1, 4x(4, 3), 4, 1, 4x(4, 3), 4`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 131 Patch Pattern from Kentucky (p. 197, diagram 26) VERBATIM
- Ends 150; longest weft float 9; longest warp float 3; parity OK; sym=12.
- Threading: `4x(1, 2), 3, 4, 4x(1, 2), 3, 4, 4x(1, 2), 3, 4, 4x(1, 2), 3, 4, 4x(1, 2), 3, 4, 4x(1, 2), 3, 4, 4x(1, 2), 3, 4, 4x(3, 2), 3, 4, 4x(3, 2), 3, 4, 4x(3, 2), 3, 4x(4, 1), 4, 3, 4x(4, 1), 4, 4x(3, 2), 3, 4, 4x(3, 2), 3, 4, 4x(3, 2), 3, 4, 3, 2`
- Tie-up: standard; treadling: tromp as writ with tabby (Atwater prints a special treadling on the facing text page, not transcribed here)
##### No. 132 Doors and Windows (p. 199, diagram 27) VERBATIM
- Ends 96; longest weft float 13; longest warp float 3; parity OK; sym=16.
- Threading: `7x(1, 2, 1, 2, 3, 4, 3, 4), 1, 2, 1, 6x(2, 3), 6x(4, 1), 6x(2, 3), 2`
- Tie-up: standard; treadling: tromp as writ with tabby, omit two-thread accidentals in treadling
##### No. 137 Ladies' Delight (Sunflower) (p. 200, diagram 28) VERBATIM
- Ends 178; longest weft float 4; longest warp float 3; parity OK; sym=0.
- Threading: `1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4, 1, 2, 1, 2, 3, 2, 3, 4x(4, 3, 4, 1), 4, 9x(3, 4, 3, 2), 3, 4x(4, 3, 4, 1), 4, 3, 4, 3, 2, 3, 2, 1, 2, 1, 4, 1, 4, 3, 4, 3, 2, 3, 2, 4x(1, 2, 1, 4), 1, 9x(2, 1, 2, 3), 2, 4x(1, 2, 1, 4)`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 138/139 Cluster of Vines (ends 1-142 = Double Rose) (p. 200, diagram 28) UNCERTAIN-MINOR
- Ends 304; longest weft float 11; longest warp float 3; parity OK; sym=12. check ends 38
- Threading: `2x(1, 2, 1, 2, 3, 2, 3, 2), 3x(1, 2, 1, 4, 1, 4, 1, 2), 2x(1, 2, 3, 2, 3, 2, 1, 2), 1, 4, 1, 4, 3, 4, 3, 2, 3, 2, 1, 2, 1, 4, 1, 2x(4, 3, 4, 3, 2, 3, 2, 3), 3x(4, 3, 4, 1, 4, 1, 4, 3), 2x(4, 3, 2, 3, 2, 3, 4, 3), 4, 1, 4, 1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4, 2x(1, 2, 1, 2, 3, 2, 3, 2), 3x(1, 2, 1, 4, 1, 4, 1, 2), 2x(1, 2, 3, 2, 3, 2, 1, 2), 1, 4, 1, 4, 3, 4, 5x(3, 2), 1, 4, 1, 4, 5x(3, 2), 1, 4, 1, 4, 5x(3, 2), 1, 4, 1, 4, 5x(3, 2), 1, 4, 1, 4, 5x(3, 2), 1, 4, 1, 4, 5x(3, 2), 1, 4, 1, 4, 5x(3, 2), 3, 4, 3, 4, 1, 4`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 140 Small-Figured Coverlet (p. 200, diagram 28) VERBATIM
- Ends 202; longest weft float 6; longest warp float 3; parity OK; sym=0.
- Threading: `3x(1, 2), 2x(3, 2, 3, 2, 1, 2, 1, 2), 3x(1, 4), 3x(3, 4, 3, 4, 1, 4, 1, 4), 3x(1, 2), 2x(3, 2, 3, 2, 1, 2, 1, 2), 1, 4, 1, 4, 3, 4, 3, 2, 3, 2, 1, 2, 1, 4, 1, 4, 3, 4, 3, 2, 3, 2, 1, 2, 1, 4, 1, 3x(4, 3), 2x(2, 3, 2, 3, 4, 3, 4, 3), 3x(4, 1), 3x(2, 1, 2, 1, 4, 1, 4, 1), 3x(4, 3), 2x(2, 3, 2, 3, 4, 3, 4, 3), 4, 1, 4, 1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4, 1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 141 Double Sunflower (China Double) (p. 200, diagram 28) UNCERTAIN-MINOR
- Ends 422; longest weft float 5; longest warp float 3; parity OK; sym=0. check ends 373, 376
- Threading: `3x(1, 2, 1, 2, 3, 2, 3, 2), 1, 2, 1, 4, 1, 4, 3, 4, 3, 2, 3, 2, 3, 4, 3, 4, 1, 4, 3x(1, 2, 1, 2, 3, 2, 3, 2), 8x(1, 2, 1, 4, 1, 4, 1, 2), 3x(1, 2, 3, 2, 3, 2, 1, 2), 1, 4, 1, 4, 3, 4, 3, 2, 3, 2, 3, 4, 3, 4, 1, 4, 3x(1, 2, 1, 2, 3, 2, 3, 2), 1, 2, 1, 4, 1, 4, 3, 4, 3, 2, 3, 2, 1, 2, 1, 4, 1, 3x(4, 3, 4, 3, 2, 3, 2, 3), 4, 3, 4, 1, 4, 1, 2, 1, 2, 3, 2, 3, 2, 1, 2, 1, 4, 1, 3x(4, 3, 4, 3, 2, 3, 2, 3), 8x(4, 3, 4, 1, 4, 1, 4, 3), 3x(4, 3, 2, 3, 2, 3, 4, 3), 4, 1, 4, 1, 2, 1, 2, 3, 2, 3, 2, 1, 2, 1, 4, 1, 3x(4, 3, 4, 3, 2, 3, 2, 3), 4, 3, 4, 1, 4, 1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 1, 4`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 143 Work Complete (Catalpa Flower) (p. 202, diagram 29) UNCERTAIN-MINOR
- Ends 224; longest weft float 12; longest warp float 3; parity OK; sym=0. check ends 109
- Threading: `6x(1, 2), 3x(3, 2, 3, 2, 1, 2, 1, 2), 3x(1, 2), 6x(1, 4), 5x(3, 4), 3x(3, 2, 3, 2, 3, 4, 3, 4), 4x(3, 4), 10x(1, 4, 1, 4, 3, 4, 3, 4), 3x(3, 4), 3x(3, 2, 3, 2, 3, 4, 3, 4), 4x(3, 4), 5x(1, 4)`
- Tie-up: standard; treadling: tromp as writ with tabby
##### No. 144 Young Man's Fancy (p. 202, diagram 29) UNCERTAIN-MINOR
- Ends 216; longest weft float 16; longest warp float 3; parity OK; sym=0. check ends 121
- Threading: `8x(1, 2), 3x(3, 2, 3, 2, 1, 2, 1, 2), 5x(1, 2), 8x(1, 4), 7x(3, 4), 3x(3, 2, 3, 2, 3, 4, 3, 4), 6x(3, 4), 5x(1, 4, 1, 4, 3, 4, 3, 4), 5x(3, 4), 3x(3, 2, 3, 2, 3, 4, 3, 4), 6x(3, 4), 7x(1, 4)`
- Tie-up: standard; treadling: tromp as writ with tabby

##### Eight-shaft overshot on opposites without accidentals (p. 203, diagram 30) VERBATIM threading
- No. 148 adapted from the John Landes drawings: 192 ends, parity OK, sym=0. Threading `4x(1, 2), 3, 4, 3, 2, 1, 2, 5x(3, 4), 3, 2, 1, 2, 3, 4, 3, 4x(2, 1), 8, 7, 8, 7, 6, 5, 6, 5, 4, 3, 4, 3, 3x(2, 1), 2, 3, 4, 3, 4, 5, 6, 5, 6, 7, 8, 7, 8, 4x(1, 2), 3, 4, 3, 2, 1, 2, 5x(3, 4), 3, 2, 1, 2, 3, 4, 3, 4x(2, 1), 4x(6, 5), 2x(6, 7, 8, 7, 6, 5), 6, 6x(7, 8), 7, 6, 6x(7, 8), 7, 6, 6x(7, 8), 2x(7, 6, 5, 6, 7, 8), 7, 4x(6, 5), 6`
- No. 149 Diamond Coverlet, from Bronson: 78 ends, parity OK, sym=0. Threading `8, 7, 4x(6, 5), 6, 7, 8, 7, 8, 7, 6, 5, 6, 5, 4, 3, 4, 3, 2, 1, 2, 1, 2, 4x(3, 4), 3, 2, 1, 2, 4x(3, 4), 3, 2, 1, 2, 1, 2, 3, 4, 3, 4, 5, 6, 5, 6, 7, 8, 7, 8, 7, 4x(6, 5), 6, 7`
- Tie-up printed for 148 (sinking X marks read from the plate: 1=1,2,5,7; 2=3,4,6,8; 3=1,3,5,6; 4=2,4,7,8; A=2,4,6,8; B=1,3,5,7). RISING: `3+4+6+8, 1+2+5+7, 2+4+7+8, 1+3+5+6, 1+3+5+7, 2+4+6+8` (treadles 5, 6 tabby). Tromp as writ with tabby. Atwater: "Two methods of tie-up are given. Either tie-up can be used with either threading." [Atwater 1928, p. 203](https://archive.org/details/shuttlecraftbook028554mbp). Tie-up: VERBATIM-read, complement DERIVED.

### Gaps
- Read but failing checks, therefore omitted: Nos. 16, 19, 20 (Bonaparte's March), 25, 30, 31, 45, 53 alone, 80B/C, 83, 86, 102, 103, 104 (Walls of Jericho), 107 (Lee's Surrender), 111, 118, 119, 126, 133-136, 142, 145, 146, 147. They are legible in the scans and could be hand-finished. Sunrise is represented by Nos. 105, 106 and 108.
- John Landes's own book: no accessible full scan was located in the searches run; No. 46 and No. 148 are Atwater's adaptations of Landes drawings. Hall 1912 and Worst plates were not machine-read.
- Davison (1944) and Bertha Hayes miniature overshot: status not established by the searches run, so nothing was copied. Structural idea only: miniature overshot is a classic overshot threading with each block reduced to its minimum (2-4 ends) so floats stay short. Applying that to any draft above is a safe DERIVED route.
- No 1928 renewal search is needed for a work past 95 years, but no separate declaration of status was found beyond the open archive.org scan.

## Exact 4-shaft threadings for the classics

### Takeaway
Every named classic is in the list above by number.

### Cited Findings
- Honeysuckle: No. 6 — [Atwater 1928](https://archive.org/details/shuttlecraftbook028554mbp)
- Whig Rose: No. 91; on opposites 92; with Lover's Knot 98 — [Atwater 1928](https://archive.org/details/shuttlecraftbook028554mbp)
- Lover's Knot: No. 69 (small), 79, 88 (double), 70 (opposites) — [Atwater 1928](https://archive.org/details/shuttlecraftbook028554mbp)
- Blooming Leaf: No. 112, 113 — [Atwater 1928](https://archive.org/details/shuttlecraftbook028554mbp)
- Orange Peel: No. 10 (first 88 ends = single) — [Atwater 1928](https://archive.org/details/shuttlecraftbook028554mbp)
- Wheel of Fortune: No. 100; Wheels of Time 101 — [Atwater 1928](https://archive.org/details/shuttlecraftbook028554mbp)
- Cat Track and Snail Trail: No. 38 — [Atwater 1928](https://archive.org/details/shuttlecraftbook028554mbp)
- Chariot Wheels: No. 65 (small), 80A, 84, 85, 87 — [Atwater 1928](https://archive.org/details/shuttlecraftbook028554mbp)
- Pine Bloom: No. 26 — [Atwater 1928](https://archive.org/details/shuttlecraftbook028554mbp)
- Sunrise: No. 105, 106, 108 — [Atwater 1928](https://archive.org/details/shuttlecraftbook028554mbp)
- Governor's Garden: No. 23 — [Atwater 1928](https://archive.org/details/shuttlecraftbook028554mbp)
- Rose of Sharon: No. 22 — [Atwater 1928](https://archive.org/details/shuttlecraftbook028554mbp)
- Rose path to star forms: No. 110 Star of Bethlehem — [Atwater 1928](https://archive.org/details/shuttlecraftbook028554mbp)
- Double Bow-Knot / Muscadine Hulls: No. 115 — [Atwater 1928](https://archive.org/details/shuttlecraftbook028554mbp)
- Monk's Belt: No. 121 — [Atwater 1928](https://archive.org/details/shuttlecraftbook028554mbp)
- Queen's Delight / Mary Simmons: No. 61 — [Atwater 1928](https://archive.org/details/shuttlecraftbook028554mbp)
- Church Windows: No. 84 — [Atwater 1928](https://archive.org/details/shuttlecraftbook028554mbp)
- Federal Knot: No. 55 — [Atwater 1928](https://archive.org/details/shuttlecraftbook028554mbp)
- Irish Chain: No. 89 — [Atwater 1928](https://archive.org/details/shuttlecraftbook028554mbp)
- Dog Tracks: No. 37 — [Atwater 1928](https://archive.org/details/shuttlecraftbook028554mbp)
- Rattlesnake / Winding Vine: No. 39 — [Atwater 1928](https://archive.org/details/shuttlecraftbook028554mbp)
- Tennessee Trouble: No. 54 — [Atwater 1928](https://archive.org/details/shuttlecraftbook028554mbp)

### Inferences
- Names are unstable: Atwater warns the same name covers unlike patterns, so treat number + book as the identifier.

### Gaps
- Variants under the same names in other books were not compared.

## Correct forms of beiderwand, Quigley, Bergman, 3/1 tied (and related tied weaves)

### Takeaway
Threading units for Quigley, Bergman, half satin, summer and winter and double two-tie are confirmed by sources. Tied 4:1 beiderwand is confirmed by a published handout. Tie-ups and treadlings below are derived and checked by drawdown script, except where marked.

### Cited Findings
- Quigley: four tie-down shafts 1-4, one pattern shaft per block from shaft 5; A = 1-5-2-5-3-5-4-5, B = 1-6-2-6-3-6-4-6 — [Handwoven](https://handwovenmagazine.com/quigley-and-half-satin/)
- Bergman: three tie-downs in rosepath order, pattern shafts from 4; A = 1-4-3-4-2-4-1-4-3-4-1-4-2-4-3-4 (16 ends) — [Handwoven](https://handwovenmagazine.com/quigley-and-half-satin/); independently, "3 shaft tie-down using a rose path threading for the tiedown, giving a 16 thread unit", woven with pattern and tabby wefts — [WeaveTech archive, Jan 2000](https://www2.cs.arizona.edu/patterns/weaving/weavetech/WeaveTech0001.pdf)
- Half satin: three tie-downs in straight order, A = 1-4-2-4-3-4, B = 1-5-2-5-3-5 — [Handwoven](https://handwovenmagazine.com/quigley-and-half-satin/)
- Single two-tie = summer and winter 1-3-2-3; double two-tie = 1-3-2-4, 1-5-2-6, 1-7-2-8; 2/2, 1/3 and 3/1 twills possible on double two-tie — [Handwoven](https://handwovenmagazine.com/double-two-tie-unit-system/)
- "4:1 beiderwand" = double two-tie with unpaired ties, 1:4 ratio: two pattern shafts per block, ties 1 and 2, eight pattern ends per unit in reverse-point order with the tie on 2 at the point, each block starting on tie 1; tabbies all odd vs all even; pattern picks = tie 1 (then tie 2) with all pattern shafts of the block (SINKING). True beiderwand is a double weave with two warps and two wefts and the name is cautioned against for the tied form — [Petrini 2024](https://www.marcypetrini.com/images/Block-Aid/Beiderwand%204%201.pdf) (copyrighted handout: structure only)
- True beiderwand is a doublecloth with 2:1 or 4:1 warp, 2 ties, 2 shafts per block; tied beiderwand occurs at 2:1, 3:1, 4:1; they differ by "two hooks in the tie-up that determine the action of the warp tie-downs" on the same warp and treadling — [Coverlet Index, True](https://coverletindex.miraheze.org/wiki/True_Beiderwand), [Tied](https://coverletindex.miraheze.org/wiki/Tied_Beiderwand)
- Taqueté, samitum and lampas (including beiderwand) are the classic tied weaves; main:binding ratios 1:1 to 4:1, 4:1 for beiderwand — [von Tresckow PDF](https://woolgatherers.com/Books%20and%20PDF%20Files/TIED%20WEAVES%20ON%20THE%20DRAWLOOM-FINAL.pdf)
- Opphämta = supplementary-weft weave on a plain ground, two shuttles, set up on 4 ground shafts — [von Tresckow PDF](https://woolgatherers.com/Books%20and%20PDF%20Files/TIED%20WEAVES%20ON%20THE%20DRAWLOOM-FINAL.pdf); a Småland-style wall hanging uses four plain-weave ground shafts with pattern picked by half-heddle sticks — [Glimåkra](https://glimakrausa.com/shop/wpimages/0-opphamta-hanging-web.pdf) (search summary only)
- Halvdräll: 4 shafts, tabby plus pattern weft, two blocks, short floats tied every few ends — [Gist Yarn](https://www.gistyarn.com/blogs/how-to-weave/weave-structures-monks-belt-crackle-weave-summer-and-winter-halvdrall); one ground pick then one pattern pick — [Shuttles and Needles](https://shuttlesandneedles.com/blogs/news-1/halvdrall-the-swedish-weave); block 1 on shafts 1 and 2, block 2 on 3 and 4 (search summary). Monk's belt: ends paired on 1-2 or 3-4, repeated freely — Gist Yarn, same page.
- Star fashion weaves blocks in threading order; rose fashion swaps a pair of blocks (A<->B, C<->D) — [Handwoven](https://handwovenmagazine.com/star-and-rose-treadling/)
- Crackle (4 shafts): A 1,2,3,2; B 2,3,4,3; C 3,4,1,4; D 4,1,2,1; odd/even alternation, no more than 3 threads on two adjacent shafts, no more than 4 shafts before turning; incidental after a block = its first shaft number (A 1, B 2, C 3, D 4), and when a block is skipped include the skipped block's incidental too — [Griswold](https://www2.cs.arizona.edu/patterns/weaving/webdocs/mo/F/Crackle.pdf)
- Summer and winter (1928): unit 1,3,2,3 / 1,4,2,4; tabby sinks 1&2 or all pattern shafts; block n pattern sheds sink 1&n and 2&n; unit picks P1, A, P2, B, P2, A, P1, B (bird-eye), or one-and-one P1, P2, P1, P2 with tabby — [Atwater 1928, pp. 150, 207-210](https://archive.org/details/shuttlecraftbook028554mbp)

### Inferences
All tie-ups here are RISING and DERIVED; every one was run through a drawdown script (floats are in ends/picks, cyclic, no uninterlaced threads).
Generation rule for any supplementary-weft tied weave: tabby treadles split warp odd/even; pattern treadle = (tie shafts NOT covering this pick: raise those ties that bind) + pattern shafts of blocks that are to show ground; weft then floats over the block's pattern shafts and over the lowered ties. Max float = (ends between raised ties).
- Tied beiderwand 4:1, three blocks, 8 shafts. DERIVED. Threading `2x(1, 4, 3, 4, 3, 2, 3, 4, 3, 4), 2x(1, 6, 5, 6, 5, 2, 5, 6, 5, 6), 2x(1, 8, 7, 8, 7, 2, 7, 8, 7, 8)`; tie-up `1+3+5+7, 2+4+6+8, 2+5+6+7+8, 1+5+6+7+8, 2+3+4+7+8, 1+3+4+7+8, 2+3+4+5+6, 1+3+4+5+6`; treadling `5x(1, 3, 2, 4), 5x(1, 5, 2, 6), 5x(1, 7, 2, 8)`. weft float 9, warp float 3. Structure confirmed by Petrini.
- True (double-cloth) beiderwand 4:1, same threading. DERIVED. Threading `2x(1, 4, 3, 4, 3, 2, 3, 4, 3, 4), 2x(1, 6, 5, 6, 5, 2, 5, 6, 5, 6), 2x(1, 8, 7, 8, 7, 2, 7, 8, 7, 8)`; tie-up `3+5+7, 4+6+8, 2+5+6+7+8, 1+5+6+7+8, 2+3+4+7+8, 1+3+4+7+8, 2+3+4+5+6, 1+3+4+5+6`; treadling `5x(1, 3, 2, 4), 5x(1, 5, 2, 6), 5x(1, 7, 2, 8)`. UNCERTAIN: drops exactly the two tie hooks (1 and 2) from the ground treadles, my reading of "two hooks"; ties to be a separate, finer warp.
- Tied beiderwand 2:1, two blocks, 6 shafts. DERIVED. Threading `3x(1, 4, 3, 2, 3, 4), 3x(1, 6, 5, 2, 5, 6)`; tie-up `1+3+5, 2+4+6, 2+5+6, 1+5+6, 2+3+4, 1+3+4`; treadling `5x(1, 3, 2, 4), 5x(1, 5, 2, 6)`. weft float 5, warp float 3.
- Quigley, two blocks, 6 shafts, one tie raised per pattern pick. DERIVED. Threading `2x(1, 5, 2, 5, 3, 5, 4, 5), 2x(1, 6, 2, 6, 3, 6, 4, 6)`; tie-up `1+2+3+4, 5+6, 1+6, 2+6, 3+6, 4+6, 1+5, 2+5, 3+5, 4+5`; treadling `2x(1, 3, 2, 4, 1, 5, 2, 6), 2x(1, 7, 2, 8, 1, 9, 2, 10)`. threading VERBATIM; weft float 7, warp float 3.
- Quigley, two ties raised per pattern pick (2/2 twill tie-down, firmer). DERIVED. Threading `2x(1, 5, 2, 5, 3, 5, 4, 5), 2x(1, 6, 2, 6, 3, 6, 4, 6)`; tie-up `1+2+3+4, 5+6, 1+2+6, 2+3+6, 3+4+6, 1+4+6, 1+2+5, 2+3+5, 3+4+5, 1+4+5`; treadling `2x(1, 3, 2, 4, 1, 5, 2, 6), 2x(1, 7, 2, 8, 1, 9, 2, 10)`. threading VERBATIM; weft float 5, warp float 3.
- Bergman, two blocks, 5 shafts. DERIVED. Threading `1, 4, 3, 4, 2, 4, 1, 4, 3, 4, 1, 4, 2, 4, 3, 4, 1, 5, 3, 5, 2, 5, 1, 5, 3, 5, 1, 5, 2, 5, 3, 5`; tie-up `1+2+3, 4+5, 1+5, 2+5, 3+5, 1+4, 2+4, 3+4`; treadling `1, 3, 2, 5, 1, 4, 2, 3, 1, 5, 2, 3, 1, 4, 2, 5, 1, 6, 2, 8, 1, 7, 2, 6, 1, 8, 2, 6, 1, 7, 2, 8`. block A threading VERBATIM, B by substitution; weft float 7, warp float 3; ties treadled in the same rosepath order as threaded.
- Half satin (three-tie), two blocks, 5 shafts. DERIVED. Threading `2x(1, 4, 2, 4, 3, 4), 2x(1, 5, 2, 5, 3, 5)`; tie-up `1+2+3, 4+5, 1+5, 2+5, 3+5, 1+4, 2+4, 3+4`; treadling `2x(1, 3, 2, 4, 1, 5, 2, 3, 1, 4, 2, 5), 2x(1, 6, 2, 7, 1, 8, 2, 6, 1, 7, 2, 8)`. threading VERBATIM; weft float 5, warp float 3.
- Summer and winter bird-eye, 4 shafts. DERIVED. Threading `2x(1, 3, 2, 3), 2x(1, 4, 2, 4)`; tie-up `1+2, 3+4, 2+4, 1+4, 2+3, 1+3`; treadling `2x(3, 2, 4, 1, 4, 2, 3, 1), 2x(5, 2, 6, 1, 6, 2, 5, 1)`. threading and pick order VERBATIM (Atwater 1928), complemented; floats 3.
- Double two-tie, three blocks, 8 shafts, supplementary weft. DERIVED. Threading `2x(1, 3, 2, 4), 2x(1, 5, 2, 6), 2x(1, 7, 2, 8)`; tie-up `1+2, 3+4+5+6+7+8, 1+5+6+7+8, 2+5+6+7+8, 1+3+4+7+8, 2+3+4+7+8, 1+3+4+5+6, 2+3+4+5+6`; treadling `2x(1, 3, 2, 4, 1, 4, 2, 3), 2x(1, 5, 2, 6, 1, 6, 2, 5), 2x(1, 7, 2, 8, 1, 8, 2, 7)`. threading unit VERBATIM; floats 3.
- Double two-tie, 2/2 twill in all blocks. DERIVED. Threading `1, 3, 2, 4, 1, 5, 2, 6`; tie-up `1+3+5, 2+3+5, 2+4+6, 1+4+6`; treadling `4x(1, 2, 3, 4)`. floats 2. Per-block reversal of twill direction: exchange the two pattern shafts of a block in the tie-up.
- 3/1 tied reading 1: 3:1 ratio, unpaired ties, two blocks, 6 shafts. DERIVED. Threading `2x(1, 3, 4, 3, 2, 3, 4, 3), 2x(1, 5, 6, 5, 2, 5, 6, 5)`; tie-up `1+2+4+6, 3+5, 2+5+6, 1+5+6, 2+3+4, 1+3+4`; treadling `4x(1, 3, 2, 4), 4x(1, 5, 2, 6)`. UNCERTAIN as to name; structure sound: weft float 7, warp float 3.
- 3/1 tied reading 2: double-faced 3/1 vs 1/3 twill blocks, 8 shafts (single-weft block weave, not a tied unit). DERIVED. Threading `3x(1, 2, 3, 4), 3x(5, 6, 7, 8)`; tie-up `1+2+3+5, 2+3+4+6, 1+3+4+7, 1+2+4+8, 1+5+6+7, 2+6+7+8, 3+5+7+8, 4+5+6+8`; treadling `3x(1, 2, 3, 4), 3x(5, 6, 7, 8)`. UNCERTAIN as to name; floats 3. Generation by 4-shaft block substitution, as Atwater p. 151 prescribes (unit 1,2,3,4 / 5,6,7,8).
- Halvdräll, two blocks, 4 shafts. DERIVED. Threading `4x(1, 2, 1, 4), 4x(3, 4, 3, 2)`; tie-up `1+3, 2+4, 3+4, 1+2`; treadling `4x(1, 3, 2, 3), 4x(1, 4, 2, 4)`. UNCERTAIN: my reconstruction from "block 1 on 1-2, block 2 on 3-4, floats tied every few ends"; no source gave the numbers. Weft float 4 (3 within a block), warp float 3.
- Crackle ABCD with incidentals, 4 shafts. DERIVED. Threading `3x(1, 2, 3, 2), 1, 3x(2, 3, 4, 3), 2, 3x(3, 4, 1, 4), 3, 3x(4, 1, 2, 1), 4`; tie-up `1+3, 2+4, 1+2, 2+3, 3+4, 1+4`; treadling `6x(1, 3, 2, 3), 6x(1, 4, 2, 4), 6x(1, 5, 2, 5), 6x(1, 6, 2, 6)`. rule VERBATIM (Griswold), draft DERIVED; weft float 3, warp float 3.
- Opphämta (DERIVED): ground shafts straight `1-4` (tabby `1+3, 2+4`) plus pattern shafts (or pick-up) carrying groups of ends, 4-6 ends per unit; pick order tabby, pattern, tabby, pattern. On a plain shaft loom this is the same cloth as unlimited-block monk's belt. Smålandsväv: treat the same way, but the only source found is the Glimåkra half-heddle hanging, so mark UNCERTAIN.
- Star-and-rose generator: star = as-drawn pick list; rose = apply permutation (1<->2, 3<->4) to each motif's picks.

### Profile drafts (Atwater 1928, public domain) VERBATIM-by-machine
One letter = one 4-end unit (A = lowest row). Use with summer and winter (A: 1,3,2,3; B: 1,4,2,4; C: 1,5,2,5; D: 1,6,2,6), double two-tie, turned twill, etc. Unit counts agree with the printed thread totals; those without agreement were dropped.
- No. 151 (no name, two-block), p. 218: 16 units `A, B, 6A, B, A, 6B`  ([Atwater 1928](https://archive.org/details/shuttlecraftbook028554mbp))
- No. 152 (no name, two-block), p. 218: 34 units `15A, B, A, 6B, A, B, A, 6B, A, B`  ([Atwater 1928](https://archive.org/details/shuttlecraftbook028554mbp))
- No. 153 (no name, two-block), p. 218: 52 units `A, B, A, B, A, B, A, B, 6A, 6B, 6A, B, A, B, A, B, A, B, A, 6B, 6A, 6B`  ([Atwater 1928](https://archive.org/details/shuttlecraftbook028554mbp))
- No. 154 (no name, two-block), p. 218: 30 units `2A, B, 2A, B, 2A, B, 2A, 4B, A, 4B, A, 4B, A, 4B`  ([Atwater 1928](https://archive.org/details/shuttlecraftbook028554mbp))
- No. 155 (no name, two-block), p. 218: 69 units `34A, 4B, A, 4B, 6A, B, A, B, A, B, 6A, 4B, A, 4B`  ([Atwater 1928](https://archive.org/details/shuttlecraftbook028554mbp))
- No. 169 Simple Rose, from an ancient coverlet (three-block), p. 219: 53 units `3A, 3B, A, 3B, 3A, C, B, A, B, C, A, 2B, A, C, B, A, B, C, 3A, 3B, A, 3B, 3A, 13C`  ([Atwater 1928](https://archive.org/details/shuttlecraftbook028554mbp))
- No. 170 From an old weaving book (three-block), p. 219: 66 units `A, B, 6C, 6B, C, B, A, B, C, 6B, 6C, B, A, C, B, 6A, 6B, A, B, C, B, A, 6B, 6A, B, C`  ([Atwater 1928](https://archive.org/details/shuttlecraftbook028554mbp))
- No. 171 Circle and Star (three-block), p. 219: 66 units `A, B, C, A, B, C, 3A, 3B, 3C, B, C, B, 3C, B, C, B, 3C, 3B, 3A, C, B, A, C, B, A, 3C, 3B, 3A, B, A, B, 3A, B, A, B, 3A, 3B, 3C`  ([Atwater 1928](https://archive.org/details/shuttlecraftbook028554mbp))
- No. 172 Geneva, Illinois, coverlet (three-block), p. 219: 50 units `4A, B, 4A, B, C, A, C, B, 4A, B, 4A, 6B, 6C, B, C, B, 6C, 6B`  ([Atwater 1928](https://archive.org/details/shuttlecraftbook028554mbp))
- No. 174 John Landes pattern (three-block), p. 219: 50 units `4A, 3B, C, A, C, 3B, C, A, C, 3B, 4A, 3C, B, 3C, B, 3C, B, 3C, B, 3C, B, 3C, B, 3C`  ([Atwater 1928](https://archive.org/details/shuttlecraftbook028554mbp))
- No. 175 Blooming Leaf (three-block), p. 219: 92 units `21A, B, C, A, B, C, 2A, 2B, 8C, 2B, 3C, 2A, 2B, C, A, B, C, A, B, C, A, 3B, A, C, B, A, C, B, A, C, 2B, 2A, 3C, 2B, 8C, 2B, 2A, C, B, A, C, B`  ([Atwater 1928](https://archive.org/details/shuttlecraftbook028554mbp))
- No. 176 Diamond a (four-block), p. 221: 24 units `4A, 4B, 4C, 4D, 4C, 4B`  ([Atwater 1928](https://archive.org/details/shuttlecraftbook028554mbp))
- No. 177 Diamond b (four-block), p. 221: 24 units `4A, 2B, 4C, 2D, 4A, 2D, 4C, 2B`  ([Atwater 1928](https://archive.org/details/shuttlecraftbook028554mbp))
- No. 178 Diamond c (four-block), p. 221: 32 units `8A, 4B, 4C, 8D, 4C, 4B`  ([Atwater 1928](https://archive.org/details/shuttlecraftbook028554mbp))
- No. 179 Diamond d (four-block), p. 221: 22 units `A, B, A, 4D, 4C, B, A, B, 4C, 4D`  ([Atwater 1928](https://archive.org/details/shuttlecraftbook028554mbp))
- No. 180 Fish in the Pond (four-block), p. 221: 52 units `A, B, C, B, A, B, C, B, A, 5D, 5C, 5B, 5A, B, A, B, 5A, 5B, 5C, 5D`  ([Atwater 1928](https://archive.org/details/shuttlecraftbook028554mbp))
- No. 182 From an ancient fragment (four-block), p. 221: 54 units `A, B, C, D, 5A, 5B, 5C, 5D, A, B, C, D, C, B, A, 5D, 5C, 5B, 5A, D, C, B`  ([Atwater 1928](https://archive.org/details/shuttlecraftbook028554mbp))
- No. 184 Tuning Fork coverlet (four-block), p. 221: 82 units `B, A, B, A, B, 8D, 8C, 8B, 8A, D, C, B, A, D, C, D, C, D, A, B, C, D, 8A, 8B, 8C, 8D`  ([Atwater 1928](https://archive.org/details/shuttlecraftbook028554mbp))
- No. 186 Border (four-block), p. 221: 94 units `4A, B, A, B, A, B, A, B, A, B, A, B, A, B, A, B, A, B, A, B, A, B, A, B, A, B, A, B, A, B, 20A, B, 4D, C, B, 4A, B, C, 4D, C, B, 4A, B, C, 4D, C, B, 4A, 6D`  ([Atwater 1928](https://archive.org/details/shuttlecraftbook028554mbp))

Expansion rule: tie shafts first, then pattern shaft per letter; treadle the profile in the same order (as drawn in) unless a tie-up for combined blocks is wanted.

### Gaps
- No openly readable source gave Quigley, Bergman, half-satin tie-ups/treadlings; those are derived. "Beiderwand" is disputed terminology (true vs tied).
- "3/1 tied": no source used this exact term; two readings are supplied and marked UNCERTAIN.
- Halvdräll, smålandsväv, dräll and bound rosengång: no free numeric draft was found; the sites reached gave prose only. [Norwegian Textile Letter](https://norwegiantextileletter.com/article/flesberg-swedish/) names two 3-shaft bound-rosepath threadings (v-punkt and spets) without numbers.
- Polychrome taqueté/samitum: not extended beyond what the library already has. The von Tresckow PDF has copyrighted drafts; not copied.
- handweaving.net was not used as a source of drafts; nothing was taken from commercial pattern libraries.
