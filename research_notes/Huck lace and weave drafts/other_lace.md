# Other lace weaves: rules and working drafts (non-huck)

Notation: end 1 first; tie-up lists RISING shafts, one entry per treadle; one treadle per pick. N = number of shafts. E = `2+3+...+N`. All checks below are from `drafts2.py` / `fin.py` in `scratch/ol/` (endless repeat, both directions). Float = longest run on either face. Every listed draft passes "every end and pick interlaces".

## Q1. Units, tie-up and treadling rules, adding blocks, warp/weft floats, combining neighbours

### Takeaway
Bronson lace is the simplest fully independent generator: N-2 blocks, any subset of blocks lace on any pick group, floats never exceed 5. Spot Bronson gives N-1 blocks but neighbours cannot combine; M's and O's with full independence costs 4 shafts per block; canvas costs 4 shafts per block and has no true tabby.

### Cited Findings
**Bronson lace (Atwater-Bronson)**
- Block A `1,3,1,3,1,2`; block B `1,4,1,4,1,2`; tabby 1 vs the rest; each extra shaft adds a block; units may repeat; blocks weave singly or together and unselected blocks are plain weave — [Gist part 2](https://www.gistyarn.com/blogs/how-to-weave/lace-weaving-part-two-bronson-and-swedish-lace)
- The Gist diagram's lace treadles are `1+3` (A), `1+4` (B), `1+3+4` (both), with tabby `1` and `2+3+4`; picks per unit `1, E, 1+p, E, 1+p, E` — [diagram](https://cdn.shopify.com/s/files/1/1815/3893/files/05_bronson_basic_draft.jpg)
- Atwater: form (a) (no tie) has N-1 blocks, adjoining blocks cannot be woven together because long skips result; form (b) puts a tie on shaft 2 between units, has one block fewer, all blocks may combine, plain borders are `1,2,1,2`; the lace needs each block repeated at least twice; (a) cannot make lace — [Atwater, The Bronson Weave - Four Ways](https://www.cs.arizona.edu/patterns/weaving/articles/tw_6_2-02.pdf)
- Every other end on shaft 1; weft skips on one face and warp skips on the other in the same block, so large blocks are weak; usually no more than five threads under a block — [Atwater 1928 pp. 252-253](https://archive.org/details/shuttlecraftbook028554mbp)

**Spot Bronson / barley corn (droppdräll, Gerstenkorn)**
- Blocks `1,2,1,2` / `1,3,1,3` / `1,4,1,4`; no plain weave area between blocks unless a spare shaft is given; spot lift `1+p` alternating with `2+3+4` — [Gist part 3](https://gistyarn.com/blogs/how-to-weave/lace-weaving-part-three-huck-spot-bronson), [diagram](https://cdn.shopify.com/s/files/1/1815/3893/files/06_spot_bronson_draft.jpg)
- Plain-weave areas: thread them on a shaft that is in no pattern treadle (Atwater no. 271 uses shaft 8 that way) — [Atwater 1928 p. 261](https://archive.org/details/shuttlecraftbook028554mbp)
- Atwater "brings down" 1 + p for the pattern shot and returns with tabby B (all pattern shafts down) — [Atwater 1928 p. 253](https://archive.org/details/shuttlecraftbook028554mbp)

**Swedish lace - joins resolved**
- A `1,2,1,2,1`; B `4,3,4,3,4`; tabby `1+3` / `2+4`. Repeating A: insert one end on 4 between units. Between A and B nothing is added — [Gist part 2](https://www.gistyarn.com/blogs/how-to-weave/lace-weaving-part-two-bronson-and-swedish-lace). Same rule (incidental inside repeats, none between blocks) — [Jane Stafford help, read via search snippet only](https://help.janestaffordtextiles.com/article/359-sett-for-lace-weave)
- Lace treadles in the diagram: A `1+2+3`, B `2+3+4` — [diagram](https://cdn.shopify.com/s/files/1/1815/3893/files/05_swedish_basic_draft_600x600.jpg)
- Gist says extra shafts cannot add blocks and A and B cannot be woven simultaneously — [Gist part 2](https://www.gistyarn.com/blogs/how-to-weave/lace-weaving-part-two-bronson-and-swedish-lace); **conflict**: draft `swedish-lace-8-six` below does add blocks and passes the check.

**Canvas weave**
- Threading `1,2,2,1` and `4,3,3,4`; no true tabby, near-tabby by threading 1,4; treadled like the threading: single pick, doubled pick, single pick; floating selvedge needed — [Gist part 1](https://www.gistyarn.com/blogs/how-to-weave/lace-weaving-part-one-what-is-lace-canvas-weave)
- Oelsner Fig. 767 (4+4 mock leno, 8x8) is exactly this cloth; reducing it to 4 shafts gives that threading — [Oelsner 1915 p. 166](https://archive.org/details/handbookofweaves00oelsiala)
- Canvas spots in alternating squares with plain weave take 8 shafts; canvas in every (column) square takes 4 — [Schacht napkins](https://schachtspindle.com/blogs/archives/luncheon-napkin-fabric), [Schacht 8-shaft Lace Napkins](https://schachtspindle.com/blogs/projects/lace-napkins) (designer draft, copyrighted: idea only)

**Mock leno**
- Groups of 3+ threads; last thread of one group and first of the next weave in exact opposition, forcing a gap. Sley each group in one dent, empty dent between groups — [Oelsner 1915 pp. 166-169](https://archive.org/details/handbookofweaves00oelsiala)

**M's and O's**
- A `1,2,1,2,3,4,3,4` woven `1+2` / `3+4`; B `1,3,1,3,2,4,2,4` woven `1+3` / `2+4`; 8 picks each; each block's ribs are over plain weave in the other; no true tabby, `1+4`/`2+3` gives a near-plain cloth — [Atwater 1928 p. 251](https://archive.org/details/shuttlecraftbook028554mbp), [Worst 1918](https://archive.org/details/footpowerloomwea00worsrich), [Leigh's Fiber Journal](https://leighsfiberjournal.blogspot.com/2008/02/ms-and-os.html)
- Tabby selvedges on 1,4; larger units (6- or 8-end ribs), 3- or 5-end ribs, and an extra `1,4` after each unit are workable variants — [Tidball Feb 1957](https://www2.cs.arizona.edu/patterns/weaving/articles/sc_57_02_01.pdf), [Tidball Mar 1957](https://www2.cs.arizona.edu/patterns/weaving/articles/sc_57_03_01.pdf)

**Deflected threads**
- Plain ground plus effect ends/picks that float; loose, coarser, contrasting effect yarn curves or slants after weaving — [Oelsner 1915 pp. 170-174](https://archive.org/details/handbookofweaves00oelsiala)

### Inferences (generator rules, verified by script)
- **Bronson lace, warp-float face**: thread block b as `1,p,1,p,1,2` with p=b+2. Active set S, each 6-pick unit: `1 | E | 1+S | E | 1+S | E`. **Weft-float face**: `E | 1 | E minus S | 1 | E minus S | 1`. Inactive blocks are plain in both. Adjacent active blocks join safely through the 2. Warp and weft floats max 5. 8 shafts=6 blocks, 12=10, 16=14, 32=30. Treadles needed = 2 + distinct sets S.
- **Spot Bronson**: block b `1,p,1,p`, p=b+1; unit of 4 picks: `E | 1+S | E | 1+S` (warp-float face) or `1 | E minus S | 1 | E minus S` (weft-float face). S must not contain blocks adjacent in the threading (including across the repeat join), nor be repeated in consecutive 4-pick units; then floats max 5. Two adjacent identical units raise the float to 9 (seen in Atwater no. 266 at the join if all 84 ends repeat).
- **Swedish lace, extended**: shafts 1 and 2 are odd/even grounds. Odd-type block `1,p,1,p,1`, even-type `2,q,2,q,2`. Tabby O = 1 + all q; V = 2 + all p. Odd-type lace: `V | O+p | V | O+p | V`; even-type: `O | V+q | O | V+q | O`. Between same-type units insert one end (and one pick) of the opposite ground; between unlike types insert nothing. Total blocks N-2, any mix of types. Weft-float face: replace `O+p` picks by `V minus p` used in place of V. Same-type blocks can lace together; adjacent unlike blocks should not be laced on the same picks with this 5-pick order. A tied odd-type unit `1,p,1,p,1,2` is literally the Bronson unit, so extended Swedish = Bronson blocks plus a mirrored set.
- **Our current library `swedish-lace` is correct** in its joins: `...1,2,1,2,1 | 4,3,4,3,4 ...` has no end between A and B, ties are 4 inside A and 1 inside B. Its tie-up `1+3, 4, 2+4, 1` is the weft-float face of the same structure.
- **Mock leno 5+5 and its plain-weave form equal full huck lace** (first-half odd ends and second-half even ends always weave plain), so it can share 2 ground shafts: 2 + 2 per block (3 blocks on 8, 5 on 12, 7 on 16). Not drafted here; overlaps the huck assignment.
- **Canvas**: pick cycle `1+3 | 3+4 | 3+4 | 1+3 | 2+4 | 1+2 | 1+2 | 2+4`. Each independent block needs 4 shafts; the alternative for an inactive block is `1+3`/`2+4`, plain weave with the inner ends paired. True plain columns need 2 extra shafts (draft `canvas-6-stripe`); true plain picks need `1,2,3,4 / 5,6,7,8` threading (draft `canvas-8-plain-ready`). Any canvas/any true plain in both directions needs 8 shafts per block.
- **M's and O's independent blocks**: 4 shafts per block (a,b,c,d), threaded `a,b,a,b,c,d,c,d`. Every pick pair: active block lifts `a+b` then `c+d`, inactive lifts `a+c` then `b+d`. 8 shafts=2 blocks, 12=3, 16=4, 32=8; true plain weave everywhere is available (contrary to the 4-shaft form), as are ribs everywhere. Any neighbours can combine. Floats 4 weft, 2 warp.

### Gaps
- Myggtros: no source giving its interlacement was found (English and Swedish searches). Do not label any draft "myggtros".
- Baltic/Estonian/Latvian/Lithuanian loom-lace drafts: one search, none found. Tidball reports M's and O's in Swedish books as "Sallvav" (as scanned) and in Finnish books ([source](https://www2.cs.arizona.edu/patterns/weaving/articles/sc_57_02_01.pdf)); Gist reports Droppdräll for spot Bronson.
- Väv and Complex Weavers articles, Handwoven member drafts: not accessible or not consulted; Handwoven returned 403 to direct download.
- True (crossed-end) leno and the Davison/Dixon versions: not researched.

## Q2. Exact openly available drafts (4 to 32 shafts)

### Takeaway
42 machine-readable drafts follow: about 20 are Atwater 1928 or Oelsner 1915 (public domain in the US by date), the rest are generated from traditional units.

### Cited Findings
Notes on the transcription:
- Atwater threadings were sampled by script from the 3617-pixel page images (pp. 256, 260) with very high contrast per cell; only no. 267 end 32 was marginal. Tie-up marks are sinking in her text ("bringing down"), so each entry is complemented. Threading numbered from the right of the page.
- **Correction**: her text for nos. 256-260 says "tabby A, B not used". Script check with A: shaft 1 never rises, so half the warp never interlaces. Tabby B (rise shaft 1) weaves correctly and matches her own general rule on p. 253; B is used below. She also says "Tabby A" for 262's plain parts together with B, which is fine. — [scan](https://archive.org/details/shuttlecraftbook028554mbp)

#### 1. `bronson-diamond-256b` - Bronson simple diamond, return shot B
- Status: as 256 with tabby B (DERIVED correction). Source: Atwater, Shuttle-Craft Book (1928) no. 256, scan p. 256; https://archive.org/details/shuttlecraftbook028554mbp
- shafts: 4
- threading: `2x(1, 2), 1, 3, 2x(1, 4), 1, 3`
- tie-up: `3+4, 2+4, 2+3, 2+3+4, 1`
- treadling: `2x(1, 5), 2, 2x(5, 3), 5, 2, 5`
- Check: 12 ends x 12 picks; longest warp float 5, weft float 5; every thread interlaces.

#### 2. `bronson-257` - Bronson two-block checker
- Status: threading+tie-up VERBATIM; treadling order VERBATIM, tabby B substituted for A (DERIVED). Source: Atwater, Shuttle-Craft Book (1928) no. 257, scan p. 256; https://archive.org/details/shuttlecraftbook028554mbp
- shafts: 4
- threading: `2x(1, 2, 1, 2, 1, 3), 2x(1, 4, 1, 4, 1, 3)`
- tie-up: `3+4, 2+4, 2+3, 2+3+4, 1`
- treadling: `2x(1, 5, 1, 5, 2, 5), 2x(3, 5, 3, 5, 2, 5)`
- Check: 24 ends x 24 picks; longest warp float 5, weft float 5; every thread interlaces.

#### 3. `bronson-258` - Bronson unequal checker
- Status: threading+tie-up VERBATIM; treadling order VERBATIM, tabby B substituted (DERIVED). Source: Atwater, Shuttle-Craft Book (1928) no. 258, scan p. 256; https://archive.org/details/shuttlecraftbook028554mbp
- shafts: 4
- threading: `2x(1, 2, 1, 2, 1, 3), 4x(1, 4, 1, 4, 1, 3)`
- tie-up: `3+4, 2+4, 2+3, 2+3+4, 1`
- treadling: `2x(1, 5, 1, 5, 2, 5), 4x(3, 5, 3, 5, 2, 5)`
- Check: 36 ends x 36 picks; longest warp float 5, weft float 5; every thread interlaces.

#### 4. `spot-diamond-259` - Spot Bronson point diamond
- Status: threading+tie-up VERBATIM; treadling VERBATIM with tabby B substituted (DERIVED). Source: Atwater, Shuttle-Craft Book (1928) no. 259, scan p. 256; https://archive.org/details/shuttlecraftbook028554mbp
- shafts: 4
- threading: `2x(1, 2), 2x(1, 3), 2x(1, 4), 2x(1, 3)`
- tie-up: `3+4, 2+4, 2+3, 2+3+4, 1`
- treadling: `2x(1, 5), 2x(2, 5), 2x(3, 5), 2x(2, 5)`
- Check: 16 ends x 16 picks; longest warp float 5, weft float 5; every thread interlaces.

#### 5. `bronson-table-260` - Bronson framed square (woven as drawn in)
- Status: threading+tie-up VERBATIM; treadling DERIVED "as drawn in", tabby B. Source: Atwater, Shuttle-Craft Book (1928) no. 260, scan p. 256; https://archive.org/details/shuttlecraftbook028554mbp
- shafts: 4
- threading: `1, 3, 2x(1, 2), 4x(1, 3, 1, 4, 1, 4), 1, 3, 2x(1, 2), 1, 3, 2x(1, 4), 4x(1, 3, 1, 2, 1, 2), 1, 3, 2x(1, 4)`
- tie-up: `3+4, 2+4, 2+3, 2+3+4, 1`
- treadling: `2, 2x(5, 1), 4x(5, 2, 5, 3, 5, 3), 5, 2, 2x(5, 1), 5, 2, 2x(5, 3), 4x(5, 2, 5, 1, 5, 1), 5, 2, 2x(5, 3), 5`
- Check: 72 ends x 72 picks; longest warp float 5, weft float 5; every thread interlaces.

#### 6. `bronson-spots-262` - Bronson staggered spots on plain weave
- Status: threading+tie-up VERBATIM; treadling VERBATIM (including the printed A as second shot). Source: Atwater, Shuttle-Craft Book (1928) no. 262, scan p. 256; https://archive.org/details/shuttlecraftbook028554mbp
- shafts: 4
- threading: `2x(1, 2, 1, 2, 1, 3), 4x(1, 3), 2x(1, 4, 1, 4, 1, 3), 4x(1, 3)`
- tie-up: `3+4, 2+4, 2+3, 2+3+4, 1`
- treadling: `1, 4, 1, 5, 4, 2x(5, 1), 5x(5, 4), 2x(5, 3, 5, 3, 5, 4), 4x(5, 4), 5`
- Check: 40 ends x 40 picks; longest warp float 5, weft float 5; every thread interlaces.

#### 7. `bronson-xs-os-263` - Bronson Xs and Os on plain weave
- Status: threading+tie-up VERBATIM (sinking converted); treadling VERBATIM from text. Source: Atwater, Shuttle-Craft Book (1928) no. 263, scan p. 256; https://archive.org/details/shuttlecraftbook028554mbp
- shafts: 4
- threading: `2x(1, 2), 2x(1, 4), 2x(1, 2), 8x(1, 3), 2x(1, 4), 2x(1, 2), 2x(1, 4), 8x(1, 3)`
- tie-up: `3+4, 2+4, 2+3, 2+3+4, 1`
- treadling: `2x(1, 5), 2x(3, 5), 2x(1, 5), 8x(4, 5), 2x(3, 5), 2x(1, 5), 2x(3, 5), 8x(4, 5)`
- Check: 56 ends x 56 picks; longest warp float 5, weft float 5; every thread interlaces.

#### 8. `spot5-264` - Cross and Diamond (from the 1817 Bronson book), 5-shaft spot Bronson
- Status: threading+tie-up VERBATIM (sinking converted); treadling DERIVED by "woven as drawn in". Source: Atwater, Shuttle-Craft Book (1928) no. 264, scan p. 260; https://archive.org/details/shuttlecraftbook028554mbp
- shafts: 5
- threading: `2x(1, 2), 2x(1, 3), 2x(1, 4), 2x(1, 5), 2x(1, 4), 2x(1, 3), 2x(1, 2), 2x(1, 5), 2x(1, 4), 2x(1, 3), 2x(1, 4), 2x(1, 5)`
- tie-up: `3+4+5, 2+4+5, 2+3+5, 2+3+4, 2+3+4+5, 1`
- treadling: `2x(1, 6), 2x(2, 6), 2x(3, 6), 2x(4, 6), 2x(3, 6), 2x(2, 6), 2x(1, 6), 2x(4, 6), 2x(3, 6), 2x(2, 6), 2x(3, 6), 2x(4, 6)`
- Check: 48 ends x 48 picks; longest warp float 5, weft float 5; every thread interlaces.

#### 9. `spot5-265` - Bronson pattern no. 265, 5-shaft spot Bronson
- Status: threading+tie-up VERBATIM (sinking converted); treadling DERIVED by "woven as drawn in". Source: Atwater, Shuttle-Craft Book (1928) no. 265, scan p. 260; https://archive.org/details/shuttlecraftbook028554mbp
- shafts: 5
- threading: `2x(1, 2, 1, 2, 1, 3, 1, 3), 2x(1, 2), 2x(1, 5), 2x(1, 4), 2x(1, 3, 1, 3, 1, 2, 1, 2), 2x(1, 3), 2x(1, 4), 2x(1, 5)`
- tie-up: `3+4+5, 2+4+5, 2+3+5, 2+3+4, 2+3+4+5, 1`
- treadling: `2x(1, 6, 1, 6, 2, 6, 2, 6), 2x(1, 6), 2x(4, 6), 2x(3, 6), 2x(2, 6, 2, 6, 1, 6, 1, 6), 2x(2, 6), 2x(3, 6), 2x(4, 6)`
- Check: 56 ends x 56 picks; longest warp float 5, weft float 5; every thread interlaces.

#### 10. `spot5-266` - The Compass (first 80 of 84 ends; the last 4 repeat the first block and are a balancing block for the far edge), 5-shaft spot Bronson
- Status: threading+tie-up VERBATIM (sinking converted); treadling DERIVED by "woven as drawn in". Source: Atwater, Shuttle-Craft Book (1928) no. 266, scan p. 260; https://archive.org/details/shuttlecraftbook028554mbp
- shafts: 5
- threading: `5x(1, 3, 1, 3, 1, 2, 1, 2), 2x(1, 3), 2x(1, 4), 2x(1, 5), 2x(1, 4), 2x(1, 3), 2x(1, 2), 2x(1, 3), 2x(1, 4), 2x(1, 5), 2x(1, 4)`
- tie-up: `3+4+5, 2+4+5, 2+3+5, 2+3+4, 2+3+4+5, 1`
- treadling: `5x(2, 6, 2, 6, 1, 6, 1, 6), 2x(2, 6), 2x(3, 6), 2x(4, 6), 2x(3, 6), 2x(2, 6), 2x(1, 6), 2x(2, 6), 2x(3, 6), 2x(4, 6), 2x(3, 6)`
- Check: 80 ends x 80 picks; longest warp float 5, weft float 5; every thread interlaces.

#### 11. `spot5-267` - Rose and Diamond (from the 1817 Bronson book), 5-shaft spot Bronson
- Status: threading+tie-up VERBATIM (sinking converted); treadling DERIVED by "woven as drawn in". Source: Atwater, Shuttle-Craft Book (1928) no. 267, scan p. 260; https://archive.org/details/shuttlecraftbook028554mbp
- shafts: 5
- threading: `3x(1, 2, 1, 2, 1, 3, 1, 3), 2x(1, 2), 2x(1, 5), 2x(1, 4), 2x(1, 3), 2x(1, 2), 2x(1, 5), 2x(1, 4), 2x(1, 5), 2x(1, 2), 2x(1, 3), 2x(1, 4), 2x(1, 5)`
- tie-up: `3+4+5, 2+4+5, 2+3+5, 2+3+4, 2+3+4+5, 1`
- treadling: `3x(1, 6, 1, 6, 2, 6, 2, 6), 2x(1, 6), 2x(4, 6), 2x(3, 6), 2x(2, 6), 2x(1, 6), 2x(4, 6), 2x(3, 6), 2x(4, 6), 2x(1, 6), 2x(2, 6), 2x(3, 6), 2x(4, 6)`
- Check: 72 ends x 72 picks; longest warp float 5, weft float 5; every thread interlaces.

#### 12. `spot6-268` - Rose and Compass, 6-shaft spot Bronson
- Status: threading+tie-up VERBATIM (sinking converted); treadling VERBATIM from text. Source: Atwater, Shuttle-Craft Book (1928) no. 268, scan p. 260; https://archive.org/details/shuttlecraftbook028554mbp
- shafts: 6
- threading: `2x(1, 2), 3x(1, 3, 1, 3, 1, 4, 1, 4), 2x(1, 3), 2x(1, 2), 2x(1, 6), 2x(1, 5), 2x(1, 6), 2x(1, 2), 2x(1, 3), 2x(1, 2), 2x(1, 6), 2x(1, 5), 2x(1, 6)`
- tie-up: `3+5+6, 2+4+5+6, 2+3+5+6, 2+3+4+6, 2+3+4+5, 2+3+4+5+6, 1`
- treadling: `2x(5, 7), 2x(4, 7), 2x(5, 7), 2x(1, 7), 2x(2, 7), 2x(1, 7), 2x(5, 7), 2x(4, 7), 2x(5, 7), 2x(3, 7), 3x(2, 7, 2, 7, 1, 7, 1, 7), 2x(2, 7), 2x(3, 7)`
- Check: 72 ends x 72 picks; longest warp float 5, weft float 5; every thread interlaces.

#### 13. `bronson-tied-269` - Old table-cloth: tied 3-block Bronson, 5 shafts
- Status: threading VERBATIM; tie-up from 266 without treadle 1 (per text); treadling DERIVED as drawn in with A shot for the 1-2 ties (per text). Source: Atwater, Shuttle-Craft Book (1928) no. 269, scan p. 260; https://archive.org/details/shuttlecraftbook028554mbp
- shafts: 5
- threading: `2x(1, 2, 1, 3, 1, 3), 4x(1, 2, 1, 4, 1, 4), 2x(1, 2, 1, 3, 1, 3), 8x(1, 2, 1, 5, 1, 5)`
- tie-up: `2+4+5, 2+3+5, 2+3+4, 2+3+4+5, 1`
- treadling: `2x(4, 5, 1, 5, 1, 5), 4x(4, 5, 2, 5, 2, 5), 2x(4, 5, 1, 5, 1, 5), 8x(4, 5, 3, 5, 3, 5)`
- Check: 96 ends x 96 picks; longest warp float 5, weft float 5; every thread interlaces.

#### 14. `spot7-270a` - Diamond from old note-book (a), 7 shafts
- Status: threading+tie-up VERBATIM (sinking converted); treadling VERBATIM from text. Source: Atwater, Shuttle-Craft Book (1928) no. 270a, scan p. 260; https://archive.org/details/shuttlecraftbook028554mbp
- shafts: 7
- threading: `2x(1, 2), 2x(1, 3), 2x(1, 4), 2x(1, 5), 2x(1, 6), 2x(1, 7), 2x(1, 6), 2x(1, 5), 2x(1, 4), 2x(1, 3)`
- tie-up: `3+4+5+6+7, 2+4+5+6+7, 3+5+6+7, 2+3+4+6, 2+3+4+5+7, 2+3+4+5+6, 2+3+4+5+6+7, 1`
- treadling: `2x(1, 8), 2x(2, 8), 2x(3, 8), 2x(4, 8), 2x(5, 8), 2x(6, 8), 2x(5, 8), 2x(4, 8), 2x(3, 8), 2x(2, 8)`
- Check: 40 ends x 40 picks; longest warp float 5, weft float 5; every thread interlaces.

#### 15. `spot7-270b` - Diamond from old note-book (b), 7 shafts
- Status: threading+tie-up VERBATIM (sinking converted); treadling VERBATIM from text. Source: Atwater, Shuttle-Craft Book (1928) no. 270b, scan p. 260; https://archive.org/details/shuttlecraftbook028554mbp
- shafts: 7
- threading: `2x(1, 2), 2x(1, 3), 2x(1, 4), 2x(1, 5), 2x(1, 6), 2x(1, 7), 2x(1, 6), 2x(1, 5), 2x(1, 4), 2x(1, 3)`
- tie-up: `3+4+5+6+7, 2+4+5+6+7, 3+5+6+7, 2+4+6+7, 2+3+4+5+7, 2+3+4+5+6, 2+3+4+5+6+7, 1`
- treadling: `2x(1, 8), 2x(2, 8), 2x(3, 8), 2x(4, 8), 2x(5, 8), 2x(6, 8), 2x(5, 8), 2x(4, 8), 2x(3, 8), 2x(2, 8)`
- Check: 40 ends x 40 picks; longest warp float 5, weft float 5; every thread interlaces.

#### 16. `spot8-271` - Diamond on plain weave, 8 shafts
- Status: threading+tie-up VERBATIM (sinking converted; treadle 1 read from blurred marks); treadling order VERBATIM, plain-square length DERIVED (16 picks). Source: Atwater, Shuttle-Craft Book (1928) no. 271, scan p. 260; https://archive.org/details/shuttlecraftbook028554mbp
- shafts: 8
- threading: `2x(1, 2), 2x(1, 3), 2x(1, 4), 2x(1, 5), 2x(1, 6), 2x(1, 7), 2x(1, 6), 2x(1, 5), 2x(1, 4), 2x(1, 3), 2x(1, 2), 8x(1, 8), 2x(1, 2), 2x(1, 3), 2x(1, 2), 8x(1, 8)`
- tie-up: `3+5+6+8, 2+4+6+7+8, 2+3+5+7+8, 2+3+4+6+8, 2+3+4+5+7+8, 2+3+4+5+6+8, 2+3+4+5+6+7+8, 1`
- treadling: `2x(6, 8), 2x(5, 8), 2x(4, 8), 2x(3, 8), 2x(2, 8), 2x(1, 8), 2x(2, 8), 2x(3, 8), 2x(4, 8), 2x(5, 8), 2x(6, 8), 8x(7, 8), 2x(6, 8), 2x(5, 8), 2x(6, 8), 8x(7, 8)`
- Check: 88 ends x 88 picks; longest warp float 5, weft float 5; every thread interlaces.

#### 17. `ms-os-252` - M's and O's no. 252, 4 shafts
- Status: threading VERBATIM; tie-up VERBATIM (4 treadles used); last figure 32 picks, text says about 34 (DERIVED). Source: Atwater, Shuttle-Craft Book (1928) no. 252, scan p. 256; https://archive.org/details/shuttlecraftbook028554mbp
- shafts: 4
- threading: `2x(1, 2, 1, 2, 3, 4, 3, 4, 1, 3, 1, 3, 2, 4, 2, 4), 3x(1, 3, 1, 3, 2, 4, 2, 4)`
- tie-up: `3+4, 1+2, 1+3, 2+4`
- treadling: `2x(1, 2, 1, 2, 1, 2, 1, 2, 3, 4, 3, 4, 3, 4, 3, 4), 12x(3, 4)`
- Check: 56 ends x 56 picks; longest warp float 2, weft float 4; every thread interlaces.

#### 18. `swedish-lace-1x1` - Swedish lace A/B checker
- Status: threading, tie-up VERBATIM (Gist diagram, generic traditional); treadling DERIVED (5+5 picks; the source shows separate 6-pick samples joined). Source: https://www.gistyarn.com/blogs/how-to-weave/lace-weaving-part-two-bronson-and-swedish-lace
- shafts: 4
- threading: `2x(1, 2), 1, 2x(4, 3), 4`
- tie-up: `1+3, 2+4, 1+2+3, 2+3+4`
- treadling: `2x(2, 3), 2, 2x(1, 4), 1`
- Check: 10 ends x 10 picks; longest warp float 5, weft float 5; every thread interlaces.

#### 19. `swedish-lace-2x2-tied` - Swedish lace, two units per block, tied in warp and weft
- Status: DERIVED from the same rule applied to the treadling. Source: https://www.gistyarn.com/blogs/how-to-weave/lace-weaving-part-two-bronson-and-swedish-lace
- shafts: 4
- threading: `2x(1, 2, 1, 2, 1, 4), 2x(3, 4), 1, 2x(4, 3), 4`
- tie-up: `1+3, 2+4, 1+2+3, 2+3+4`
- treadling: `2x(2, 3, 2, 3, 2, 1), 2x(4, 1), 2, 2x(1, 4), 1`
- Check: 22 ends x 22 picks; longest warp float 5, weft float 5; every thread interlaces.

#### 20. `bronson-lace-8-diamond` - Atwater-Bronson lace, 8 shafts, 6 blocks, point profile, one lace block at a time
- Status: DERIVED (unit VERBATIM Gist/Atwater (b) form). Source: https://www.cs.arizona.edu/patterns/weaving/articles/tw_6_2-02.pdf
- shafts: 8
- threading: `2x(1, 3, 1, 3, 1, 2), 2x(1, 4, 1, 4, 1, 2), 2x(1, 5, 1, 5, 1, 2), 2x(1, 6, 1, 6, 1, 2), 2x(1, 7, 1, 7, 1, 2), 2x(1, 8, 1, 8, 1, 2), 2x(1, 7, 1, 7, 1, 2), 2x(1, 6, 1, 6, 1, 2), 2x(1, 5, 1, 5, 1, 2), 2x(1, 4, 1, 4, 1, 2)`
- tie-up: `1, 2+3+4+5+6+7+8, 1+3, 1+4, 1+5, 1+6, 1+7, 1+8`
- treadling: `2x(1, 2, 3, 2, 3, 2), 2x(1, 2, 4, 2, 4, 2), 2x(1, 2, 5, 2, 5, 2), 2x(1, 2, 6, 2, 6, 2), 2x(1, 2, 7, 2, 7, 2), 2x(1, 2, 8, 2, 8, 2), 2x(1, 2, 7, 2, 7, 2), 2x(1, 2, 6, 2, 6, 2), 2x(1, 2, 5, 2, 5, 2), 2x(1, 2, 4, 2, 4, 2)`
- Check: 120 ends x 120 picks; longest warp float 5, weft float 5; every thread interlaces.

#### 21. `bronson-lace-8-filled` - Atwater-Bronson lace, 8 shafts: growing filled diamond (adjacent blocks combined)
- Status: DERIVED. Source: https://www.cs.arizona.edu/patterns/weaving/articles/tw_6_2-02.pdf
- shafts: 8
- threading: `2x(1, 3, 1, 3, 1, 2), 2x(1, 4, 1, 4, 1, 2), 2x(1, 5, 1, 5, 1, 2), 2x(1, 6, 1, 6, 1, 2), 2x(1, 7, 1, 7, 1, 2), 2x(1, 8, 1, 8, 1, 2), 2x(1, 7, 1, 7, 1, 2), 2x(1, 6, 1, 6, 1, 2), 2x(1, 5, 1, 5, 1, 2), 2x(1, 4, 1, 4, 1, 2)`
- tie-up: `1, 2+3+4+5+6+7+8, 1+8, 1+7+8, 1+6+7+8, 1+5+6+7+8, 1+4+5+6+7+8, 1+3+4+5+6+7+8`
- treadling: `2x(1, 2, 3, 2, 3, 2), 2x(1, 2, 4, 2, 4, 2), 2x(1, 2, 5, 2, 5, 2), 2x(1, 2, 6, 2, 6, 2), 2x(1, 2, 7, 2, 7, 2), 2x(1, 2, 8, 2, 8, 2), 2x(1, 2, 7, 2, 7, 2), 2x(1, 2, 6, 2, 6, 2), 2x(1, 2, 5, 2, 5, 2), 2x(1, 2, 4, 2, 4, 2)`
- Check: 120 ends x 120 picks; longest warp float 5, weft float 5; every thread interlaces.

#### 22. `bronson-lace-8-weft` - Same warp, weft-float face
- Status: DERIVED. Source: https://www.cs.arizona.edu/patterns/weaving/articles/tw_6_2-02.pdf
- shafts: 8
- threading: `2x(1, 3, 1, 3, 1, 2), 2x(1, 4, 1, 4, 1, 2), 2x(1, 5, 1, 5, 1, 2), 2x(1, 6, 1, 6, 1, 2), 2x(1, 7, 1, 7, 1, 2), 2x(1, 8, 1, 8, 1, 2), 2x(1, 7, 1, 7, 1, 2), 2x(1, 6, 1, 6, 1, 2), 2x(1, 5, 1, 5, 1, 2), 2x(1, 4, 1, 4, 1, 2)`
- tie-up: `1, 2+3+4+5+6+7+8, 2+4+5+6+7+8, 2+3+5+6+7+8, 2+3+4+6+7+8, 2+3+4+5+7+8, 2+3+4+5+6+8, 2+3+4+5+6+7`
- treadling: `2x(2, 1, 3, 1, 3, 1), 2x(2, 1, 4, 1, 4, 1), 2x(2, 1, 5, 1, 5, 1), 2x(2, 1, 6, 1, 6, 1), 2x(2, 1, 7, 1, 7, 1), 2x(2, 1, 8, 1, 8, 1), 2x(2, 1, 7, 1, 7, 1), 2x(2, 1, 6, 1, 6, 1), 2x(2, 1, 5, 1, 5, 1), 2x(2, 1, 4, 1, 4, 1)`
- Check: 120 ends x 120 picks; longest warp float 5, weft float 5; every thread interlaces.

#### 23. `bronson-lace-8-checker` - Bronson lace 8 shafts, odd/even block checkerboard
- Status: DERIVED. Source: https://www.cs.arizona.edu/patterns/weaving/articles/tw_6_2-02.pdf
- shafts: 8
- threading: `2x(1, 3, 1, 3, 1, 2), 2x(1, 4, 1, 4, 1, 2), 2x(1, 5, 1, 5, 1, 2), 2x(1, 6, 1, 6, 1, 2), 2x(1, 7, 1, 7, 1, 2), 2x(1, 8, 1, 8, 1, 2)`
- tie-up: `1, 2+3+4+5+6+7+8, 1+3+5+7, 1+4+6+8`
- treadling: `2x(1, 2, 3, 2, 3, 2), 2x(1, 2, 4, 2, 4, 2)`
- Check: 72 ends x 24 picks; longest warp float 5, weft float 5; every thread interlaces.

#### 24. `bronson-lace-12` - Bronson lace, 12 shafts, 10 blocks, lattice
- Status: DERIVED. Source: https://www.cs.arizona.edu/patterns/weaving/articles/tw_6_2-02.pdf
- shafts: 12
- threading: `2x(1, 3), 1, 2, 2x(1, 4), 1, 2, 2x(1, 5), 1, 2, 2x(1, 6), 1, 2, 2x(1, 7), 1, 2, 2x(1, 8), 1, 2, 2x(1, 9), 1, 2, 2x(1, 10), 1, 2, 2x(1, 11), 1, 2, 2x(1, 12), 1, 2, 2x(1, 11), 1, 2, 2x(1, 10), 1, 2, 2x(1, 9), 1, 2, 2x(1, 8), 1, 2, 2x(1, 7), 1, 2, 2x(1, 6), 1, 2, 2x(1, 5), 1, 2, 2x(1, 4), 1, 2`
- tie-up: `1, 2+3+4+5+6+7+8+9+10+11+12, 1+3+12, 1+4+11, 1+5+10, 1+6+9, 1+7+8`
- treadling: `2x(1, 2, 3, 2, 3, 2, 1, 2, 4, 2, 4, 2, 1, 2, 5, 2, 5, 2, 1, 2, 6, 2, 6, 2, 1, 2, 7, 2, 7, 2, 1, 2, 7, 2, 7, 2, 1, 2, 6, 2, 6, 2, 1, 2, 5, 2, 5, 2, 1, 2, 4, 2, 4, 2)`
- Check: 108 ends x 108 picks; longest warp float 5, weft float 5; every thread interlaces.

#### 25. `bronson-lace-16` - Bronson lace, 16 shafts, 14 blocks, diamond with plain centre
- Status: DERIVED. Source: https://www.cs.arizona.edu/patterns/weaving/articles/tw_6_2-02.pdf
- shafts: 16
- threading: `2x(1, 3), 1, 2, 2x(1, 4), 1, 2, 2x(1, 5), 1, 2, 2x(1, 6), 1, 2, 2x(1, 7), 1, 2, 2x(1, 8), 1, 2, 2x(1, 9), 1, 2, 2x(1, 10), 1, 2, 2x(1, 11), 1, 2, 2x(1, 12), 1, 2, 2x(1, 13), 1, 2, 2x(1, 14), 1, 2, 2x(1, 15), 1, 2, 2x(1, 16), 1, 2, 2x(1, 15), 1, 2, 2x(1, 14), 1, 2, 2x(1, 13), 1, 2, 2x(1, 12), 1, 2, 2x(1, 11), 1, 2, 2x(1, 10), 1, 2, 2x(1, 9), 1, 2, 2x(1, 8), 1, 2, 2x(1, 7), 1, 2, 2x(1, 6), 1, 2, 2x(1, 5), 1, 2, 2x(1, 4), 1, 2`
- tie-up: `1, 2+3+4+5+6+7+8+9+10+11+12+13+14+15+16, 1+3+4, 1+3+4+5, 1+4+5+6, 1+5+6+7, 1+6+7+8, 1+7+8+9, 1+8+9+10, 1+9+10+11, 1+10+11+12, 1+11+12+13, 1+12+13+14, 1+13+14+15, 1+14+15+16, 1+15+16`
- treadling: `1, 2x(2, 3), 2, 1, 2x(2, 4), 2, 1, 2x(2, 5), 2, 1, 2x(2, 6), 2, 1, 2x(2, 7), 2, 1, 2x(2, 8), 2, 1, 2x(2, 9), 2, 1, 2x(2, 10), 2, 1, 2x(2, 11), 2, 1, 2x(2, 12), 2, 1, 2x(2, 13), 2, 1, 2x(2, 14), 2, 1, 2x(2, 15), 2, 1, 2x(2, 16), 2, 1, 2x(2, 15), 2, 1, 2x(2, 14), 2, 1, 2x(2, 13), 2, 1, 2x(2, 12), 2, 1, 2x(2, 11), 2, 1, 2x(2, 10), 2, 1, 2x(2, 9), 2, 1, 2x(2, 8), 2, 1, 2x(2, 7), 2, 1, 2x(2, 6), 2, 1, 2x(2, 5), 2, 1, 2x(2, 4), 2`
- Check: 156 ends x 156 picks; longest warp float 5, weft float 5; every thread interlaces.

#### 26. `bronson-lace-32` - Bronson lace, 32 shafts, 30 blocks, advancing diagonal pair
- Status: DERIVED. Source: https://www.cs.arizona.edu/patterns/weaving/articles/tw_6_2-02.pdf
- shafts: 32
- threading: `2x(1, 3), 1, 2, 2x(1, 4), 1, 2, 2x(1, 5), 1, 2, 2x(1, 6), 1, 2, 2x(1, 7), 1, 2, 2x(1, 8), 1, 2, 2x(1, 9), 1, 2, 2x(1, 10), 1, 2, 2x(1, 11), 1, 2, 2x(1, 12), 1, 2, 2x(1, 13), 1, 2, 2x(1, 14), 1, 2, 2x(1, 15), 1, 2, 2x(1, 16), 1, 2, 2x(1, 17), 1, 2, 2x(1, 18), 1, 2, 2x(1, 19), 1, 2, 2x(1, 20), 1, 2, 2x(1, 21), 1, 2, 2x(1, 22), 1, 2, 2x(1, 23), 1, 2, 2x(1, 24), 1, 2, 2x(1, 25), 1, 2, 2x(1, 26), 1, 2, 2x(1, 27), 1, 2, 2x(1, 28), 1, 2, 2x(1, 29), 1, 2, 2x(1, 30), 1, 2, 2x(1, 31), 1, 2, 2x(1, 32), 1, 2`
- tie-up: `1, 2+3+4+5+6+7+8+9+10+11+12+13+14+15+16+17+18+19+20+21+22+23+24+25+26+27+28+29+30+31+32, 1+3+4, 1+4+5, 1+5+6, 1+6+7, 1+7+8, 1+8+9, 1+9+10, 1+10+11, 1+11+12, 1+12+13, 1+13+14, 1+14+15, 1+15+16, 1+16+17, 1+17+18, 1+18+19, 1+19+20, 1+20+21, 1+21+22, 1+22+23, 1+23+24, 1+24+25, 1+25+26, 1+26+27, 1+27+28, 1+28+29, 1+29+30, 1+30+31, 1+31+32, 1+3+32`
- treadling: `1, 2x(2, 3), 2, 1, 2x(2, 4), 2, 1, 2x(2, 5), 2, 1, 2x(2, 6), 2, 1, 2x(2, 7), 2, 1, 2x(2, 8), 2, 1, 2x(2, 9), 2, 1, 2x(2, 10), 2, 1, 2x(2, 11), 2, 1, 2x(2, 12), 2, 1, 2x(2, 13), 2, 1, 2x(2, 14), 2, 1, 2x(2, 15), 2, 1, 2x(2, 16), 2, 1, 2x(2, 17), 2, 1, 2x(2, 18), 2, 1, 2x(2, 19), 2, 1, 2x(2, 20), 2, 1, 2x(2, 21), 2, 1, 2x(2, 22), 2, 1, 2x(2, 23), 2, 1, 2x(2, 24), 2, 1, 2x(2, 25), 2, 1, 2x(2, 26), 2, 1, 2x(2, 27), 2, 1, 2x(2, 28), 2, 1, 2x(2, 29), 2, 1, 2x(2, 30), 2, 1, 2x(2, 31), 2, 1, 2x(2, 32), 2`
- Check: 180 ends x 180 picks; longest warp float 5, weft float 5; every thread interlaces.

#### 27. `spot-bronson-8-point` - Spot Bronson / barley corn, 8 shafts, 7 blocks, point
- Status: DERIVED (unit VERBATIM Gist). Source: https://gistyarn.com/blogs/how-to-weave/lace-weaving-part-three-huck-spot-bronson
- shafts: 8
- threading: `2x(1, 2), 2x(1, 3), 2x(1, 4), 2x(1, 5), 2x(1, 6), 2x(1, 7), 2x(1, 8), 2x(1, 7), 2x(1, 6), 2x(1, 5), 2x(1, 4), 2x(1, 3)`
- tie-up: `1, 2+3+4+5+6+7+8, 1+2, 1+3, 1+4, 1+5, 1+6, 1+7, 1+8`
- treadling: `2x(2, 3), 2x(2, 4), 2x(2, 5), 2x(2, 6), 2x(2, 7), 2x(2, 8), 2x(2, 9), 2x(2, 8), 2x(2, 7), 2x(2, 6), 2x(2, 5), 2x(2, 4)`
- Check: 48 ends x 48 picks; longest warp float 5, weft float 5; every thread interlaces.

#### 28. `spot-bronson-8-double` - Spot Bronson 8 shafts, two non-adjacent spots per pick
- Status: DERIVED. Source: https://gistyarn.com/blogs/how-to-weave/lace-weaving-part-three-huck-spot-bronson
- shafts: 8
- threading: `2x(1, 2), 2x(1, 3), 2x(1, 4), 2x(1, 5), 2x(1, 6), 2x(1, 7), 2x(1, 8)`
- tie-up: `1, 2+3+4+5+6+7+8, 1+2+5, 1+3+6, 1+4+7, 1+5+8, 1+2+6, 1+3+7, 1+4+8`
- treadling: `2x(2, 3), 2x(2, 4), 2x(2, 5), 2x(2, 6), 2x(2, 7), 2x(2, 8), 2x(2, 9)`
- Check: 28 ends x 28 picks; longest warp float 5, weft float 5; every thread interlaces.

#### 29. `spot-bronson-16` - Spot Bronson 16 shafts, 15 blocks, lattice of three spots
- Status: DERIVED. Source: https://gistyarn.com/blogs/how-to-weave/lace-weaving-part-three-huck-spot-bronson
- shafts: 16
- threading: `2x(1, 2), 2x(1, 3), 2x(1, 4), 2x(1, 5), 2x(1, 6), 2x(1, 7), 2x(1, 8), 2x(1, 9), 2x(1, 10), 2x(1, 11), 2x(1, 12), 2x(1, 13), 2x(1, 14), 2x(1, 15), 2x(1, 16), 2x(1, 15), 2x(1, 14), 2x(1, 13), 2x(1, 12), 2x(1, 11), 2x(1, 10), 2x(1, 9), 2x(1, 8), 2x(1, 7), 2x(1, 6), 2x(1, 5), 2x(1, 4), 2x(1, 3)`
- tie-up: `1, 2+3+4+5+6+7+8+9+10+11+12+13+14+15+16, 1+2+16, 1+3+15, 1+4+14, 1+5+13, 1+6+12, 1+7+11, 1+8+10, 1+9`
- treadling: `2x(2, 3, 2, 3, 2, 4, 2, 4, 2, 5, 2, 5, 2, 6, 2, 6, 2, 7, 2, 7, 2, 8, 2, 8, 2, 9, 2, 9, 2, 10, 2, 10, 2, 9, 2, 9, 2, 8, 2, 8, 2, 7, 2, 7, 2, 6, 2, 6, 2, 5, 2, 5, 2, 4, 2, 4)`
- Check: 112 ends x 112 picks; longest warp float 5, weft float 5; every thread interlaces.

#### 30. `swedish-lace-8-six` - Extended Swedish lace, 8 shafts, 6 blocks (3 of each parity)
- Status: DERIVED (extends the 4-shaft rule; see conflict note). Source: https://www.gistyarn.com/blogs/how-to-weave/lace-weaving-part-two-bronson-and-swedish-lace
- shafts: 8
- threading: `2x(1, 3, 1, 3, 1, 2), 2x(4, 2), 1, 2x(2, 4), 2x(2, 1, 5, 1, 5, 1), 2x(2, 6, 2, 6, 2, 1), 2x(7, 1), 2, 2x(1, 7), 2x(1, 2, 8, 2, 8, 2)`
- tie-up: `1+4+6+8, 2+3+5+7, 1+3+4+6+8, 2+3+4+5+7, 1+4+5+6+8, 2+3+5+6+7, 1+4+6+7+8, 2+3+5+7+8`
- treadling: `2x(2, 3, 2, 3, 2, 1), 2x(4, 1), 2, 2x(1, 4), 2x(1, 2, 5, 2, 5, 2), 2x(1, 6, 1, 6, 1, 2), 2x(7, 2), 1, 2x(2, 7), 2x(2, 1, 8, 1, 8, 1)`
- Check: 66 ends x 66 picks; longest warp float 5, weft float 5; every thread interlaces.

#### 31. `canvas-4` - Canvas weave, 4 shafts, standard
- Status: threading VERBATIM Gist (1,2,2,1 / 4,3,3,4); interlacement VERBATIM Oelsner 1915 Fig. 767; tie-up DERIVED by reducing Fig. 767 to 4 shafts. Source: https://www.gistyarn.com/blogs/how-to-weave/lace-weaving-part-one-what-is-lace-canvas-weave + https://archive.org/details/handbookofweaves00oelsiala
- shafts: 4
- threading: `1, 2, 2, 1, 4, 3, 3, 4`
- tie-up: `1+3, 3+4, 2+4, 1+2`
- treadling: `1, 2, 2, 1, 3, 4, 4, 3`
- Check: 8 ends x 8 picks; longest warp float 4, weft float 4; every thread interlaces.

#### 32. `canvas-8-plain-ready` - Canvas on 8 straight-draw shafts: true plain weave bands possible
- Status: DERIVED. Source: https://archive.org/details/handbookofweaves00oelsiala
- shafts: 8
- threading: `1, 2, 3, 4, 5, 6, 7, 8`
- tie-up: `1+4+6+7, 5+6+7+8, 2+3+5+8, 1+2+3+4, 1+3+5+7, 2+4+6+8`
- treadling: `2x(1, 2, 2, 1, 3, 4, 4, 3), 4x(5, 6)`
- Check: 8 ends x 24 picks; longest warp float 5, weft float 4; every thread interlaces.

#### 33. `canvas-6-stripe` - Canvas columns beside true plain-weave columns, 6 shafts (plain columns stay true plain weave)
- Status: DERIVED. Source: https://www.gistyarn.com/blogs/how-to-weave/lace-weaving-part-one-what-is-lace-canvas-weave
- shafts: 6
- threading: `2x(1, 2, 2, 1, 4, 3, 3, 4), 4x(5, 6)`
- tie-up: `1+3+5, 3+4+6, 3+4+5, 1+3+6, 2+4+5, 1+2+6, 1+2+5, 2+4+6`
- treadling: `1, 2, 3, 4, 5, 6, 7, 8`
- Check: 24 ends x 8 picks; longest warp float 4, weft float 5; every thread interlaces.

#### 34. `canvas-8-two-block` - Two independent canvas blocks, 8 shafts (other block weaves near-plain)
- Status: DERIVED. Source: https://www.gistyarn.com/blogs/how-to-weave/lace-weaving-part-one-what-is-lace-canvas-weave
- shafts: 8
- threading: `2x(1, 2, 2, 1, 4, 3, 3, 4), 2x(5, 6, 6, 5, 8, 7, 7, 8)`
- tie-up: `1+3+5+7, 3+4+6+8, 3+4+5+7, 1+3+6+8, 2+4+5+7, 1+2+6+8, 1+2+5+7, 2+4+6+8, 2+4+7+8, 1+3+7+8, 2+4+5+6, 1+3+5+6`
- treadling: `2x(1, 2, 3, 4, 5, 6, 7, 8), 2x(1, 9, 10, 5, 4, 11, 12, 8)`
- Check: 32 ends x 32 picks; longest warp float 4, weft float 5; every thread interlaces.

#### 35. `mock-leno-5` - Mock leno 5+5
- Status: VERBATIM. Source: Oelsner, Handbook of Weaves (1915) Fig. 770; https://archive.org/details/handbookofweaves00oelsiala
- shafts: 4
- threading: `2x(1, 2), 1, 2x(3, 4), 3`
- tie-up: `2+3, 1+2, 1+4, 3+4`
- treadling: `2x(1, 2), 1, 2x(3, 4), 3`
- Check: 10 ends x 10 picks; longest warp float 5, weft float 5; every thread interlaces.

#### 36. `mock-leno-5-checker` - Mock leno 5+5 squares alternating with plain weave
- Status: VERBATIM figure read; regular alternation. Source: Oelsner, Handbook of Weaves (1915) Fig. 772; https://archive.org/details/handbookofweaves00oelsiala
- shafts: 8
- threading: `2x(1, 2), 1, 2x(3, 4), 3, 2x(5, 6), 5, 2x(7, 8), 7`
- tie-up: `2+3+6+7, 1+2+5+8, 1+4+5+8, 3+4+6+7, 1+4+5+6, 2+3+7+8`
- treadling: `2x(1, 2), 1, 2x(3, 4), 3, 2x(1, 5), 1, 2x(3, 6), 3`
- Check: 20 ends x 20 picks; longest warp float 5, weft float 5; every thread interlaces.

#### 37. `deflected-776` - Deflected-thread weave (2 effect ends/picks)
- Status: VERBATIM; colours warp 4 light 2 dark, weft 4 light 2 dark. Source: Oelsner, Handbook of Weaves (1915) Fig. 776; https://archive.org/details/handbookofweaves00oelsiala
- shafts: 8
- threading: `1, 2, 3, 4, 5, 6, 3, 4, 1, 2, 7, 8`
- tie-up: `1+3+5+7+8, 2+4+6+7+8, 1+3+5+6+7, 2+4+5+6+8, 3+5+6, 4+5+6, 1+7+8, 2+7+8`
- treadling: `1, 2, 3, 4, 5, 6, 3, 4, 1, 2, 7, 8`
- Check: 12 ends x 12 picks; longest warp float 7, weft float 7; every thread interlaces.

#### 38. `deflected-782` - Deflected-thread weave, crossing pairs
- Status: VERBATIM (repeat limits by printed marks); warp 4 light 2 dark, weft 6 light 2 dark. Source: Oelsner, Handbook of Weaves (1915) Fig. 782; https://archive.org/details/handbookofweaves00oelsiala
- shafts: 8
- threading: `2x(1, 2), 3, 4, 2x(5, 6), 7, 8`
- tie-up: `2+3+6+8, 1+3+5+8, 4+5+6+7+8, 1+2+3+7+8, 2+4+6+7, 1+4+5+7, 1+2+3+4+8, 3+4+5+6+7`
- treadling: `3x(1, 2), 3, 4, 3x(5, 6), 7, 8`
- Check: 12 ends x 16 picks; longest warp float 8, weft float 7; every thread interlaces.

#### 39. `ms-os-8-two` - M's and O's, 8 shafts, 2 fully independent blocks incl. true plain weave
- Status: DERIVED. Source: https://archive.org/details/shuttlecraftbook028554mbp
- shafts: 8
- threading: `2x(1, 2, 1, 2, 3, 4, 3, 4), 2x(5, 6, 5, 6, 7, 8, 7, 8)`
- tie-up: `1+2+5+7, 3+4+6+8, 1+3+5+7, 2+4+6+8, 1+3+5+6, 2+4+7+8`
- treadling: `4x(1, 2), 4x(3, 4), 4x(5, 6), 4x(3, 4)`
- Check: 32 ends x 32 picks; longest warp float 2, weft float 4; every thread interlaces.

#### 40. `ms-os-12-three` - M's and O's, 12 shafts, 3 independent blocks
- Status: DERIVED. Source: https://archive.org/details/shuttlecraftbook028554mbp
- shafts: 12
- threading: `2x(1, 2), 2x(3, 4), 2x(5, 6), 2x(7, 8), 2x(9, 10), 2x(11, 12), 2x(5, 6), 2x(7, 8)`
- tie-up: `1+2+5+7+9+11, 3+4+6+8+10+12, 1+3+5+6+9+11, 2+4+7+8+10+12, 1+3+5+7+9+10, 2+4+6+8+11+12`
- treadling: `4x(1, 2), 4x(3, 4), 4x(5, 6), 4x(3, 4)`
- Check: 32 ends x 32 picks; longest warp float 2, weft float 4; every thread interlaces.

#### 41. `ms-os-16-four` - M's and O's, 16 shafts, 4 independent blocks, diamond
- Status: DERIVED. Source: https://archive.org/details/shuttlecraftbook028554mbp
- shafts: 16
- threading: `2x(1, 2), 2x(3, 4), 2x(5, 6), 2x(7, 8), 2x(9, 10), 2x(11, 12), 2x(13, 14), 2x(15, 16), 2x(9, 10), 2x(11, 12), 2x(5, 6), 2x(7, 8)`
- tie-up: `1+2+5+7+9+11+13+15, 3+4+6+8+10+12+14+16, 1+2+5+6+9+11+13+15, 3+4+7+8+10+12+14+16, 1+3+5+6+9+10+13+15, 2+4+7+8+11+12+14+16, 1+3+5+7+9+10+13+14, 2+4+6+8+11+12+15+16`
- treadling: `2x(1, 2), 2x(3, 4), 2x(5, 6), 2x(7, 8), 2x(5, 6), 2x(3, 4)`
- Check: 48 ends x 24 picks; longest warp float 2, weft float 4; every thread interlaces.

#### 42. `ms-os-3rib` - M's and O's with 3-end ribs, 4 shafts
- Status: DERIVED from Tidball 1957 structural idea (odd-count ribs). Source: https://www2.cs.arizona.edu/patterns/weaving/articles/sc_57_03_01.pdf
- shafts: 4
- threading: `2x(1, 2, 1, 4, 3, 4), 2x(1, 3, 1, 4, 2, 4)`
- tie-up: `1+2, 3+4, 1+3, 2+4`
- treadling: `4x(1, 2), 4x(3, 4)`
- Check: 24 ends x 16 picks; longest warp float 2, weft float 3; every thread interlaces.

### Inferences
- Drafts marked DERIVED use only traditional units plus a simple profile, so they carry no third-party design.

### Gaps
- No verbatim 12-, 16- or 32-shaft lace draft of open status was found; those sizes are derived. 8-shaft verbatim: no. 271 (spot Bronson), Oelsner Figs. 772, 776, 782 (reduced to 8 shafts).
- Not transcribed though public domain: Atwater nos. 253, 254, 255, 261; Oelsner Figs. 769, 771, 773 (mock leno stripes and figures), 774, 775, 777-781, 783-794 (more deflected weaves); Worst 1918 Figs. 200/202 (M's and O's).
- Fig. 775 is irregular as printed and its stated size (14 x 4) does not match its 14 x 14 grid, so it was skipped.

## Q3. Canvas weave and Swedish lace verification

### Takeaway
Canvas: threading `1,2,2,1,4,3,3,4`, tie-up `1+3, 3+4, 2+4, 1+2`, treadling `1,2,2,1,3,4,4,3`. Swedish lace: no end between unlike blocks, one opposite-tabby end between repeats of the same block.

### Cited Findings
- Canvas threading and treadling shape — [Gist part 1](https://www.gistyarn.com/blogs/how-to-weave/lace-weaving-part-one-what-is-lace-canvas-weave); interlacement — [Oelsner Fig. 767](https://archive.org/details/handbookofweaves00oelsiala)
- Swedish joins — [Gist part 2](https://www.gistyarn.com/blogs/how-to-weave/lace-weaving-part-two-bronson-and-swedish-lace); "2 block weave with one thread in common between the 2 blocks" (Mary Black, Key to Weaving fig. 420) — [Nova Scotia Archives](https://archives.novascotia.ca/black/archives/?ID=107)

### Inferences
- In the derived canvas draft shafts 1 and 4 are opposite on every pick, which independently confirms the source's remark that 1,4 gives near-tabby.
- The sources' "one thread in common" (Black) and "no incidental between blocks" (Gist, Stafford) are different conventions: sharing means the block ends overlap. Both avoid adding an end; the Gist form keeps 5 ends per unit.
- Treadling trap: ending A with a lace pick and starting B without a low-p pick makes warp floats of 7, and repeating A without the tie pick gives 13 (both measured). Start and end each lace group on the plain pick.

### Gaps
- The Gist canvas tie-up is in an image not extracted; the tie-up here comes from Oelsner's interlacement.

## Q4. Copyright status

### Takeaway
Use Atwater 1928 and Oelsner 1915 freely; treat Gist, Schacht, Tidball 1957, Atwater's magazine article as sources of structural facts only.

### Cited Findings
- Shuttle-Craft Book first edition title page is dated 1928 — [archive.org scan](https://archive.org/details/shuttlecraftbook028554mbp)
- Tidball gives a 1951 revised edition (not used) — [Tidball Feb 1957](https://www2.cs.arizona.edu/patterns/weaving/articles/sc_57_02_01.pdf)
- Oelsner, A Handbook of Weaves, 1915 — [archive.org scan](https://archive.org/details/handbookofweaves00oelsiala); Worst, Foot-Power Loom Weaving, 1918 — [archive.org scan](https://archive.org/details/footpowerloomwea00worsrich)
- Schacht page is marked (c) Schacht Spindle Company — [page](https://schachtspindle.com/blogs/archives/luncheon-napkin-fabric)

### Inferences
- By the assignment's pre-1931 rule, works of 1915, 1918 and 1928 are public domain in the US.
- Unit threadings (1,3,1,3,1,2; 1,2,2,1; etc.) are traditional structure, not a designer's draft.
- Atwater's "Four Ways" article (file name suggests The Weaver vol. 6 no. 2) was not used verbatim: its 8-shaft threading diagrams b-2 and a-2 are readable but renewal status is unknown.

### Gaps
- Copyright renewal status of The Weaver (1930s-40s) and Shuttle Craft (1957) not checked. Outside the US, Atwater's work (check author death date) may have different terms.
