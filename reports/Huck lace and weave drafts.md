# Generate huck lace, transcribe the rest

A free app can ship a large, clean library today: **about 440 weavable drafts, from 3 to 32 shafts**. Public-domain books supply the traditional cloths and short structural rules supply the multi-shaft ones. Complex huck lace must be generated, because the search found **no openly licensed huck lace file anywhere** and no public-domain draft of figured multi-shaft huck. One rule is enough: a pattern lift is the plain-weave lift with the chosen lace blocks' shafts toggled. That rule yields N−2 independent blocks on N shafts and bounds every float by the unit length. I re-ran it on 2,000 random drafts of 4 to 32 shafts for this report, and all 2,000 held. No source squarely decides whether a weaving draft is copyrightable, so the defensible position is pre-1931 US books, traditional structures and the project's own profiles, with no bulk copying from handweaving.net or Griswold's compilation. Structural checks are strong and aesthetic evidence is nil: nobody has woven the generated designs, and about a dozen entries are duplicates or suspect readings that should be fixed before release.

*This is research, not legal advice. Notes were retrieved on 24 November 2026. "Recomputed" marks checks I ran for this report on the drafts printed in the notes. Drafts are rising-shed, end 1 and pick 1 first.*

## About 440 drafts pass structural tests

The exact threadings, tie-ups and treadlings are in the four draft files under `research_notes/Huck lace and weave drafts/`. I parsed all 323 complete drafts (those outside overshot) back from their printed notation. **Every end and pick interlaces in all 323.** All 119 four-shaft overshot threadings also keep odd/even alternation through the repeat, and their lengths match the stated end counts.

| Family (notes file) | Drafts | Read from a public-domain plate | Generated | Shafts |
|---|---|---|---|---|
| Huck (`huck_lace.md`) | 57 | 8 | 49 | 3–32 |
| Other lace (`other_lace.md`) | 42 | about half; many treadlings are partly derived | about half | 4–32 |
| Twill, satin, damask, crepe (`twill_satin_crepe.md`) | 146 | 83 | 63 | 4–32 |
| Waffle, Brighton, sponge, cords, shadow, rep, taqueté, jin, double and deflected double (`double_compound_texture.md`) | 78 | 32 | 46 | 3–32 |
| Overshot (`overshot_blocks.md`) | 119 four-shaft, plus 8-shaft | 119 threadings | tie-ups | 4 (8) |

`overshot_blocks.md` also holds 19 public-domain profile drafts and roughly 15 tied-weave recipes (beiderwand, Quigley, Bergman, half satin, double two-tie).

**Huck.** The eight verbatim drafts are Watson's Fig. 85 A, B and G–L: Devon, standard 10×10, four-float, 8×8, two-sided forms, honeycomb-huckaback and Grecian ([Watson, p. 82](https://archive.org/details/textiledesigncol00wats)). All are simple textures on 3 to 6 shafts. The complex set is the 49 generated drafts. Across the 57 drafts there are 11 on six shafts, 20 on eight, two on ten, six each on 12 and 16, one on 24 and two on 32. They cover diamonds, trellises, rings, hearts, butterflies, snowflakes, stars, medallions, checkers, mixed warp/weft textures, networked curves, graded units and turned huck.

**Overshot** is the richest verbatim haul. Atwater's 1928 book gives Honeysuckle, Whig Rose, Lover's Knot, Blooming Leaf, Orange Peel, Wheel of Fortune, Chariot Wheels, Pine Bloom, Governor's Garden and more ([Atwater 1928](https://archive.org/details/shuttlecraftbook028554mbp)). Recomputed, only **62 of the 119 keep weft floats to 9 ends or fewer**; 25 exceed 11 and the worst reaches 17. The app should show float length and sett, not just a thumbnail. Names need a source number, because Atwater warns that the same name covers unlike patterns.

**Twills and crepes** rest on Oelsner, who prints 125 "most frequently used" crepes on point paper clean enough to read by program ([Oelsner 1915](https://archive.org/details/handbookofweaves00oelsiala)). Watson supplies named oatmeal and granite weaves ([Watson 1921](https://archive.org/details/TextileDesignAndColour)). The next cheap source is Bronson's 1817 manual: about 35 numbered drafts, many with threading and treading spelled out in prose ([Bronson](https://archive.org/details/domesticmanufact00bron)).

## Pre-1931 books are safe; large archives are not

US works published before 1931 are in the public domain by expiration ([Cornell](https://guides.library.cornell.edu/copyright/publicdomain)). That covers Bronson 1817, Watson 1912–21, Nisbet 1906, Oelsner 1915, Posselt, Worst 1918 and Atwater 1928. Use the dated scans, since later editions and reprints can add protected matter.

| Source | Verdict | Reason |
|---|---|---|
| Dated pre-1931 scans on Internet Archive | **Use, title by title** | Public domain by date; check each item's rights field |
| Own drafts from structural rules | **Use; dedicate as CC0** | No third-party design copied |
| Wikimedia Commons, e.g. a German 1805 draft book | Use per file | [Marked public domain](https://commons.wikimedia.org/wiki/File:Weaver%27s_Draft_Book_(Germany),_1805_(CH_18394477-15).jpg), but needs hand transcription |
| handweaving.net, over 75,000 drafts ([count](https://handwovenmagazine.com/handweaving-net-from-the-beginning-and-into-the-future/)) | **No bulk use without written permission** | No reuse grant found on [its public pages](https://handweaving.net/about); silence is not a license |
| Griswold compiled pattern PDFs | Singles only | Individual patterns are free; "all or substantial parts" need [written permission](https://www2.cs.arizona.edu/patterns/weaving/webdocs/gre_opb_0.pdf) |
| Complex Weavers study groups | **No** | Authors keep rights, [explicitly including a WIF](https://www.complex-weavers.org/member-resources/study-groups/complex-weavers-study-group-copyright-policy-and-guidelines-for-sharing/) |
| Handwoven library files | **No** | Personal use only, per a [product page](https://handwovenmagazine.com/library/63253643/) seen in search summary |
| Antique Pattern Library | Do not ship scans | Non-commercial license claimed on the scans ([site](https://www.antiquepatternlibrary.org/)); find the same title elsewhere |
| GitHub WIF sets | Test fixtures | [WIFViewer](https://github.com/JGalego/WIFViewer) (MIT) has 10 basic samples; [Macawe/weaving](https://github.com/Macawe/weaving) is CC0 but empty |

**US law leans toward freedom for structures, not for every design.** The Copyright Office excludes methods of making things ([Compendium ch. 300](https://www.copyright.gov/comp3/chap300/ch300-copyrightable-authorship.pdf)). Pattern-book text and drawings, including diagrams demonstrating weaving, can be protected, but the claim does not reach the article made from them ([ch. 900](https://www.copyright.gov/comp3/chap900/ch900-visual-art.pdf)). The counterargument is real: a sufficiently creative arrangement of shapes can qualify as a work, so a modern figurative or large networked design may be protected even where its threading formula is not. Re-key in your own notation, write your own descriptions, and leave out named modern designs.

**The EU needs a separate check.** Protection fails where technical constraints leave no free choice ([*Brompton*, C-833/18](https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:62018CJ0833)), which favors plain structures. Books follow life plus 70 years: Atwater died in September 1956 ([Wikipedia](https://www.wikipedia.org/wiki/Mary_Meigs_Atwater)), so her text leaves protection in life+70 states **on 1 January 2027**, five weeks away. Death dates for Worst, Watson, Nisbet, Dale and Donat were not verified. EU-made databases also carry an extraction right ([Directive 96/9](https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:31996L0009)), a reason to avoid harvesting Nordic collections even when the objects are old.

## One toggle rule generates all huck lace

Published teaching establishes the pieces. Two shafts carry ground and each further shaft is one block, so 8 shafts give 6 blocks ([Gist](https://www.gistyarn.com/blogs/how-to-weave/how-to-name-draft-in-lace)). Units have an odd thread count, usually five, and start and end on the same shaft ([Schacht](https://schachtspindle.com/blogs/archives/weaving-a-lace-sampler)). Adding a shaft to a tabby makes a warp float; subtracting one makes a weft float ([Neilson](https://hwotv.org/wp-content/uploads/2022/09/February-2022-Roving.pdf)). The notes fuse these into one formula that no public source prints:

```
Threading (shafts 1, 2 = ground; pattern shaft p = 3..N)
  ground g(p) = 1 if p is odd, 2 if p is even
  half-unit, odd length n (3,5,7,9):  g p g p ... g
  consecutive half-units alternate parity of p, including across the repeat

Tabbies:  A = {1} + even pattern shafts     B = {2} + odd pattern shafts

Weft half-unit j (n picks), with any set S[j] of pattern shafts as lace
  j even: outer = B, base = A      j odd: outer = A, base = B
  inner lift P = base XOR S[j]
  weave outer, P, outer, P, ... outer; use an even number of half-units per repeat
```

**Why it holds.** The two grounds and the outer tabbies always weave plain, so every float is trapped at its neighboring unit and cannot exceed n. The only hard failures are parity failures: putting `13131` beside `15151` doubles ends and produces a 10-end weft float. Keep that as a failing unit test, along with two consecutive weft half-units of the same type.

**Four textures from one threading.** Pair an odd shaft `o` with an even shaft `e` as a full-unit block. Lace puts both in S on both weft types. Warp spots put `o` in S on even half-units and `e` on odd ones. Weft spots reverse that. Plain leaves both out. Every block chooses independently in every weft half-unit, which makes a block-profile painter the natural interface.

**Extensions.** Point, M-and-W, advancing and networked threadings all work when they respect the parity walk. For a network, snap each design-line value to the nearest shaft of the required parity. The published three-thread initial is `1, O, 1, 2, E, 2` ([Tien Chiu](https://tienchiu.com/2009/01/doodling-with-network-drafted-huck-lace/)). Turned huck swaps threading with treadling and complements the transposed tie-up. Repeating one block needs an incidental end, and a straight draft on an odd number of shafts fails at the repeat join. **Treadles are the real ceiling**: two plus the number of distinct (weft type, S) pairs, so the 12-shaft heart needs 17. Offer a liftplan whenever that exceeds the loom.

**Structural validity is not lace quality.** Holes form where warp-float cells meet weft-float cells, so openwork needs regions at least 2×2 half-units; thin profile lines read as spots. Validate parity, floats, doubled threads and single-cloth connectivity as errors, and treat thin lace regions as warnings. Guidance for use: sett near balanced plain weave or a little more open ([Stafford](https://help.janestaffordtextiles.com/article/359-sett-for-lace-weave), [Handwoven](https://handwovenmagazine.com/the-lure-of-lace/)) and wet-finish. Sleying advice conflicts: Watson splits the groups 2-3-2-3 to stop bunching ([Watson, p. 82](https://archive.org/details/textiledesigncol00wats)), as does a modern 20/2 cotton recipe ([Harvey](https://fiberarts.org/weavers/Susan_Harvey/index.html)). No public data relates sett to hole size.

## Short rules extend other families to 32 shafts

Huck is the most flexible generator but not the only one. Costs per block decide what is practical on real looms.

| Family | Rule | Capacity and limit |
|---|---|---|
| Bronson lace | Block `1,p,1,p,1,2`; lift `1 + S`, alternating with all but shaft 1 | N−2 blocks, any combination; floats ≤ 5 |
| Spot Bronson | Block `1,p,1,p` | N−1 blocks; neighbors cannot combine |
| Extended Swedish lace | Odd and even block types on two grounds | N−2 blocks; adjacent unlike blocks cannot lace on the same picks |
| M's and O's | `a,b,a,b,c,d,c,d`; active lifts `a+b` / `c+d`, inactive lifts `a+c` / `b+d` | 4 shafts per independent block |
| Overshot | Adjacent blocks share an end; odd turning blocks; unbroken parity | Weft float = longest block + 1 |
| Summer and winter, half satin, Quigley | 2, 3 or 4 tie-down shafts plus one pattern shaft per block | Bergman also uses 3 ties; tie-ups largely derived |
| Shadow (Atwater form) | Ends `d, d+n` on 2n shafts; Powell form is a shaft relabeling | Same cloth, floats ≤ 2 |
| Rep | 2 shafts per block; thin pick complements thick | 8 blocks on 16 shafts |
| Deflected double weave | Two binary block matrices, 2 shafts per block | Even groups of g float g+1 |
| Double weave blocks | 4 shafts per block | 8 blocks on 32 shafts |
| Damask, turned twill | Complemented, mirrored blocks | n shafts per block; boundaries must cut cleanly |
| Waffle / Brighton | Point formula / 4m-shaft formula | Waffle floats 2n−3; Brighton N/2−1 |

The Bronson units and block limits come from Atwater's and Gist's accounts ([Atwater](https://www.cs.arizona.edu/patterns/weaving/articles/tw_6_2-02.pdf), [Gist](https://www.gistyarn.com/blogs/how-to-weave/lace-weaving-part-two-bronson-and-swedish-lace)). Gist says Swedish lace cannot gain blocks; the notes' 8-shaft, six-block draft passes the checks, so I side with the extension and recommend labeling it as such. Tied threading units are sourced ([Handwoven](https://handwovenmagazine.com/quigley-and-half-satin/), [double two-tie](https://handwovenmagazine.com/double-two-tie-unit-system/)), as is crackle's incidental rule ([Griswold](https://www2.cs.arizona.edu/patterns/weaving/webdocs/mo/F/Crackle.pdf)).

More shafts do not always mean better cloth. The generated 16-shaft waffle floats over 29 threads, and an n-shaft satin floats over n−1. Keep both under "simulation or very fine sett", not in the default library.

## Reliability varies by source and by draft

**Best evidence** comes from Oelsner plates that print several repeats, where overlapping cells agree, and from overshot threadings. Atwater's Honeysuckle scan matches her own verbal threading, and 86 of the overshot entries are perfect mirrors. A 1/3 or 2/4 confusion is the remaining overshot risk, and about 20 entries carry a "check ends" list. **Middle:** single-repeat plates, including Watson huck G–L, which have no independent pegplan. "Verbatim" here usually means the drawdown: threading and tie-up were factored from it. **Lowest:** beiderwand naming, halvdräll, 3/1 tied, gebrochene and smålandsväv, all marked uncertain.

Conversion errors are the main trap. Atwater's tie-ups sink and her drafts read right to left ([Atwater 1928, pp. 95–106](https://archive.org/details/shuttlecraftbook028554mbp)); Bronson's lifts also sink. One printed instruction is wrong: following "tabby A" for Nos. 256–260 leaves half the warp unwoven, and tabby B fixes it. Even a posted WIF can mislead, since Harvey's 8-shaft huck file contradicts its own page ([page](https://fiberarts.org/weavers/Susan_Harvey/index.html)).

My recomputation found these problems, most not flagged in the notes:

| Entries | Finding | Action |
|---|---|---|
| `huckaback-10` (Nisbet) | Differs from complemented Watson 85B in **2 of 100 cells**, though the notes call them equivalent; its picks 2 and 4 look irregular | Quarantine; recheck plate |
| `huck-6-diamond`, `huck-6-inlay` | Identical cloth, shifted | Drop one |
| `watson-85B`, `huck-turned-4`, `swedish-lace-1x1` | Same interlacement | Ship once, with aliases |
| `brighton-12`/`honeycomb-turned-12`; `brighton-16`/`honeycomb-16`; `brighton-20`/`honeycomb-20` | Same cloth, pair by pair | Keep one set |
| `brighton-8`, `oelsner-814` | Same cloth | Merge provenance |
| `watson-80`, `oelsner-812` | Complements | Keep both as faces, or link |
| `watson-84`, `crepe-satin-10` | Mirror images | Merge |
| Shadow Atwater/Powell; satin/sateen pairs | Equivalent by design | Alternate views, not new designs |
| `huck-6-incidental` | Uses 5 shafts | Rename |

## Gaps concentrate in huck and Nordic weaves

**Huck:** no open WIF, no open turned or color-and-weave draft, and no public-domain figured multi-shaft draft exists in what was searched. Muller, van der Hoogt and Neilson's book were not consulted, so similarity between our generic motifs and published ones is unchecked. Handweaving.net's huck holdings were not enumerated, and GitHub code search for WIFs needs a login.

**Named weaves without a usable open draft:** myggtros, Baltic loom lace, gothic twill, shaft-loom pebble weave and the published snowflake twill. Dräll, bound rosengång and smålandsväv have prose only. Ship none of these names until a source appears. True leno, waved piqué, warp velvet and terry were not extracted.

**Available but unfinished:** Oelsner's other crepes and deflected-thread plates; Worst's overshot graphics; Bronson; Nisbet's larger hucks; Palmgren 1923–26 ([scan](https://archive.org/details/praktisk-vavbok)), likely to hold Swedish lace; and Frickinger's many-shaft diapers ([1783](https://archive.org/details/weberbildbuchals00fric)). About 25 Atwater overshot strips failed machine checks and need hand work. No Ziegler 1677 scan was found.

**Legal and physical:** there is no case law directly on weaving drafts, no UK analysis, and no lawyer's opinion. No sample has been woven.

## Conclusion

The licensing constraint points to a better product. A huck library of fixed files would always trail the commercial books, while a profile painter backed by the toggle rule reaches any block-profile huck lace the loom can hold and makes its output the user's own. Treat the 49 generated drafts as presets and regression tests for that painter.

Store provenance per draft from the start: book, year, figure, what was read, what was derived, shed conversion, license and a canonical drawdown hash. The hash catches the duplicates above, and the fields let the project withdraw or correct one entry without doubting the rest. Before release, weave at least a 4-, an 8- and a 16-shaft huck sample, email handweaving.net's owner, and settle the EU author dates; those three steps retire the largest remaining unknowns.
