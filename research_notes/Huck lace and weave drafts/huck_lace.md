# Multi-shaft and complex huck lace

All drafts: rising shed, end 1 first, pick 1 first. 57 drafts: 49 DERIVED, 8 VERBATIM public domain. All 57 passed the checks described under "Verification".

## 1. Threading: half-units on N shafts

### Takeaway
N shafts give N-2 independent pattern blocks: shafts 1 and 2 are ground, every other shaft is one block. Each block is an odd-length half-unit; half-units on the two ground shafts must strictly alternate.

### Cited Findings
- Two shafts for plain weave plus one per pattern block; 4 shafts = 2 blocks, 8 shafts = 6 blocks. — [Gist](https://www.gistyarn.com/blogs/how-to-weave/how-to-name-draft-in-lace); 8 shafts = 6 blocks also in [Neilson workshop description](https://hwotv.org/wp-content/uploads/2022/09/February-2022-Roving.pdf) and [ANWG 2023](https://anwgconference.org/archive/2023//color-and-design-in-huck-lace/)
- Blocks have an odd number of threads, begin and end on the same shaft; five is typical, three or seven possible. — [Schacht](https://schachtspindle.com/blogs/archives/weaving-a-lace-sampler)
- Each 5-, 3- or 7-thread block is a "half-unit"; adjacent blocks must begin and end on different shafts to avoid doubled threads; shaft 2 alternates with odd pattern shafts and shaft 1 with even ones (Interweave convention). — [Interweave "How to Weave Huck"](https://www.interweave.com/wp-content/uploads/How_To_Weave_Huck.pdf) (seen only as a search extract; direct fetch returned 403)
- The other published convention pairs shaft 1 with odd pattern shafts: A=13131, B=24242, C=15151, D=26262, E=17171, F=28282, with plain borders on 2,1. — [Susan Harvey](https://fiberarts.org/weavers/Susan_Harvey/index.html). CONFLICT is only of labeling: swapping shafts 1 and 2 converts one to the other. This file uses 1+odd, 2+even (tabbies 1+evens, 2+odds). With Interweave's convention the tabbies become plain odds vs evens.
- Older threadings use other shaft orders (even where odd expected). — [Handwoven](https://handwovenmagazine.com/huck-lace-and-huck-the-dog/)
- Shafts 1 and 2 stay in plain-weave rhythm throughout and anchor the pattern on the others. — [flodesk newsletter](https://view.flodesk.com/emails/606c3ec6156edee0890ac6e7)
- Blocks cannot simply be repeated in threading or treadling (doubled ends/long floats). — [Gist](https://gistyarn.com/blogs/how-to-weave/lace-weaving-part-three-huck-spot-bronson); an incidental thread is needed to separate repeats, so budget six ends per block. — [Gist](https://www.gistyarn.com/blogs/how-to-weave/how-to-name-draft-in-lace)
- Public-domain statement of the same idea for 4 shafts: odd threads on two shafts, even threads on two others, so plain cloth can be woven without re-threading. — [Watson, p. 82](https://archive.org/details/textiledesigncol00wats)

### Inferences (exact rules, tested)
- R1 pattern shaft p, 3 <= p <= N. Ground g(p) = 1 if p odd, 2 if p even. Half-unit of length n (3,5,7,9): `(n//2)x(g, p), g`; n=5: `g,p,g,p,g`. The PATTERN end is the inner one (positions 2,4); ground ends sit outside.
- R2 consecutive half-units (including across the repeat) must have opposite parity of p. Straight (3,4,..,N with N even), point, M-W, advancing (runs of 3, i.e. 3 4 5 / 4 5 6 / ...), and any walk with odd steps are legal. Two half-units per repeat minimum; repeat must contain an even number of half-units. Straight draft on odd N fails at the repeat (use point, or one incidental).
- R3 point threading: turning block once (3..N..4) has 2(N-2)-2 half-units, always even: always legal.
- R4 plain weave anywhere: any even run `1,2` before an odd half-unit and after an even half-unit (or `2,1` conversely); just keep 1-side/2-side alternation. Fill can also be added as a half-unit whose pattern shaft is never in a lace set.
- R4b to widen one block beyond a half-unit: (a) full-unit blocks, use shaft pair (3,4) alternating as often as wanted: (N-2)/2 blocks, any width; (b) incidental: `g,p,g,p,g,o` with o the other ground shaft, repeated (Swedish/huck hybrid; draft huck-6-incidental).
- R5 half-unit length may vary freely along the warp and weft (3,5,7 mixed): floats equal the crossing unit's length.

### Gaps
- Handwoven/van der Hoogt "Designing Huck Lace", Best of Weaver's Huck Lace, Muller's Handwoven Laces, and Neilson's Exaltation of Blocks are paid copyrighted works; not consulted.

## 2. Tie-up and lift rules

### Takeaway
Pattern lift = tabby XOR (set of blocks that make lace). One formula covers warp lace, weft lace, all-over lace, plain weave and any number of shafts.

### Cited Findings
- "Background is the default ... plain weave or tabby"; "Adding a shaft to a tabby sequence creates a warp float"; "Subtracting a shaft from a tabby sequence creates a weft float." Thousands of designs come from one threading by changing the tie-up. — [Rosalie Neilson, HWOTV Roving Feb 2022](https://hwotv.org/wp-content/uploads/2022/09/February-2022-Roving.pdf)
- The tie-up can give warp or weft floats in one block and plain in the other, or lace in both. — [Gist](https://www.gistyarn.com/blogs/how-to-weave/how-to-name-draft-in-lace)
- Four-shaft threading with two blocks gives sixteen two-block textures. — [Neilson](https://hwotv.org/wp-content/uploads/2022/09/February-2022-Roving.pdf)
- A warp float is a warp end kept raised for five picks; a weft float on the face is a warp float on the back (those ends kept down for five picks). — [flodesk](https://view.flodesk.com/emails/606c3ec6156edee0890ac6e7)
- An 8-shaft, 8-treadle pattern uses two tabbies plus six pattern treadles; treadled "1-B, 1-B, A, 2-A, 2-A, B": lace pick and opposite tabby alternate, with the other tabby closing the unit. — [Harvey/Heinrich alternate floor version](https://web.archive.org/web/20040831144049/http://fiberarts.org/weavers/Susan_Harvey/floor1.html)
- Turning the 4-shaft threading for plain weave needs coupling only, no re-threading. — [Watson p. 82](https://archive.org/details/textiledesigncol00wats)

### Inferences (exact rules, tested)
- Tabby A = 1 + all even pattern shafts. Tabby B = 2 + all odd pattern shafts.
- Weft half-unit j, length n, has an outer tabby and inner base tabby: type 0 outer B (treadle 2), inner base A; type 1 outer A (treadle 1), inner base B. Types alternate strictly, even number per repeat.
- R6 for weft half-unit j choose ANY set S_j of pattern shafts (blocks that are to be lace). Inner lift P_j = base XOR S_j. Weave `outer, P, outer, P, outer`.
- What each block does (n=5):

| warp half-unit | weft type | plain inner lift | lace change | result on face | on back |
|---|---|---|---|---|---|
| odd p (ground 1) | 0 (outer B, inner A) | 1 up, p down | ADD p | 2 inner ends float over 5 picks | 5-end weft floats |
| even p (ground 2) | 0 | p up, 2 down | REMOVE p | weft floats over 5 ends | 5-pick warp floats |
| odd p | 1 (outer A, inner B) | p up, 1 down | REMOVE p | weft floats over 5 ends | 5-pick warp floats |
| even p | 1 | 2 up, p down | ADD p | warp floats over 5 picks | 5-end weft floats |

- Per-block states inside full-unit blocks (o odd shaft, e even shaft): PLAIN add nothing to S; LACE (all-over: warp/weft floats in a checkerboard, true openwork) S contains {o,e} in both weft types; WARP spots S contains o in type 0, e in type 1; WEFT spots S contains e in type 0, o in type 1. All four states are independent per block and per weft half-unit.
- All-over lace on any threading = two pattern treadles: type 0 inner = 1 + all odds; type 1 inner = 2 + all evens.
- All-over warp face: both pattern inner lifts: type 0 = everything except 2 (1+all pattern); type 1 = 2+all pattern. All-over weft face: type 0 = 1 only; type 1 = 2 only.
- Two-shaft-lift huck: inner lift = outer/base ground shaft + ONE pattern shaft of the opposite parity (type 0: 1+odd q; type 1: 2+even q). Weft spots everywhere with a warp-float line. Structural idea seen in Harvey/Heinrich; drafts here are our own profiles.
- Generation from a profile: profile row -> S_j = set of shafts whose column is filled, where column = pattern shaft. To keep a row for two half-units just repeat S (two different treadles arise, one per type). Treadles needed = 2 + distinct (type, S) pairs; on a dobby no limit. For a point profile with each row index parity matching, rows 2+N-2 = N treadles.
- Any drawdown profile not of a "tie-up" form needs one shaft per distinct profile column.
- Worked 6 shafts: A=1+4+6, B=2+3+5. Type 0 S={3,4}: A xor = 1+3+6. Type 1 S={4,5}: B xor = 2+3+4. Type 0 S={5,6}: 1+4+5. Type 1 all four: 2+4+6.
- Worked 8 shafts: A=1+4+6+8, B=2+3+5+7. Type 0 S={8}: 1+4+6. Type 1 S={7,8}: 2+3+5+8. Type 0 S={6,7,8}: 1+4+7.
- Worked 12 shafts: A=1+4+6+8+10+12, B=2+3+5+7+9+11. Type 0 S={11,12}: 1+4+6+8+10+11. Type 1 S={3,12}: 2+5+7+9+11+12. Type 0 all ten: 1+3+5+7+9+11.

### Verification (1500 random profiles)
- Randomized test: m = 2..30 pattern shafts, n = 3,5,7,9, random legal threadings, random S sets, 1500 drafts. Every one: longest float on either face in either system <= n, every end and pick interlaces, strongly connected "over" graph (one cloth), no doubled ends or picks. Reason: ground ends with the outer tabbies always interlace plainly, and each float is bounded by the plain-weaving ground ends/outer picks of its neighbors.
- Negative test: two same-parity half-units adjacent (13131 15151) gives doubled ends and weft float 10. Two weft half-units of the same type do the same in warp. Use both as failing tests for the generator.
- Test method: cyclic run lengths over two repeats; cohesion = directed graph end->pick if end over pick, pick->end otherwise, must be strongly connected.

### Gaps
- None of the public sources prints the XOR rule as such; it is our restatement of Neilson's add/subtract rule, plus computed tests.

## 3. Constraints, sett, finishing

### Takeaway
Holes appear where warp-float cells meet weft-float cells, i.e. in areas at least 2 x 2 half-units of lace; isolated cells are only spots. Sett as for plain weave or slightly more open, beat square, wet-finish.

### Cited Findings
- Sett lace as for balanced plain weave; raise sett if it packs, open if too hard to beat; balanced looks best. — [Jane Stafford](https://help.janestaffordtextiles.com/article/359-sett-for-lace-weave); lace generally "a little more openly than a balanced tabby". — [Handwoven](https://handwovenmagazine.com/the-lure-of-lace/) (mild disagreement)
- Same yarn in warp and weft, ppi = epi, not too open; 36 epi/ppi for 20/2 cotton; avoid fulling wool. — [Handwoven](https://handwovenmagazine.com/lace-and-frustration/)
- 20/2 mercerized cotton 38 epi, 15-dent reed sleyed 2-3-2-3 with the core three ends of each half-unit in one dent; borders wider than 1/2 inch should be weighted separately because lace takes up differently; countermarch looms see 2-against-6 sheds; soaked 20 minutes, swished vigorously, rinsed and pressed till dry. — [Harvey](https://fiberarts.org/weavers/Susan_Harvey/index.html)
- Contrast: Watson's denting: last end of one group with first of next in one dent, center three in one dent, to stop ends bunching in fives. Same 2-3-2-3 rule, stated in 1921. — [Watson p. 82](https://archive.org/details/textiledesigncol00wats)
- Picks 1,3,5 of a half-unit take up most, 2 and 4 least; press, do not beat; about 16 ppi for an 8/2 cotton class towel. — [Neilson](https://hwotv.org/wp-content/uploads/2022/09/February-2022-Roving.pdf); 8/2 yarn stated at [ANWG](https://anwgconference.org/archive/2023//color-and-design-in-huck-lace/)
- Huck errors appear only after washing and pressing. — [Handwoven](https://handwovenmagazine.com/the-lure-of-lace/)
- Skeleton tie-ups for huck on countermarch must move every shaft: one treadle group for 1-2, another for the pattern shafts. — [Handwoven](https://handwovenmagazine.com/skeleton-tie-ups-and-countermarch-looms)

### Inferences
- Float limits for tests: max float = n of the crossing half-unit (5 normally, both faces), 1 side only for spot weaves.
- A lone lace cell is one # (2 floats, 3 in the other direction); a line one block wide reads as spots. Make profile lines 2+ cells wide for openwork.
- Edges: begin and end the cloth with at least 2-4 ends of `1,2` and picks of A,B; ground ends bound all floats, so no floating selvage needed.
- Layers: single layer; no thread has more than one float over it inside a cell; both faces carry floats (warp on one, weft on other) in each lace cell.

### Gaps
- No quantitative public data on hole size vs. sett.

## 4. Turned, colored, plain-striped and networked huck

### Cited Findings
- Color-and-weave huck: pale and dark alternate in warp and weft in the plain areas, three darker ends added in the huck stripes; two shuttles. — [Handwoven](https://handwovenmagazine.com/huck-lace-meets-color-and-weave/) (idea only)
- Towels with three lace sections in different colors separated by plain stripes. — [Neilson](https://hwotv.org/wp-content/uploads/2022/09/February-2022-Roving.pdf) (idea only)
- Networked huck: 3-thread initial of 6 ends, `1, O, 1, 2, E, 2`, where O is any odd and E any even pattern shaft; tie-up must be huck-compatible; treadled as drawn in; block substitution also works. — [Tien Chiu](https://tienchiu.com/2009/01/doodling-with-network-drafted-huck-lace/), [second post](https://tienchiu.com/2009/01/more-doodling-with-network-drafted-huck-lace/)
- 3-end huck on 8 shafts (reduced from 16): curve = vertical lace areas joined by diagonal ones. — [flodesk](https://view.flodesk.com/emails/6079ad8c1717a7cf890ea038)

### Inferences
- Network rule: take any design line value v (0..m-1) at half-unit k, round to the nearest v with v mod 2 = k mod 2. That is the parity network. Drafts huck-16-network and -5 do this.
- Turned huck: new threading = old treadling; new treadle t raises every new shaft (old treadle) that did NOT raise old shaft t; new treadling = old threading. Profile turns 90 degrees, warp and weft floats exchange. It is again a legal huck draft.
- Color variants (color orders over any draft above; do not change the weave): (a) pattern ends colored: warp order per half-unit `1,2,1,2,1`, weft all color 1: colored warp-spot dots; (b) alternating `1,2` through both warp and weft: log-cabin/color-and-weave in plain areas, lace in two colors. Half-unit length is odd, so in strictly alternating order odd units have color 2 on pattern ends and even units have color 1 there; (c) color per half-unit `5x1, 5x2` (blocks); (d) weft in contrast on inner picks only: 3/5 light, inner picks dark: two shuttles, weft-float spots in color.
- Profiles offered below: straight, point, diamonds, nested, trellis, cross, heart, butterfly, snowflake, tree, star, rings, medallion, checker, M-W, advancing, networked, undulating sizes.

### Gaps
- No open published draft of turned huck or color huck was found; those drafts are DERIVED.

## 5. Openly published and public-domain drafts

### Takeaway
Reliable open source for exact multi-shaft huck: Watson 1921 (PD). Most web drafts belong to named designers and were not transcribed.

### Cited Findings
- Watson, Textile Design and Colour (1921 printing, first 1912): Fig. 85 A-L, p. 82; PD by date in the US. — [archive.org](https://archive.org/details/textiledesigncol00wats)
- Nisbet, Grammar of Textile Design (1906), Figs. 245-251, pp. 90-93: huck-a-back 10x10 (equivalent to Watson B), bulky Fig. 246-249 (12x12 with 11-float, described as four planes "without any interlacement whatever": expected to fail a cohesion/quality test), and Fig. 250 (24 x 12 text, plate). Not transcribed. — [archive.org](https://archive.org/details/grammaroftextile00nisb)
- Harvey/Heinrich 8-shaft diamonds: freely posted on FiberArts.org, author credited, NO open license: not transcribed. Its .wif threading is inconsistent with the page's threading guide (WIF has 1,2,3,2,1,6,5,4,...; guide has 13131 etc.), so the WIF must not be imported as is. — [page](https://fiberarts.org/weavers/Susan_Harvey/index.html)
- Arizona archive: PD scan collection; compilation reuse restricted though individual patterns free. — [index](https://www2.cs.arizona.edu/patterns/weaving/webdocs.html). No huck lace title found there.
- Tien Chiu six-shaft shawl uses a Muller draft (copyright); newsletter WIFs (flodesk) are twill-type, not huck. Not transcribed. — [Tien Chiu](https://tienchiu.com/2009/08/six-shaft-huck-lace-shawl/)
- Watson's Fig. 85 I "produces the same effect on both sides"; J shows "both warp and weft floats on each side"; K "honeycomb-huckaback"; L "Grecian"; A "Devon". — [Watson p. 82](https://archive.org/details/textiledesigncol00wats)

### VERBATIM drafts
#### watson-85A: Devon (6-pick) huck
- Status: VERBATIM (Watson 1921 Fig. 85, read from the point-paper; black = warp up; public domain)
- Shafts 4, treadles 4, repeat 10 x 6
- threading: `2x(1, 3), 1, 2x(4, 2), 4`
- tieup: `3+4, 1+2+3, 1+2, 2+3+4`
- treadling: `1, 2, 1, 3, 4, 3`
- Check: longest warp float up/down 3/1, weft over/under 1/5; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

#### watson-85B: Standard 10x10 huckaback
- Status: VERBATIM (Watson 1921 Fig. 85, read from the point-paper; black = warp up; public domain)
- Shafts 4, treadles 4, repeat 10 x 10
- threading: `2x(1, 3), 1, 2x(4, 2), 4`
- tieup: `3+4, 1+2+3, 1+2, 2+3+4`
- treadling: `2x(1, 2), 1, 2x(3, 4), 3`
- Check: longest warp float up/down 5/1, weft over/under 1/5; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

#### watson-85G: Four-float modification 10x6
- Status: VERBATIM (Watson 1921 Fig. 85, read from the point-paper; black = warp up; public domain)
- Shafts 6, treadles 6, repeat 10 x 6
- threading: `1, 2, 3, 2, 3, 4, 5, 6, 5, 6`
- tieup: `2+4+5+6, 1+2+3+5, 2+4+6, 1+3+5+6, 2+3+4+6, 1+3+5`
- treadling: `1-6`
- Check: longest warp float up/down 3/1, weft over/under 1/5; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

#### watson-85H: 8x8 variation (three shafts)
- Status: VERBATIM (Watson 1921 Fig. 85, read from the point-paper; black = warp up; public domain)
- Shafts 3, treadles 3, repeat 8 x 8
- threading: `2x(1, 2), 2x(1, 3)`
- tieup: `2+3, 1+2, 1+3`
- treadling: `2x(1, 2), 2x(1, 3)`
- Check: longest warp float up/down 5/1, weft over/under 1/5; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

#### watson-85I: 10x8, same both sides
- Status: VERBATIM (Watson 1921 Fig. 85, read from the point-paper; black = warp up; public domain)
- Shafts 4, treadles 3, repeat 10 x 8
- threading: `2x(1, 2), 1, 2x(3, 4), 3`
- tieup: `2+3, 1+2+4, 1`
- treadling: `2x(1, 2), 2x(1, 3)`
- Check: longest warp float up/down 5/5, weft over/under 5/5; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

#### watson-85J: 8x8, warp and weft floats both sides
- Status: VERBATIM (Watson 1921 Fig. 85, read from the point-paper; black = warp up; public domain)
- Shafts 5, treadles 5, repeat 8 x 8
- threading: `1, 2, 3, 2, 1, 4, 5, 4`
- tieup: `2+4, 1+2+3, 2+5, 1+4+5, 3+4`
- treadling: `1, 2, 3, 2, 1, 4, 5, 4`
- Check: longest warp float up/down 5/3, weft over/under 3/5; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

#### watson-85K: Honeycomb-huckaback 18x18
- Status: VERBATIM (Watson 1921 Fig. 85, read from the point-paper; black = warp up; public domain)
- Shafts 4, treadles 4, repeat 18 x 18
- threading: `4x(1, 3), 1, 4x(4, 2), 4`
- tieup: `3+4, 1+2+3, 1+2, 2+3+4`
- treadling: `4x(1, 2), 1, 4x(3, 4), 3`
- Check: longest warp float up/down 9/1, weft over/under 1/9; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

#### watson-85L: Grecian 16x16
- Status: VERBATIM (Watson 1921 Fig. 85, read from the point-paper; black = warp up; public domain)
- Shafts 6, treadles 6, repeat 16 x 16
- threading: `1, 3x(2, 3), 4, 1, 3x(5, 6), 4`
- tieup: `2+4+5, 1+2+3+6, 2+4, 1+3+6, 1+6, 2+4+5+6`
- treadling: `1, 3x(2, 3), 4, 1, 3x(5, 6), 4`
- Check: longest warp float up/down 7/7, weft over/under 7/7; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

### DERIVED drafts
#### huck-turned-4: Turned 4-shaft huck spot (weft floats to warp floats)
- Status: DERIVED (from rules R1-R6; generic structure, our own profile)
- Shafts 4, treadles 4, repeat 10 x 10
- threading: `2x(2, 4), 2, 2x(1, 3), 1`
- tieup: `2+3, 1+4, 1+3+4, 2+3+4`
- treadling: `2x(1, 3), 1, 2x(2, 4), 2`
- Check: longest warp float up/down 5/1, weft over/under 1/5; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

#### huck-6-incidental: Same compacted to five shafts: 3 blocks + incidental
- Status: DERIVED (from rules R1-R6; generic structure, our own profile)
- Shafts 5, treadles 5, repeat 54 x 54
- threading: `3x(2x(1, 3), 1, 2), 3x(2x(1, 4), 1, 2), 3x(2x(1, 5), 1, 2)`
- tieup: `1, 2+3+4+5, 1+3, 1+4, 1+5`
- treadling: `3x(2x(2, 3), 2, 1), 3x(2x(2, 4), 2, 1), 3x(2x(2, 5), 2, 1)`
- Note: Swedish-lace type (warp floats)
- Check: longest warp float up/down 5/1, weft over/under 1/5; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

#### huck-5-point: Five-shaft lace point (three pattern shafts)
- Status: DERIVED (from rules R1-R6; generic structure, our own profile)
- Shafts 5, treadles 6, repeat 20 x 30
- threading: `2x(1, 3), 1, 2x(2, 4), 2, 2x(1, 5), 1, 2x(2, 4), 2`
- tieup: `1+4, 2+3+5, 1+4+5, 2+3+4, 1+3+5, 2+4`
- treadling: `2x(2, 3), 2, 2x(1, 4), 1, 2x(2, 5), 2, 2x(1, 6), 1, 2x(2, 5), 2, 2x(1, 4), 1`
- Profile, one string per treadling half-unit row listed (pattern shaft 3 at left, first-woven row first; symmetric designs list half): `..# / .## / ### / ###`
- Note: smallest point set: 3,4,5,4
- Check: longest warp float up/down 5/5, weft over/under 5/5; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

#### huck-6-diagonal: Six-shaft diagonal lace
- Status: DERIVED (from rules R1-R6; generic structure, our own profile)
- Shafts 6, treadles 6, repeat 20 x 20
- threading: `2x(1, 3), 1, 2x(2, 4), 2, 2x(1, 5), 1, 2x(2, 6), 2`
- tieup: `1+4+6, 2+3+5, 1+3+6, 2+3+4, 1+4+5, 2+5+6`
- treadling: `2x(2, 3), 2, 2x(1, 4), 1, 2x(2, 5), 2, 2x(1, 6), 1`
- Profile, one string per treadling half-unit row listed (pattern shaft 3 at left, first-woven row first; symmetric designs list half): `##.. / .##. / ..## / #..#`
- Note: 2-block-wide stripe steps one block per unit
- Check: longest warp float up/down 5/5, weft over/under 5/5; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

#### huck-6-diamond: Six-shaft point diamond
- Status: DERIVED (from rules R1-R6; generic structure, our own profile)
- Shafts 6, treadles 6, repeat 30 x 30
- threading: `2x(1, 3), 1, 2x(2, 4), 2, 2x(1, 5), 1, 2x(2, 6), 2, 2x(1, 5), 1, 2x(2, 4), 2`
- tieup: `1+4+6, 2+3+5, 1+4, 2+3+6, 1+5, 2+4+6`
- treadling: `2x(2, 3), 2, 2x(1, 4), 1, 2x(2, 5), 2, 2x(1, 6), 1, 2x(2, 5), 2, 2x(1, 4), 1`
- Profile, one string per treadling half-unit row listed (pattern shaft 3 at left, first-woven row first; symmetric designs list half): `...# / ..## / .### / ####`
- Note: solid lace diamond, growing
- Check: longest warp float up/down 5/5, weft over/under 5/5; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

#### huck-6-rings: Six-shaft open diamond (trellis)
- Status: DERIVED (from rules R1-R6; generic structure, our own profile)
- Shafts 6, treadles 6, repeat 30 x 30
- threading: `2x(1, 3), 1, 2x(2, 4), 2, 2x(1, 5), 1, 2x(2, 6), 2, 2x(1, 5), 1, 2x(2, 4), 2`
- tieup: `1+4+6, 2+3+5, 1+3+6, 2+3+4, 1+4+5, 2+3+5+6`
- treadling: `2x(2, 3), 2, 2x(1, 4), 1, 2x(2, 5), 2, 2x(1, 6), 1, 2x(2, 5), 2, 2x(1, 4), 1`
- Profile, one string per treadling half-unit row listed (pattern shaft 3 at left, first-woven row first; symmetric designs list half): `##.. / .##. / ..## / ...#`
- Note: 2-wide diagonal line, point = trellis
- Check: longest warp float up/down 5/5, weft over/under 5/5; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

#### huck-6-checker: Six-shaft lace/plain checkerboard
- Status: DERIVED (from rules R1-R6; generic structure, our own profile)
- Shafts 6, treadles 6, repeat 40 x 40
- threading: `2x(1, 3), 1, 2x(2, 4), 2, 2x(1, 3), 1, 2x(2, 4), 2, 2x(1, 5), 1, 2x(2, 6), 2, 2x(1, 5), 1, 2x(2, 6), 2`
- tieup: `1+4+6, 2+3+5, 1+3+6, 2+4+5, 1+4+5, 2+3+6`
- treadling: `2x(2, 3), 2, 2x(1, 4), 1, 2x(2, 3), 2, 2x(1, 4), 1, 2x(2, 5), 2, 2x(1, 6), 1, 2x(2, 5), 2, 2x(1, 6), 1`
- Profile, one string per treadling half-unit row listed (pattern shaft 3 at left, first-woven row first; symmetric designs list half): `##.. / ..##`
- Note: two 4-half-unit blocks; each row woven 4 times
- Check: longest warp float up/down 5/5, weft over/under 5/5; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

#### huck-6-inlay: Six-shaft lace with plain-weave diamonds
- Status: DERIVED (from rules R1-R6; generic structure, our own profile)
- Shafts 6, treadles 6, repeat 30 x 30
- threading: `2x(1, 3), 1, 2x(2, 4), 2, 2x(1, 5), 1, 2x(2, 6), 2, 2x(1, 5), 1, 2x(2, 4), 2`
- tieup: `1+4+6, 2+3+5, 1+3+5, 2+4, 1+3+6, 2+5`
- treadling: `2x(2, 3), 2, 2x(1, 4), 1, 2x(2, 5), 2, 2x(1, 6), 1, 2x(2, 5), 2, 2x(1, 4), 1`
- Profile, one string per treadling half-unit row listed (pattern shaft 3 at left, first-woven row first; symmetric designs list half): `#### / ###. / ##.. / #...`
- Note: inverse diamond: plain diamonds in all-over lace
- Check: longest warp float up/down 5/5, weft over/under 5/5; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

#### huck-6-crosses: Six-shaft crosses
- Status: DERIVED (from rules R1-R6; generic structure, our own profile)
- Shafts 6, treadles 6, repeat 30 x 30
- threading: `2x(1, 3), 1, 2x(2, 4), 2, 2x(1, 5), 1, 2x(2, 6), 2, 2x(1, 5), 1, 2x(2, 4), 2`
- tieup: `1+4+6, 2+3+5, 1+4+5, 2+3+6, 1+3+5, 2+4+6`
- treadling: `2x(2, 3), 2, 2x(1, 4), 1, 2x(2, 5), 2, 2x(1, 6), 1, 2x(2, 5), 2, 2x(1, 4), 1`
- Profile, one string per treadling half-unit row listed (pattern shaft 3 at left, first-woven row first; symmetric designs list half): `..## / ..## / #### / ####`
- Note: Greek cross on point threading
- Check: longest warp float up/down 5/5, weft over/under 5/5; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

#### huck-6-warp-weft: Six-shaft warp-float block against weft-float block
- Status: DERIVED (from rules R1-R6; generic structure, our own profile)
- Shafts 6, treadles 6, repeat 40 x 40
- threading: `2x(1, 3), 1, 2x(2, 4), 2, 2x(1, 3), 1, 2x(2, 4), 2, 2x(1, 5), 1, 2x(2, 6), 2, 2x(1, 5), 1, 2x(2, 6), 2`
- tieup: `1+4+6, 2+3+5, 1+3+4, 2+3+4, 1+5+6, 2+5+6`
- treadling: `2x(2, 3), 2, 2x(1, 4), 1, 2x(2, 3), 2, 2x(1, 4), 1, 2x(2, 5), 2, 2x(1, 6), 1, 2x(2, 5), 2, 2x(1, 6), 1`
- Note: texture checker, W face vs F face
- Check: longest warp float up/down 5/5, weft over/under 5/5; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

#### huck-6-four-textures: Four textures on two full-unit blocks
- Status: DERIVED (from rules R1-R6; generic structure, our own profile)
- Shafts 6, treadles 10, repeat 40 x 80
- threading: `2x(1, 3), 1, 2x(2, 4), 2, 2x(1, 3), 1, 2x(2, 4), 2, 2x(1, 5), 1, 2x(2, 6), 2, 2x(1, 5), 1, 2x(2, 6), 2`
- tieup: `1+4+6, 2+3+5, 1+3+6, 2+4+5, 1+3+4, 2+3+4, 1+4+5, 2+3+6, 1+5+6, 2+5+6`
- treadling: `2x(2, 3), 2, 2x(1, 4), 1, 2x(2, 3), 2, 2x(1, 4), 1, 2x(2, 5), 2, 2x(1, 6), 1, 2x(2, 5), 2, 2x(1, 6), 1, 2x(2, 7), 2, 2x(1, 8), 1, 2x(2, 7), 2, 2x(1, 8), 1, 2x(2, 9), 2, 2x(1, 10), 1, 2x(2, 9), 2, 2x(1, 10), 1`
- Note: lace/plain, warp/weft, plain/lace, weft/warp
- Check: longest warp float up/down 5/5, weft over/under 5/5; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

#### huck-6-two-shaft-lift: Two shafts per pattern lift, 6 shafts
- Status: DERIVED (from rules R1-R6; generic structure, our own profile)
- Shafts 6, treadles 6, repeat 30 x 30
- threading: `2x(1, 3), 1, 2x(2, 4), 2, 2x(1, 5), 1, 2x(2, 6), 2, 2x(1, 5), 1, 2x(2, 4), 2`
- tieup: `1+4+6, 2+3+5, 1+3, 2+4, 1+5, 2+6`
- treadling: `2x(2, 3), 2, 2x(1, 4), 1, 2x(2, 5), 2, 2x(1, 6), 1, 2x(2, 5), 2, 2x(1, 4), 1`
- Note: pattern lift = ground shaft + one pattern shaft
- Check: longest warp float up/down 5/5, weft over/under 5/5; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

#### huck-8-diamond: Eight-shaft solid lace diamond
- Status: DERIVED (from rules R1-R6; generic structure, our own profile)
- Shafts 8, treadles 8, repeat 50 x 50
- threading: `2x(1, 3), 1, 2x(2, 4), 2, 2x(1, 5), 1, 2x(2, 6), 2, 2x(1, 7), 1, 2x(2, 8), 2, 2x(1, 7), 1, 2x(2, 6), 2, 2x(1, 5), 1, 2x(2, 4), 2`
- tieup: `1+4+6+8, 2+3+5+7, 1+4+6, 2+3+5+8, 1+4+7, 2+3+6+8, 1+5+7, 2+4+6+8`
- treadling: `2x(2, 3), 2, 2x(1, 4), 1, 2x(2, 5), 2, 2x(1, 6), 1, 2x(2, 7), 2, 2x(1, 8), 1, 2x(2, 7), 2, 2x(1, 6), 1, 2x(2, 5), 2, 2x(1, 4), 1`
- Profile, one string per treadling half-unit row listed (pattern shaft 3 at left, first-woven row first; symmetric designs list half): `.....# / ....## / ...### / ..#### / .##### / ######`
- Check: longest warp float up/down 5/5, weft over/under 5/5; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

#### huck-8-concentric: Concentric diamonds
- Status: DERIVED (from rules R1-R6; generic structure, our own profile)
- Shafts 8, treadles 6, repeat 50 x 30
- threading: `2x(1, 3), 1, 2x(2, 4), 2, 2x(1, 5), 1, 2x(2, 6), 2, 2x(1, 7), 1, 2x(2, 8), 2, 2x(1, 7), 1, 2x(2, 6), 2, 2x(1, 5), 1, 2x(2, 4), 2`
- tieup: `1+4+6+8, 2+3+5+7, 1+3+4+7+8, 2+3+6+7, 1+5+6, 2+4+5+8`
- treadling: `2x(2, 3), 2, 2x(1, 4), 1, 2x(2, 5), 2, 2x(1, 6), 1, 2x(2, 5), 2, 2x(1, 4), 1`
- Profile, one string per treadling half-unit row listed (pattern shaft 3 at left, first-woven row first; symmetric designs list half): `#..##. / ..##.. / .##..# / ##..##`
- Check: longest warp float up/down 5/5, weft over/under 5/5; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

#### huck-8-trellis: Trellis
- Status: DERIVED (from rules R1-R6; generic structure, our own profile)
- Shafts 8, treadles 8, repeat 50 x 50
- threading: `2x(1, 3), 1, 2x(2, 4), 2, 2x(1, 5), 1, 2x(2, 6), 2, 2x(1, 7), 1, 2x(2, 8), 2, 2x(1, 7), 1, 2x(2, 6), 2, 2x(1, 5), 1, 2x(2, 4), 2`
- tieup: `1+4+6+8, 2+3+5+7, 1+3+6+8, 2+3+4+7, 1+4+5+8, 2+3+5+6, 1+4+6+7, 2+3+5+7+8`
- treadling: `2x(2, 3), 2, 2x(1, 4), 1, 2x(2, 5), 2, 2x(1, 6), 1, 2x(2, 7), 2, 2x(1, 8), 1, 2x(2, 7), 2, 2x(1, 6), 1, 2x(2, 5), 2, 2x(1, 4), 1`
- Profile, one string per treadling half-unit row listed (pattern shaft 3 at left, first-woven row first; symmetric designs list half): `##.... / .##... / ..##.. / ...##. / ....## / .....#`
- Check: longest warp float up/down 5/5, weft over/under 5/5; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

#### huck-8-heart: Heart
- Status: DERIVED (from rules R1-R6; generic structure, our own profile)
- Shafts 8, treadles 11, repeat 50 x 50
- threading: `2x(1, 3), 1, 2x(2, 4), 2, 2x(1, 5), 1, 2x(2, 6), 2, 2x(1, 7), 1, 2x(2, 8), 2, 2x(1, 7), 1, 2x(2, 6), 2, 2x(1, 5), 1, 2x(2, 4), 2`
- tieup: `1+4+6+8, 2+3+5+7, 1+4+6, 2+3+5+8, 1+4+7, 2+3+6+8, 1+5+7, 2+4+6+8, 1+3+5+7, 2+3+4+6, 1+4+5+8`
- treadling: `2x(2, 3), 2, 2x(1, 4), 1, 2x(2, 5), 2, 2x(1, 6), 1, 2x(2, 7), 2, 2x(1, 8), 1, 2x(2, 9), 2, 2x(1, 10), 1, 2x(2, 11), 2, 2x(1, 2), 1`
- Profile, one string per treadling half-unit row listed (pattern shaft 3 at left, first-woven row first; symmetric designs list half): `.....# / ....## / ...### / ..#### / .##### / ###### / ###### / .####. / ..##.. / ......`
- Note: mirror False; heart upright if woven bottom up
- Check: longest warp float up/down 5/5, weft over/under 5/5; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

#### huck-8-butterfly: Butterfly
- Status: DERIVED (from rules R1-R6; generic structure, our own profile)
- Shafts 8, treadles 11, repeat 50 x 60
- threading: `2x(1, 3), 1, 2x(2, 4), 2, 2x(1, 5), 1, 2x(2, 6), 2, 2x(1, 7), 1, 2x(2, 8), 2, 2x(1, 7), 1, 2x(2, 6), 2, 2x(1, 5), 1, 2x(2, 4), 2`
- tieup: `1+4+6+8, 2+3+5+7, 1+3+6, 2+4+7+8, 1+3+5, 2+3+4+6+8, 1+4+5+7, 1+3+5+7, 2+4+6+8, 2+4+7, 1+3+6+8`
- treadling: `2x(2, 3), 2, 2x(1, 4), 1, 2x(2, 5), 2, 2x(1, 6), 1, 2x(2, 7), 2, 2x(1, 6), 1, 2x(2, 8), 2, 2x(1, 9), 1, 2x(2, 5), 2, 2x(1, 10), 1, 2x(2, 11), 2, 2x(1, 2), 1`
- Profile, one string per treadling half-unit row listed (pattern shaft 3 at left, first-woven row first; symmetric designs list half): `##...# / ###..# / ####.# / .##### / ..#### / .##### / ###### / ###### / ####.# / ###... / ##.... / ......`
- Note: body on shaft 8
- Check: longest warp float up/down 5/5, weft over/under 5/5; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

#### huck-8-snowflake: Snowflake
- Status: DERIVED (from rules R1-R6; generic structure, our own profile)
- Shafts 8, treadles 8, repeat 50 x 50
- threading: `2x(1, 3), 1, 2x(2, 4), 2, 2x(1, 5), 1, 2x(2, 6), 2, 2x(1, 7), 1, 2x(2, 8), 2, 2x(1, 7), 1, 2x(2, 6), 2, 2x(1, 5), 1, 2x(2, 4), 2`
- tieup: `1+4+6+8, 2+3+5+7, 1+4+6, 2+3+5+6+7+8, 1+4+6+7, 2+3+4+5+7+8, 1+4+5+6, 2+4+6+8`
- treadling: `2x(2, 3), 2, 2x(1, 4), 1, 2x(2, 5), 2, 2x(1, 6), 1, 2x(2, 7), 2, 2x(1, 8), 1, 2x(2, 7), 2, 2x(1, 6), 1, 2x(2, 5), 2, 2x(1, 4), 1`
- Profile, one string per treadling half-unit row listed (pattern shaft 3 at left, first-woven row first; symmetric designs list half): `.....# / ...#.# / ....## / .#...# / ..#..# / ######`
- Note: point both ways
- Check: longest warp float up/down 5/5, weft over/under 5/5; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

#### huck-8-cross: Cross and corners
- Status: DERIVED (from rules R1-R6; generic structure, our own profile)
- Shafts 8, treadles 8, repeat 50 x 60
- threading: `2x(1, 3), 1, 2x(2, 4), 2, 2x(1, 5), 1, 2x(2, 6), 2, 2x(1, 7), 1, 2x(2, 8), 2, 2x(1, 7), 1, 2x(2, 6), 2, 2x(1, 5), 1, 2x(2, 4), 2`
- tieup: `1+4+6+8, 2+3+5+7, 1+3+6+8, 2+4+5+7, 2+3+5+8, 1+4+6+7, 2+3+6+8, 1+4+5+7`
- treadling: `2x(2, 3), 2, 2x(1, 4), 1, 2x(2, 1), 2, 2x(1, 5), 1, 2x(2, 6), 2, 2x(1, 7), 1, 2x(2, 8), 2, 2x(1, 7), 1, 2x(2, 6), 2, 2x(1, 5), 1, 2x(2, 1), 2, 2x(1, 4), 1`
- Profile, one string per treadling half-unit row listed (pattern shaft 3 at left, first-woven row first; symmetric designs list half): `##.... / ##.... / ...... / ....## / ....## / ..#### / ..####`
- Check: longest warp float up/down 5/5, weft over/under 5/5; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

#### huck-8-checker3: Three-block checker
- Status: DERIVED (from rules R1-R6; generic structure, our own profile)
- Shafts 8, treadles 6, repeat 60 x 40
- threading: `2x(1, 3), 1, 2x(2, 4), 2, 2x(1, 3), 1, 2x(2, 4), 2, 2x(1, 5), 1, 2x(2, 6), 2, 2x(1, 5), 1, 2x(2, 6), 2, 2x(1, 7), 1, 2x(2, 8), 2, 2x(1, 7), 1, 2x(2, 8), 2`
- tieup: `1+4+6+8, 2+3+5+7, 1+3+6+7, 2+4+5+8, 1+4+5+8, 2+3+6+7`
- treadling: `2x(2, 3), 2, 2x(1, 4), 1, 2x(2, 3), 2, 2x(1, 4), 1, 2x(2, 5), 2, 2x(1, 6), 1, 2x(2, 5), 2, 2x(1, 6), 1`
- Profile, one string per treadling half-unit row listed (pattern shaft 3 at left, first-woven row first; symmetric designs list half): `##..## / ..##..`
- Note: 3 full-unit blocks
- Check: longest warp float up/down 5/5, weft over/under 5/5; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

#### huck-8-advancing: Advancing threading
- Status: DERIVED (from rules R1-R6; generic structure, our own profile)
- Shafts 8, treadles 8, repeat 90 x 90
- threading: `2x(1, 3), 1, 2x(2, 4), 2, 2x(1, 5), 1, 2x(2, 4), 2, 2x(1, 5), 1, 2x(2, 6), 2, 2x(1, 5), 1, 2x(2, 6), 2, 2x(1, 7), 1, 2x(2, 6), 2, 2x(1, 7), 1, 2x(2, 8), 2, 2x(1, 7), 1, 2x(2, 8), 2, 2x(1, 3), 1, 2x(2, 8), 2, 2x(1, 3), 1, 2x(2, 4), 2`
- tieup: `1+4+6+8, 2+3+5+7, 1+3+6+8, 2+3+4+7, 1+4+5+8, 2+3+5+6, 1+4+6+7, 2+5+7+8`
- treadling: `2x(2, 3), 2, 2x(1, 4), 1, 2x(2, 5), 2, 2x(1, 4), 1, 2x(2, 5), 2, 2x(1, 6), 1, 2x(2, 5), 2, 2x(1, 6), 1, 2x(2, 7), 2, 2x(1, 6), 1, 2x(2, 7), 2, 2x(1, 8), 1, 2x(2, 7), 2, 2x(1, 8), 1, 2x(2, 3), 2, 2x(1, 8), 1, 2x(2, 3), 2, 2x(1, 4), 1`
- Note: runs of 3 advancing by one; treadled as drawn with 2 of 6 blocks
- Check: longest warp float up/down 5/5, weft over/under 5/5; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

#### huck-8-three-block: Three full-unit blocks, three textures
- Status: DERIVED (from rules R1-R6; generic structure, our own profile)
- Shafts 8, treadles 8, repeat 60 x 30
- threading: `2x(1, 3), 1, 2x(2, 4), 2, 2x(1, 3), 1, 2x(2, 4), 2, 2x(1, 5), 1, 2x(2, 6), 2, 2x(1, 5), 1, 2x(2, 6), 2, 2x(1, 7), 1, 2x(2, 8), 2, 2x(1, 7), 1, 2x(2, 8), 2`
- tieup: `1+4+6+8, 2+3+5+7, 1+3+5+6, 2+4+5+6, 1+5+7+8, 2+6+7+8, 1+3+4+7, 2+3+4+8`
- treadling: `2x(2, 3), 2, 2x(1, 4), 1, 2x(2, 5), 2, 2x(1, 6), 1, 2x(2, 7), 2, 2x(1, 8), 1`
- Note: lace, warp, weft textures rotating
- Check: longest warp float up/down 5/5, weft over/under 5/5; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

#### huck-8-mw: M and W zigzag
- Status: DERIVED (from rules R1-R6; generic structure, our own profile)
- Shafts 8, treadles 8, repeat 80 x 30
- threading: `2x(1, 3), 1, 2x(2, 4), 2, 2x(1, 5), 1, 2x(2, 6), 2, 2x(1, 7), 1, 2x(2, 8), 2, 2x(1, 7), 1, 2x(2, 6), 2, 2x(1, 5), 1, 2x(2, 6), 2, 2x(1, 7), 1, 2x(2, 8), 2, 2x(1, 7), 1, 2x(2, 6), 2, 2x(1, 5), 1, 2x(2, 4), 2`
- tieup: `1+4+6+8, 2+3+5+7, 1+3+6+8, 2+3+4+7, 1+4+5+8, 2+3+5+6, 1+4+6+7, 2+5+7+8`
- treadling: `2x(2, 3), 2, 2x(1, 4), 1, 2x(2, 5), 2, 2x(1, 6), 1, 2x(2, 7), 2, 2x(1, 8), 1`
- Profile, one string per treadling half-unit row listed (pattern shaft 3 at left, first-woven row first; symmetric designs list half): `##.... / .##... / ..##.. / ...##. / ....## / #....#`
- Note: M-W point threading, straight treadling gives chevron
- Check: longest warp float up/down 5/5, weft over/under 5/5; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

#### huck-8-medallion: Medallion
- Status: DERIVED (from rules R1-R6; generic structure, our own profile)
- Shafts 8, treadles 8, repeat 50 x 50
- threading: `2x(1, 3), 1, 2x(2, 4), 2, 2x(1, 5), 1, 2x(2, 6), 2, 2x(1, 7), 1, 2x(2, 8), 2, 2x(1, 7), 1, 2x(2, 6), 2, 2x(1, 5), 1, 2x(2, 4), 2`
- tieup: `1+4+6+8, 2+3+5+7, 1+3+4+6+8, 2+3+4+5+8, 1+4+5+7, 2+3+6+8, 1+5+6, 2+3+4+7+8`
- treadling: `2x(2, 3), 2, 2x(1, 4), 1, 2x(2, 5), 2, 2x(1, 6), 1, 2x(2, 7), 2, 2x(1, 8), 1, 2x(2, 7), 2, 2x(1, 6), 1, 2x(2, 5), 2, 2x(1, 4), 1`
- Profile, one string per treadling half-unit row listed (pattern shaft 3 at left, first-woven row first; symmetric designs list half): `#..... / .#..## / ..#### / ..#### / .##..# / .##..#`
- Check: longest warp float up/down 5/5, weft over/under 5/5; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

#### huck-8-diag3: Wide diagonal
- Status: DERIVED (from rules R1-R6; generic structure, our own profile)
- Shafts 8, treadles 8, repeat 30 x 30
- threading: `2x(1, 3), 1, 2x(2, 4), 2, 2x(1, 5), 1, 2x(2, 6), 2, 2x(1, 7), 1, 2x(2, 8), 2`
- tieup: `1+4+6+8, 2+3+5+7, 1+3+5+6+8, 2+3+4+6+7, 1+4+5+7+8, 2+3+5+6+8, 1+3+4+6+7, 2+4+5+7+8`
- treadling: `2x(2, 3), 2, 2x(1, 4), 1, 2x(2, 5), 2, 2x(1, 6), 1, 2x(2, 7), 2, 2x(1, 8), 1`
- Profile, one string per treadling half-unit row listed (pattern shaft 3 at left, first-woven row first; symmetric designs list half): `###... / .###.. / ..###. / ...### / #...## / ##...#`
- Check: longest warp float up/down 5/5, weft over/under 5/5; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

#### huck-8-tree: Tree
- Status: DERIVED (from rules R1-R6; generic structure, our own profile)
- Shafts 8, treadles 8, repeat 50 x 60
- threading: `2x(1, 3), 1, 2x(2, 4), 2, 2x(1, 5), 1, 2x(2, 6), 2, 2x(1, 7), 1, 2x(2, 8), 2, 2x(1, 7), 1, 2x(2, 6), 2, 2x(1, 5), 1, 2x(2, 4), 2`
- tieup: `1+4+6+8, 2+3+5+7, 1+4+6, 2+3+5+7+8, 1+5+7, 2+3+6+8, 1+4+7, 2+3+5+8`
- treadling: `2x(2, 3), 2, 2x(1, 4), 1, 2x(2, 5), 2, 2x(1, 6), 1, 2x(2, 7), 2, 2x(1, 6), 1, 2x(2, 7), 2, 2x(1, 8), 1, 2x(2, 7), 2, 2x(1, 8), 1, 2x(2, 3), 2, 2x(1, 2), 1`
- Profile, one string per treadling half-unit row listed (pattern shaft 3 at left, first-woven row first; symmetric designs list half): `.....# / .....# / .##### / ..#### / ...### / ..#### / ...### / ....## / ...### / ....## / .....# / ......`
- Check: longest warp float up/down 5/5, weft over/under 5/5; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

#### huck-8-three-thread: 3-thread half-units, curved trellis
- Status: DERIVED (from rules R1-R6; generic structure, our own profile)
- Shafts 8, treadles 11, repeat 30 x 54
- threading: `1x(1, 3), 1, 1x(2, 4), 2, 1x(1, 5), 1, 1x(2, 6), 2, 1x(1, 7), 1, 1x(2, 8), 2, 1x(1, 7), 1, 1x(2, 6), 2, 1x(1, 5), 1, 1x(2, 4), 2`
- tieup: `1+4+6+8, 2+3+5+7, 1+3+6+8, 2+3+4+7, 1+5+6+8, 2+3+6+7, 1+4+5+8, 1+4+7+8, 2+3+5+6, 1+4+6+7, 2+3+5+7+8`
- treadling: `1x(2, 3), 2, 1x(1, 4), 1, 1x(2, 5), 2, 1x(1, 6), 1, 1x(2, 7), 2, 1x(1, 6), 1, 1x(2, 8), 2, 1x(1, 9), 1, 1x(2, 10), 2, 1x(1, 11), 1, 1x(2, 10), 2, 1x(1, 9), 1, 1x(2, 8), 2, 1x(1, 6), 1, 1x(2, 7), 2, 1x(1, 6), 1, 1x(2, 5), 2, 1x(1, 4), 1`
- Profile, one string per treadling half-unit row listed (pattern shaft 3 at left, first-woven row first; symmetric designs list half): `##.... / .##... / .##... / ..##.. / ..##.. / ..##.. / ...##. / ...##. / ....## / .....#`
- Note: 3-thread
- Check: longest warp float up/down 3/3, weft over/under 3/3; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

#### huck-8-seven: 7-thread half-units diamond
- Status: DERIVED (from rules R1-R6; generic structure, our own profile)
- Shafts 8, treadles 8, repeat 70 x 70
- threading: `3x(1, 3), 1, 3x(2, 4), 2, 3x(1, 5), 1, 3x(2, 6), 2, 3x(1, 7), 1, 3x(2, 8), 2, 3x(1, 7), 1, 3x(2, 6), 2, 3x(1, 5), 1, 3x(2, 4), 2`
- tieup: `1+4+6+8, 2+3+5+7, 1+4+6, 2+3+5+8, 1+4+7+8, 2+3+6+7, 1+5+6+8, 2+4+5+7`
- treadling: `3x(2, 3), 2, 3x(1, 4), 1, 3x(2, 5), 2, 3x(1, 6), 1, 3x(2, 7), 2, 3x(1, 8), 1, 3x(2, 7), 2, 3x(1, 6), 1, 3x(2, 5), 2, 3x(1, 4), 1`
- Profile, one string per treadling half-unit row listed (pattern shaft 3 at left, first-woven row first; symmetric designs list half): `.....# / ....## / ...##. / ..##.. / .##... / ##....`
- Note: open scale lace
- Check: longest warp float up/down 7/7, weft over/under 7/7; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

#### huck-8-undulating: Graded half-units 3/5/7/5
- Status: DERIVED (from rules R1-R6; generic structure, our own profile)
- Shafts 8, treadles 8, repeat 50 x 50
- threading: `1x(1, 3), 1, 1x(2, 4), 2, 2x(1, 5), 1, 3x(2, 6), 2, 3x(1, 7), 1, 3x(2, 8), 2, 3x(1, 7), 1, 2x(2, 6), 2, 1x(1, 5), 1, 1x(2, 4), 2`
- tieup: `1+4+6+8, 2+3+5+7, 1+3+6+8, 2+3+4+7, 1+4+5+8, 2+3+5+6, 1+4+6+7, 2+3+5+8`
- treadling: `1x(2, 3), 2, 1x(1, 4), 1, 2x(2, 5), 2, 3x(1, 6), 1, 3x(2, 7), 2, 3x(1, 8), 1, 3x(2, 7), 2, 2x(1, 6), 1, 1x(2, 5), 2, 1x(1, 4), 1`
- Note: unit size varies; point
- Check: longest warp float up/down 7/7, weft over/under 7/7; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

#### huck-turned-8: Turned: diamond above, warp/weft exchanged
- Status: DERIVED (from rules R1-R6; generic structure, our own profile)
- Shafts 8, treadles 8, repeat 50 x 50
- threading: `2x(2, 3), 2, 2x(1, 4), 1, 2x(2, 5), 2, 2x(1, 6), 1, 2x(2, 7), 2, 2x(1, 8), 1, 2x(2, 7), 2, 2x(1, 6), 1, 2x(2, 5), 2, 2x(1, 4), 1`
- tieup: `2+4+6+8, 1+3+5+7, 1+3+5+7+8, 2+4+6+7, 1+3+5+6+8, 2+4+5+7, 1+3+4+6+8, 2+3+5+7`
- treadling: `2x(1, 3), 1, 2x(2, 4), 2, 2x(1, 5), 1, 2x(2, 6), 2, 2x(1, 7), 1, 2x(2, 8), 2, 2x(1, 7), 1, 2x(2, 6), 2, 2x(1, 5), 1, 2x(2, 4), 2`
- Note: rotates draft 90 deg
- Check: longest warp float up/down 5/5, weft over/under 5/5; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

#### huck-8-border: Diamond with plain-weave stripe and border
- Status: DERIVED (from rules R1-R6; generic structure, our own profile)
- Shafts 8, treadles 8, repeat 62 x 62
- threading: `6x(1, 2), 2x(1, 3), 1, 2x(2, 4), 2, 2x(1, 5), 1, 2x(2, 6), 2, 2x(1, 7), 1, 2x(2, 8), 2, 2x(1, 7), 1, 2x(2, 6), 2, 2x(1, 5), 1, 2x(2, 4), 2`
- tieup: `1+4+6+8, 2+3+5+7, 1+4+6, 2+3+5+8, 1+4+7, 2+3+6+8, 1+5+7, 2+4+6+8`
- treadling: `6x(2, 1), 2x(2, 3), 2, 2x(1, 4), 1, 2x(2, 5), 2, 2x(1, 6), 1, 2x(2, 7), 2, 2x(1, 8), 1, 2x(2, 7), 2, 2x(1, 6), 1, 2x(2, 5), 2, 2x(1, 4), 1`
- Note: plain stripe between repeats on ground shafts only. 1,2 before first odd unit; repeat ends on an even unit so 2->1 join alternates
- Check: longest warp float up/down 5/5, weft over/under 5/5; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

#### huck-8-allover: All-over huck lace, 8-shaft point
- Status: DERIVED (from rules R1-R6; generic structure, our own profile)
- Shafts 8, treadles 4, repeat 50 x 10
- threading: `2x(1, 3), 1, 2x(2, 4), 2, 2x(1, 5), 1, 2x(2, 6), 2, 2x(1, 7), 1, 2x(2, 8), 2, 2x(1, 7), 1, 2x(2, 6), 2, 2x(1, 5), 1, 2x(2, 4), 2`
- tieup: `1+4+6+8, 2+3+5+7, 1+3+5+7, 2+4+6+8`
- treadling: `2x(2, 3), 2, 2x(1, 4), 1`
- Note: every unit laced; any threading
- Check: longest warp float up/down 5/5, weft over/under 5/5; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

#### huck-10-star: Eight-pointed star
- Status: DERIVED (from rules R1-R6; generic structure, our own profile)
- Shafts 10, treadles 10, repeat 70 x 70
- threading: `2x(1, 3), 1, 2x(2, 4), 2, 2x(1, 5), 1, 2x(2, 6), 2, 2x(1, 7), 1, 2x(2, 8), 2, 2x(1, 9), 1, 2x(2, 10), 2, 2x(1, 9), 1, 2x(2, 8), 2, 2x(1, 7), 1, 2x(2, 6), 2, 2x(1, 5), 1, 2x(2, 4), 2`
- tieup: `1+4+6+8+10, 2+3+5+7+9, 1+4+6+8, 2+3+5+7+10, 1+6+9, 2+3+8+10, 1+4+5+7+9, 2+3+5+6+8+10, 1+5+7+9, 2+4+6+8+10`
- treadling: `2x(2, 3), 2, 2x(1, 4), 1, 2x(2, 5), 2, 2x(1, 6), 1, 2x(2, 7), 2, 2x(1, 8), 1, 2x(2, 9), 2, 2x(1, 10), 1, 2x(2, 9), 2, 2x(1, 8), 1, 2x(2, 7), 2, 2x(1, 6), 1, 2x(2, 5), 2, 2x(1, 4), 1`
- Profile, one string per treadling half-unit row listed (pattern shaft 3 at left, first-woven row first; symmetric designs list half): `.......# / ......## / .#...### / ..#.#### / ..###### / ...##### / .####### / ########`
- Check: longest warp float up/down 5/5, weft over/under 5/5; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

#### huck-10-concentric: Concentric diamonds, 10 shafts
- Status: DERIVED (from rules R1-R6; generic structure, our own profile)
- Shafts 10, treadles 6, repeat 40 x 20
- threading: `2x(1, 3), 1, 2x(2, 4), 2, 2x(1, 5), 1, 2x(2, 6), 2, 2x(1, 7), 1, 2x(2, 8), 2, 2x(1, 9), 1, 2x(2, 10), 2`
- tieup: `1+4+6+8+10, 2+3+5+7+9, 1+3+6+7+10, 2+3+4+7+8, 1+4+5+8+9, 2+5+6+9+10`
- treadling: `2x(2, 3), 2, 2x(1, 4), 1, 2x(2, 5), 2, 2x(1, 6), 1`
- Profile, one string per treadling half-unit row listed (pattern shaft 3 at left, first-woven row first; symmetric designs list half): `##..##.. / .##..##. / ..##..## / #..##..#`
- Note: diagonal bands
- Check: longest warp float up/down 5/5, weft over/under 5/5; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

#### huck-12-diamonds: Nested diamonds
- Status: DERIVED (from rules R1-R6; generic structure, our own profile)
- Shafts 12, treadles 12, repeat 90 x 90
- threading: `2x(1, 3), 1, 2x(2, 4), 2, 2x(1, 5), 1, 2x(2, 6), 2, 2x(1, 7), 1, 2x(2, 8), 2, 2x(1, 9), 1, 2x(2, 10), 2, 2x(1, 11), 1, 2x(2, 12), 2, 2x(1, 11), 1, 2x(2, 10), 2, 2x(1, 9), 1, 2x(2, 8), 2, 2x(1, 7), 1, 2x(2, 6), 2, 2x(1, 5), 1, 2x(2, 4), 2`
- tieup: `1+4+6+8+10+12, 2+3+5+7+9+11, 1+4+6+8+10, 2+3+5+7+9+12, 1+4+6+8+11+12, 2+3+5+7+10+11, 1+4+6+9+10, 2+3+5+8+9+12, 1+4+7+8+11+12, 2+3+6+7+10+11, 1+5+6+9+10, 2+4+5+8+9+12`
- treadling: `2x(2, 3), 2, 2x(1, 4), 1, 2x(2, 5), 2, 2x(1, 6), 1, 2x(2, 7), 2, 2x(1, 8), 1, 2x(2, 9), 2, 2x(1, 10), 1, 2x(2, 11), 2, 2x(1, 12), 1, 2x(2, 11), 2, 2x(1, 10), 1, 2x(2, 9), 2, 2x(1, 8), 1, 2x(2, 7), 2, 2x(1, 6), 1, 2x(2, 5), 2, 2x(1, 4), 1`
- Profile, one string per treadling half-unit row listed (pattern shaft 3 at left, first-woven row first; symmetric designs list half): `.........# / ........## / .......##. / ......##.. / .....##..# / ....##..## / ...##..##. / ..##..##.. / .##..##..# / ##..##..##`
- Check: longest warp float up/down 5/5, weft over/under 5/5; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

#### huck-12-snowflake: Large snowflake
- Status: DERIVED (from rules R1-R6; generic structure, our own profile)
- Shafts 12, treadles 11, repeat 90 x 90
- threading: `2x(1, 3), 1, 2x(2, 4), 2, 2x(1, 5), 1, 2x(2, 6), 2, 2x(1, 7), 1, 2x(2, 8), 2, 2x(1, 9), 1, 2x(2, 10), 2, 2x(1, 11), 1, 2x(2, 12), 2, 2x(1, 11), 1, 2x(2, 10), 2, 2x(1, 9), 1, 2x(2, 8), 2, 2x(1, 7), 1, 2x(2, 6), 2, 2x(1, 5), 1, 2x(2, 4), 2`
- tieup: `1+4+6+8+10+12, 2+3+5+7+9+11, 1+4+6+8+10, 2+3+5+7+9+10+11+12, 1+4+6+8+10+11, 2+3+5+7+8+9+11+12, 1+4+6+8+9+10, 1+4+5+8+10+11, 2+3+5+6+9+10+12, 1+6+7+8+9+11, 2+4+6+8+10+12`
- treadling: `2x(2, 3), 2, 2x(1, 4), 1, 2x(2, 5), 2, 2x(1, 6), 1, 2x(2, 7), 2, 2x(1, 4), 1, 2x(2, 8), 2, 2x(1, 9), 1, 2x(2, 10), 2, 2x(1, 11), 1, 2x(2, 10), 2, 2x(1, 9), 1, 2x(2, 8), 2, 2x(1, 4), 1, 2x(2, 7), 2, 2x(1, 6), 1, 2x(2, 5), 2, 2x(1, 4), 1`
- Profile, one string per treadling half-unit row listed (pattern shaft 3 at left, first-woven row first; symmetric designs list half): `.........# / .......#.# / ........## / .....#...# / ......#..# / .......#.# / ..##....## / ...##..### / .#..#.#### / ##########`
- Check: longest warp float up/down 5/5, weft over/under 5/5; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

#### huck-12-heart: Heart with open centre
- Status: DERIVED (from rules R1-R6; generic structure, our own profile)
- Shafts 12, treadles 17, repeat 90 x 80
- threading: `2x(1, 3), 1, 2x(2, 4), 2, 2x(1, 5), 1, 2x(2, 6), 2, 2x(1, 7), 1, 2x(2, 8), 2, 2x(1, 9), 1, 2x(2, 10), 2, 2x(1, 11), 1, 2x(2, 12), 2, 2x(1, 11), 1, 2x(2, 10), 2, 2x(1, 9), 1, 2x(2, 8), 2, 2x(1, 7), 1, 2x(2, 6), 2, 2x(1, 5), 1, 2x(2, 4), 2`
- tieup: `1+4+6+8+10+12, 2+3+5+7+9+11, 1+4+6+8+10, 2+3+5+7+9+12, 1+4+6+8+11, 2+3+5+7+10+12, 1+4+6+9+11, 2+3+5+8+10+11, 1+4+7+9+10+12, 2+3+6+8+9+11, 1+5+7+8+10+12, 2+3+4+6+7+9+11, 1+5+8+10+11, 2+3+4+6+9+10+12, 1+4+5+7+9+11, 2+3+5+6+8+10+11, 1+4+6+7+9+10+12`
- treadling: `2x(2, 3), 2, 2x(1, 4), 1, 2x(2, 5), 2, 2x(1, 6), 1, 2x(2, 7), 2, 2x(1, 8), 1, 2x(2, 9), 2, 2x(1, 10), 1, 2x(2, 11), 2, 2x(1, 12), 1, 2x(2, 13), 2, 2x(1, 14), 1, 2x(2, 15), 2, 2x(1, 16), 1, 2x(2, 17), 2, 2x(1, 2), 1`
- Profile, one string per treadling half-unit row listed (pattern shaft 3 at left, first-woven row first; symmetric designs list half): `.........# / ........## / .......### / ......#### / .....##### / ....####.. / ...####... / ..####.... / .####..... / .###...... / .###....## / .####..### / ..######## / ...#####.. / ....###... / ..........`
- Check: longest warp float up/down 5/5, weft over/under 5/5; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

#### huck-12-blocks: Five full-unit blocks, diagonal of lace on weft-float ground
- Status: DERIVED (from rules R1-R6; generic structure, our own profile)
- Shafts 12, treadles 12, repeat 100 x 50
- threading: `2x(1, 3), 1, 2x(2, 4), 2, 2x(1, 3), 1, 2x(2, 4), 2, 2x(1, 5), 1, 2x(2, 6), 2, 2x(1, 5), 1, 2x(2, 6), 2, 2x(1, 7), 1, 2x(2, 8), 2, 2x(1, 7), 1, 2x(2, 8), 2, 2x(1, 9), 1, 2x(2, 10), 2, 2x(1, 9), 1, 2x(2, 10), 2, 2x(1, 11), 1, 2x(2, 12), 2, 2x(1, 11), 1, 2x(2, 12), 2`
- tieup: `1+4+6+8+10+12, 2+3+5+7+9+11, 1+3, 2+4, 1+5, 2+6, 1+7, 2+8, 1+9, 2+10, 1+11, 2+12`
- treadling: `2x(2, 3), 2, 2x(1, 4), 1, 2x(2, 5), 2, 2x(1, 6), 1, 2x(2, 7), 2, 2x(1, 8), 1, 2x(2, 9), 2, 2x(1, 10), 1, 2x(2, 11), 2, 2x(1, 12), 1`
- Note: each block independent; lace travels over a weft-spot ground
- Check: longest warp float up/down 5/5, weft over/under 5/5; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

#### huck-12-warpweft: Warp-lace diamond on weft-lace ground
- Status: DERIVED (from rules R1-R6; generic structure, our own profile)
- Shafts 12, treadles 12, repeat 90 x 90
- threading: `2x(1, 3), 1, 2x(2, 4), 2, 2x(1, 5), 1, 2x(2, 6), 2, 2x(1, 7), 1, 2x(2, 8), 2, 2x(1, 9), 1, 2x(2, 10), 2, 2x(1, 11), 1, 2x(2, 12), 2, 2x(1, 11), 1, 2x(2, 10), 2, 2x(1, 9), 1, 2x(2, 8), 2, 2x(1, 7), 1, 2x(2, 6), 2, 2x(1, 5), 1, 2x(2, 4), 2`
- tieup: `1+4+6+8+10+12, 2+3+5+7+9+11, 1+12, 2+11+12, 1+10+11+12, 2+9+10+11+12, 1+8+9+10+11+12, 2+7+8+9+10+11+12, 1+6+7+8+9+10+11+12, 2+5+6+7+8+9+10+11+12, 1+4+5+6+7+8+9+10+11+12, 2+3+4+5+6+7+8+9+10+11+12`
- treadling: `2x(2, 3), 2, 2x(1, 4), 1, 2x(2, 5), 2, 2x(1, 6), 1, 2x(2, 7), 2, 2x(1, 8), 1, 2x(2, 9), 2, 2x(1, 10), 1, 2x(2, 11), 2, 2x(1, 12), 1, 2x(2, 11), 2, 2x(1, 10), 1, 2x(2, 9), 2, 2x(1, 8), 1, 2x(2, 7), 2, 2x(1, 6), 1, 2x(2, 5), 2, 2x(1, 4), 1`
- Note: face warp floats inside, weft floats outside; no plain
- Check: longest warp float up/down 5/5, weft over/under 5/5; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

#### huck-12-two-shaft-lift: Two shafts per pattern lift, 12 shafts
- Status: DERIVED (from rules R1-R6; generic structure, our own profile)
- Shafts 12, treadles 12, repeat 90 x 90
- threading: `2x(1, 3), 1, 2x(2, 4), 2, 2x(1, 5), 1, 2x(2, 6), 2, 2x(1, 7), 1, 2x(2, 8), 2, 2x(1, 9), 1, 2x(2, 10), 2, 2x(1, 11), 1, 2x(2, 12), 2, 2x(1, 11), 1, 2x(2, 10), 2, 2x(1, 9), 1, 2x(2, 8), 2, 2x(1, 7), 1, 2x(2, 6), 2, 2x(1, 5), 1, 2x(2, 4), 2`
- tieup: `1+4+6+8+10+12, 2+3+5+7+9+11, 1+3, 2+4, 1+5, 2+6, 1+7, 2+8, 1+9, 2+10, 1+11, 2+12`
- treadling: `2x(2, 3), 2, 2x(1, 4), 1, 2x(2, 5), 2, 2x(1, 6), 1, 2x(2, 7), 2, 2x(1, 8), 1, 2x(2, 9), 2, 2x(1, 10), 1, 2x(2, 11), 2, 2x(1, 12), 1, 2x(2, 11), 2, 2x(1, 10), 1, 2x(2, 9), 2, 2x(1, 8), 1, 2x(2, 7), 2, 2x(1, 6), 1, 2x(2, 5), 2, 2x(1, 4), 1`
- Note: weft-float ground crossed by a warp-float diamond line
- Check: longest warp float up/down 5/5, weft over/under 5/5; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

#### huck-16-trellis: Double trellis
- Status: DERIVED (from rules R1-R6; generic structure, our own profile)
- Shafts 16, treadles 16, repeat 130 x 130
- threading: `2x(1, 3), 1, 2x(2, 4), 2, 2x(1, 5), 1, 2x(2, 6), 2, 2x(1, 7), 1, 2x(2, 8), 2, 2x(1, 9), 1, 2x(2, 10), 2, 2x(1, 11), 1, 2x(2, 12), 2, 2x(1, 13), 1, 2x(2, 14), 2, 2x(1, 15), 1, 2x(2, 16), 2, 2x(1, 15), 1, 2x(2, 14), 2, 2x(1, 13), 1, 2x(2, 12), 2, 2x(1, 11), 1, 2x(2, 10), 2, 2x(1, 9), 1, 2x(2, 8), 2, 2x(1, 7), 1, 2x(2, 6), 2, 2x(1, 5), 1, 2x(2, 4), 2`
- tieup: `1+4+6+8+10+12+14+16, 2+3+5+7+9+11+13+15, 1+3+6+8+11+12+14+16, 2+3+4+7+9+12+13+15, 1+4+5+8+10+13+14+16, 2+3+5+6+9+11+14+15, 1+4+6+7+10+12+15+16, 2+3+5+7+8+11+13+16, 1+3+4+6+8+9+12+14, 2+4+5+7+9+10+13+15, 1+5+6+8+10+11+14+16, 2+3+6+7+9+11+12+15, 1+4+7+8+10+12+13+16, 2+3+5+8+9+11+13+14, 1+4+6+9+10+12+14+15, 2+5+7+10+11+13+15+16`
- treadling: `2x(2, 3), 2, 2x(1, 4), 1, 2x(2, 5), 2, 2x(1, 6), 1, 2x(2, 7), 2, 2x(1, 8), 1, 2x(2, 9), 2, 2x(1, 10), 1, 2x(2, 11), 2, 2x(1, 12), 1, 2x(2, 13), 2, 2x(1, 14), 1, 2x(2, 15), 2, 2x(1, 16), 1, 2x(2, 15), 2, 2x(1, 14), 1, 2x(2, 13), 2, 2x(1, 12), 1, 2x(2, 11), 2, 2x(1, 10), 1, 2x(2, 9), 2, 2x(1, 8), 1, 2x(2, 7), 2, 2x(1, 6), 1, 2x(2, 5), 2, 2x(1, 4), 1`
- Profile, one string per treadling half-unit row listed (pattern shaft 3 at left, first-woven row first; symmetric designs list half): `##.....##..... / .##.....##.... / ..##.....##... / ...##.....##.. / ....##.....##. / .....##.....## / #.....##.....# / ##.....##..... / .##.....##.... / ..##.....##... / ...##.....##.. / ....##.....##. / .....##.....## / #.....##.....#`
- Check: longest warp float up/down 5/5, weft over/under 5/5; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

#### huck-16-butterfly: Butterfly 16
- Status: DERIVED (from rules R1-R6; generic structure, our own profile)
- Shafts 16, treadles 18, repeat 130 x 90
- threading: `2x(1, 3), 1, 2x(2, 4), 2, 2x(1, 5), 1, 2x(2, 6), 2, 2x(1, 7), 1, 2x(2, 8), 2, 2x(1, 9), 1, 2x(2, 10), 2, 2x(1, 11), 1, 2x(2, 12), 2, 2x(1, 13), 1, 2x(2, 14), 2, 2x(1, 15), 1, 2x(2, 16), 2, 2x(1, 15), 1, 2x(2, 14), 2, 2x(1, 13), 1, 2x(2, 12), 2, 2x(1, 11), 1, 2x(2, 10), 2, 2x(1, 9), 1, 2x(2, 8), 2, 2x(1, 7), 1, 2x(2, 6), 2, 2x(1, 5), 1, 2x(2, 4), 2`
- tieup: `1+4+6+8+10+12+14+16, 2+3+5+7+9+11+13+15, 1+3+6+8+10+12+14+15, 2+4+6+7+9+11+13+14+15, 1+3+5+7+10+12+13+14+16, 2+4+6+8+11+14+15, 1+3+5+7+9+15, 2+4+6+8+10+13+14+16, 1+5+7+9+11+13+15, 2+3+5+6+8+10+12+14+16, 1+4+6+7+9+11+13+15, 2+3+6+8+10+12+14+16, 2+4+6+8+10+11+12+14+16, 1+3+5+7+9+10+12+13+15, 2+4+6+8+9+11+13+14+16, 1+3+5+8+10+12+14+15, 2+4+7+9+11+13+15, 1+3+6+8+10+12+14+16`
- treadling: `2x(2, 3), 2, 2x(1, 4), 1, 2x(2, 5), 2, 2x(1, 6), 1, 2x(2, 7), 2, 2x(1, 8), 1, 2x(2, 9), 2, 2x(1, 10), 1, 2x(2, 11), 2, 2x(1, 12), 1, 2x(2, 9), 2, 2x(1, 13), 1, 2x(2, 14), 2, 2x(1, 15), 1, 2x(2, 16), 2, 2x(1, 17), 1, 2x(2, 18), 2, 2x(1, 2), 1`
- Profile, one string per treadling half-unit row listed (pattern shaft 3 at left, first-woven row first; symmetric designs list half): `##..........## / ####.......#.. / ######....#... / #######...##.. / ########.#.### / #########..### / .############# / ...########### / ....########## / ..############ / .############# / ########.##### / #######...#### / ######.....### / ####........## / ###........... / ##............ / ..............`
- Check: longest warp float up/down 5/5, weft over/under 5/5; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

#### huck-16-network: Networked sine curve, 3-thread half-units
- Status: DERIVED (from rules R1-R6; generic structure, our own profile)
- Shafts 16, treadles 16, repeat 168 x 168
- threading: `1x(1, 3), 1, 1x(2, 4), 2, 1x(1, 3), 1, 1x(2, 4), 2, 1x(1, 3), 1, 1x(2, 4), 2, 1x(1, 5), 1, 1x(2, 4), 2, 1x(1, 5), 1, 1x(2, 6), 2, 1x(1, 7), 1, 1x(2, 8), 2, 1x(1, 9), 1, 1x(2, 8), 2, 1x(1, 9), 1, 1x(2, 10), 2, 1x(1, 11), 1, 1x(2, 12), 2, 1x(1, 13), 1, 1x(2, 12), 2, 1x(1, 13), 1, 1x(2, 14), 2, 1x(1, 15), 1, 1x(2, 16), 2, 1x(1, 15), 1, 1x(2, 16), 2, 1x(1, 15), 1, 1x(2, 16), 2, 1x(1, 15), 1, 1x(2, 16), 2, 1x(1, 15), 1, 1x(2, 16), 2, 1x(1, 15), 1, 1x(2, 16), 2, 1x(1, 15), 1, 1x(2, 14), 2, 1x(1, 13), 1, 1x(2, 12), 2, 1x(1, 13), 1, 1x(2, 12), 2, 1x(1, 11), 1, 1x(2, 10), 2, 1x(1, 9), 1, 1x(2, 8), 2, 1x(1, 9), 1, 1x(2, 8), 2, 1x(1, 7), 1, 1x(2, 6), 2, 1x(1, 5), 1, 1x(2, 4), 2, 1x(1, 5), 1, 1x(2, 4), 2, 1x(1, 3), 1, 1x(2, 4), 2, 1x(1, 3), 1, 1x(2, 4), 2`
- tieup: `1+4+6+8+10+12+14+16, 2+3+5+7+9+11+13+15, 1+3+5+6+8+10+12+14+16, 2+3+4+6+7+9+11+13+15, 1+4+5+7+8+10+12+14+16, 2+3+5+6+8+9+11+13+15, 1+4+6+7+9+10+12+14+16, 2+3+5+7+8+10+11+13+15, 1+4+6+8+9+11+12+14+16, 2+3+5+7+9+10+12+13+15, 1+4+6+8+10+11+13+14+16, 2+3+5+7+9+11+12+14+15, 1+4+6+8+10+12+13+15+16, 2+3+5+7+9+11+13+14+16, 1+3+4+6+8+10+12+14+15, 2+4+5+7+9+11+13+15+16`
- treadling: `1x(2, 3), 2, 1x(1, 4), 1, 1x(2, 3), 2, 1x(1, 4), 1, 1x(2, 3), 2, 1x(1, 4), 1, 1x(2, 5), 2, 1x(1, 4), 1, 1x(2, 5), 2, 1x(1, 6), 1, 1x(2, 7), 2, 1x(1, 8), 1, 1x(2, 9), 2, 1x(1, 8), 1, 1x(2, 9), 2, 1x(1, 10), 1, 1x(2, 11), 2, 1x(1, 12), 1, 1x(2, 13), 2, 1x(1, 12), 1, 1x(2, 13), 2, 1x(1, 14), 1, 1x(2, 15), 2, 1x(1, 16), 1, 1x(2, 15), 2, 1x(1, 16), 1, 1x(2, 15), 2, 1x(1, 16), 1, 1x(2, 15), 2, 1x(1, 16), 1, 1x(2, 15), 2, 1x(1, 16), 1, 1x(2, 15), 2, 1x(1, 16), 1, 1x(2, 15), 2, 1x(1, 14), 1, 1x(2, 13), 2, 1x(1, 12), 1, 1x(2, 13), 2, 1x(1, 12), 1, 1x(2, 11), 2, 1x(1, 10), 1, 1x(2, 9), 2, 1x(1, 8), 1, 1x(2, 9), 2, 1x(1, 8), 1, 1x(2, 7), 2, 1x(1, 6), 1, 1x(2, 5), 2, 1x(1, 4), 1, 1x(2, 5), 2, 1x(1, 4), 1, 1x(2, 3), 2, 1x(1, 4), 1, 1x(2, 3), 2, 1x(1, 4), 1`
- Note: parity network (1 O 1 2 E 2); treadled as drawn
- Check: longest warp float up/down 3/3, weft over/under 3/3; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

#### huck-16-network-5: Networked curve, 5-thread
- Status: DERIVED (from rules R1-R6; generic structure, our own profile)
- Shafts 16, treadles 16, repeat 280 x 280
- threading: `2x(1, 3), 1, 2x(2, 4), 2, 2x(1, 3), 1, 2x(2, 4), 2, 2x(1, 3), 1, 2x(2, 4), 2, 2x(1, 5), 1, 2x(2, 4), 2, 2x(1, 5), 1, 2x(2, 6), 2, 2x(1, 7), 1, 2x(2, 8), 2, 2x(1, 9), 1, 2x(2, 8), 2, 2x(1, 9), 1, 2x(2, 10), 2, 2x(1, 11), 1, 2x(2, 12), 2, 2x(1, 13), 1, 2x(2, 12), 2, 2x(1, 13), 1, 2x(2, 14), 2, 2x(1, 15), 1, 2x(2, 16), 2, 2x(1, 15), 1, 2x(2, 16), 2, 2x(1, 15), 1, 2x(2, 16), 2, 2x(1, 15), 1, 2x(2, 16), 2, 2x(1, 15), 1, 2x(2, 16), 2, 2x(1, 15), 1, 2x(2, 16), 2, 2x(1, 15), 1, 2x(2, 14), 2, 2x(1, 13), 1, 2x(2, 12), 2, 2x(1, 13), 1, 2x(2, 12), 2, 2x(1, 11), 1, 2x(2, 10), 2, 2x(1, 9), 1, 2x(2, 8), 2, 2x(1, 9), 1, 2x(2, 8), 2, 2x(1, 7), 1, 2x(2, 6), 2, 2x(1, 5), 1, 2x(2, 4), 2, 2x(1, 5), 1, 2x(2, 4), 2, 2x(1, 3), 1, 2x(2, 4), 2, 2x(1, 3), 1, 2x(2, 4), 2`
- tieup: `1+4+6+8+10+12+14+16, 2+3+5+7+9+11+13+15, 1+3+5+6+8+11+12+14+16, 2+3+4+6+7+9+12+13+15, 1+4+5+7+8+10+13+14+16, 2+3+5+6+8+9+11+14+15, 1+4+6+7+9+10+12+15+16, 2+3+5+7+8+10+11+13+16, 1+3+4+6+8+9+11+12+14, 2+4+5+7+9+10+12+13+15, 1+5+6+8+10+11+13+14+16, 2+3+6+7+9+11+12+14+15, 1+4+7+8+10+12+13+15+16, 2+3+5+8+9+11+13+14+16, 1+3+4+6+9+10+12+14+15, 2+4+5+7+10+11+13+15+16`
- treadling: `2x(2, 3), 2, 2x(1, 4), 1, 2x(2, 3), 2, 2x(1, 4), 1, 2x(2, 3), 2, 2x(1, 4), 1, 2x(2, 5), 2, 2x(1, 4), 1, 2x(2, 5), 2, 2x(1, 6), 1, 2x(2, 7), 2, 2x(1, 8), 1, 2x(2, 9), 2, 2x(1, 8), 1, 2x(2, 9), 2, 2x(1, 10), 1, 2x(2, 11), 2, 2x(1, 12), 1, 2x(2, 13), 2, 2x(1, 12), 1, 2x(2, 13), 2, 2x(1, 14), 1, 2x(2, 15), 2, 2x(1, 16), 1, 2x(2, 15), 2, 2x(1, 16), 1, 2x(2, 15), 2, 2x(1, 16), 1, 2x(2, 15), 2, 2x(1, 16), 1, 2x(2, 15), 2, 2x(1, 16), 1, 2x(2, 15), 2, 2x(1, 16), 1, 2x(2, 15), 2, 2x(1, 14), 1, 2x(2, 13), 2, 2x(1, 12), 1, 2x(2, 13), 2, 2x(1, 12), 1, 2x(2, 11), 2, 2x(1, 10), 1, 2x(2, 9), 2, 2x(1, 8), 1, 2x(2, 9), 2, 2x(1, 8), 1, 2x(2, 7), 2, 2x(1, 6), 1, 2x(2, 5), 2, 2x(1, 4), 1, 2x(2, 5), 2, 2x(1, 4), 1, 2x(2, 3), 2, 2x(1, 4), 1, 2x(2, 3), 2, 2x(1, 4), 1`
- Note: two lines
- Check: longest warp float up/down 5/5, weft over/under 5/5; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

#### huck-16-diamond: Large solid diamond with plain core
- Status: DERIVED (from rules R1-R6; generic structure, our own profile)
- Shafts 16, treadles 16, repeat 130 x 130
- threading: `2x(1, 3), 1, 2x(2, 4), 2, 2x(1, 5), 1, 2x(2, 6), 2, 2x(1, 7), 1, 2x(2, 8), 2, 2x(1, 9), 1, 2x(2, 10), 2, 2x(1, 11), 1, 2x(2, 12), 2, 2x(1, 13), 1, 2x(2, 14), 2, 2x(1, 15), 1, 2x(2, 16), 2, 2x(1, 15), 1, 2x(2, 14), 2, 2x(1, 13), 1, 2x(2, 12), 2, 2x(1, 11), 1, 2x(2, 10), 2, 2x(1, 9), 1, 2x(2, 8), 2, 2x(1, 7), 1, 2x(2, 6), 2, 2x(1, 5), 1, 2x(2, 4), 2`
- tieup: `1+4+6+8+10+12+14+16, 2+3+5+7+9+11+13+15, 1+4+6+8+10+12+14, 2+3+5+7+9+11+13+16, 1+4+6+8+10+12+15, 2+3+5+7+9+11+14+16, 1+4+6+8+10+13+15, 2+3+5+7+9+12+14+16, 1+4+6+8+11+13+15, 2+3+5+7+10+12+14, 1+4+6+9+11+13+16, 2+3+5+8+10+12+15, 1+4+7+9+11+14+16, 2+3+6+8+10+13+15+16, 1+5+7+9+12+14+15, 2+4+6+8+11+13+14+16`
- treadling: `2x(2, 3), 2, 2x(1, 4), 1, 2x(2, 5), 2, 2x(1, 6), 1, 2x(2, 7), 2, 2x(1, 8), 1, 2x(2, 9), 2, 2x(1, 10), 1, 2x(2, 11), 2, 2x(1, 12), 1, 2x(2, 13), 2, 2x(1, 14), 1, 2x(2, 15), 2, 2x(1, 16), 1, 2x(2, 15), 2, 2x(1, 14), 1, 2x(2, 13), 2, 2x(1, 12), 1, 2x(2, 11), 2, 2x(1, 10), 1, 2x(2, 9), 2, 2x(1, 8), 1, 2x(2, 7), 2, 2x(1, 6), 1, 2x(2, 5), 2, 2x(1, 4), 1`
- Profile, one string per treadling half-unit row listed (pattern shaft 3 at left, first-woven row first; symmetric designs list half): `.............# / ............## / ...........### / ..........#### / .........##### / ........###### / .......####### / ......#######. / .....#######.. / ....#######... / ...#######.... / ..#######....# / .#######....## / #######....###`
- Check: longest warp float up/down 5/5, weft over/under 5/5; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

#### huck-16-two-shaft-lift: Two shafts per lift, 16 shafts, M-W treadling
- Status: DERIVED (from rules R1-R6; generic structure, our own profile)
- Shafts 16, treadles 16, repeat 130 x 200
- threading: `2x(1, 3), 1, 2x(2, 4), 2, 2x(1, 5), 1, 2x(2, 6), 2, 2x(1, 7), 1, 2x(2, 8), 2, 2x(1, 9), 1, 2x(2, 10), 2, 2x(1, 11), 1, 2x(2, 12), 2, 2x(1, 13), 1, 2x(2, 14), 2, 2x(1, 15), 1, 2x(2, 16), 2, 2x(1, 15), 1, 2x(2, 14), 2, 2x(1, 13), 1, 2x(2, 12), 2, 2x(1, 11), 1, 2x(2, 10), 2, 2x(1, 9), 1, 2x(2, 8), 2, 2x(1, 7), 1, 2x(2, 6), 2, 2x(1, 5), 1, 2x(2, 4), 2`
- tieup: `1+4+6+8+10+12+14+16, 2+3+5+7+9+11+13+15, 1+3, 2+4, 1+5, 2+6, 1+7, 2+8, 1+9, 2+10, 1+11, 2+12, 1+13, 2+14, 1+15, 2+16`
- treadling: `2x(2, 3), 2, 2x(1, 4), 1, 2x(2, 5), 2, 2x(1, 6), 1, 2x(2, 7), 2, 2x(1, 8), 1, 2x(2, 9), 2, 2x(1, 10), 1, 2x(2, 11), 2, 2x(1, 12), 1, 2x(2, 13), 2, 2x(1, 14), 1, 2x(2, 15), 2, 2x(1, 16), 1, 2x(2, 15), 2, 2x(1, 14), 1, 2x(2, 13), 2, 2x(1, 12), 1, 2x(2, 11), 2, 2x(1, 10), 1, 2x(2, 9), 2, 2x(1, 10), 1, 2x(2, 11), 2, 2x(1, 12), 1, 2x(2, 13), 2, 2x(1, 14), 1, 2x(2, 15), 2, 2x(1, 16), 1, 2x(2, 15), 2, 2x(1, 14), 1, 2x(2, 13), 2, 2x(1, 12), 1, 2x(2, 11), 2, 2x(1, 10), 1, 2x(2, 9), 2, 2x(1, 8), 1, 2x(2, 7), 2, 2x(1, 6), 1, 2x(2, 5), 2, 2x(1, 4), 1`
- Note: treadling line reverses partway
- Check: longest warp float up/down 5/5, weft over/under 5/5; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

#### huck-24-trellis: 24-shaft trellis with medallion
- Status: DERIVED (from rules R1-R6; generic structure, our own profile)
- Shafts 24, treadles 24, repeat 210 x 210
- threading: `2x(1, 3), 1, 2x(2, 4), 2, 2x(1, 5), 1, 2x(2, 6), 2, 2x(1, 7), 1, 2x(2, 8), 2, 2x(1, 9), 1, 2x(2, 10), 2, 2x(1, 11), 1, 2x(2, 12), 2, 2x(1, 13), 1, 2x(2, 14), 2, 2x(1, 15), 1, 2x(2, 16), 2, 2x(1, 17), 1, 2x(2, 18), 2, 2x(1, 19), 1, 2x(2, 20), 2, 2x(1, 21), 1, 2x(2, 22), 2, 2x(1, 23), 1, 2x(2, 24), 2, 2x(1, 23), 1, 2x(2, 22), 2, 2x(1, 21), 1, 2x(2, 20), 2, 2x(1, 19), 1, 2x(2, 18), 2, 2x(1, 17), 1, 2x(2, 16), 2, 2x(1, 15), 1, 2x(2, 14), 2, 2x(1, 13), 1, 2x(2, 12), 2, 2x(1, 11), 1, 2x(2, 10), 2, 2x(1, 9), 1, 2x(2, 8), 2, 2x(1, 7), 1, 2x(2, 6), 2, 2x(1, 5), 1, 2x(2, 4), 2`
- tieup: `1+4+6+8+10+12+14+16+18+20+22+24, 2+3+5+7+9+11+13+15+17+19+21+23, 1+3+6+8+10+12+14+16+18+21+23, 2+4+7+9+11+13+15+17+19+22+24, 1+5+8+10+12+14+16+18+20+23, 2+3+6+9+11+13+15+17+19+21+24, 1+4+7+10+12+14+16+18+20+22, 2+3+5+8+11+13+15+17+19+21+23, 1+4+6+9+12+14+16+18+20+22+24, 2+3+5+7+10+13+15+17+19+21+23, 1+4+6+8+11+14+16+18+20+22+24, 2+3+5+7+9+12+15+17+19+21+23, 1+4+6+8+10+13+16+18+20+22+24, 2+3+5+7+9+11+14+17+19+21+23, 1+4+6+8+10+12+15+18+20+22+24, 2+3+5+7+9+11+13+16+19+21+23, 1+4+6+8+10+12+14+17+20+22+24, 2+3+5+7+9+11+13+15+18+21+23, 1+4+6+8+10+12+14+16+19+22+24, 2+5+7+9+11+13+15+17+20+23, 1+3+6+8+10+12+14+16+18+21+24, 2+4+7+9+11+13+15+17+19+22, 1+3+5+8+10+12+14+16+18+20+23, 2+4+6+9+11+13+15+17+19+21+24`
- treadling: `2x(2, 3), 2, 2x(1, 4), 1, 2x(2, 5), 2, 2x(1, 6), 1, 2x(2, 7), 2, 2x(1, 8), 1, 2x(2, 9), 2, 2x(1, 10), 1, 2x(2, 11), 2, 2x(1, 12), 1, 2x(2, 13), 2, 2x(1, 14), 1, 2x(2, 15), 2, 2x(1, 16), 1, 2x(2, 17), 2, 2x(1, 18), 1, 2x(2, 19), 2, 2x(1, 20), 1, 2x(2, 21), 2, 2x(1, 22), 1, 2x(2, 23), 2, 2x(1, 24), 1, 2x(2, 23), 2, 2x(1, 22), 1, 2x(2, 21), 2, 2x(1, 20), 1, 2x(2, 19), 2, 2x(1, 18), 1, 2x(2, 17), 2, 2x(1, 16), 1, 2x(2, 15), 2, 2x(1, 14), 1, 2x(2, 13), 2, 2x(1, 12), 1, 2x(2, 11), 2, 2x(1, 10), 1, 2x(2, 9), 2, 2x(1, 8), 1, 2x(2, 7), 2, 2x(1, 6), 1, 2x(2, 5), 2, 2x(1, 4), 1`
- Profile, one string per treadling half-unit row listed (pattern shaft 3 at left, first-woven row first; symmetric designs list half): `##...............##### / ###...............#### / .###...............### / ..###...............## / ...###...............# / ....###............... / .....###.............. / ......###............. / .......###............ / ........###........... / .........###.......... / ..........###......... / ...........###........ / ............###....... / .............###...... / ..............###..... / ...............###.... / #...............###... / ##...............###.. / ###...............###. / ####...............### / #####...............##`
- Check: longest warp float up/down 5/5, weft over/under 5/5; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

#### huck-32-rings: 32-shaft rings
- Status: DERIVED (from rules R1-R6; generic structure, our own profile)
- Shafts 32, treadles 31, repeat 290 x 290
- threading: `2x(1, 3), 1, 2x(2, 4), 2, 2x(1, 5), 1, 2x(2, 6), 2, 2x(1, 7), 1, 2x(2, 8), 2, 2x(1, 9), 1, 2x(2, 10), 2, 2x(1, 11), 1, 2x(2, 12), 2, 2x(1, 13), 1, 2x(2, 14), 2, 2x(1, 15), 1, 2x(2, 16), 2, 2x(1, 17), 1, 2x(2, 18), 2, 2x(1, 19), 1, 2x(2, 20), 2, 2x(1, 21), 1, 2x(2, 22), 2, 2x(1, 23), 1, 2x(2, 24), 2, 2x(1, 25), 1, 2x(2, 26), 2, 2x(1, 27), 1, 2x(2, 28), 2, 2x(1, 29), 1, 2x(2, 30), 2, 2x(1, 31), 1, 2x(2, 32), 2, 2x(1, 31), 1, 2x(2, 30), 2, 2x(1, 29), 1, 2x(2, 28), 2, 2x(1, 27), 1, 2x(2, 26), 2, 2x(1, 25), 1, 2x(2, 24), 2, 2x(1, 23), 1, 2x(2, 22), 2, 2x(1, 21), 1, 2x(2, 20), 2, 2x(1, 19), 1, 2x(2, 18), 2, 2x(1, 17), 1, 2x(2, 16), 2, 2x(1, 15), 1, 2x(2, 14), 2, 2x(1, 13), 1, 2x(2, 12), 2, 2x(1, 11), 1, 2x(2, 10), 2, 2x(1, 9), 1, 2x(2, 8), 2, 2x(1, 7), 1, 2x(2, 6), 2, 2x(1, 5), 1, 2x(2, 4), 2`
- tieup: `1+4+6+8+10+12+14+16+18+20+22+24+26+28+30+32, 2+3+5+7+9+11+13+15+17+19+21+23+25+27+29+31, 1+4+7+9+12+14+16+17+19+21+23+26+28+30+32, 2+3+6+8+11+13+16+18+20+23+25+27+29+31, 1+5+7+10+12+15+17+20+22+24+26+28+30+32, 2+4+6+9+11+12+14+16+19+21+23+26+28+30+32, 1+3+5+8+10+11+13+15+16+18+20+23+25+27+29+31, 2+4+7+9+10+12+14+15+17+19+20+22+24+26+28+30+32, 1+3+6+8+9+11+14+16+19+21+23+25+26+28+30+32, 2+5+7+8+10+13+15+18+20+22+23+25+27+29+31, 1+4+6+7+9+12+14+17+19+22+24+26+28+30+32, 2+3+5+6+8+11+13+14+16+18+19+21+23+25+26+28+30+32, 1+4+7+10+12+13+15+17+18+20+22+25+27+29+31, 2+3+6+8+9+11+12+14+16+17+19+21+22+24+26+28+30+32, 1+5+7+8+10+13+15+16+18+21+23+25+28+30+32, 2+3+4+6+7+9+12+14+15+17+20+22+25+27+29+31, 1+3+5+8+11+13+14+16+19+21+24+26+28+30+32, 2+4+7+10+12+13+15+18+20+21+23+25+28+30+32, 1+3+6+8+9+11+12+14+17+19+20+22+24+25+27+29+31, 2+4+5+7+8+10+13+16+18+19+21+23+24+26+28+30+32, 1+3+6+9+12+14+15+17+18+20+23+25+27+28+30+32, 2+5+8+10+11+13+14+16+19+22+24+27+29+31, 1+3+4+6+7+9+10+12+15+18+20+21+23+26+28+30+32, 2+5+8+11+14+17+19+20+22+25+27+28+30+32, 1+4+7+9+10+12+13+15+16+18+19+21+24+26+27+29+31, 2+3+5+6+8+9+11+12+14+17+20+23+25+26+28+30+32, 1+4+7+10+13+16+19+21+22+24+25+27+30+32, 2+3+5+6+8+9+11+12+14+15+17+18+20+21+23+24+26+29+31, 1+4+7+10+13+16+19+22+25+28+30+32, 2+3+5+6+8+9+11+12+14+15+17+18+20+21+23+24+26+27+29+30+32, 1+4+7+10+13+16+19+22+25+28+31`
- treadling: `2x(2, 3), 2, 2x(1, 4), 1, 2x(2, 5), 2, 2x(1, 6), 1, 2x(2, 7), 2, 2x(1, 8), 1, 2x(2, 9), 2, 2x(1, 10), 1, 2x(2, 11), 2, 2x(1, 12), 1, 2x(2, 13), 2, 2x(1, 14), 1, 2x(2, 15), 2, 2x(1, 16), 1, 2x(2, 17), 2, 2x(1, 18), 1, 2x(2, 19), 2, 2x(1, 20), 1, 2x(2, 21), 2, 2x(1, 22), 1, 2x(2, 23), 2, 2x(1, 24), 1, 2x(2, 25), 2, 2x(1, 26), 1, 2x(2, 27), 2, 2x(1, 28), 1, 2x(2, 29), 2, 2x(1, 30), 1, 2x(2, 31), 2, 2x(1, 30), 1, 2x(2, 31), 2, 2x(1, 30), 1, 2x(2, 29), 2, 2x(1, 28), 1, 2x(2, 27), 2, 2x(1, 26), 1, 2x(2, 25), 2, 2x(1, 24), 1, 2x(2, 23), 2, 2x(1, 22), 1, 2x(2, 21), 2, 2x(1, 20), 1, 2x(2, 19), 2, 2x(1, 18), 1, 2x(2, 17), 2, 2x(1, 16), 1, 2x(2, 15), 2, 2x(1, 14), 1, 2x(2, 13), 2, 2x(1, 12), 1, 2x(2, 11), 2, 2x(1, 10), 1, 2x(2, 9), 2, 2x(1, 8), 1, 2x(2, 7), 2, 2x(1, 6), 1, 2x(2, 5), 2, 2x(1, 4), 1`
- Profile, one string per treadling half-unit row listed (pattern shaft 3 at left, first-woven row first; symmetric designs list half): `...#####......########........ / ..#####.....#######........... / .#####.....#####.............. / #####....######.......######## / ####....#####......########### / ###....#####.....############# / ##....####.....########....... / #....####.....######.......... / ....####.....#####............ / ...####....#####.......####### / ...###....#####......######### / ..####...#####.....########### / .####....####....#######...... / .###....####....#####......... / ####...####....#####.......... / ###...####....####......###### / ##....###....####.....######## / ##...####...####.....######### / ##...###....###....######..... / #...####...####...#####....... / #...###....###....####........ / #...###...###....####....##### / ...####...###...####....###### / ...###...####...###....####### / ...###...###...####...####.... / ...###...###...###...####..... / ...###...###...###...###...... / ...###...###...###...###...### / ...###...###...###...###...### / ...###...###...###...###...###`
- Check: longest warp float up/down 5/5, weft over/under 5/5; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

#### huck-32-star: 32-shaft star
- Status: DERIVED (from rules R1-R6; generic structure, our own profile)
- Shafts 32, treadles 30, repeat 290 x 290
- threading: `2x(1, 3), 1, 2x(2, 4), 2, 2x(1, 5), 1, 2x(2, 6), 2, 2x(1, 7), 1, 2x(2, 8), 2, 2x(1, 9), 1, 2x(2, 10), 2, 2x(1, 11), 1, 2x(2, 12), 2, 2x(1, 13), 1, 2x(2, 14), 2, 2x(1, 15), 1, 2x(2, 16), 2, 2x(1, 17), 1, 2x(2, 18), 2, 2x(1, 19), 1, 2x(2, 20), 2, 2x(1, 21), 1, 2x(2, 22), 2, 2x(1, 23), 1, 2x(2, 24), 2, 2x(1, 25), 1, 2x(2, 26), 2, 2x(1, 27), 1, 2x(2, 28), 2, 2x(1, 29), 1, 2x(2, 30), 2, 2x(1, 31), 1, 2x(2, 32), 2, 2x(1, 31), 1, 2x(2, 30), 2, 2x(1, 29), 1, 2x(2, 28), 2, 2x(1, 27), 1, 2x(2, 26), 2, 2x(1, 25), 1, 2x(2, 24), 2, 2x(1, 23), 1, 2x(2, 22), 2, 2x(1, 21), 1, 2x(2, 20), 2, 2x(1, 19), 1, 2x(2, 18), 2, 2x(1, 17), 1, 2x(2, 16), 2, 2x(1, 15), 1, 2x(2, 14), 2, 2x(1, 13), 1, 2x(2, 12), 2, 2x(1, 11), 1, 2x(2, 10), 2, 2x(1, 9), 1, 2x(2, 8), 2, 2x(1, 7), 1, 2x(2, 6), 2, 2x(1, 5), 1, 2x(2, 4), 2`
- tieup: `1+4+6+8+10+12+14+16+18+20+22+24+26+28+30+32, 2+3+5+7+9+11+13+15+17+19+21+23+25+27+29+31, 1+3+6+8+10+12+14+16+18+20+22+24+26+28+31, 2+4+7+9+11+13+15+17+19+21+23+25+27+29+30+32, 1+5+8+10+12+14+16+18+20+22+24+26+28+31, 2+3+6+9+11+13+15+17+19+21+23+25+27+29+30+32, 1+4+7+10+12+14+16+18+20+22+24+26+28+31, 2+3+5+8+11+13+15+17+19+21+23+25+27+29+30+32, 1+4+6+9+12+14+16+18+20+22+24+26+28+31, 2+3+5+7+10+13+15+17+19+21+23+25+27+29+30+32, 1+4+6+8+11+14+16+18+20+22+24+26+28+31, 2+3+5+7+9+12+15+17+19+21+23+25+27+29+30+32, 1+4+6+8+10+13+16+18+20+22+24+26+28+29+31, 2+3+5+7+9+11+14+17+19+21+23+25+27+30+32, 1+4+6+8+10+12+15+18+20+22+24+26+28+29+31, 2+3+5+7+9+11+13+16+19+21+23+25+27+30+32, 1+4+6+8+10+12+14+17+20+22+24+26+28+29+31, 2+3+5+7+9+11+13+15+18+21+23+25+27+28+30+32, 1+4+6+8+10+12+14+16+19+22+24+26+29+31, 2+3+5+7+9+11+13+15+17+20+23+25+27+28+30+32, 1+4+6+8+10+12+14+16+18+21+24+26+27+29+31, 2+3+5+7+9+11+13+15+17+19+22+25+28+30+32, 1+4+6+8+10+12+14+16+18+20+23+27+29+31, 2+3+5+7+9+11+13+15+17+19+21+24+26+28+30+32, 1+4+6+8+10+12+14+16+18+20+22+25+27+29+31, 1+4+6+8+10+12+14+16+18+20+21+23+25+27+29+31, 2+3+5+7+9+11+13+15+17+18+20+22+24+26+28+30+32, 1+4+6+8+10+12+13+15+17+19+21+23+25+27+29+31, 2+4+6+8+10+12+14+16+18+20+22+24+26+28+30+32, 1+3+5+7+9+11+13+15+17+19+21+23+25+27+29+31`
- treadling: `2x(2, 3), 2, 2x(1, 4), 1, 2x(2, 5), 2, 2x(1, 6), 1, 2x(2, 7), 2, 2x(1, 8), 1, 2x(2, 9), 2, 2x(1, 10), 1, 2x(2, 11), 2, 2x(1, 12), 1, 2x(2, 13), 2, 2x(1, 14), 1, 2x(2, 15), 2, 2x(1, 16), 1, 2x(2, 17), 2, 2x(1, 18), 1, 2x(2, 19), 2, 2x(1, 20), 1, 2x(2, 21), 2, 2x(1, 22), 1, 2x(2, 23), 2, 2x(1, 24), 1, 2x(2, 25), 2, 2x(1, 24), 1, 2x(2, 26), 2, 2x(1, 27), 1, 2x(2, 28), 2, 2x(1, 29), 1, 2x(2, 30), 2, 2x(1, 29), 1, 2x(2, 30), 2, 2x(1, 29), 1, 2x(2, 28), 2, 2x(1, 27), 1, 2x(2, 26), 2, 2x(1, 24), 1, 2x(2, 25), 2, 2x(1, 24), 1, 2x(2, 23), 2, 2x(1, 22), 1, 2x(2, 21), 2, 2x(1, 20), 1, 2x(2, 19), 2, 2x(1, 18), 1, 2x(2, 17), 2, 2x(1, 16), 1, 2x(2, 15), 2, 2x(1, 14), 1, 2x(2, 13), 2, 2x(1, 12), 1, 2x(2, 11), 2, 2x(1, 10), 1, 2x(2, 9), 2, 2x(1, 8), 1, 2x(2, 7), 2, 2x(1, 6), 1, 2x(2, 5), 2, 2x(1, 4), 1`
- Profile, one string per treadling half-unit row listed (pattern shaft 3 at left, first-woven row first; symmetric designs list half): `##.........................### / ###........................### / .###.......................### / ..###......................### / ...###.....................### / ....###....................### / .....###...................### / ......###..................### / .......###.................### / ........###................### / .........###..............#### / ..........###.............#### / ...........###............#### / ............###...........#### / .............###..........#### / ..............###........##### / ...............###.......##### / ................###......##### / .................###....###### / ..................###...###### / ...................###.####### / ....................########## / .....................######### / ....................########## / ..................############ / ...............############### / ..........#################### / ############################## / ############################## / ##############################`
- Check: longest warp float up/down 5/5, weft over/under 5/5; all threads interlace: True; one cloth: True; doubled ends/picks: 0/0

### Gaps
- handweaving.net, Complex Weavers, Petrini and Coe materials: nothing retrievable was found in search; not consulted directly. Interweave and Lessonface pages returned 403.
- The Watson plates were read by eye from a 400 dpi scan; each is internally consistent (A/B agree with Watson's separate draft C and pegplans E/F), but G-L have no independent pegplan to check against.
