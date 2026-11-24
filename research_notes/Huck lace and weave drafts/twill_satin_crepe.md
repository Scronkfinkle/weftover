# Twill, satin, damask and crepe drafts

Notation and checks. Threading is listed from end 1, left to right as printed. Tie-up entries list shafts that RISE, one entry per treadle. Treadling is one treadle per pick, first (bottom) pick first. VERBATIM = structure read from a public-domain printed chart; Oelsner states that, unless otherwise stated, a mark means warp raised, and the limits of the repeat are the ticks at left and bottom, so nothing had to be converted from sinking. VERBATIM refers to the drawdown: the threading, tie-up and treadling are my factoring of it into fewest shafts and treadles (identical ends share a shaft, identical picks share a treadle, numbered in order of appearance). On multi-treadle drafts use a dobby or liftplan. Every draft below was re-parsed from the printed notation and checked in Python for endless repeat: every end and pick interlaces, longest float over/under cyclically, warp-up share, and whether the interlacement is one connected cloth (digraph strong connectivity).

Source keys used in the draft entries:
- OEL = G. H. Oelsner, *A Handbook of Weaves*, trans. S. S. Dale, 1915. [Scan](https://archive.org/details/handbookofweaves00oelsiala). US public domain (published 1915).
- WAT = W. Watson, *Textile Design and Colour*, 1921 printing. [Scan](https://archive.org/details/TextileDesignAndColour). US public domain (published before 1931); status outside the US not checked.
- POS = E. A. Posselt, *The Technology of Textile Design*, 1889. [Scan](https://archive.org/details/technologyoftext1889poss2). US public domain.
- OCON = P. O'Connor, *Network Drafting for Double Weave*. [PDF](https://www2.cs.arizona.edu/patterns/weaving/webdocs/opr_nddw.pdf). Copyright; rules only.
- HWG = [Handwoven twill glossary](https://handwovenmagazine.com/refresh-your-weaving-knowledge-with-this-twill-glossary). Copyright; definitions only.
- LEIGH = [Leigh's Fiber Journal, advancing twills](https://leighsfiberjournal.blogspot.com/2007/11/advancing-twills-simple-definition.html). Copyright; rule only.
- HW-SNOW = [Laura's Loom, all about twills](https://laurasloom.blogspot.com/2018/04/all-about-twills.html?m=1) and Handwoven search listings. Structural idea only.

DERIVED drafts are my own constructions from the stated rule and carry no third-party draft.

## Which public-domain books can be transcribed, and the drafts

### Takeaway
Oelsner 1915 is the best source by a wide margin: its charts are clean enough to read by program, most print more than one repeat (giving an error check), and black = warp raised. Watson 1921 is second best and uniquely names the oatmeal, granite and sponge weaves.

### Cited Findings
- Oelsner prints 125 "most frequently used" crepes as Figs. 795-919 with repeat sizes, plus many crepes derived by other methods up to about Fig. 1130. I extracted over 100 clean repeats and list a selection; the rest can be read the same way. — [Oelsner](https://archive.org/details/handbookofweaves00oelsiala)
- Oelsner Figs. 586 onward are "twills arranged to produce basket or braided effects"; Figs. 576-585 are "twills running in opposite directions"; Figs. 363-379 are undulating; Figs. 624-667 pointed, many with the drawing-in draft printed beneath. — [Oelsner](https://archive.org/details/handbookofweaves00oelsiala)
- Watson p. 375-376 names Nos. 77-79 as "typical oatmeal crepe weaves", 80-83 as granites, 84-87 as sponge weaves, and 71-76 as standard crepes. — [Watson](https://archive.org/details/TextileDesignAndColour)
- Watson p. 61 Fig. 62 M is an interlacing twill on 22 ends that "can be drafted on 16 healds"; my independent reading factors to exactly 16 shafts. — [Watson](https://archive.org/details/TextileDesignAndColour)
- Posselt has chapters on curved twills (p. 62), entwining twills (p. 75) and granites (p. 85). — [Posselt](https://archive.org/details/technologyoftext1889poss2)
- The Griswold index lists Oelsner, Posselt, Frickinger (Weber-Bild-Buch), Kirschbaum (Neues Weberbild- und Musterbuch) and Serrure (Atlas de 4000 Armures), with a per-title copyright line such as "Copyright expired". It points to free WIFs of Posselt's Dictionary of Weaves at handweaving.net. — [Griswold index](https://www2.cs.arizona.edu/patterns/weaving/books.html)

### Inferences
- Reading method: 500 dpi render, perspective registration of each grid (hill climb on contrast), cell-centre sampling, then folding on the stated repeat. A draft is trustworthy when overlapping copies agree; this is given per draft under "evidence". Where the printed area is exactly one repeat there is no such check, only a high-contrast reading.
- Posselt has no equivalent clean-up here: its OCR is poor and I did not read its charts, only its text rules.

### Gaps
- Ziegler 1677, Frickinger, Kirschbaum, Serrure and Dieterich were not opened; I only confirmed that Frickinger, Kirschbaum and Serrure are listed. Their charts are tie-up/profile images that need separate reading.
- Fig. 597, 598, 600, 601, 603 and 612 (Oelsner) did not register cleanly and are left out. Fig. 843 and 1016 were left out because the measured repeat disagrees with the printed size. Fig. 837 is printed as "8 x 10" but the ticks and the chart give 10 ends x 8 picks. Fig. 642 is printed as 13 x 13 but the chart repeats on 13 x 24.
- Fig. 369 had 3 disagreeing cells out of 2016.

### Drafts

#### `oelsner-796` Crepe, 4-shaft Oelsner 796
- VERBATIM; OEL p.175 Fig. 796; 4 shafts, 4 treadles, repeat 8 ends x 8 picks
- threading: `1-3, 1, 4, 2-4`
- tie-up: `1+2, 2+4, 1+3, 3+4`
- treadling: `1-3, 1, 4-2, 4`
- check: every thread interlaces; max warp float 2, max weft float 2; warp-up 50%; single cloth yes
- evidence: printed area 16x16, repeat 8x8, 100% of repeat cells printed more than once, 0 disagreeing cells

#### `oelsner-797` Crepe, 4-shaft Oelsner 797
- VERBATIM; OEL p.175 Fig. 797; 4 shafts, 4 treadles, repeat 8 ends x 4 picks
- threading: `1-4, 1, 3, 2, 4`
- tie-up: `1+3, 2+4, 1+2, 3+4`
- treadling: `1-4`
- check: every thread interlaces; max warp float 2, max weft float 2; warp-up 50%; single cloth yes
- evidence: printed area 16x16, repeat 8x4, 100% of repeat cells printed more than once, 0 disagreeing cells

#### `oelsner-798` Crepe, Oelsner 798
- VERBATIM; OEL p.175 Fig. 798; 6 shafts, 6 treadles, repeat 6 ends x 6 picks
- threading: `1-6`
- tie-up: `1+2+5, 1+2+4, 1+3+4, 2+5+6, 3+5+6, 3+4+6`
- treadling: `1-6`
- check: every thread interlaces; max warp float 3, max weft float 2; warp-up 50%; single cloth yes
- evidence: printed area 16x16, repeat 6x6, 100% of repeat cells printed more than once, 0 disagreeing cells

#### `oelsner-801` Crepe, Oelsner 801
- VERBATIM; OEL p.175 Fig. 801; 6 shafts, 6 treadles, repeat 6 ends x 6 picks
- threading: `1-6`
- tie-up: `3+4+5, 1+2+3+5, 1+5+6, 1+2+6, 2+4+5+6, 2+3+4`
- treadling: `1-6`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 56%; single cloth yes
- evidence: printed area 16x16, repeat 6x6, 100% of repeat cells printed more than once, 0 disagreeing cells

#### `oelsner-802` Crepe, Oelsner 802
- VERBATIM; OEL p.175 Fig. 802; 5 shafts, 8 treadles, repeat 6 ends x 8 picks
- threading: `1-3, 1, 4, 5`
- tie-up: `1+4, 1+2, 2+3+5, 2+3+4, 1+3, 1+5, 2+4+5, 3+4+5`
- treadling: `1-8`
- check: every thread interlaces; max warp float 3, max weft float 2; warp-up 50%; single cloth yes
- evidence: printed area 16x16, repeat 6x8, 100% of repeat cells printed more than once, 0 disagreeing cells

#### `oelsner-803` Crepe, Oelsner 803
- VERBATIM; OEL p.176 Fig. 803; 8 shafts, 8 treadles, repeat 8 ends x 8 picks
- threading: `1-8`
- tie-up: `4+5+7+8, 1+3+4+8, 3+6+7+8, 2+3+4+7, 1+2+4+5, 1+5+6+8, 1+2+3+6, 2+5+6+7`
- treadling: `1-8`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 50%; single cloth yes
- evidence: printed area 16x16, repeat 8x8, 100% of repeat cells printed more than once, 0 disagreeing cells

#### `oelsner-804` Crepe, Oelsner 804
- VERBATIM; OEL p.176 Fig. 804; 5 shafts, 8 treadles, repeat 8 ends x 8 picks
- threading: `1-3, 2, 4, 2, 5, 2`
- tie-up: `1+2, 1+4+5, 2+5, 1+3+5, 2+3, 3+4+5, 2+4, 1+3+4`
- treadling: `1-8`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 50%; single cloth yes
- evidence: printed area 16x16, repeat 8x8, 100% of repeat cells printed more than once, 0 disagreeing cells

#### `oelsner-806` Crepe, Oelsner 806
- VERBATIM; OEL p.176 Fig. 806; 8 shafts, 8 treadles, repeat 8 ends x 8 picks
- threading: `1-8`
- tie-up: `1+5+6+8, 2+6+7+8, 3+5+6+7, 4+5+7+8, 1+3+4+8, 1+2+3+7, 2+3+4+6, 1+2+4+5`
- treadling: `1-8`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 50%; single cloth yes
- evidence: printed area 16x16, repeat 8x8, 100% of repeat cells printed more than once, 0 disagreeing cells

#### `oelsner-807` Crepe, Oelsner 807
- VERBATIM; OEL p.176 Fig. 807; 5 shafts, 8 treadles, repeat 6 ends x 8 picks
- threading: `1-5, 3`
- tie-up: `1+2+5, 1+2+4, 3+5, 2+3, 1+4+5, 2+4+5, 1+3, 3+4`
- treadling: `1-8`
- check: every thread interlaces; max warp float 2, max weft float 2; warp-up 50%; single cloth yes
- evidence: printed area 16x16, repeat 6x8, 100% of repeat cells printed more than once, 0 disagreeing cells

#### `oelsner-808` Crepe, Oelsner 808
- VERBATIM; OEL p.176 Fig. 808; 8 shafts, 8 treadles, repeat 8 ends x 8 picks
- threading: `1-8`
- tie-up: `1+2+4+5+7, 1+3+5+6+8, 1+2+7, 1+2+4, 2+3+5+6+8, 1+2+4+6+7, 5+6+8, 3+5+6`
- treadling: `1-8`
- check: every thread interlaces; max warp float 4, max weft float 4; warp-up 50%; single cloth yes
- evidence: printed area 16x16, repeat 8x8, 100% of repeat cells printed more than once, 0 disagreeing cells

#### `oelsner-809` Crepe, Oelsner 809
- VERBATIM; OEL p.176 Fig. 809; 7 shafts, 8 treadles, repeat 8 ends x 8 picks
- threading: `1-6, 3, 7`
- tie-up: `2+4+7, 1+3+4+5, 2+4+5+6+7, 3+5, 4+6+7, 1+3+5+7, 1+2+4+6+7, 1+3`
- treadling: `1-8`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 50%; single cloth yes
- evidence: printed area 16x16, repeat 8x8, 100% of repeat cells printed more than once, 0 disagreeing cells

#### `oelsner-811` Crepe, Oelsner 811
- VERBATIM; OEL p.176 Fig. 811; 6 shafts, 8 treadles, repeat 6 ends x 8 picks
- threading: `1-6`
- tie-up: `2+4+5, 1+2+5, 1+3, 2+4, 3+4+6, 1+3+6, 1+5, 4+6`
- treadling: `1-8`
- check: every thread interlaces; max warp float 4, max weft float 3; warp-up 42%; single cloth yes
- evidence: printed area 16x16, repeat 6x8, 100% of repeat cells printed more than once, 0 disagreeing cells

#### `oelsner-812` Crepe, Oelsner 812
- VERBATIM; OEL p.176 Fig. 812; 8 shafts, 8 treadles, repeat 8 ends x 8 picks
- threading: `1-8`
- tie-up: `1+2+4+5, 1+2+3+6+7, 2+3+5+6+7, 1+5+6+8, 1+3+4+8, 2+3+4+6+7, 2+3+6+7+8, 4+5+7+8`
- treadling: `1-8`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 56%; single cloth yes
- evidence: printed area 16x16, repeat 8x8, 100% of repeat cells printed more than once, 0 disagreeing cells

#### `oelsner-814` Crepe, Oelsner 814
- VERBATIM; OEL p.176 Fig. 814; 8 shafts, 8 treadles, repeat 8 ends x 8 picks
- threading: `1-8`
- tie-up: `1+3+5, 2+4+5+6+8, 1+3+5+7+8, 2+4+8, 1+5+7, 1+2+4+6+8, 1+3+4+5+7, 4+6+8`
- treadling: `1-8`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 50%; single cloth yes
- evidence: printed area 16x16, repeat 8x8, 100% of repeat cells printed more than once, 0 disagreeing cells

#### `oelsner-818` Crepe, Oelsner 818
- VERBATIM; OEL p.176 Fig. 818; 6 shafts, 8 treadles, repeat 8 ends x 8 picks
- threading: `1-3, 1, 4-6, 4`
- tie-up: `3+4+5, 1+3+6, 1+2+5, 2+4+6, 1+3+5, 2+4+5, 3+4+6, 1+2+6`
- treadling: `1-8`
- check: every thread interlaces; max warp float 2, max weft float 2; warp-up 50%; single cloth yes
- evidence: printed area 16x16, repeat 8x8, 100% of repeat cells printed more than once, 0 disagreeing cells

#### `oelsner-819` Crepe, Oelsner 819
- VERBATIM; OEL p.177 Fig. 819; 8 shafts, 8 treadles, repeat 8 ends x 8 picks
- threading: `1-8`
- tie-up: `1+2+4+5, 1+3+4+8, 4+5+7+8, 1+5+6+8, 2+3+5+6, 3+4+6+7, 2+3+7+8, 1+2+6+7`
- treadling: `1-8`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 50%; single cloth yes
- evidence: printed area 16x16, repeat 8x8, 100% of repeat cells printed more than once, 0 disagreeing cells

#### `oelsner-822` Crepe, Oelsner 822
- VERBATIM; OEL p.177 Fig. 822; 8 shafts, 8 treadles, repeat 8 ends x 8 picks
- threading: `1-8`
- tie-up: `1+2+5+7, 1+3+5+6, 2+3+7+8, 4+5+7+8, 1+2+4+6, 2+5+6+8, 1+3+4+8, 3+4+6+7`
- treadling: `1-8`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 50%; single cloth yes
- evidence: printed area 16x16, repeat 8x8, 100% of repeat cells printed more than once, 0 disagreeing cells

#### `oelsner-824` Crepe, Oelsner 824
- VERBATIM; OEL p.177 Fig. 824; 8 shafts, 8 treadles, repeat 8 ends x 8 picks
- threading: `1-8`
- tie-up: `1+3+4+8, 1+2+3+7, 1+2+4+5, 2+6+7+8, 4+5+7+8, 3+5+6+7, 1+5+6+8, 2+3+4+6`
- treadling: `1-8`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 50%; single cloth yes
- evidence: printed area 16x16, repeat 8x8, 100% of repeat cells printed more than once, 0 disagreeing cells

#### `oelsner-828` Crepe, Oelsner 828
- VERBATIM; OEL p.177 Fig. 828; 8 shafts, 6 treadles, repeat 8 ends x 8 picks
- threading: `1-8`
- tie-up: `1+2+4+7, 2+4+5+8, 1+3+6+7, 3+5+6+8, 2+3+5+7, 1+4+6+8`
- treadling: `1-3, 1, 4-6, 4`
- check: every thread interlaces; max warp float 2, max weft float 2; warp-up 50%; single cloth yes
- evidence: printed area 16x16, repeat 8x8, 100% of repeat cells printed more than once, 0 disagreeing cells

#### `oelsner-829` Crepe, Oelsner 829
- VERBATIM; OEL p.177 Fig. 829; 5 shafts, 5 treadles, repeat 8 ends x 8 picks
- threading: `1-3, 2, 4, 2, 5, 2`
- tie-up: `2, 1+4+5, 1+3+5, 3+4+5, 1+3+4`
- treadling: `1, 2, 1, 3, 1, 4, 1, 5`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 44%; single cloth yes
- evidence: printed area 16x16, repeat 8x8, 100% of repeat cells printed more than once, 0 disagreeing cells

#### `oelsner-830` Crepe, Oelsner 830
- VERBATIM; OEL p.177 Fig. 830; 8 shafts, 8 treadles, repeat 8 ends x 8 picks
- threading: `1-8`
- tie-up: `1+2+5+6, 1+2+4+7, 1+3+4+8, 2+3+5+8, 2+3+6+7, 1+4+6+7, 4+5+7+8, 3+5+6+8`
- treadling: `1-8`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 50%; single cloth yes
- evidence: printed area 16x16, repeat 8x8, 100% of repeat cells printed more than once, 0 disagreeing cells

#### `oelsner-833` Crepe, Oelsner 833
- VERBATIM; OEL p.177 Fig. 833; 8 shafts, 8 treadles, repeat 8 ends x 8 picks
- threading: `1-8`
- tie-up: `1+2+3+4, 3+4+5+6, 1+3+6+7, 2+3+5+7, 1+2+7+8, 5+6+7+8, 2+4+5+8, 1+4+6+8`
- treadling: `1-8`
- check: every thread interlaces; max warp float 4, max weft float 4; warp-up 50%; single cloth yes
- evidence: printed area 16x16, repeat 8x8, 100% of repeat cells printed more than once, 0 disagreeing cells

#### `oelsner-834` Crepe, Oelsner 834
- VERBATIM; OEL p.177 Fig. 834; 8 shafts, 8 treadles, repeat 8 ends x 8 picks
- threading: `1-8`
- tie-up: `1+3+6+8, 2+3+5+8, 5+6+7+8, 1+2+7+8, 2+4+5+7, 1+4+6+7, 1+2+3+4, 3+4+5+6`
- treadling: `1-8`
- check: every thread interlaces; max warp float 4, max weft float 4; warp-up 50%; single cloth yes
- evidence: printed area 16x16, repeat 8x8, 100% of repeat cells printed more than once, 0 disagreeing cells

#### `oelsner-835` Crepe, Oelsner 835
- VERBATIM; OEL p.178 Fig. 835; 8 shafts, 9 treadles, repeat 8 ends x 10 picks
- threading: `1-8`
- tie-up: `1+2+5+7, 2+4+6+7, 2+3+6+8, 1+3+5+6, 3+4+7+8, 2+5+6+8, 1+3+5+8, 1+4+5+7, 1+2+4+6`
- treadling: `1-9, 5`
- check: every thread interlaces; max warp float 3, max weft float 2; warp-up 50%; single cloth yes
- evidence: printed area 16x16, repeat 8x10, 100% of repeat cells printed more than once, 0 disagreeing cells

#### `oelsner-837` Crepe, Oelsner 837
- VERBATIM; OEL p.178 Fig. 837; 9 shafts, 8 treadles, repeat 10 ends x 8 picks
- threading: `1-5, 1, 6-9`
- tie-up: `1+3+5+8, 1+4+7+9, 2+4+5+6+8, 2+3+5+7+9, 1+3+6+8, 1+2+4+7, 3+5+6+7+9, 2+4+6+8+9`
- treadling: `1-8`
- check: every thread interlaces; max warp float 2, max weft float 2; warp-up 50%; single cloth yes
- evidence: printed area 16x16, repeat 10x8, 100% of repeat cells printed more than once, 0 disagreeing cells

#### `oelsner-838` Crepe, Oelsner 838
- VERBATIM; OEL p.178 Fig. 838; 10 shafts, 10 treadles, repeat 10 ends x 10 picks
- threading: `1-10`
- tie-up: `3+8+9+10, 4+7+8+10, 1+4+5+6+9+10, 2+3+5+9, 3+4+5+8, 3+6+7+8, 2+6+8+9, 1+2+5+6+7+10, 1+3+4+7, 1+2+3+8`
- treadling: `1-10`
- check: every thread interlaces; max warp float 4, max weft float 4; warp-up 44%; single cloth yes
- evidence: printed area 16x16, repeat 10x10, 84% of repeat cells printed more than once, 0 disagreeing cells

#### `oelsner-841` Crepe, Oelsner 841
- VERBATIM; OEL p.178 Fig. 841; 10 shafts, 10 treadles, repeat 10 ends x 10 picks
- threading: `1-10`
- tie-up: `1+2+5+6+8+9, 1+3+4+6+7+10, 2+3+4+7, 2+3+5+6, 1+4+5+6, 1+2+4+5+7+8, 2+3+6+7+9+10, 1+6+9+10, 1+7+8+10, 2+7+8+9`
- treadling: `1-10`
- check: every thread interlaces; max warp float 5, max weft float 5; warp-up 48%; single cloth yes
- evidence: printed area 16x16, repeat 10x10, 84% of repeat cells printed more than once, 0 disagreeing cells

#### `oelsner-842` Crepe, Oelsner 842
- VERBATIM; OEL p.178 Fig. 842; 6 shafts, 6 treadles, repeat 10 ends x 10 picks
- threading: `1-6, 1, 2, 5, 6`
- tie-up: `1+2+4, 1+4+5, 4+5+6, 1+2+3, 2+3+6, 3+5+6`
- treadling: `1-6, 1, 2, 5, 6`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 50%; single cloth yes
- evidence: printed area 16x16, repeat 10x10, 84% of repeat cells printed more than once, 0 disagreeing cells

#### `oelsner-844` Crepe, Oelsner 844
- VERBATIM; OEL p.178 Fig. 844; 8 shafts, 8 treadles, repeat 10 ends x 10 picks
- threading: `1-3, 1, 4-7, 5, 8`
- tie-up: `3+5+8, 2+4+5, 1+6+7, 2+4+6+8, 2+3+5, 1+6+8, 1+4+7, 3+4+7+8`
- treadling: `1-7, 5, 8, 3`
- check: every thread interlaces; max warp float 3, max weft float 2; warp-up 40%; single cloth yes
- evidence: printed area 16x16, repeat 10x10, 84% of repeat cells printed more than once, 0 disagreeing cells

#### `oelsner-845` Crepe, Oelsner 845
- VERBATIM; OEL p.178 Fig. 845; 10 shafts, 10 treadles, repeat 10 ends x 10 picks
- threading: `1-10`
- tie-up: `2+3+6+7+9+10, 1+4+5+9+10, 1+4+5+6+10, 2+3+5+6+8+9, 2+3+4+7+8+9, 1+3+4+7+8+10, 1+5+6+9+10, 4+5+6+9+10, 1+2+4+5+7+8, 1+2+3+6+7+8`
- treadling: `1-10`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 56%; single cloth yes
- evidence: printed area 16x16, repeat 10x10, 84% of repeat cells printed more than once, 0 disagreeing cells

#### `oelsner-846` Crepe, Oelsner 846
- VERBATIM; OEL p.178 Fig. 846; 10 shafts, 10 treadles, repeat 10 ends x 10 picks
- threading: `1-10`
- tie-up: `1+4+7+8+10, 2+5+7+10, 2+3+5+6+9, 1+3+4+6+8, 1+2+4+7+9, 2+3+6+9+10, 3+5+8+10, 1+4+5+7+8, 2+4+6+7+9, 1+3+6+8+9`
- treadling: `1-10`
- check: every thread interlaces; max warp float 3, max weft float 2; warp-up 48%; single cloth yes
- evidence: printed area 16x16, repeat 10x10, 84% of repeat cells printed more than once, 0 disagreeing cells

#### `oelsner-850` Crepe, Oelsner 850
- VERBATIM; OEL p.178 Fig. 850; 10 shafts, 10 treadles, repeat 10 ends x 10 picks
- threading: `1-10`
- tie-up: `3+5+6+7+9, 2+6+8+9+10, 2+3+4+6, 1+2+4+5+6+8+9, 4+6+7+8, 1+2+4+8+10, 1+3+4+5+7, 1+7+8+9, 1+3+4+6+7+9+10, 1+2+3+9`
- treadling: `1-10`
- check: every thread interlaces; max warp float 5, max weft float 5; warp-up 50%; single cloth yes
- evidence: printed area 16x16, repeat 10x10, 84% of repeat cells printed more than once, 0 disagreeing cells

#### `oelsner-856` Crepe, Oelsner 856
- VERBATIM; OEL p.179 Fig. 856; 6 shafts, 6 treadles, repeat 12 ends x 12 picks
- threading: `1-4, 4, 3, 5, 6, 6, 5, 2, 1`
- tie-up: `1+3+5, 2+4+6, 1+3+6, 2+4+5, 1+4+5, 2+3+6`
- treadling: `1-4, 4, 3, 5, 6, 6, 5, 2, 1`
- check: every thread interlaces; max warp float 2, max weft float 2; warp-up 50%; single cloth yes
- evidence: printed area 16x16, repeat 12x12, 56% of repeat cells printed more than once, 0 disagreeing cells

#### `oelsner-857` Crepe, Oelsner 857
- VERBATIM; OEL p.179 Fig. 857; 12 shafts, 12 treadles, repeat 12 ends x 12 picks
- threading: `1-12`
- tie-up: `1+2+3+4+9+10+11, 2+3+4+8+9+11+12, 1+3+4+7+8+10+12, 1+2+4+6+7+9+10, 2+3+5+6+8+9+10, 3+4+5+7+8+9+10, 1+2+4+5+6+11+12, 1+3+4+6+7+11+12, 2+3+5+7+8+11+12, 1+2+5+6+8+9+11, 1+5+6+7+9+10+12, 5+6+7+8+10+11+12`
- treadling: `1-12`
- check: every thread interlaces; max warp float 4, max weft float 4; warp-up 58%; single cloth yes
- evidence: printed area 16x16, repeat 12x12, 56% of repeat cells printed more than once, 0 disagreeing cells

#### `oelsner-858` Crepe, Oelsner 858
- VERBATIM; OEL p.179 Fig. 858; 12 shafts, 12 treadles, repeat 12 ends x 12 picks
- threading: `1-12`
- tie-up: `2+3+4+6+8, 1+2+3+4+5+9, 1+2+4+10+12, 1+5+9+10+11+12, 6+8+10+11+12, 1+5+6+7+11+12, 2+4+5+6+12, 3+4+5+6+7+11, 4+6+7+8+10, 3+7+8+9+10+11, 2+8+9+10+12, 1+2+3+7+8+9`
- treadling: `1-12`
- check: every thread interlaces; max warp float 5, max weft float 5; warp-up 46%; single cloth yes
- evidence: printed area 16x16, repeat 12x12, 56% of repeat cells printed more than once, 0 disagreeing cells

#### `oelsner-860` Crepe, Oelsner 860
- VERBATIM; OEL p.179 Fig. 860; 8 shafts, 8 treadles, repeat 12 ends x 12 picks
- threading: `1-8, 1, 2, 7, 8`
- tie-up: `4+6+7+8, 3+4+7+8, 2+3+4+8, 1+2+3+4, 5+6+7+8, 1+5+6+7, 1+2+5+6, 1+2+3+5`
- treadling: `1-8, 1, 2, 7, 8`
- check: every thread interlaces; max warp float 4, max weft float 4; warp-up 50%; single cloth yes
- evidence: printed area 16x16, repeat 12x12, 56% of repeat cells printed more than once, 0 disagreeing cells

#### `oelsner-861` Crepe, Oelsner 861
- VERBATIM; OEL p.179 Fig. 861; 8 shafts, 8 treadles, repeat 12 ends x 12 picks
- threading: `1-4, 1, 2, 5-8, 5, 6`
- tie-up: `1+5+6+7, 1+2+3+5, 3+5+7+8, 1+3+4+7, 2+5+6+8, 1+2+4+6, 4+6+7+8, 2+3+4+8`
- treadling: `1-4, 1, 2, 5-8, 5, 6`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 53%; single cloth yes
- evidence: printed area 16x16, repeat 12x12, 56% of repeat cells printed more than once, 0 disagreeing cells

#### `oelsner-863` Crepe, Oelsner 863
- VERBATIM; OEL p.179 Fig. 863; 12 shafts, 12 treadles, repeat 12 ends x 12 picks
- threading: `1-12`
- tie-up: `3+4+6+10+11+12, 3+4+5+9+11+12, 1+4+5+7+8+10, 2+3+6+7+8+12, 1+2+3+6+7+9, 1+2+4+5+8+11, 4+5+6+9+10+12, 3+5+6+9+10+11, 1+2+4+7+10+11, 1+2+6+8+9+12, 1+3+7+8+9+12, 2+5+7+8+10+11`
- treadling: `1-12`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 50%; single cloth yes
- evidence: printed area 16x16, repeat 12x12, 56% of repeat cells printed more than once, 0 disagreeing cells

#### `oelsner-865` Crepe, Oelsner 865
- VERBATIM; OEL p.179 Fig. 865; 6 shafts, 6 treadles, repeat 12 ends x 12 picks
- threading: `1-3, 1, 4-6, 2, 3, 6, 4, 5`
- tie-up: `1+5+6, 1+4+6, 1+2+3, 3+4+5, 2+4+5, 2+3+6`
- treadling: `1-5, 3, 1, 2, 6, 4-6`
- check: every thread interlaces; max warp float 4, max weft float 4; warp-up 50%; single cloth yes
- evidence: printed area 16x16, repeat 12x12, 56% of repeat cells printed more than once, 0 disagreeing cells

#### `oelsner-920` Crepe from 8-leaf satin
- VERBATIM; OEL p.185 Fig. 920; 8 shafts, 8 treadles, repeat 8 ends x 8 picks
- threading: `1-8`
- tie-up: `1+2+4+5, 1+2+6+7, 3+4+6+7, 1+3+4+8, 1+5+6+8, 2+3+5+6, 2+3+7+8, 4+5+7+8`
- treadling: `1-8`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 50%; single cloth yes
- evidence: printed area 16x16, repeat 8x8, 100% of repeat cells printed more than once, 0 disagreeing cells

#### `oelsner-1005` Crepe by transposition, checkerboard method
- VERBATIM; OEL p.194 Fig. 1005; 6 shafts, 6 treadles, repeat 8 ends x 8 picks
- threading: `1-5, 2, 3, 6`
- tie-up: `1+2+4, 1+2+5, 3+4+6, 1+3+4, 2+5+6, 3+5+6`
- treadling: `1-5, 2, 3, 6`
- check: every thread interlaces; max warp float 2, max weft float 2; warp-up 50%; single cloth yes
- evidence: printed area 16x16, repeat 8x8, 100% of repeat cells printed more than once, 0 disagreeing cells

#### `oelsner-1006` Crepe by transposition
- VERBATIM; OEL p.194 Fig. 1006; 6 shafts, 6 treadles, repeat 8 ends x 8 picks
- threading: `1-4, 1, 5, 6, 4`
- tie-up: `1+2+5, 1+5+6, 4+5+6, 3+4+6, 1+2+3, 2+3+4`
- treadling: `1-4, 1, 5, 6, 4`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 50%; single cloth yes
- evidence: printed area 16x16, repeat 8x8, 100% of repeat cells printed more than once, 0 disagreeing cells

#### `oelsner-1009` Crepe by transposition
- VERBATIM; OEL p.194 Fig. 1009; 8 shafts, 8 treadles, repeat 8 ends x 8 picks
- threading: `1-8`
- tie-up: `1+2+3+4, 1+2+3+5, 1+2+5+6, 1+5+6+7, 2+3+4+8, 3+4+7+8, 4+6+7+8, 5+6+7+8`
- treadling: `1-8`
- check: every thread interlaces; max warp float 4, max weft float 4; warp-up 50%; single cloth yes
- evidence: printed area 16x16, repeat 8x8, 100% of repeat cells printed more than once, 0 disagreeing cells

#### `oelsner-937` Crepe, float group in satin order
- VERBATIM; OEL p.187 Fig. 937; 10 shafts, 10 treadles, repeat 10 ends x 10 picks
- threading: `1-10`
- tie-up: `3+4+5+7+9, 2+4+5+6+10, 1+3+5+9+10, 1+2+6+8+10, 1+5+6+7+9, 2+4+6+7+8, 1+2+3+5+7, 2+3+4+8+10, 1+3+7+8+9, 4+6+8+9+10`
- treadling: `1-10`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 50%; single cloth yes
- evidence: printed area 16x16, repeat 10x10, 84% of repeat cells printed more than once, 0 disagreeing cells

#### `oelsner-942` Crepe, float group in satin order
- VERBATIM; OEL p.187 Fig. 942; 10 shafts, 10 treadles, repeat 10 ends x 10 picks
- threading: `1-10`
- tie-up: `1+2+4+5+9, 1+3+4+6+10, 1+5+7+8+10, 2+6+7+9+10, 1+3+4+6+7, 2+3+5+6+8, 2+3+7+9+10, 1+2+4+8+9, 3+5+6+8+9, 4+5+7+8+10`
- treadling: `1-10`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 50%; single cloth yes
- evidence: printed area 16x16, repeat 10x10, 84% of repeat cells printed more than once, 0 disagreeing cells

#### `oelsner-596` Plaited/braided (entwining) twill, large
- VERBATIM; OEL p.123 Fig. 596; 16 shafts, 16 treadles, repeat 24 ends x 24 picks
- threading: `1-12, 2, 1, 13, 10, 11, 14, 7, 8, 15, 4, 5, 16`
- tie-up: `3+4+5+9+10+11+13+15, 4+5+6+10+11+12+14+16, 2+5+6+7+11+12+14, 1+2+3+6+7+8+12+14, 1+2+7+8+9+13+15+16, 1+5+8+9+10+13+16, 4+5+6+9+10+11+13+16, 3+4+5+10+11+12+14+15, 2+3+4+8+11+12+15, 1+2+3+7+8+9+12+15, 1+2+6+7+8+13+14+16, 1+5+6+7+11+14+16, 2+3+4+8+9+10+15, 1+5+6+7+10+13+16, 2+3+4+7+11+12+14, 1+4+8+9+10+13+15`
- treadling: `1-12, 2, 1, 13, 10, 11, 14, 7, 8, 15, 4, 5, 16`
- check: every thread interlaces; max warp float 4, max weft float 4; warp-up 49%; single cloth yes
- evidence: 36x36 printed, repeat 24x24, 75% redundant, 0 disagreeing
- note: 16 shafts; the true plaited twill

#### `oelsner-599` Interlacing diamond twill
- VERBATIM; OEL p.123 Fig. 599; 16 shafts, 16 treadles, repeat 16 ends x 16 picks
- threading: `1-16`
- tie-up: `1+3+4+8+12+13+16, 2+3+7+11+12+14+15, 2+6+10+11+15+16, 1+5+9+10+12+16, 1+2+4+8+9+13, 2+3+7+8+10+14, 3+4+6+7+10+11+15, 4+5+8+9+11+12+16, 1+5+6+8+9+12+13, 2+6+7+10+11+13+14, 3+7+9+10+14+15, 4+8+9+13+15+16, 1+5+7+8+12+16, 1+2+6+7+11+15, 2+3+5+6+10+14+15, 1+4+5+9+13+14+16`
- treadling: `1-16`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 41%; single cloth yes
- evidence: 24x24 printed, repeat 16x16, 75% redundant, 0 disagreeing

#### `oelsner-586` Basket/braided twill
- VERBATIM; OEL p.122 Fig. 586; 7 shafts, 7 treadles, repeat 8 ends x 8 picks
- threading: `1-5, 2, 6, 7`
- tie-up: `1+6+7, 1+2+7, 1+2+3+5+6, 2+4+5, 3+4+5, 2+3+4, 2+6+7`
- treadling: `1-6, 3, 7`
- check: every thread interlaces; max warp float 5, max weft float 5; warp-up 53%; single cloth yes
- evidence: printed area 16x16, repeat 8x8, 100% of repeat cells printed more than once, 0 disagreeing cells

#### `oelsner-587` Braided twill, weft-emphasis
- VERBATIM; OEL p.122 Fig. 587; 6 shafts, 6 treadles, repeat 8 ends x 8 picks
- threading: `1-4, 1, 5, 3, 6`
- tie-up: `1, 2+4+6, 3, 4+5+6, 2+4+5, 2+5+6`
- treadling: `1-4, 1, 5, 3, 6`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 31%; single cloth yes
- evidence: printed area 16x16, repeat 8x8, 100% of repeat cells printed more than once, 0 disagreeing cells

#### `oelsner-588` Braided twill, 6-shaft
- VERBATIM; OEL p.122 Fig. 588; 6 shafts, 6 treadles, repeat 8 ends x 8 picks
- threading: `1-6, 3, 4`
- tie-up: `1+2+3, 2+6, 1+5, 1+2+4, 2+3+4+6, 1+3+4+5`
- treadling: `1-4, 1, 5, 6, 4`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 50%; single cloth yes
- evidence: 16x16 printed, repeat 8x8, 100% redundant, 0 disagreeing

#### `oelsner-589` Braided twill, weft-emphasis 10-end
- VERBATIM; OEL p.122 Fig. 589; 8 shafts, 8 treadles, repeat 10 ends x 10 picks
- threading: `1-6, 3, 2, 7, 8`
- tie-up: `1+3+5, 4+6+8, 1+5+7, 2+6+8, 1+3+7+8, 2+4+8, 3+5+7, 2+4+5+6`
- treadling: `1-6, 3, 2, 7, 8`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 38%; single cloth yes
- evidence: printed area 20x20, repeat 10x10, 100% of repeat cells printed more than once, 0 disagreeing cells

#### `oelsner-591` Braided twill 12-end
- VERBATIM; OEL p.122 Fig. 591; 9 shafts, 9 treadles, repeat 12 ends x 12 picks
- threading: `1-8, 5-3, 9`
- tie-up: `1+2+3+5, 2+3+4+6+8+9, 1+3+4+5+7, 2+4+5+6+8+9, 3+5+7+8, 4+6+7+8, 3+5+6+7, 1+3+5+9, 1+2+4+9`
- treadling: `1-7, 4-2, 8, 9`
- check: every thread interlaces; max warp float 5, max weft float 5; warp-up 57%; single cloth yes
- evidence: 18x18 printed, 75% redundant, 0 disagreeing

#### `oelsner-592` Braided twill 12-end
- VERBATIM; OEL p.122 Fig. 592; 11 shafts, 11 treadles, repeat 12 ends x 12 picks
- threading: `1-7, 2, 8-11`
- tie-up: `1+2+6+8+9+11, 1+2+3+7+8, 2+3+4+6+7+11, 1+3+4+5+7+10, 4+5+6+9+11, 3+5+6+7+8+10, 2+3+4+6+7+9, 1+2+4+8+9+11, 1+3+5+8+10+11, 4+6+9+10+11, 1+5+7+8+9+10`
- treadling: `1-7, 2, 8-11`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 51%; single cloth yes
- evidence: printed area 24x24, repeat 12x12, 100% of repeat cells printed more than once, 0 disagreeing cells

#### `oelsner-594` Interlaced line twill on open ground
- VERBATIM; OEL p.122 Fig. 594; 16 shafts, 16 treadles, repeat 16 ends x 16 picks
- threading: `1-16`
- tie-up: `1+7+11, 2+8+12+16, 3+9+13+15, 4+10+14, 3+5+11+13, 2+6+12, 1+5+7+11, 4+8+10+16, 3+9+15, 2+8+10+14, 1+7+11+13, 6+12+16, 5+7+13+15, 4+8+14, 3+5+9+15, 2+6+10+16`
- treadling: `1-16`
- check: every thread interlaces; max warp float 5, max weft float 5; warp-up 23%; single cloth yes
- evidence: printed area 24x24, repeat 16x16, 75% of repeat cells printed more than once, 0 disagreeing cells

#### `oelsner-595` Interlaced twill 16-end on 8 shafts
- VERBATIM; OEL p.122 Fig. 595; 8 shafts, 10 treadles, repeat 16 ends x 16 picks
- threading: `1-4, 1, 2, 5-8, 4, 3, 7, 8, 5, 6`
- tie-up: `1+4+6+7, 3+4+5+6, 2+3+5+7, 1+2+7+8, 1+4+5+8, 1+3+6+7, 2+3+5+8, 1+4+6+8, 2+3+6+7, 2+4+5+8`
- treadling: `1-5, 2, 6, 4, 7, 2, 8, 4, 9, 2, 10, 4`
- check: every thread interlaces; max warp float 3, max weft float 2; warp-up 50%; single cloth yes
- evidence: printed area 24x24, repeat 16x16, 75% of repeat cells printed more than once, 0 disagreeing cells

#### `oelsner-580` Twills in opposite directions, 9 shafts
- VERBATIM; OEL p.121 Fig. 580; 9 shafts, 10 treadles, repeat 16 ends x 16 picks
- threading: `1-9, 3, 2, 5, 4, 7, 6, 9`
- tie-up: `1+4+5+8+9, 1+2+4+7+8, 2+3+6+7, 3+4+6+9, 1+2+5+6+8, 1+3+4+7+8, 3+5+6+9, 1+2+5+7+8, 3+4+7+9, 1+2+5+6+9`
- treadling: `1-4, 1, 5, 3, 6, 1, 7, 3, 8, 1, 9, 3, 10`
- check: every thread interlaces; max warp float 3, max weft float 4; warp-up 50%; single cloth yes
- evidence: full repeat printed once, so no redundancy check; printed area equals the stated repeat; grid registered at high contrast

#### `oelsner-581` Twills in opposite directions, 14 shafts
- VERBATIM; OEL p.121 Fig. 581; 14 shafts, 14 treadles, repeat 18 ends x 18 picks
- threading: `1-6, 1, 7, 8, 4, 9, 10, 1, 11, 12, 4, 13, 14`
- tie-up: `1+2+3+5+6+9+10+13+14, 2+3+4+6+9+10+13, 3+4+5+8+9+12+13, 2+4+5+6+7+8+11+12, 1+2+3+5+6+8+11+12, 1+2+6+7+10+11+14, 1+5+7+8+9+10+13+14, 4+5+6+7+8+10+13+14, 2+3+4+7+9+10+11+12, 1+2+3+7+8+9+10+12, 1+5+6+9+11+12+13+14, 4+5+6+9+10+11+12+14, 2+3+4+7+8+11+13+14, 1+3+7+8+11+12+13+14`
- treadling: `1-8, 3, 9, 10, 6, 11, 12, 3, 13, 14, 6`
- check: every thread interlaces; max warp float 4, max weft float 5; warp-up 54%; single cloth yes
- evidence: full repeat printed once, so no redundancy check; printed area equals the stated repeat; grid registered at high contrast

#### `oelsner-576` Twills in opposite directions, 12 shafts
- VERBATIM; OEL p.121 Fig. 576; 12 shafts, 12 treadles, repeat 12 ends x 12 picks
- threading: `1-12`
- tie-up: `4+6+9+10+12, 5+7+10+11, 4+6+8+11+12, 1+3+5+7+9+12, 1+2+4+8+10, 2+3+9+11, 3+4+8+10+12, 1+4+5+7+9+11, 2+5+6+8+12, 1+3+6+7, 2+4+7+8+12, 1+3+5+8+9+11`
- treadling: `1-12`
- check: every thread interlaces; max warp float 5, max weft float 5; warp-up 42%; single cloth yes
- evidence: 18x18 printed, repeat 12x12, 75% redundant, 0 disagreeing

#### `oelsner-583` Twills in opposite directions, 24 shafts
- VERBATIM; OEL p.121 Fig. 583; 24 shafts, 24 treadles, repeat 24 ends x 24 picks
- threading: `1-24`
- tie-up: `1+2+3+7+8+9+11+12+13+16+17+18+21+22+23, 2+3+4+8+9+10+12+16+17+18+20+21+22, 1+3+4+5+9+10+11+13+14+15+19+20+21, 1+2+4+5+6+10+11+12+14+15+18+19+20+24, 1+3+5+6+7+11+12+13+15+17+18+19+23+24, 3+4+6+7+8+12+13+14+16+17+18+22+23+24, 3+4+5+7+8+9+13+14+15+17+21+22+23, 1+2+6+8+9+10+14+15+16+20+21+22+24, 1+2+5+6+7+9+10+11+15+16+17+19+20+21+24, 1+2+4+5+6+10+11+12+16+17+18+20+24, 3+4+5+9+11+12+13+17+18+19+21+22+23, 2+3+4+8+9+10+12+13+14+18+19+20+22+23, 1+2+3+7+8+9+11+13+14+15+19+20+21+23, 1+2+6+7+8+11+12+14+15+16+20+21+22+24, 1+5+6+7+11+12+13+15+16+17+21+22+23, 4+5+6+8+9+10+14+16+17+18+22+23+24, 1+3+4+5+8+9+10+13+14+15+17+18+19+23+24, 1+2+4+8+9+10+12+13+14+18+19+20+24, 1+2+3+5+6+7+11+12+13+17+19+20+21, 2+3+4+6+7+10+11+12+16+17+18+20+21+22, 3+4+5+7+9+10+11+15+16+17+19+21+22+23, 4+5+6+8+9+10+14+15+16+19+20+22+23+24, 1+5+6+7+9+13+14+15+19+20+21+23+24, 1+2+6+7+8+12+13+14+16+17+18+22+24`
- treadling: `1-24`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 57%; single cloth yes
- evidence: full repeat printed once, so no redundancy check; printed area equals the stated repeat; grid registered at high contrast

#### `oelsner-582` Open diamond twill lines, 14 shafts
- VERBATIM; OEL p.121 Fig. 582; 14 shafts, 15 treadles, repeat 24 ends x 24 picks
- threading: `1-4, 1, 5, 3, 6, 1, 7, 3, 8, 1, 9, 3, 10, 1, 11, 3, 12, 1, 13, 3, 14`
- tie-up: `1, 2+5+7+9+10+12+14, 3, 2+4+6+8+10+11+13, 4+5+7+9+11+12+14, 2+5+6+8+10+12+13, 4+6+7+9+11+13+14, 2+5+7+8+10+12+14, 2+4+6+8+9+11+13, 4+5+7+9+10+12+14, 2+5+6+8+10+11+13, 3+5, 4+6+7+9+11+12+14, 2+5+7+8+10+12+13, 4+6+8+9+11+13+14`
- treadling: `1-4, 1, 5, 3, 6, 1, 7, 3, 8, 1, 9, 3, 10, 1, 11-13, 1, 14, 3, 15`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 27%; single cloth yes
- evidence: full repeat printed once, so no redundancy check; printed area equals the stated repeat; grid registered at high contrast

#### `oelsner-579` Twills in opposite directions, blocks
- VERBATIM; OEL p.121 Fig. 579; 12 shafts, 12 treadles, repeat 12 ends x 12 picks
- threading: `1-12`
- tie-up: `3+4+5+7+8+9+11, 4+6+7+8+10+11+12, 1+5+6+7+9+10+11, 1+2+6+8+9+10+12, 1+3+7+8+9+11+12, 2+3+4+8+10+11+12, 1+2+3+5+9+10+11, 1+2+4+5+6+10+12, 1+3+4+5+7+11+12, 2+3+4+6+7+8+12, 1+2+3+5+6+7+9, 2+4+5+6+8+9+10`
- treadling: `1-12`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 58%; single cloth yes
- evidence: 16x16 printed, repeat 12x12, 56% redundant, 0 disagreeing

#### `oelsner-604` Twill with braided ground
- VERBATIM; OEL p.125 Fig. 604; 12 shafts, 22 treadles, repeat 12 ends x 22 picks
- threading: `1-12`
- tie-up: `1+5+8+9+10, 1+2+6+7+9, 1+3+7+8+12, 2+3+4+7+11, 2+3+5+6+10, 1+2+4+5+6+9, 3+4+5+7+8+12, 3+4+6+7+11, 2+3+5+6+7+10, 1+4+5+6+8+9, 4+5+7+8+12, 3+6+7+8+11, 2+3+7+9+10, 1+3+4+8+9, 1+2+5+9+12, 1+2+6+10+11, 2+3+7+10+11+12, 1+4+8+9+11+12, 1+5+9+10+12, 1+2+6+9+10+11, 3+7+8+10+11+12, 4+8+9+11+12`
- treadling: `1-22`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 45%; single cloth yes
- evidence: 33% redundant, 0 disagreeing

#### `oelsner-608` Braided fancy twill, 32 shafts
- VERBATIM; OEL p.126 Fig. 608; 32 shafts, 32 treadles, repeat 32 ends x 32 picks
- threading: `1-32`
- tie-up: `1+5+6+7+11+12+13+17+21+22+23+25+29+30+31, 2+6+7+8+12+13+14+18+21+22+24+26+29+30+32, 3+7+8+9+13+14+15+19+21+23+24+27+29+31+32, 4+8+9+10+14+15+16+20+22+23+24+28+30+31+32, 1+2+3+5+9+10+11+15+16+17+21+25+26+27+29, 2+4+6+10+11+12+16+17+18+22+25+26+28+30, 1+3+4+7+11+12+13+17+18+19+23+25+27+28+31, 2+3+4+8+12+13+14+18+19+20+24+26+27+28+32, 1+5+6+7+9+13+14+15+19+20+21+25+29+30+31, 2+5+6+8+10+14+15+16+20+21+22+26+29+30+32, 3+5+7+8+11+15+16+17+21+22+23+27+29+31+32, 4+6+7+8+12+16+17+18+22+23+24+28+30+31+32, 1+2+3+5+9+10+11+13+17+18+19+23+24+25+29, 1+2+4+6+9+10+12+14+18+19+20+24+25+26+30, 1+3+4+7+9+11+12+15+19+20+21+25+26+27+31, 2+3+4+8+10+11+12+16+20+21+22+26+27+28+32, 1+5+6+7+9+13+14+15+17+21+22+23+27+28+29, 2+5+6+8+10+13+14+16+18+22+23+24+28+29+30, 3+5+7+8+11+13+15+16+19+23+24+25+29+30+31, 4+6+7+8+12+14+15+16+20+24+25+26+30+31+32, 1+5+9+10+11+13+17+18+19+21+25+26+27+31+32, 2+6+9+10+12+14+17+18+20+22+26+27+28+32, 3+7+9+11+12+15+17+19+20+23+27+28+29, 3+4+8+10+11+12+16+18+19+20+24+28+29+30, 4+5+9+13+14+15+17+21+22+23+25+29+30+31, 4+6+10+13+14+16+18+21+22+24+26+30+31+32, 1+5+6+7+11+13+15+16+19+21+23+24+27+31+32, 1+2+7+8+12+14+15+16+20+22+23+24+28+32, 1+3+7+8+9+13+17+18+19+21+25+26+27+29, 2+3+4+9+10+14+17+18+20+22+25+26+28+30, 3+4+5+9+10+11+15+17+19+20+23+25+27+28+31, 4+5+6+10+11+12+16+18+19+20+24+26+27+28+32`
- treadling: `1-32`
- check: every thread interlaces; max warp float 5, max weft float 5; warp-up 46%; single cloth yes
- evidence: full repeat printed once, so no redundancy check; printed area equals the stated repeat; grid registered at high contrast

#### `oelsner-613` Braided steep twill, 24 shafts
- VERBATIM; OEL p.127 Fig. 613; 24 shafts, 24 treadles, repeat 24 ends x 48 picks
- threading: `1-24`
- tie-up: `4+7+10+14+15+16+17+21+22+23+24, 1+4+8+9+10+11+15+16+17+18+22, 2+5+9+10+11+12+16+17+18+19+23, 3+4+5+6+10+11+12+13+17+20+23, 4+5+6+7+11+12+13+14+18+21+24, 1+5+6+7+8+12+15+18+22+23+24, 1+2+6+7+8+9+13+16+19+23+24, 1+2+3+7+10+13+17+18+19+20+24, 1+2+3+4+8+11+14+18+19+20+21, 2+5+8+12+13+14+15+19+20+21+22, 3+6+9+13+14+15+16+20+21+22+23, 3+7+8+9+10+14+15+16+17+21+24, 2+3+4+5+9+10+11+12+16+19+22, 4+5+6+7+11+14+17+21+22+23+24, 1+2+6+9+12+16+17+18+19+23+24, 1+4+7+11+12+13+14+18+19+20+21, 2+6+7+8+9+13+14+15+16+20+23, 1+2+3+4+8+9+10+11+15+18+21, 3+4+5+6+10+13+16+20+21+22+23, 1+5+8+11+15+16+17+18+22+23+24, 3+6+10+11+12+13+17+18+19+20+24, 1+5+6+7+8+12+13+14+15+19+22, 1+2+3+7+8+9+10+14+17+20+24, 2+3+4+5+9+12+15+19+20+21+22`
- treadling: `1-12, 2, 13, 4, 14, 6, 15, 8, 16, 10, 17, 12, 18, 13, 19, 14, 20, 15, 21, 16, 22, 17, 23, 18, 24, 19, 1, 20, 3, 21, 5, 22, 7, 23, 9, 24, 11`
- check: every thread interlaces; max warp float 4, max weft float 4; warp-up 46%; single cloth yes
- evidence: full repeat printed once, so no redundancy check; printed area equals the stated repeat; grid registered at high contrast

#### `oelsner-572` Twill combined with crepe, 24 shafts
- VERBATIM; OEL p.120 Fig. 572; 24 shafts, 40 treadles, repeat 24 ends x 48 picks
- threading: `1-24`
- tie-up: `1+3+4+5+9+11+12+13+17+19+20+21+23+24, 1+4+5+8+9+12+13+16+17+20+21+24, 1+2+5+7+8+9+13+15+16+17+20+21+22+24, 1+2+6+7+8+9+14+15+16+17+21+22, 1+2+3+5+10+11+12+13+18+19+21+22+23, 2+3+6+10+11+12+14+18+19+20+22+23, 2+3+4+6+7+10+11+14+15+18+19+22+23+24, 3+4+6+7+8+10+14+15+16+18+23+24, 1+2+4+5+6+8+9+13+15+16+17+21+24, 1+2+5+6+8+9+14+15+16+17+22+23, 1+2+3+5+6+7+10+11+12+13+18+19+20+21, 2+3+6+7+10+11+12+14+18+19+20+22, 2+3+4+6+7+8+10+11+14+15+18+19+22+23, 3+4+7+8+10+14+15+16+18+22+23+24, 1+3+4+5+7+8+9+11+12+13+17+19+20+21, 1+4+5+6+8+9+10+13+15+16+17+21+23+24, 1+5+6+9+10+14+15+16+17+22+23+24, 2+3+5+6+7+9+10+11+13+18+19+20+21, 2+3+4+6+7+10+11+14+18+19+20+22, 2+3+6+7+8+10+11+12+14+15+18+19+22+23, 2+7+8+11+12+14+15+16+18+22+23+24, 1+5+8+9+10+12+13+14+16+17+21+23+24, 1+6+7+9+10+13+14+16+17+22+23+24, 2+3+4+5+9+10+11+13+14+15+18+19+20+21, 2+3+4+6+10+11+14+15+18+19+20+22, 2+3+6+7+10+11+12+14+15+16+18+19+22+23, 2+6+7+8+11+12+15+16+18+22+23+24, 1+3+4+5+9+11+12+13+15+16+17+19+20+21, 1+5+7+8+9+12+13+14+16+17+18+21+23+24, 1+6+7+8+9+13+14+17+18+22+23+24, 2+3+4+5+10+11+13+14+15+17+18+19+21, 2+3+4+6+10+11+12+14+15+18+19+22, 2+3+6+7+10+11+14+15+16+18+19+20+22+23, 2+6+7+8+10+15+16+19+20+22+23+24, 1+5+7+8+9+13+16+17+18+20+21+22+24, 1+6+7+8+9+14+15+17+18+21+22+24, 2+3+4+5+10+11+12+13+17+18+19+21+22+23, 2+3+4+6+10+11+12+14+18+19+22+23, 2+3+6+7+10+11+14+15+18+19+20+22+23+24, 2+6+7+8+10+14+15+16+19+20+23+24`
- treadling: `1-8, 1, 2, 9-15, 2, 16-21, 15, 2, 22-28, 2, 29-34, 28, 2, 35-40`
- check: every thread interlaces; max warp float 5, max weft float 4; warp-up 54%; single cloth yes
- evidence: full repeat printed once, so no redundancy check; printed area equals the stated repeat; grid registered at high contrast

#### `oelsner-369` Curved (undulating) herringbone twill, 12 shafts
- VERBATIM; OEL p.77 Fig. 369; 12 shafts, 12 treadles, repeat 56 ends x 12 picks
- threading: `1-6, 1, 7, 8, 2, 9, 9, 3, 3, 10, 10, 4, 4, 11, 5, 12, 6, 7, 2-4, 12, 7, 4, 9, 7-3, 9, 2, 8, 7, 7, 1, 1, 6, 6, 12, 12, 5, 11, 4, 10, 3, 2, 7-5, 10`
- tie-up: `1+2+3+7+8+12, 1+5+6+7+8+9, 1+2+6+7+11+12, 1+4+5+6+8+12, 5+6+7+10+11+12, 1+3+4+5+11+12, 4+5+6+9+10+11, 2+3+4+10+11+12, 3+4+5+8+9+10, 2+3+7+9+10+11, 1+2+3+4+8+9, 2+6+7+8+9+10`
- treadling: `1-12`
- check: every thread interlaces; max warp float 4, max weft float 8; warp-up 50%; single cloth yes **long floats**
- evidence: 56x36 printed, repeat 56x12, 100% redundant; 3 of 2016 disagreed and were settled by majority

#### `oelsner-371` Undulating twill
- VERBATIM; OEL p.79 Fig. 371; 16 shafts, 15 treadles, repeat 16 ends x 16 picks
- threading: `1-16`
- tie-up: `1+2+4+6+8+10+13+14, 2+3+6+7+10+11+14+15, 3+4+7+9+11+13+15+16, 1+4+5+7+8+11+12+16, 1+2+5+6+8+10+12+14, 2+3+6+7+9+12+13+16, 1+3+4+7+8+11+13+15, 1+2+4+5+8+9+13+14, 2+5+6+9+10+12+14+16, 1+3+5+7+8+11+12+15, 3+4+8+9+12+13+15+16, 2+4+6+9+10+13+14+16, 1+4+5+8+10+11+14+15, 3+5+7+9+11+12+15+16, 1+5+6+9+10+12+13+16`
- treadling: `1-9, 2, 10-15`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 50%; single cloth yes
- evidence: full repeat printed once, so no redundancy check; printed area equals the stated repeat; grid registered at high contrast

#### `oelsner-372` Undulating twill, graded
- VERBATIM; OEL p.79 Fig. 372; 16 shafts, 16 treadles, repeat 16 ends x 16 picks
- threading: `1-16`
- tie-up: `1+3+4+7+8+11+13+14+15+16, 1+2+4+8+12+14+15+16, 1+2+3+5+8+9+12+13+15+16, 1+2+3+4+6+9+13+16, 1+2+3+4+5+7+9+10+13+14, 2+3+4+5+6+8+10+14+16, 1+3+4+5+6+7+10+11+14+15, 2+4+5+6+7+8+11+15, 3+5+6+7+8+9+11+12+15+16, 4+6+7+8+9+10+12+16, 1+4+5+7+8+9+10+11+13+16, 1+5+8+9+10+11+12+14, 1+2+5+6+9+10+11+12+13+15, 2+6+8+10+11+12+13+14+16, 2+3+6+7+9+11+12+13+14+15, 3+7+10+12+13+14+15+16`
- treadling: `1-16`
- check: every thread interlaces; max warp float 5, max weft float 5; warp-up 57%; single cloth yes
- evidence: full repeat printed once, so no redundancy check; printed area equals the stated repeat; grid registered at high contrast

#### `oelsner-373` Undulating twill
- VERBATIM; OEL p.79 Fig. 373; 16 shafts, 15 treadles, repeat 16 ends x 16 picks
- threading: `1-16`
- tie-up: `1+4+5+8+10+11+14+15, 1+2+5+6+9+11+15, 2+3+6+7+11+12+15+16, 3+4+7+8+10+12+16, 1+4+5+8+9+12+13+16, 1+5+7+9+10+13+14, 1+2+5+6+10+11+14+15, 2+6+8+11+12+15+16, 2+3+6+7+9+12+13+16, 1+3+7+9+10+13+14, 3+4+7+8+10+11+14+15, 2+4+8+11+12+15+16, 1+2+5+6+9+13+15, 2+3+6+7+9+10+13+14, 3+4+7+8+10+14+16`
- treadling: `1-12, 5, 13-15`
- check: every thread interlaces; max warp float 5, max weft float 3; warp-up 47%; single cloth yes
- evidence: 24x24 printed, 75% redundant, 0 disagreeing

#### `oelsner-376` Undulating steep twill
- VERBATIM; OEL p.79 Fig. 376; 18 shafts, 54 treadles, repeat 18 ends x 54 picks
- threading: `1-18`
- tie-up: `1+3+4+5+6+7+12+13, 2+4+5+6+7+8+13+14, 3+5+6+7+8+9+14+15, 4+6+7+8+9+10+14+15+16, 5+7+8+9+10+11+15+16+17, 6+8+9+10+11+12+16+17+18, 1+7+10+11+12+13+16+17+18, 1+2+8+12+13+14+17+18, 1+2+3+9+14+15+18, 1+2+3+4+9+10+16+18, 1+2+3+4+5+10+11+17, 2+3+4+5+6+11+12+18, 1+3+4+5+6+7+11+12+13, 2+4+5+6+7+8+12+13+14, 3+5+6+7+8+9+13+14+15, 4+7+8+9+10+13+14+15+16, 5+9+10+11+14+15+16+17, 6+11+12+15+16+17+18, 1+6+7+13+15+16+17+18, 1+2+7+8+14+16+17+18, 1+2+3+8+9+15+17+18, 1+2+3+4+8+9+10+16+18, 1+2+3+4+5+9+10+11+17, 2+3+4+5+6+10+11+12+18, 1+4+5+6+7+10+11+12+13, 2+6+7+8+11+12+13+14, 3+8+9+12+13+14+15, 3+4+10+12+13+14+15+16, 4+5+11+13+14+15+16+17, 5+6+12+14+15+16+17+18, 1+5+6+7+13+15+16+17+18, 1+2+6+7+8+14+16+17+18, 1+2+3+7+8+9+15+17+18, 1+2+3+4+7+8+9+10+16, 3+4+5+8+9+10+11+17, 5+6+9+10+11+12+18, 1+7+9+10+11+12+13+18, 1+2+8+10+11+12+13+14, 2+3+9+11+12+13+14+15, 2+3+4+10+12+13+14+15+16, 3+4+5+11+13+14+15+16+17, 4+5+6+12+14+15+16+17+18, 1+4+5+6+7+13+16+17+18, 1+2+5+6+7+8+14+18, 2+3+6+7+8+9+15, 4+6+7+8+9+10+15+16, 5+7+8+9+10+11+16+17, 6+8+9+10+11+12+17+18, 1+7+9+10+11+12+13+17+18, 1+2+8+10+11+12+13+14+18, 1+2+3+9+11+12+13+14+15, 1+2+3+4+10+13+14+15+16, 2+3+4+5+11+15+16+17, 3+4+5+6+12+17+18`
- treadling: `1-54`
- check: every thread interlaces; max warp float 5, max weft float 5; warp-up 46%; single cloth yes
- evidence: 36x54 printed, 100% redundant, 0 disagreeing

#### `oelsner-375` Undulating twill, 24 shafts
- VERBATIM; OEL p.79 Fig. 375; 24 shafts, 48 treadles, repeat 24 ends x 48 picks
- threading: `1-24`
- tie-up: `3+5+6+7+8+9+12+13+14+15+20+21, 4+7+8+9+10+12+13+14+15+16+20+21+22, 5+9+10+11+13+14+15+16+17+21+22+23, 5+6+11+12+14+15+16+17+18+21+22+23+24, 1+6+7+13+15+16+17+18+19+22+23+24, 1+2+6+7+8+14+17+18+19+20+22+23+24, 1+2+3+8+9+15+19+20+21+23+24, 1+2+3+4+7+8+9+10+15+16+21+22+24, 1+2+3+4+5+8+9+10+11+16+17+23, 3+4+5+6+8+9+10+11+12+16+17+18+24, 1+5+6+7+9+10+11+12+13+17+18+19, 1+2+7+8+10+11+12+13+14+17+18+19+20, 2+3+9+11+12+13+14+15+18+19+20+21, 2+3+4+10+13+14+15+16+18+19+20+21+22, 3+4+5+11+15+16+17+19+20+21+22+23, 3+4+5+6+11+12+17+18+20+21+22+23+24, 1+4+5+6+7+12+13+19+21+22+23+24, 1+2+4+5+6+7+8+12+13+14+20+23+24, 1+2+3+5+6+7+8+9+13+14+15+21, 3+4+6+7+8+9+10+13+14+15+16+21+22, 5+7+8+9+10+11+14+15+16+17+22+23, 6+9+10+11+12+14+15+16+17+18+22+23+24, 1+7+11+12+13+15+16+17+18+19+23+24, 1+2+7+8+13+14+16+17+18+19+20+23+24, 1+2+3+8+9+15+17+18+19+20+21+24, 1+2+3+4+8+9+10+16+19+20+21+22+24, 1+2+3+4+5+9+10+11+17+21+22+23, 2+3+4+5+6+9+10+11+12+17+18+23+24, 1+3+4+5+6+7+10+11+12+13+18+19, 2+5+6+7+8+10+11+12+13+14+18+19+20, 3+7+8+9+11+12+13+14+15+19+20+21, 3+4+9+10+12+13+14+15+16+19+20+21+22, 4+5+11+13+14+15+16+17+20+21+22+23, 4+5+6+12+15+16+17+18+20+21+22+23+24, 1+5+6+7+13+17+18+19+21+22+23+24, 1+2+5+6+7+8+13+14+20+22+23+24, 1+2+3+6+7+8+9+14+15+21+23+24, 1+2+3+4+6+7+8+9+10+14+15+16+22, 3+4+5+7+8+9+10+11+15+16+17+22+23, 5+6+8+9+10+11+12+15+16+17+18+23+24, 1+7+9+10+11+12+13+16+17+18+19+23+24, 1+2+8+11+12+13+14+16+17+18+19+20+24, 1+2+3+9+13+14+15+17+18+19+20+21+24, 1+2+3+4+9+10+15+16+18+19+20+21+22, 1+2+3+4+5+10+11+17+19+20+21+22+23, 2+3+4+5+6+10+11+12+18+21+22+23+24, 1+3+4+5+6+7+11+12+13+19+23+24, 1+2+4+5+6+7+8+11+12+13+14+19+20`
- treadling: `1-48`
- check: every thread interlaces; max warp float 5, max weft float 5; warp-up 52%; single cloth yes
- evidence: full repeat printed once, so no redundancy check; printed area equals the stated repeat; grid registered at high contrast

#### `oelsner-377` Undulating twill on 20 shafts
- VERBATIM; OEL p.80 Fig. 377; 20 shafts, 26 treadles, repeat 40 ends x 40 picks
- threading: `1-4, 1-8, 5-12, 9-16, 13-20, 17-20`
- tie-up: `1+4+5+8+9+12+13+16+17+20, 1+3+5+6+9+10+13+15+17+18, 1+2+6+7+10+11+13+14+18+19, 2+4+7+8+11+12+14+16+19+20, 2+3+5+8+9+12+14+15+17+20, 3+4+6+7+10+11+15+16+18+19, 1+3+5+6+9+11+13+14+17+18, 1+2+6+7+9+10+14+15+18+19, 2+4+7+8+10+12+15+16+19+20, 2+3+5+8+10+11+13+16+17+20, 3+4+6+7+11+12+14+15+18+19, 1+2+5+6+9+11+13+14+17+19, 2+3+6+7+9+10+14+15+17+18, 3+4+7+8+10+12+15+16+18+20, 1+4+5+8+10+11+13+16+18+19, 2+3+6+7+11+12+14+15+19+20, 1+2+5+7+9+10+13+14+17+19, 2+3+5+6+10+11+14+15+17+18, 3+4+6+8+11+12+15+16+18+20, 1+4+6+7+9+12+13+16+18+19, 2+3+7+8+10+11+14+15+19+20, 1+2+5+7+9+10+13+15+17+18, 2+3+5+6+10+11+13+14+18+19, 3+4+6+8+11+12+14+16+19+20, 1+4+6+7+9+12+14+15+17+20, 2+3+7+8+10+11+15+16+18+19`
- treadling: `1-5, 2, 6, 4, 1, 7-10, 7, 11, 9, 1, 12-15, 12, 16, 14, 1, 17-20, 17, 21, 19, 1, 22-25, 22, 26, 24`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 50%; single cloth yes
- evidence: full repeat printed once, so no redundancy check; printed area equals the stated repeat; grid registered at high contrast

#### `oelsner-378` Undulating twill
- VERBATIM; OEL p.80 Fig. 378; 16 shafts, 16 treadles, repeat 16 ends x 16 picks
- threading: `1-16`
- tie-up: `2+3+4+8+12+15+16, 2+3+4+6+7+11+14+15+16, 3+4+5+7+10+13+14+15, 1+3+4+5+8+9+12+13+14, 1+4+5+6+9+11+12+13+16, 2+5+6+7+11+12+13+15, 3+6+7+8+10+11+12+14+15, 4+7+8+10+11+12+16, 1+5+9+10+11+13+14, 2+6+7+9+10+11+13+14+15, 3+6+8+9+10+14+15+16, 1+4+5+8+9+10+12+15+16, 1+2+4+7+8+9+12+13+16, 1+2+6+7+8+11+14+16, 1+2+3+5+6+7+10+14+15, 1+2+3+5+6+9+13`
- treadling: `1-16`
- check: every thread interlaces; max warp float 6, max weft float 3; warp-up 52%; single cloth yes
- evidence: 32x32 printed, 100% redundant, 0 disagreeing

#### `oelsner-379` Undulating twill
- VERBATIM; OEL p.80 Fig. 379; 16 shafts, 16 treadles, repeat 16 ends x 16 picks
- threading: `1-16`
- tie-up: `1+4+5+6+9+10+11, 2+6+7+8+11+12+13+16, 2+3+8+9+10+13+14+16, 1+3+4+10+11+14+15, 1+3+4+5+11+12+15, 1+4+5+6+12+13+15, 2+4+5+6+7+13+16, 2+5+6+7+8+13+14+16, 2+3+5+6+7+8+9+14+16, 1+3+6+7+8+9+10+14+15, 1+3+4+7+8+9+10+11+15, 1+4+8+9+10+11+12+15, 2+4+5+10+11+12+13+16, 2+5+6+12+13+14+16, 2+3+6+7+14+15, 1+3+4+7+8+9+16`
- treadling: `1-16`
- check: every thread interlaces; max warp float 5, max weft float 6; warp-up 48%; single cloth yes
- evidence: 32x32 printed, 100% redundant, 0 disagreeing

#### `oelsner-642` Point diaper
- VERBATIM; OEL p.136 Fig. 642; 13 shafts, 13 treadles, repeat 13 ends x 24 picks
- threading: `1-13`
- tie-up: `1+2+5+6+9+10+13, 1+2+6+7+10+11+13, 3+4+5+7+8+11+12, 3+4+5+8+9+12+13, 1+3+4+5+9+10+13, 1+2+6+7+8+10+11, 2+3+6+7+8+11+12, 3+4+6+7+8+12+13, 1+4+5+9+10+11+13, 1+2+5+6+9+10+11, 2+3+6+7+9+10+11, 1+3+4+7+8+12+13, 1+4+5+8+9+12+13`
- treadling: `1-13, 12-2`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 54%; single cloth yes
- evidence: 26x37 printed; folds to 13 wide x 24 high, 1 disagreeing cell settled by majority
- note: Book text says 13x13; the printed chart folds to 13x24

#### `oelsner-652` Pointed diamond diaper, 12-end on 7 shafts
- VERBATIM; OEL p.138 Fig. 652; 7 shafts, 7 treadles, repeat 12 ends x 12 picks
- threading: `1-7, 6-2`
- tie-up: `1+2+3, 1+2+4, 1+3+5, 2+4+6, 3+5+7, 4+6+7, 5+6+7`
- treadling: `1-7, 6-2`
- check: every thread interlaces; max warp float 7, max weft float 7; warp-up 43%; single cloth yes
- evidence: printed area 22x22, repeat 12x12, 97% of repeat cells printed more than once, 0 disagreeing cells

#### `oelsner-657` Pointed diaper, 14-end on 8 shafts
- VERBATIM; OEL p.138 Fig. 657; 8 shafts, 8 treadles, repeat 14 ends x 14 picks
- threading: `1-8, 7-2`
- tie-up: `4+6+7+8, 3+5+7+8, 2+5+6+8, 1+5+6+7, 2+3+4+8, 1+3+4+7, 1+2+4+6, 1+2+3+5`
- treadling: `1-8, 7-2`
- check: every thread interlaces; max warp float 5, max weft float 5; warp-up 50%; single cloth yes
- evidence: printed area 22x22, repeat 14x14, 82% of repeat cells printed more than once, 0 disagreeing cells

#### `watson-77` Oatmeal crepe (No. 77)
- VERBATIM; WAT p.375 Fig. 418 No. 77; 9 shafts, 6 treadles, repeat 12 ends x 6 picks
- threading: `1-6, 1, 7, 5, 8, 3, 9`
- tie-up: `1+2+6+8, 2+5+7+8, 2+3+4+7, 1+4+7+9, 4+5+6+9, 3+6+8+9`
- treadling: `1-6`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 42%; single cloth yes
- evidence: cell-sampled and compared by eye with an enlargement (marked squares taken as warp up; Watson lets marks mean either system)

#### `watson-78` Oatmeal crepe (No. 78)
- VERBATIM; WAT p.375 Fig. 418 No. 78; 11 shafts, 8 treadles, repeat 12 ends x 10 picks
- threading: `1-6, 1, 7-11`
- tie-up: `2+3+4+7+10, 2+5+7+8+9, 1+2+6+9, 3+6+9+10+11, 4+5+6+8+11, 1+4+7+8, 1+2+3+9, 1+4+7+11`
- treadling: `1-7, 4, 5, 8`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 42%; single cloth yes
- evidence: cell-sampled and compared by eye with an enlargement (marked squares taken as warp up; Watson lets marks mean either system)

#### `watson-79` Oatmeal crepe (No. 79)
- VERBATIM; WAT p.375 Fig. 418 No. 79; 12 shafts, 12 treadles, repeat 12 ends x 12 picks
- threading: `1-12`
- tie-up: `1+2+4+6+9+10, 1+2+3+5+8+11, 2+3+6+7+10+12, 1+4+5+7+9+12, 2+4+5+6+8+11, 1+3+5+6+9+10, 3+4+7+9+11+12, 2+5+8+10+11+12, 1+3+6+7+10+11, 1+4+6+8+9+12, 2+5+7+8+9+11, 3+4+7+8+10+12`
- treadling: `1-12`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 50%; single cloth yes
- evidence: cell-sampled and compared by eye with an enlargement (marked squares taken as warp up; Watson lets marks mean either system)

#### `watson-80` Granite weave (No. 80)
- VERBATIM; WAT p.375 Fig. 418 No. 80; 8 shafts, 8 treadles, repeat 8 ends x 8 picks
- threading: `1-8`
- tie-up: `2+3+7, 1+4+7+8, 1+4+5+6, 2+3+6, 2+6+7, 1+2+5+8, 3+4+5+8, 3+6+7`
- treadling: `1-8`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 44%; single cloth yes
- evidence: cell-sampled and compared by eye with an enlargement (marked squares taken as warp up; Watson lets marks mean either system)

#### `watson-84` Sponge weave on 10-thread sateen (No. 84)
- VERBATIM; WAT p.375 Fig. 418 No. 84; 10 shafts, 10 treadles, repeat 10 ends x 10 picks
- threading: `1-10`
- tie-up: `1+5+6+8+10, 1+3+4+8+9, 1+2+4+6+7, 4+5+7+9+10, 2+3+7+8+10, 1+3+5+6+10, 3+4+6+8+9, 1+2+6+7+9, 2+4+5+9+10, 2+3+5+7+8`
- treadling: `1-10`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 50%; single cloth yes
- evidence: cell-sampled and compared by eye with an enlargement (marked squares taken as warp up; Watson lets marks mean either system)

#### `watson-m` Interlacing twill, 22 ends on 16 healds
- VERBATIM; WAT p.61 Fig. 62 M; 16 shafts, 16 treadles, repeat 22 ends x 22 picks
- threading: `1-14, 9-4, 15, 16`
- tie-up: `1+2+3+7+11+12+13+15+16, 1+2+4+10+12+13+14+15+16, 1+3+4+5+9+10+11+13+14+15+16, 2+3+4+5+6+8+9+10+14+15+16, 3+4+5+6+7+9+15, 4+5+6+7+8+12, 1+5+6+7+8+9, 4+6+7+8+9+10+14, 3+4+5+7+8+9+10+11+13+14+15, 2+3+4+8+9+10+11+12+14+15+16, 1+2+3+9+10+11+12+13+15, 1+2+6+10+11+12+13+14+16, 1+3+9+11+12+13+14+15+16, 2+3+4+8+9+10+12+13+14+15+16, 1+2+3+4+5+9+10+11+13+14+15, 1+2+3+4+10+11+12+14+16`
- treadling: `1-14, 9-4, 15, 16`
- check: every thread interlaces; max warp float 5, max weft float 5; warp-up 56%; single cloth yes
- evidence: cell-sampled and compared by eye with an enlargement; factors to exactly the 16 healds the book states

#### `gebrochene-8` Gebrochene-style (irregularly reversed) twill, 8 shafts
- DERIVED; Rule: OEL pp.136,141 (vary the distance before reversing); 8 shafts, 8 treadles, repeat 90 ends x 90 picks
- threading: `1-8, 1-5, 4-2, 3-8, 7-5, 6-8, 1-3, 2, 1, 8, 1-8, 1-4, 3-1, 8-1, 8, 1-3, 2, 1, 8-5, 6-8, 7-2, 3-5, 4-1, 8-2`
- tie-up: `1+2+6+7, 2+3+7+8, 1+3+4+8, 1+2+4+5, 2+3+5+6, 3+4+6+7, 4+5+7+8, 1+5+6+8`
- treadling: `1-8, 1-5, 4-2, 3-8, 7-5, 6-8, 1-3, 2, 1, 8, 1-8, 1-4, 3-1, 8-1, 8, 1-3, 2, 1, 8-5, 6-8, 7-2, 3-5, 4-1, 8-2`
- check: every thread interlaces; max warp float 5, max weft float 5; warp-up 50%; single cloth yes
- note: UNCERTAIN that this matches any historic draft called gebrochene; own generation

#### `gebrochene-16` Gebrochene-style twill, 16 shafts
- DERIVED; same rule; 16 shafts, 16 treadles, repeat 146 ends x 146 picks
- threading: `1-16, 1-5, 4-1, 16, 1-9, 8-4, 5-13, 12-8, 9-16, 1-12, 11-1, 16-8, 9-13, 12-4, 5-9, 8-1, 16, 1-5, 4-1, 16-2`
- tie-up: `1+2+3+7+8+12+13+14, 2+3+4+8+9+13+14+15, 3+4+5+9+10+14+15+16, 1+4+5+6+10+11+15+16, 1+2+5+6+7+11+12+16, 1+2+3+6+7+8+12+13, 2+3+4+7+8+9+13+14, 3+4+5+8+9+10+14+15, 4+5+6+9+10+11+15+16, 1+5+6+7+10+11+12+16, 1+2+6+7+8+11+12+13, 2+3+7+8+9+12+13+14, 3+4+8+9+10+13+14+15, 4+5+9+10+11+14+15+16, 1+5+6+10+11+12+15+16, 1+2+6+7+11+12+13+16`
- treadling: `1-16, 1-5, 4-1, 16, 1-9, 8-4, 5-13, 12-8, 9-16, 1-12, 11-1, 16-8, 9-13, 12-4, 5-9, 8-1, 16, 1-5, 4-1, 16-2`
- check: every thread interlaces; max warp float 5, max weft float 5; warp-up 50%; single cloth yes
- note: UNCERTAIN name match

#### `advancing-8-5` Advancing twill, 5-end runs advancing 1, 8 shafts
- DERIVED; Rule: LEIGH; 8 shafts, 8 treadles, repeat 40 ends x 40 picks
- threading: `1-5, 2-6, 3-7, 4-8, 5-8, 1, 6-8, 1, 2, 7, 8, 1-3, 8, 1-4`
- tie-up: `1+2+6+7, 2+3+7+8, 1+3+4+8, 1+2+4+5, 2+3+5+6, 3+4+6+7, 4+5+7+8, 1+5+6+8`
- treadling: `1-5, 2-6, 3-7, 4-8, 5-8, 1, 6-8, 1, 2, 7, 8, 1-3, 8, 1-4`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 50%; single cloth yes

#### `advancing-12-5` Advancing twill, 5-end runs advancing 1, 12 shafts
- DERIVED; Rule: LEIGH; 12 shafts, 12 treadles, repeat 60 ends x 60 picks
- threading: `1-5, 2-6, 3-7, 4-8, 5-9, 6-10, 7-11, 8-12, 9-12, 1, 10-12, 1, 2, 11, 12, 1-3, 12, 1-4`
- tie-up: `1+2+6+7+9+10, 2+3+7+8+10+11, 3+4+8+9+11+12, 1+4+5+9+10+12, 1+2+5+6+10+11, 2+3+6+7+11+12, 1+3+4+7+8+12, 1+2+4+5+8+9, 2+3+5+6+9+10, 3+4+6+7+10+11, 4+5+7+8+11+12, 1+5+6+8+9+12`
- treadling: `1-5, 2-6, 3-7, 4-8, 5-9, 6-10, 7-11, 8-12, 9-12, 1, 10-12, 1, 2, 11, 12, 1-3, 12, 1-4`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 50%; single cloth yes

#### `advancing-16-5` Advancing twill, 5-end runs advancing 1, 16 shafts
- DERIVED; Rule: LEIGH; 16 shafts, 16 treadles, repeat 80 ends x 80 picks
- threading: `1-5, 2-6, 3-7, 4-8, 5-9, 6-10, 7-11, 8-12, 9-13, 10-14, 11-15, 12-16, 13-16, 1, 14-16, 1, 2, 15, 16, 1-3, 16, 1-4`
- tie-up: `1+2+3+7+8+12+13+14, 2+3+4+8+9+13+14+15, 3+4+5+9+10+14+15+16, 1+4+5+6+10+11+15+16, 1+2+5+6+7+11+12+16, 1+2+3+6+7+8+12+13, 2+3+4+7+8+9+13+14, 3+4+5+8+9+10+14+15, 4+5+6+9+10+11+15+16, 1+5+6+7+10+11+12+16, 1+2+6+7+8+11+12+13, 2+3+7+8+9+12+13+14, 3+4+8+9+10+13+14+15, 4+5+9+10+11+14+15+16, 1+5+6+10+11+12+15+16, 1+2+6+7+11+12+13+16`
- treadling: `1-5, 2-6, 3-7, 4-8, 5-9, 6-10, 7-11, 8-12, 9-13, 10-14, 11-15, 12-16, 13-16, 1, 14-16, 1, 2, 15, 16, 1-3, 16, 1-4`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 50%; single cloth yes

#### `advancing-point-8` Advancing points (4-shaft point advancing 1), 8 shafts
- DERIVED; Rule: advancing definition (HWG, LEIGH) applied to point units; 8 shafts, 8 treadles, repeat 48 ends x 48 picks
- threading: `1-4, 3, 2, 2-5, 4, 3, 3-6, 5, 4, 4-7, 6, 5, 5-8, 7, 6, 6-8, 1, 8, 7, 7, 8, 1, 2, 1, 8, 8, 1-3, 2, 1`
- tie-up: `1+2+6+7, 2+3+7+8, 1+3+4+8, 1+2+4+5, 2+3+5+6, 3+4+6+7, 4+5+7+8, 1+5+6+8`
- treadling: `1-4, 3, 2, 2-5, 4, 3, 3-6, 5, 4, 4-7, 6, 5, 5-8, 7, 6, 6-8, 1, 8, 7, 7, 8, 1, 2, 1, 8, 8, 1-3, 2, 1`
- check: every thread interlaces; max warp float 8, max weft float 8; warp-up 50%; single cloth yes **long floats**

#### `advancing-point-12` Advancing points (4-shaft point advancing 1), 12 shafts
- DERIVED; Rule: advancing definition (HWG, LEIGH) applied to point units; 12 shafts, 12 treadles, repeat 72 ends x 72 picks
- threading: `1-4, 3, 2, 2-5, 4, 3, 3-6, 5, 4, 4-7, 6, 5, 5-8, 7, 6, 6-9, 8, 7, 7-10, 9, 8, 8-11, 10, 9, 9-12, 11, 10, 10-12, 1, 12, 11, 11, 12, 1, 2, 1, 12, 12, 1-3, 2, 1`
- tie-up: `1+2+6+7+9+10, 2+3+7+8+10+11, 3+4+8+9+11+12, 1+4+5+9+10+12, 1+2+5+6+10+11, 2+3+6+7+11+12, 1+3+4+7+8+12, 1+2+4+5+8+9, 2+3+5+6+9+10, 3+4+6+7+10+11, 4+5+7+8+11+12, 1+5+6+8+9+12`
- treadling: `1-4, 3, 2, 2-5, 4, 3, 3-6, 5, 4, 4-7, 6, 5, 5-8, 7, 6, 6-9, 8, 7, 7-10, 9, 8, 8-11, 10, 9, 9-12, 11, 10, 10-12, 1, 12, 11, 11, 12, 1, 2, 1, 12, 12, 1-3, 2, 1`
- check: every thread interlaces; max warp float 8, max weft float 8; warp-up 50%; single cloth yes **long floats**

#### `advancing-point-16` Advancing points (5-shaft point advancing 1), 16 shafts
- DERIVED; Rule: advancing definition (HWG, LEIGH) applied to point units; 16 shafts, 16 treadles, repeat 128 ends x 128 picks
- threading: `1-5, 4-2, 2-6, 5-3, 3-7, 6-4, 4-8, 7-5, 5-9, 8-6, 6-10, 9-7, 7-11, 10-8, 8-12, 11-9, 9-13, 12-10, 10-14, 13-11, 11-15, 14-12, 12-16, 15-13, 13-16, 1, 16-14, 14-16, 1, 2, 1, 16, 15, 15, 16, 1-3, 2, 1, 16, 16, 1-4, 3-1`
- tie-up: `1+2+3+7+8+12+13+14, 2+3+4+8+9+13+14+15, 3+4+5+9+10+14+15+16, 1+4+5+6+10+11+15+16, 1+2+5+6+7+11+12+16, 1+2+3+6+7+8+12+13, 2+3+4+7+8+9+13+14, 3+4+5+8+9+10+14+15, 4+5+6+9+10+11+15+16, 1+5+6+7+10+11+12+16, 1+2+6+7+8+11+12+13, 2+3+7+8+9+12+13+14, 3+4+8+9+10+13+14+15, 4+5+9+10+11+14+15+16, 1+5+6+10+11+12+15+16, 1+2+6+7+11+12+13+16`
- treadling: `1-5, 4-2, 2-6, 5-3, 3-7, 6-4, 4-8, 7-5, 5-9, 8-6, 6-10, 9-7, 7-11, 10-8, 8-12, 11-9, 9-13, 12-10, 10-14, 13-11, 11-15, 14-12, 12-16, 15-13, 13-16, 1, 16-14, 14-16, 1, 2, 1, 16, 15, 15, 16, 1-3, 2, 1, 16, 16, 1-4, 3-1`
- check: every thread interlaces; max warp float 6, max weft float 6; warp-up 50%; single cloth yes

#### `snowflake-style-8` Snowflake-style mirrored advancing twill, 8 shafts
- DERIVED; Structural idea only: HW-SNOW (advancing twill, radiating motif); 8 shafts, 8 treadles, repeat 40 ends x 40 picks
- threading: `1-4, 2-5, 3-6, 4-7, 5-8, 1, 8-5, 7-4, 6-3, 5-2, 4-2`
- tie-up: `1+2+6+7, 2+3+7+8, 1+3+4+8, 1+2+4+5, 2+3+5+6, 3+4+6+7, 4+5+7+8, 1+5+6+8`
- treadling: `1-4, 2-5, 3-6, 4-7, 5-8, 1, 8-5, 7-4, 6-3, 5-2, 4-2`
- check: every thread interlaces; max warp float 6, max weft float 6; warp-up 52%; single cloth yes
- note: Not Atwater/Xenakis; own construction

#### `snowflake-style-6` Snowflake-style mirrored advancing twill, 6 shafts
- DERIVED; Structural idea only: HW-SNOW; 6 shafts, 6 treadles, repeat 24 ends x 24 picks
- threading: `1-4, 2-5, 3-6, 1, 6-3, 5-2, 4-2`
- tie-up: `1+2+4, 2+3+5, 3+4+6, 1+4+5, 2+5+6, 1+3+6`
- treadling: `1-4, 2-5, 3-6, 1, 6-3, 5-2, 4-2`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 51%; single cloth yes
- note: Own construction

#### `mw-16` M and W twill, 16 shafts
- DERIVED; standard extended point rule (HWG); 16 shafts, 16 treadles, repeat 62 ends x 62 picks
- threading: `1-16, 1-8, 7-1, 16, 1-8, 7-1, 16-2`
- tie-up: `1+2+3+7+8+9+12+13, 2+3+4+8+9+10+13+14, 3+4+5+9+10+11+14+15, 4+5+6+10+11+12+15+16, 1+5+6+7+11+12+13+16, 1+2+6+7+8+12+13+14, 2+3+7+8+9+13+14+15, 3+4+8+9+10+14+15+16, 1+4+5+9+10+11+15+16, 1+2+5+6+10+11+12+16, 1+2+3+6+7+11+12+13, 2+3+4+7+8+12+13+14, 3+4+5+8+9+13+14+15, 4+5+6+9+10+14+15+16, 1+5+6+7+10+11+15+16, 1+2+6+7+8+11+12+16`
- treadling: `1-16, 1-8, 7-1, 16, 1-8, 7-1, 16-2`
- check: every thread interlaces; max warp float 5, max weft float 5; warp-up 50%; single cloth yes

#### `herringbone-broken-8` Broken-reverse herringbone, 8 shafts
- DERIVED; HWG broken twill rule (skip shafts at the reversal); 8 shafts, 8 treadles, repeat 32 ends x 8 picks
- threading: `2x(1-8), 2x(4-1, 8-5)`
- tie-up: `1+2+5+6, 2+3+6+7, 3+4+7+8, 1+4+5+8, 1+2+5+6, 2+3+6+7, 3+4+7+8, 1+4+5+8`
- treadling: `1-8`
- check: every thread interlaces; max warp float 2, max weft float 4; warp-up 50%; single cloth yes

#### `herringbone-broken-8b` Broken-reverse herringbone, 3/2/1/2
- DERIVED; HWG; 8 shafts, 8 treadles, repeat 32 ends x 8 picks
- threading: `2x(1-8), 2x(4-1, 8-5)`
- tie-up: `1+2+3+6, 2+3+4+7, 3+4+5+8, 1+4+5+6, 2+5+6+7, 3+6+7+8, 1+4+7+8, 1+2+5+8`
- treadling: `1-8`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 50%; single cloth yes

#### `point-16-fancy` 16-shaft point, 4/1/2/3/1/1/2/2-type twill
- DERIVED; OEL p.136 point rule; 16 shafts, 16 treadles, repeat 30 ends x 30 picks
- threading: `1-16, 15-2`
- tie-up: `1+2+3+7+8+12+13+14, 2+3+4+8+9+13+14+15, 3+4+5+9+10+14+15+16, 1+4+5+6+10+11+15+16, 1+2+5+6+7+11+12+16, 1+2+3+6+7+8+12+13, 2+3+4+7+8+9+13+14, 3+4+5+8+9+10+14+15, 4+5+6+9+10+11+15+16, 1+5+6+7+10+11+12+16, 1+2+6+7+8+11+12+13, 2+3+7+8+9+12+13+14, 3+4+8+9+10+13+14+15, 4+5+9+10+11+14+15+16, 1+5+6+10+11+12+15+16, 1+2+6+7+11+12+13+16`
- treadling: `1-16, 15-2`
- check: every thread interlaces; max warp float 5, max weft float 5; warp-up 50%; single cloth yes

#### `network-sine-8` Networked undulating twill, 4-end initial, 8 shafts
- DERIVED; Rule: OCON (initial, network, pattern line, cut-and-paste peg plan); 8 shafts, 8 treadles, repeat 64 ends x 64 picks
- threading: `1-4, 1-5, 2-7, 4-8, 1, 6-8, 1, 2, 7, 8, 1-3, 8, 1-3, 8, 1, 2, 7, 8, 1, 2, 7, 8, 1, 6-8, 5-7, 4-6, 3-5, 2-4, 1-4`
- tie-up: `1+2+3+5, 2+3+4+6, 3+4+5+7, 4+5+6+8, 1+5+6+7, 2+6+7+8, 1+3+7+8, 1+2+4+8`
- treadling: `1-4, 1-5, 2-7, 4-8, 1, 6-8, 1, 2, 7, 8, 1-3, 8, 1-3, 8, 1, 2, 7, 8, 1, 2, 7, 8, 1, 6-8, 5-7, 4-6, 3-5, 2-4, 1-4`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 50%; single cloth yes
- note: Threading and treadling both from one cosine line

#### `network-sine-12` Networked undulating twill, 4-end initial, 12 shafts
- DERIVED; Rule: OCON (initial, network, pattern line, cut-and-paste peg plan); 12 shafts, 12 treadles, repeat 96 ends x 96 picks
- threading: `1-4, 1-5, 2-6, 3-8, 5-10, 7-12, 9-12, 1, 2, 11, 12, 1-3, 12, 1-3, 12, 1-3, 12, 1-3, 12, 1, 2, 11, 12, 1, 10-12, 9-11, 8-10, 7-9, 6-8, 5-7, 4-6, 3-5, 2-5, 2-4, 1-4`
- tie-up: `1+2+3+5+6+9, 2+3+4+6+7+10, 3+4+5+7+8+11, 4+5+6+8+9+12, 1+5+6+7+9+10, 2+6+7+8+10+11, 3+7+8+9+11+12, 1+4+8+9+10+12, 1+2+5+9+10+11, 2+3+6+10+11+12, 1+3+4+7+11+12, 1+2+4+5+8+12`
- treadling: `1-4, 1-5, 2-6, 3-8, 5-10, 7-12, 9-12, 1, 2, 11, 12, 1-3, 12, 1-3, 12, 1-3, 12, 1-3, 12, 1, 2, 11, 12, 1, 10-12, 9-11, 8-10, 7-9, 6-8, 5-7, 4-6, 3-5, 2-5, 2-4, 1-4`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 50%; single cloth yes
- note: Threading and treadling both from one cosine line

#### `network-sine-16` Networked undulating twill, 4-end initial, 16 shafts
- DERIVED; Rule: OCON (initial, network, pattern line, cut-and-paste peg plan); 16 shafts, 16 treadles, repeat 128 ends x 128 picks
- threading: `1-4, 1-5, 2-5, 2-7, 4-9, 6-11, 8-13, 10-15, 12-16, 1, 14-16, 1, 2, 15, 16, 1-3, 16, 1-3, 16, 1-3, 16, 1-3, 16, 1, 2, 15, 16, 1, 2, 15, 16, 1, 14-16, 13-15, 12-14, 11-13, 10-12, 9-11, 8-10, 7-9, 6-8, 5-7, 4-6, 3-5, 2-5, 2-4, 1-4`
- tie-up: `1+2+3+5+6+7+9+13, 2+3+4+6+7+8+10+14, 3+4+5+7+8+9+11+15, 4+5+6+8+9+10+12+16, 1+5+6+7+9+10+11+13, 2+6+7+8+10+11+12+14, 3+7+8+9+11+12+13+15, 4+8+9+10+12+13+14+16, 1+5+9+10+11+13+14+15, 2+6+10+11+12+14+15+16, 1+3+7+11+12+13+15+16, 1+2+4+8+12+13+14+16, 1+2+3+5+9+13+14+15, 2+3+4+6+10+14+15+16, 1+3+4+5+7+11+15+16, 1+2+4+5+6+8+12+16`
- treadling: `1-4, 1-5, 2-5, 2-7, 4-9, 6-11, 8-13, 10-15, 12-16, 1, 14-16, 1, 2, 15, 16, 1-3, 16, 1-3, 16, 1-3, 16, 1-3, 16, 1, 2, 15, 16, 1, 2, 15, 16, 1, 14-16, 13-15, 12-14, 11-13, 10-12, 9-11, 8-10, 7-9, 6-8, 5-7, 4-6, 3-5, 2-5, 2-4, 1-4`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 50%; single cloth yes
- note: Threading and treadling both from one cosine line

#### `network-sine-24` Networked undulating twill, 4-end initial, 24 shafts
- DERIVED; Rule: OCON (initial, network, pattern line, cut-and-paste peg plan); 24 shafts, 24 treadles, repeat 192 ends x 192 picks
- threading: `1-4, 1-4, 1-5, 2-6, 3-7, 4-8, 5-10, 7-13, 10-15, 12-17, 14-20, 17-22, 19-23, 20-24, 1, 22-24, 1, 2, 23, 24, 1, 2, 23, 24, 1-3, 24, 1-3, 24, 1-3, 24, 1-3, 24, 1, 2, 23, 24, 1, 2, 23, 24, 1, 22-24, 1, 22-24, 21-23, 20-22, 19-21, 18-20, 17-19, 16-18, 15-17, 14-16, 13-15, 12-14, 11-13, 10, 11, 8-10, 7-9, 6-8, 5-8, 5-7, 4-6, 3-5, 2-5, 2-4, 1-4, 1-4`
- tie-up: `1+2+3+5+6+7+9+10+11+13+17+21, 2+3+4+6+7+8+10+11+12+14+18+22, 3+4+5+7+8+9+11+12+13+15+19+23, 4+5+6+8+9+10+12+13+14+16+20+24, 1+5+6+7+9+10+11+13+14+15+17+21, 2+6+7+8+10+11+12+14+15+16+18+22, 3+7+8+9+11+12+13+15+16+17+19+23, 4+8+9+10+12+13+14+16+17+18+20+24, 1+5+9+10+11+13+14+15+17+18+19+21, 2+6+10+11+12+14+15+16+18+19+20+22, 3+7+11+12+13+15+16+17+19+20+21+23, 4+8+12+13+14+16+17+18+20+21+22+24, 1+5+9+13+14+15+17+18+19+21+22+23, 2+6+10+14+15+16+18+19+20+22+23+24, 1+3+7+11+15+16+17+19+20+21+23+24, 1+2+4+8+12+16+17+18+20+21+22+24, 1+2+3+5+9+13+17+18+19+21+22+23, 2+3+4+6+10+14+18+19+20+22+23+24, 1+3+4+5+7+11+15+19+20+21+23+24, 1+2+4+5+6+8+12+16+20+21+22+24, 1+2+3+5+6+7+9+13+17+21+22+23, 2+3+4+6+7+8+10+14+18+22+23+24, 1+3+4+5+7+8+9+11+15+19+23+24, 1+2+4+5+6+8+9+10+12+16+20+24`
- treadling: `1-4, 1-4, 1-5, 2-6, 3-7, 4-8, 5-10, 7-13, 10-15, 12-17, 14-20, 17-22, 19-23, 20-24, 1, 22-24, 1, 2, 23, 24, 1, 2, 23, 24, 1-3, 24, 1-3, 24, 1-3, 24, 1-3, 24, 1, 2, 23, 24, 1, 2, 23, 24, 1, 22-24, 1, 22-24, 21-23, 20-22, 19-21, 18-20, 17-19, 16-18, 15-17, 14-16, 13-15, 12-14, 11-13, 10, 11, 8-10, 7-9, 6-8, 5-8, 5-7, 4-6, 3-5, 2-5, 2-4, 1-4, 1-4`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 50%; single cloth yes
- note: Threading and treadling both from one cosine line

#### `network-sine-32` Networked undulating twill, 4-end initial, 32 shafts
- DERIVED; Rule: OCON (initial, network, pattern line, cut-and-paste peg plan); 32 shafts, 32 treadles, repeat 256 ends x 256 picks
- threading: `1-4, 1-4, 1-5, 2-5, 2-6, 3-7, 4-9, 6-10, 7-12, 9-14, 11-16, 13-19, 16-21, 18-24, 21-26, 23-28, 25-30, 27-31, 28-32, 29-32, 1, 30-32, 1, 2, 31, 32, 1-3, 32, 1-3, 32, 1-3, 32, 1-3, 32, 1-3, 32, 1-3, 32, 1, 2, 31, 32, 1, 2, 31, 32, 1, 30-32, 29-32, 29-31, 28-30, 27-29, 26-28, 25-27, 24-26, 23-25, 22-24, 21-23, 20-22, 19-21, 18-20, 17-19, 16-18, 15, 16, 13-15, 12-14, 11-13, 10-12, 9-11, 8-10, 7-9, 6-9, 6-8, 5-7, 4-6, 3-6, 3-5, 2-5, 2-4, 1-4, 1-4`
- tie-up: `1+2+3+5+6+7+9+10+11+13+14+15+17+21+25+29, 2+3+4+6+7+8+10+11+12+14+15+16+18+22+26+30, 3+4+5+7+8+9+11+12+13+15+16+17+19+23+27+31, 4+5+6+8+9+10+12+13+14+16+17+18+20+24+28+32, 1+5+6+7+9+10+11+13+14+15+17+18+19+21+25+29, 2+6+7+8+10+11+12+14+15+16+18+19+20+22+26+30, 3+7+8+9+11+12+13+15+16+17+19+20+21+23+27+31, 4+8+9+10+12+13+14+16+17+18+20+21+22+24+28+32, 1+5+9+10+11+13+14+15+17+18+19+21+22+23+25+29, 2+6+10+11+12+14+15+16+18+19+20+22+23+24+26+30, 3+7+11+12+13+15+16+17+19+20+21+23+24+25+27+31, 4+8+12+13+14+16+17+18+20+21+22+24+25+26+28+32, 1+5+9+13+14+15+17+18+19+21+22+23+25+26+27+29, 2+6+10+14+15+16+18+19+20+22+23+24+26+27+28+30, 3+7+11+15+16+17+19+20+21+23+24+25+27+28+29+31, 4+8+12+16+17+18+20+21+22+24+25+26+28+29+30+32, 1+5+9+13+17+18+19+21+22+23+25+26+27+29+30+31, 2+6+10+14+18+19+20+22+23+24+26+27+28+30+31+32, 1+3+7+11+15+19+20+21+23+24+25+27+28+29+31+32, 1+2+4+8+12+16+20+21+22+24+25+26+28+29+30+32, 1+2+3+5+9+13+17+21+22+23+25+26+27+29+30+31, 2+3+4+6+10+14+18+22+23+24+26+27+28+30+31+32, 1+3+4+5+7+11+15+19+23+24+25+27+28+29+31+32, 1+2+4+5+6+8+12+16+20+24+25+26+28+29+30+32, 1+2+3+5+6+7+9+13+17+21+25+26+27+29+30+31, 2+3+4+6+7+8+10+14+18+22+26+27+28+30+31+32, 1+3+4+5+7+8+9+11+15+19+23+27+28+29+31+32, 1+2+4+5+6+8+9+10+12+16+20+24+28+29+30+32, 1+2+3+5+6+7+9+10+11+13+17+21+25+29+30+31, 2+3+4+6+7+8+10+11+12+14+18+22+26+30+31+32, 1+3+4+5+7+8+9+11+12+13+15+19+23+27+31+32, 1+2+4+5+6+8+9+10+12+13+14+16+20+24+28+32`
- treadling: `1-4, 1-4, 1-5, 2-5, 2-6, 3-7, 4-9, 6-10, 7-12, 9-14, 11-16, 13-19, 16-21, 18-24, 21-26, 23-28, 25-30, 27-31, 28-32, 29-32, 1, 30-32, 1, 2, 31, 32, 1-3, 32, 1-3, 32, 1-3, 32, 1-3, 32, 1-3, 32, 1-3, 32, 1, 2, 31, 32, 1, 2, 31, 32, 1, 30-32, 29-32, 29-31, 28-30, 27-29, 26-28, 25-27, 24-26, 23-25, 22-24, 21-23, 20-22, 19-21, 18-20, 17-19, 16-18, 15, 16, 13-15, 12-14, 11-13, 10-12, 9-11, 8-10, 7-9, 6-9, 6-8, 5-7, 4-6, 3-6, 3-5, 2-5, 2-4, 1-4, 1-4`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 50%; single cloth yes
- note: Threading and treadling both from one cosine line

#### `network-arch-16` Networked arch (parabola) threading, straight treadling, 16 shafts
- DERIVED; Rule: OCON; 16 shafts, 16 treadles, repeat 96 ends x 16 picks
- threading: `1-9, 6-12, 9-15, 12-16, 13-16, 1, 2, 15, 16, 1, 2, 15, 16, 1-3, 16, 1-3, 16, 1-3, 16, 1-3, 16, 1, 2, 15, 16, 1, 2, 15, 16, 1, 14-16, 13-16, 13-15, 12-14, 11, 12, 9-11, 8-10, 7-9, 6, 7, 4-6, 3, 4`
- tie-up: `1+2+3+5+6+7+9+13, 2+3+4+6+7+8+10+14, 3+4+5+7+8+9+11+15, 4+5+6+8+9+10+12+16, 1+5+6+7+9+10+11+13, 2+6+7+8+10+11+12+14, 3+7+8+9+11+12+13+15, 4+8+9+10+12+13+14+16, 1+5+9+10+11+13+14+15, 2+6+10+11+12+14+15+16, 1+3+7+11+12+13+15+16, 1+2+4+8+12+13+14+16, 1+2+3+5+9+13+14+15, 2+3+4+6+10+14+15+16, 1+3+4+5+7+11+15+16, 1+2+4+5+6+8+12+16`
- treadling: `1-16`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 50%; single cloth yes

#### `satin-9` 9-shaft warp satin, counter 4
- DERIVED; Rule: counter m, 1<m<N-1, gcd(m,N)=1; 9 shafts, 9 treadles, repeat 9 ends x 9 picks
- threading: `1-9`
- tie-up: `2+3+4+5+6+7+8+9, 1+2+3+4+5+6+7+9, 1+2+3+4+5+7+8+9, 1+2+3+5+6+7+8+9, 1+3+4+5+6+7+8+9, 1+2+3+4+5+6+7+8, 1+2+3+4+5+6+8+9, 1+2+3+4+6+7+8+9, 1+2+4+5+6+7+8+9`
- treadling: `1-9`
- check: every thread interlaces; max warp float 8, max weft float 8; warp-up 89%; single cloth yes **long floats**

#### `sateen-9` 9-shaft weft satin, counter 4
- DERIVED; same rule; 9 shafts, 9 treadles, repeat 9 ends x 9 picks
- threading: `1-9`
- tie-up: `1, 8, 6, 4, 2, 9, 7, 5, 3`
- treadling: `1-9`
- check: every thread interlaces; max warp float 8, max weft float 8; warp-up 11%; single cloth yes **long floats**

#### `satin-12` 12-shaft warp satin, counter 5
- DERIVED; Rule: counter m, 1<m<N-1, gcd(m,N)=1; 12 shafts, 12 treadles, repeat 12 ends x 12 picks
- threading: `1-12`
- tie-up: `2+3+4+5+6+7+8+9+10+11+12, 1+2+3+4+5+7+8+9+10+11+12, 1+2+3+4+5+6+7+8+9+10+12, 1+2+3+5+6+7+8+9+10+11+12, 1+2+3+4+5+6+7+8+10+11+12, 1+3+4+5+6+7+8+9+10+11+12, 1+2+3+4+5+6+8+9+10+11+12, 1+2+3+4+5+6+7+8+9+10+11, 1+2+3+4+6+7+8+9+10+11+12, 1+2+3+4+5+6+7+8+9+11+12, 1+2+4+5+6+7+8+9+10+11+12, 1+2+3+4+5+6+7+9+10+11+12`
- treadling: `1-12`
- check: every thread interlaces; max warp float 11, max weft float 11; warp-up 92%; single cloth yes **long floats**

#### `sateen-12` 12-shaft weft satin, counter 5
- DERIVED; same rule; 12 shafts, 12 treadles, repeat 12 ends x 12 picks
- threading: `1-12`
- tie-up: `1, 6, 11, 4, 9, 2, 7, 12, 5, 10, 3, 8`
- treadling: `1-12`
- check: every thread interlaces; max warp float 11, max weft float 11; warp-up 8%; single cloth yes **long floats**

#### `satin-13` 13-shaft warp satin, counter 5
- DERIVED; Rule: counter m, 1<m<N-1, gcd(m,N)=1; 13 shafts, 13 treadles, repeat 13 ends x 13 picks
- threading: `1-13`
- tie-up: `2+3+4+5+6+7+8+9+10+11+12+13, 1+2+3+4+5+6+7+8+10+11+12+13, 1+2+3+5+6+7+8+9+10+11+12+13, 1+2+3+4+5+6+7+8+9+10+11+13, 1+2+3+4+5+6+8+9+10+11+12+13, 1+3+4+5+6+7+8+9+10+11+12+13, 1+2+3+4+5+6+7+8+9+11+12+13, 1+2+3+4+6+7+8+9+10+11+12+13, 1+2+3+4+5+6+7+8+9+10+11+12, 1+2+3+4+5+6+7+9+10+11+12+13, 1+2+4+5+6+7+8+9+10+11+12+13, 1+2+3+4+5+6+7+8+9+10+12+13, 1+2+3+4+5+7+8+9+10+11+12+13`
- treadling: `1-13`
- check: every thread interlaces; max warp float 12, max weft float 12; warp-up 92%; single cloth yes **long floats**

#### `sateen-13` 13-shaft weft satin, counter 5
- DERIVED; same rule; 13 shafts, 13 treadles, repeat 13 ends x 13 picks
- threading: `1-13`
- tie-up: `1, 9, 4, 12, 7, 2, 10, 5, 13, 8, 3, 11, 6`
- treadling: `1-13`
- check: every thread interlaces; max warp float 12, max weft float 12; warp-up 8%; single cloth yes **long floats**

#### `satin-16` 16-shaft warp satin, counter 7
- DERIVED; Rule: counter m, 1<m<N-1, gcd(m,N)=1; 16 shafts, 16 treadles, repeat 16 ends x 16 picks
- threading: `1-16`
- tie-up: `2+3+4+5+6+7+8+9+10+11+12+13+14+15+16, 1+2+3+4+5+6+7+9+10+11+12+13+14+15+16, 1+2+3+4+5+6+7+8+9+10+11+12+13+14+16, 1+2+3+4+5+7+8+9+10+11+12+13+14+15+16, 1+2+3+4+5+6+7+8+9+10+11+12+14+15+16, 1+2+3+5+6+7+8+9+10+11+12+13+14+15+16, 1+2+3+4+5+6+7+8+9+10+12+13+14+15+16, 1+3+4+5+6+7+8+9+10+11+12+13+14+15+16, 1+2+3+4+5+6+7+8+10+11+12+13+14+15+16, 1+2+3+4+5+6+7+8+9+10+11+12+13+14+15, 1+2+3+4+5+6+8+9+10+11+12+13+14+15+16, 1+2+3+4+5+6+7+8+9+10+11+12+13+15+16, 1+2+3+4+6+7+8+9+10+11+12+13+14+15+16, 1+2+3+4+5+6+7+8+9+10+11+13+14+15+16, 1+2+4+5+6+7+8+9+10+11+12+13+14+15+16, 1+2+3+4+5+6+7+8+9+11+12+13+14+15+16`
- treadling: `1-16`
- check: every thread interlaces; max warp float 15, max weft float 15; warp-up 94%; single cloth yes **long floats**

#### `sateen-16` 16-shaft weft satin, counter 7
- DERIVED; same rule; 16 shafts, 16 treadles, repeat 16 ends x 16 picks
- threading: `1-16`
- tie-up: `1, 8, 15, 6, 13, 4, 11, 2, 9, 16, 7, 14, 5, 12, 3, 10`
- treadling: `1-16`
- check: every thread interlaces; max warp float 15, max weft float 15; warp-up 6%; single cloth yes **long floats**

#### `satin-24` 24-shaft warp satin, counter 7
- DERIVED; Rule: counter m, 1<m<N-1, gcd(m,N)=1; 24 shafts, 24 treadles, repeat 24 ends x 24 picks
- threading: `1-24`
- tie-up: `2+3+4+5+6+7+8+9+10+11+12+13+14+15+16+17+18+19+20+21+22+23+24, 1+2+3+4+5+6+7+9+10+11+12+13+14+15+16+17+18+19+20+21+22+23+24, 1+2+3+4+5+6+7+8+9+10+11+12+13+14+16+17+18+19+20+21+22+23+24, 1+2+3+4+5+6+7+8+9+10+11+12+13+14+15+16+17+18+19+20+21+23+24, 1+2+3+4+6+7+8+9+10+11+12+13+14+15+16+17+18+19+20+21+22+23+24, 1+2+3+4+5+6+7+8+9+10+11+13+14+15+16+17+18+19+20+21+22+23+24, 1+2+3+4+5+6+7+8+9+10+11+12+13+14+15+16+17+18+20+21+22+23+24, 1+3+4+5+6+7+8+9+10+11+12+13+14+15+16+17+18+19+20+21+22+23+24, 1+2+3+4+5+6+7+8+10+11+12+13+14+15+16+17+18+19+20+21+22+23+24, 1+2+3+4+5+6+7+8+9+10+11+12+13+14+15+17+18+19+20+21+22+23+24, 1+2+3+4+5+6+7+8+9+10+11+12+13+14+15+16+17+18+19+20+21+22+24, 1+2+3+4+5+7+8+9+10+11+12+13+14+15+16+17+18+19+20+21+22+23+24, 1+2+3+4+5+6+7+8+9+10+11+12+14+15+16+17+18+19+20+21+22+23+24, 1+2+3+4+5+6+7+8+9+10+11+12+13+14+15+16+17+18+19+21+22+23+24, 1+2+4+5+6+7+8+9+10+11+12+13+14+15+16+17+18+19+20+21+22+23+24, 1+2+3+4+5+6+7+8+9+11+12+13+14+15+16+17+18+19+20+21+22+23+24, 1+2+3+4+5+6+7+8+9+10+11+12+13+14+15+16+18+19+20+21+22+23+24, 1+2+3+4+5+6+7+8+9+10+11+12+13+14+15+16+17+18+19+20+21+22+23, 1+2+3+4+5+6+8+9+10+11+12+13+14+15+16+17+18+19+20+21+22+23+24, 1+2+3+4+5+6+7+8+9+10+11+12+13+15+16+17+18+19+20+21+22+23+24, 1+2+3+4+5+6+7+8+9+10+11+12+13+14+15+16+17+18+19+20+22+23+24, 1+2+3+5+6+7+8+9+10+11+12+13+14+15+16+17+18+19+20+21+22+23+24, 1+2+3+4+5+6+7+8+9+10+12+13+14+15+16+17+18+19+20+21+22+23+24, 1+2+3+4+5+6+7+8+9+10+11+12+13+14+15+16+17+19+20+21+22+23+24`
- treadling: `1-24`
- check: every thread interlaces; max warp float 23, max weft float 23; warp-up 96%; single cloth yes **long floats**

#### `sateen-24` 24-shaft weft satin, counter 7
- DERIVED; same rule; 24 shafts, 24 treadles, repeat 24 ends x 24 picks
- threading: `1-24`
- tie-up: `1, 8, 15, 22, 5, 12, 19, 2, 9, 16, 23, 6, 13, 20, 3, 10, 17, 24, 7, 14, 21, 4, 11, 18`
- treadling: `1-24`
- check: every thread interlaces; max warp float 23, max weft float 23; warp-up 4%; single cloth yes **long floats**

#### `damask-5x3` Damask diaper, 3 blocks of 5-end satin, 15 shafts
- DERIVED; Rule: POS p.29-30 (clean-cut satin); own block generator; 15 shafts, 15 treadles, repeat 40 ends x 40 picks
- threading: `2x(1-5), 2x(6-10), 2x(11-15), 2x(6-10)`
- tie-up: `1+2+3+4+6+11, 1+3+4+5+9+14, 1+2+3+5+7+12, 2+3+4+5+10+15, 1+2+4+5+8+13, 1+6+7+8+9+11, 4+6+8+9+10+14, 2+6+7+8+10+12, 5+7+8+9+10+15, 3+6+7+9+10+13, 1+6+11+12+13+14, 4+9+11+13+14+15, 2+7+11+12+13+15, 5+10+12+13+14+15, 3+8+11+12+14+15`
- treadling: `2x(1-5), 2x(6-10), 2x(11-15), 2x(6-10)`
- check: every thread interlaces; max warp float 5, max weft float 4; warp-up 42%; single cloth yes
- note: One block warp-faced per treadle group; mirrored counter-satin for clean cut

#### `damask-5x4` Damask diaper, 4 blocks of 5-end satin, 20 shafts
- DERIVED; Rule: POS p.29-30 (clean-cut satin); own block generator; 20 shafts, 20 treadles, repeat 60 ends x 60 picks
- threading: `2x(1-5), 2x(6-10), 2x(11-15), 2x(16-20), 2x(11-15), 2x(6-10)`
- tie-up: `1+2+3+4+6+11+16, 1+3+4+5+9+14+19, 1+2+3+5+7+12+17, 2+3+4+5+10+15+20, 1+2+4+5+8+13+18, 1+6+7+8+9+11+16, 4+6+8+9+10+14+19, 2+6+7+8+10+12+17, 5+7+8+9+10+15+20, 3+6+7+9+10+13+18, 1+6+11+12+13+14+16, 4+9+11+13+14+15+19, 2+7+11+12+13+15+17, 5+10+12+13+14+15+20, 3+8+11+12+14+15+18, 1+6+11+16+17+18+19, 4+9+14+16+18+19+20, 2+7+12+16+17+18+20, 5+10+15+17+18+19+20, 3+8+13+16+17+19+20`
- treadling: `2x(1-5), 2x(6-10), 2x(11-15), 2x(16-20), 2x(11-15), 2x(6-10)`
- check: every thread interlaces; max warp float 5, max weft float 4; warp-up 37%; single cloth yes
- note: One block warp-faced per treadle group; mirrored counter-satin for clean cut

#### `damask-5x6` Damask diaper, 6 blocks of 5-end satin, 30 shafts
- DERIVED; Rule: POS p.29-30 (clean-cut satin); own block generator; 30 shafts, 30 treadles, repeat 100 ends x 100 picks
- threading: `2x(1-5), 2x(6-10), 2x(11-15), 2x(16-20), 2x(21-25), 2x(26-30), 2x(21-25), 2x(16-20), 2x(11-15), 2x(6-10)`
- tie-up: `1+2+3+4+6+11+16+21+26, 1+3+4+5+9+14+19+24+29, 1+2+3+5+7+12+17+22+27, 2+3+4+5+10+15+20+25+30, 1+2+4+5+8+13+18+23+28, 1+6+7+8+9+11+16+21+26, 4+6+8+9+10+14+19+24+29, 2+6+7+8+10+12+17+22+27, 5+7+8+9+10+15+20+25+30, 3+6+7+9+10+13+18+23+28, 1+6+11+12+13+14+16+21+26, 4+9+11+13+14+15+19+24+29, 2+7+11+12+13+15+17+22+27, 5+10+12+13+14+15+20+25+30, 3+8+11+12+14+15+18+23+28, 1+6+11+16+17+18+19+21+26, 4+9+14+16+18+19+20+24+29, 2+7+12+16+17+18+20+22+27, 5+10+15+17+18+19+20+25+30, 3+8+13+16+17+19+20+23+28, 1+6+11+16+21+22+23+24+26, 4+9+14+19+21+23+24+25+29, 2+7+12+17+21+22+23+25+27, 5+10+15+20+22+23+24+25+30, 3+8+13+18+21+22+24+25+28, 1+6+11+16+21+26+27+28+29, 4+9+14+19+24+26+28+29+30, 2+7+12+17+22+26+27+28+30, 5+10+15+20+25+27+28+29+30, 3+8+13+18+23+26+27+29+30`
- treadling: `2x(1-5), 2x(6-10), 2x(11-15), 2x(16-20), 2x(21-25), 2x(26-30), 2x(21-25), 2x(16-20), 2x(11-15), 2x(6-10)`
- check: every thread interlaces; max warp float 5, max weft float 4; warp-up 31%; single cloth yes
- note: One block warp-faced per treadle group; mirrored counter-satin for clean cut

#### `damask-8x3` Damask diaper, 3 blocks of 8-end satin, 24 shafts
- DERIVED; Rule: POS p.29-30 (clean-cut satin); own block generator; 24 shafts, 24 treadles, repeat 64 ends x 64 picks
- threading: `2x(1-8), 2x(9-16), 2x(17-24), 2x(9-16)`
- tie-up: `1+2+3+4+5+6+7+9+17, 1+2+3+4+6+7+8+12+20, 1+3+4+5+6+7+8+15+23, 1+2+3+4+5+6+8+10+18, 1+2+3+5+6+7+8+13+21, 2+3+4+5+6+7+8+16+24, 1+2+3+4+5+7+8+11+19, 1+2+4+5+6+7+8+14+22, 1+9+10+11+12+13+14+15+17, 4+9+10+11+12+14+15+16+20, 7+9+11+12+13+14+15+16+23, 2+9+10+11+12+13+14+16+18, 5+9+10+11+13+14+15+16+21, 8+10+11+12+13+14+15+16+24, 3+9+10+11+12+13+15+16+19, 6+9+10+12+13+14+15+16+22, 1+9+17+18+19+20+21+22+23, 4+12+17+18+19+20+22+23+24, 7+15+17+19+20+21+22+23+24, 2+10+17+18+19+20+21+22+24, 5+13+17+18+19+21+22+23+24, 8+16+18+19+20+21+22+23+24, 3+11+17+18+19+20+21+23+24, 6+14+17+18+20+21+22+23+24`
- treadling: `2x(1-8), 2x(9-16), 2x(17-24), 2x(9-16)`
- check: every thread interlaces; max warp float 7, max weft float 7; warp-up 41%; single cloth yes
- note: One block warp-faced per treadle group; mirrored counter-satin for clean cut

#### `damask-8x4` Damask diaper, 4 blocks of 8-end satin, 32 shafts
- DERIVED; Rule: POS p.29-30 (clean-cut satin); own block generator; 32 shafts, 32 treadles, repeat 96 ends x 96 picks
- threading: `2x(1-8), 2x(9-16), 2x(17-24), 2x(25-32), 2x(17-24), 2x(9-16)`
- tie-up: `1+2+3+4+5+6+7+9+17+25, 1+2+3+4+6+7+8+12+20+28, 1+3+4+5+6+7+8+15+23+31, 1+2+3+4+5+6+8+10+18+26, 1+2+3+5+6+7+8+13+21+29, 2+3+4+5+6+7+8+16+24+32, 1+2+3+4+5+7+8+11+19+27, 1+2+4+5+6+7+8+14+22+30, 1+9+10+11+12+13+14+15+17+25, 4+9+10+11+12+14+15+16+20+28, 7+9+11+12+13+14+15+16+23+31, 2+9+10+11+12+13+14+16+18+26, 5+9+10+11+13+14+15+16+21+29, 8+10+11+12+13+14+15+16+24+32, 3+9+10+11+12+13+15+16+19+27, 6+9+10+12+13+14+15+16+22+30, 1+9+17+18+19+20+21+22+23+25, 4+12+17+18+19+20+22+23+24+28, 7+15+17+19+20+21+22+23+24+31, 2+10+17+18+19+20+21+22+24+26, 5+13+17+18+19+21+22+23+24+29, 8+16+18+19+20+21+22+23+24+32, 3+11+17+18+19+20+21+23+24+27, 6+14+17+18+20+21+22+23+24+30, 1+9+17+25+26+27+28+29+30+31, 4+12+20+25+26+27+28+30+31+32, 7+15+23+25+27+28+29+30+31+32, 2+10+18+25+26+27+28+29+30+32, 5+13+21+25+26+27+29+30+31+32, 8+16+24+26+27+28+29+30+31+32, 3+11+19+25+26+27+28+29+31+32, 6+14+22+25+26+28+29+30+31+32`
- treadling: `2x(1-8), 2x(9-16), 2x(17-24), 2x(25-32), 2x(17-24), 2x(9-16)`
- check: every thread interlaces; max warp float 7, max weft float 7; warp-up 33%; single cloth yes
- note: One block warp-faced per treadle group; mirrored counter-satin for clean cut

#### `turned-twill-12` Turned 1/3-3/1 twill, 3 blocks, 12 shafts
- DERIVED; HWG turned twill definition; own block generator; 12 shafts, 12 treadles, repeat 32 ends x 32 picks
- threading: `2x(1-4), 2x(5-8), 2x(9-12), 2x(5-8)`
- tie-up: `1+2+3+5+9, 1+2+4+6+10, 1+3+4+7+11, 2+3+4+8+12, 1+5+6+7+9, 2+5+6+8+10, 3+5+7+8+11, 4+6+7+8+12, 1+5+9+10+11, 2+6+9+10+12, 3+7+9+11+12, 4+8+10+11+12`
- treadling: `2x(1-4), 2x(5-8), 2x(9-12), 2x(5-8)`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 44%; single cloth yes
- note: diagonals oppose, clean cut

#### `turned-twill-16` Turned 1/3-3/1 twill, 4 blocks, 16 shafts
- DERIVED; HWG turned twill definition; own block generator; 16 shafts, 16 treadles, repeat 48 ends x 48 picks
- threading: `2x(1-4), 2x(5-8), 2x(9-12), 2x(13-16), 2x(9-12), 2x(5-8)`
- tie-up: `1+2+3+5+9+13, 1+2+4+6+10+14, 1+3+4+7+11+15, 2+3+4+8+12+16, 1+5+6+7+9+13, 2+5+6+8+10+14, 3+5+7+8+11+15, 4+6+7+8+12+16, 1+5+9+10+11+13, 2+6+9+10+12+14, 3+7+9+11+12+15, 4+8+10+11+12+16, 1+5+9+13+14+15, 2+6+10+13+14+16, 3+7+11+13+15+16, 4+8+12+14+15+16`
- treadling: `2x(1-4), 2x(5-8), 2x(9-12), 2x(13-16), 2x(9-12), 2x(5-8)`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 39%; single cloth yes
- note: diagonals oppose, clean cut

#### `turned-twill-24` Turned 1/3-3/1 twill, 6 blocks, 24 shafts
- DERIVED; HWG turned twill definition; own block generator; 24 shafts, 24 treadles, repeat 80 ends x 80 picks
- threading: `2x(1-4), 2x(5-8), 2x(9-12), 2x(13-16), 2x(17-20), 2x(21-24), 2x(17-20), 2x(13-16), 2x(9-12), 2x(5-8)`
- tie-up: `1+2+3+5+9+13+17+21, 1+2+4+6+10+14+18+22, 1+3+4+7+11+15+19+23, 2+3+4+8+12+16+20+24, 1+5+6+7+9+13+17+21, 2+5+6+8+10+14+18+22, 3+5+7+8+11+15+19+23, 4+6+7+8+12+16+20+24, 1+5+9+10+11+13+17+21, 2+6+9+10+12+14+18+22, 3+7+9+11+12+15+19+23, 4+8+10+11+12+16+20+24, 1+5+9+13+14+15+17+21, 2+6+10+13+14+16+18+22, 3+7+11+13+15+16+19+23, 4+8+12+14+15+16+20+24, 1+5+9+13+17+18+19+21, 2+6+10+14+17+18+20+22, 3+7+11+15+17+19+20+23, 4+8+12+16+18+19+20+24, 1+5+9+13+17+21+22+23, 2+6+10+14+18+21+22+24, 3+7+11+15+19+21+23+24, 4+8+12+16+20+22+23+24`
- treadling: `2x(1-4), 2x(5-8), 2x(9-12), 2x(13-16), 2x(17-20), 2x(21-24), 2x(17-20), 2x(13-16), 2x(9-12), 2x(5-8)`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 34%; single cloth yes
- note: diagonals oppose, clean cut

#### `turned-twill-32` Turned 1/3-3/1 twill, 8 blocks, 32 shafts
- DERIVED; HWG turned twill definition; own block generator; 32 shafts, 32 treadles, repeat 112 ends x 112 picks
- threading: `2x(1-4), 2x(5-8), 2x(9-12), 2x(13-16), 2x(17-20), 2x(21-24), 2x(25-28), 2x(29-32), 2x(25-28), 2x(21-24), 2x(17-20), 2x(13-16), 2x(9-12), 2x(5-8)`
- tie-up: `1+2+3+5+9+13+17+21+25+29, 1+2+4+6+10+14+18+22+26+30, 1+3+4+7+11+15+19+23+27+31, 2+3+4+8+12+16+20+24+28+32, 1+5+6+7+9+13+17+21+25+29, 2+5+6+8+10+14+18+22+26+30, 3+5+7+8+11+15+19+23+27+31, 4+6+7+8+12+16+20+24+28+32, 1+5+9+10+11+13+17+21+25+29, 2+6+9+10+12+14+18+22+26+30, 3+7+9+11+12+15+19+23+27+31, 4+8+10+11+12+16+20+24+28+32, 1+5+9+13+14+15+17+21+25+29, 2+6+10+13+14+16+18+22+26+30, 3+7+11+13+15+16+19+23+27+31, 4+8+12+14+15+16+20+24+28+32, 1+5+9+13+17+18+19+21+25+29, 2+6+10+14+17+18+20+22+26+30, 3+7+11+15+17+19+20+23+27+31, 4+8+12+16+18+19+20+24+28+32, 1+5+9+13+17+21+22+23+25+29, 2+6+10+14+18+21+22+24+26+30, 3+7+11+15+19+21+23+24+27+31, 4+8+12+16+20+22+23+24+28+32, 1+5+9+13+17+21+25+26+27+29, 2+6+10+14+18+22+25+26+28+30, 3+7+11+15+19+23+25+27+28+31, 4+8+12+16+20+24+26+27+28+32, 1+5+9+13+17+21+25+29+30+31, 2+6+10+14+18+22+26+29+30+32, 3+7+11+15+19+23+27+29+31+32, 4+8+12+16+20+24+28+30+31+32`
- treadling: `2x(1-4), 2x(5-8), 2x(9-12), 2x(13-16), 2x(17-20), 2x(21-24), 2x(25-28), 2x(29-32), 2x(25-28), 2x(21-24), 2x(17-20), 2x(13-16), 2x(9-12), 2x(5-8)`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 32%; single cloth yes
- note: diagonals oppose, clean cut

#### `twill-damask-16` Twill damask (turned broken 1/3-3/1), 4 blocks, 16 shafts
- DERIVED; HWG twill damask definition; 16 shafts, 16 treadles, repeat 48 ends x 48 picks
- threading: `2x(1-4), 2x(5-8), 2x(9-12), 2x(13-16), 2x(9-12), 2x(5-8)`
- tie-up: `1+2+3+5+9+13, 1+2+4+6+10+14, 2+3+4+8+12+16, 1+3+4+7+11+15, 1+5+6+7+9+13, 2+5+6+8+10+14, 4+6+7+8+12+16, 3+5+7+8+11+15, 1+5+9+10+11+13, 2+6+9+10+12+14, 4+8+10+11+12+16, 3+7+9+11+12+15, 1+5+9+13+14+15, 2+6+10+13+14+16, 4+8+12+14+15+16, 3+7+11+13+15+16`
- treadling: `2x(1-4), 2x(5-8), 2x(9-12), 2x(13-16), 2x(9-12), 2x(5-8)`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 39%; single cloth yes

#### `shaded-twill-30` Single-shaded twill 5/1 4/2 3/3 2/4 1/5
- DERIVED; WAT p.47 (text gives this exact sequence; Fig. 46 C); 30 shafts, 30 treadles, repeat 30 ends x 30 picks
- threading: `1-30`
- tie-up: `1+2+3+4+5+7+8+9+10+13+14+15+19+20+25, 2+3+4+5+6+8+9+10+11+14+15+16+20+21+26, 3+4+5+6+7+9+10+11+12+15+16+17+21+22+27, 4+5+6+7+8+10+11+12+13+16+17+18+22+23+28, 5+6+7+8+9+11+12+13+14+17+18+19+23+24+29, 6+7+8+9+10+12+13+14+15+18+19+20+24+25+30, 1+7+8+9+10+11+13+14+15+16+19+20+21+25+26, 2+8+9+10+11+12+14+15+16+17+20+21+22+26+27, 3+9+10+11+12+13+15+16+17+18+21+22+23+27+28, 4+10+11+12+13+14+16+17+18+19+22+23+24+28+29, 5+11+12+13+14+15+17+18+19+20+23+24+25+29+30, 1+6+12+13+14+15+16+18+19+20+21+24+25+26+30, 1+2+7+13+14+15+16+17+19+20+21+22+25+26+27, 2+3+8+14+15+16+17+18+20+21+22+23+26+27+28, 3+4+9+15+16+17+18+19+21+22+23+24+27+28+29, 4+5+10+16+17+18+19+20+22+23+24+25+28+29+30, 1+5+6+11+17+18+19+20+21+23+24+25+26+29+30, 1+2+6+7+12+18+19+20+21+22+24+25+26+27+30, 1+2+3+7+8+13+19+20+21+22+23+25+26+27+28, 2+3+4+8+9+14+20+21+22+23+24+26+27+28+29, 3+4+5+9+10+15+21+22+23+24+25+27+28+29+30, 1+4+5+6+10+11+16+22+23+24+25+26+28+29+30, 1+2+5+6+7+11+12+17+23+24+25+26+27+29+30, 1+2+3+6+7+8+12+13+18+24+25+26+27+28+30, 1+2+3+4+7+8+9+13+14+19+25+26+27+28+29, 2+3+4+5+8+9+10+14+15+20+26+27+28+29+30, 1+3+4+5+6+9+10+11+15+16+21+27+28+29+30, 1+2+4+5+6+7+10+11+12+16+17+22+28+29+30, 1+2+3+5+6+7+8+11+12+13+17+18+23+29+30, 1+2+3+4+6+7+8+9+12+13+14+18+19+24+30`
- treadling: `1-30`
- check: every thread interlaces; max warp float 5, max weft float 5; warp-up 50%; single cloth yes

#### `shaded-twill-30-double` Double-shaded twill 1/4 2/3 3/2 4/1 3/2 2/3
- DERIVED; WAT p.48 (component twills stated; Fig. 46 D); 30 shafts, 30 treadles, repeat 30 ends x 30 picks
- threading: `1-30`
- tie-up: `1+6+7+11+12+13+16+17+18+19+21+22+23+26+27, 2+7+8+12+13+14+17+18+19+20+22+23+24+27+28, 3+8+9+13+14+15+18+19+20+21+23+24+25+28+29, 4+9+10+14+15+16+19+20+21+22+24+25+26+29+30, 1+5+10+11+15+16+17+20+21+22+23+25+26+27+30, 1+2+6+11+12+16+17+18+21+22+23+24+26+27+28, 2+3+7+12+13+17+18+19+22+23+24+25+27+28+29, 3+4+8+13+14+18+19+20+23+24+25+26+28+29+30, 1+4+5+9+14+15+19+20+21+24+25+26+27+29+30, 1+2+5+6+10+15+16+20+21+22+25+26+27+28+30, 1+2+3+6+7+11+16+17+21+22+23+26+27+28+29, 2+3+4+7+8+12+17+18+22+23+24+27+28+29+30, 1+3+4+5+8+9+13+18+19+23+24+25+28+29+30, 1+2+4+5+6+9+10+14+19+20+24+25+26+29+30, 1+2+3+5+6+7+10+11+15+20+21+25+26+27+30, 1+2+3+4+6+7+8+11+12+16+21+22+26+27+28, 2+3+4+5+7+8+9+12+13+17+22+23+27+28+29, 3+4+5+6+8+9+10+13+14+18+23+24+28+29+30, 1+4+5+6+7+9+10+11+14+15+19+24+25+29+30, 1+2+5+6+7+8+10+11+12+15+16+20+25+26+30, 1+2+3+6+7+8+9+11+12+13+16+17+21+26+27, 2+3+4+7+8+9+10+12+13+14+17+18+22+27+28, 3+4+5+8+9+10+11+13+14+15+18+19+23+28+29, 4+5+6+9+10+11+12+14+15+16+19+20+24+29+30, 1+5+6+7+10+11+12+13+15+16+17+20+21+25+30, 1+2+6+7+8+11+12+13+14+16+17+18+21+22+26, 2+3+7+8+9+12+13+14+15+17+18+19+22+23+27, 3+4+8+9+10+13+14+15+16+18+19+20+23+24+28, 4+5+9+10+11+14+15+16+17+19+20+21+24+25+29, 5+6+10+11+12+15+16+17+18+20+21+22+25+26+30`
- treadling: `1-30`
- check: every thread interlaces; max warp float 4, max weft float 4; warp-up 50%; single cloth yes
- note: Return half 3/2, 2/3 is inferred from "shade in both directions"

#### `shaded-twill-20` Single-shaded 4-end twill 3/1 3/1 2/2 1/3 ...
- DERIVED; WAT p.47 rule; 20 shafts, 20 treadles, repeat 20 ends x 20 picks
- threading: `1-20`
- tie-up: `1+2+3+5+6+7+9+10+13+17, 2+3+4+6+7+8+10+11+14+18, 3+4+5+7+8+9+11+12+15+19, 4+5+6+8+9+10+12+13+16+20, 1+5+6+7+9+10+11+13+14+17, 2+6+7+8+10+11+12+14+15+18, 3+7+8+9+11+12+13+15+16+19, 4+8+9+10+12+13+14+16+17+20, 1+5+9+10+11+13+14+15+17+18, 2+6+10+11+12+14+15+16+18+19, 3+7+11+12+13+15+16+17+19+20, 1+4+8+12+13+14+16+17+18+20, 1+2+5+9+13+14+15+17+18+19, 2+3+6+10+14+15+16+18+19+20, 1+3+4+7+11+15+16+17+19+20, 1+2+4+5+8+12+16+17+18+20, 1+2+3+5+6+9+13+17+18+19, 2+3+4+6+7+10+14+18+19+20, 1+3+4+5+7+8+11+15+19+20, 1+2+4+5+6+8+9+12+16+20`
- treadling: `1-20`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 50%; single cloth yes

#### `shaded-twill-16` Single-shaded 16-shaft twill 3/1 2/2 2/2 1/3
- DERIVED; WAT p.47 rule; 16 shafts, 16 treadles, repeat 16 ends x 16 picks
- threading: `1-16`
- tie-up: `1+2+3+5+6+9+10+13, 2+3+4+6+7+10+11+14, 3+4+5+7+8+11+12+15, 4+5+6+8+9+12+13+16, 1+5+6+7+9+10+13+14, 2+6+7+8+10+11+14+15, 3+7+8+9+11+12+15+16, 1+4+8+9+10+12+13+16, 1+2+5+9+10+11+13+14, 2+3+6+10+11+12+14+15, 3+4+7+11+12+13+15+16, 1+4+5+8+12+13+14+16, 1+2+5+6+9+13+14+15, 2+3+6+7+10+14+15+16, 1+3+4+7+8+11+15+16, 1+2+4+5+8+9+12+16`
- treadling: `1-16`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 50%; single cloth yes

#### `shaded-satin-stripe-5` Shaded 5-end satin stripe (1/4 to 4/1 and back), vertical shading
- DERIVED; Rule: add one mark next to each satin mark per step; 20 shafts, 5 treadles, repeat 60 ends x 5 picks
- threading: `1-5, 1-10, 6-15, 11-20, 16-20, 11-15, 11-15, 6-10, 6-10`
- tie-up: `1+6+8+11+13+15+16+17+18+20, 4+6+9+11+13+14+16+18+19+20, 2+7+9+11+12+14+16+17+18+19, 5+7+10+12+14+15+16+17+19+20, 3+8+10+12+13+15+17+18+19+20`
- treadling: `1-5`
- check: every thread interlaces; max warp float 4, max weft float 4; warp-up 50%; single cloth yes

#### `entwining-8-22` Entwining (plaited) 2/2 twill, 8x8
- DERIVED; Rule: POS p.75 (repeat = base twill repeat x number of twill lines); 4 shafts, 6 treadles, repeat 8 ends x 8 picks
- threading: `1-3, 1, 4, 2-4`
- tie-up: `1+4, 2+4, 2+3, 1+2, 3+4, 1+3`
- treadling: `1-4, 1, 5, 3, 6`
- check: every thread interlaces; max warp float 3, max weft float 2; warp-up 50%; single cloth yes
- evidence: offsets chosen by search for shortest floats

#### `entwining-12-22` Entwining (plaited) 2/2 twill, 12x12
- DERIVED; Rule: POS p.75 (repeat = base twill repeat x number of twill lines); 8 shafts, 8 treadles, repeat 12 ends x 12 picks
- threading: `1-7, 4, 5, 2, 3, 8`
- tie-up: `1+4+5+8, 2+5+6+8, 2+3+6+7, 1+2+4+7, 3+4+6+8, 1+2+5+7, 3+5+6+8, 1+3+4+7`
- treadling: `1-4, 1, 5, 3, 6, 1, 7, 3, 8`
- check: every thread interlaces; max warp float 3, max weft float 2; warp-up 50%; single cloth yes
- evidence: offsets chosen by search for shortest floats

#### `entwining-16-22` Entwining (plaited) 2/2 twill, 16x16
- DERIVED; Rule: POS p.75 (repeat = base twill repeat x number of twill lines); 8 shafts, 10 treadles, repeat 16 ends x 16 picks
- threading: `1-7, 1, 8, 6, 7, 4, 5, 2, 3, 8`
- tie-up: `1+4+5+8, 2+5+6+8, 2+3+6+7, 1+2+4+7, 3+4+6+8, 1+2+5+6, 3+4+7+8, 1+2+5+7, 3+5+6+8, 1+3+4+7`
- treadling: `1-4, 1, 5, 3, 6, 1, 7, 3, 8, 1, 9, 3, 10`
- check: every thread interlaces; max warp float 3, max weft float 2; warp-up 50%; single cloth yes
- evidence: offsets chosen by search for shortest floats

#### `entwining-20-22` Entwining (plaited) 2/2 twill, 20x20
- DERIVED; Rule: POS p.75 (repeat = base twill repeat x number of twill lines); 12 shafts, 12 treadles, repeat 20 ends x 20 picks
- threading: `1-11, 8, 9, 6, 7, 4, 5, 2, 3, 12`
- tie-up: `1+4+5+8+9+12, 2+5+6+9+10+12, 2+3+6+7+10+11, 1+2+4+7+8+11, 3+4+6+9+10+12, 1+2+5+6+8+11, 3+4+7+8+10+12, 1+2+5+6+9+11, 3+4+7+9+10+12, 1+2+5+7+8+11, 3+5+6+9+10+12, 1+3+4+7+8+11`
- treadling: `1-4, 1, 5, 3, 6, 1, 7, 3, 8, 1, 9, 3, 10, 1, 11, 3, 12`
- check: every thread interlaces; max warp float 3, max weft float 2; warp-up 50%; single cloth yes
- evidence: offsets chosen by search for shortest floats

#### `entwining-24-33` Entwining (plaited) 3/3 twill, 24x24
- DERIVED; Rule: POS p.75 (repeat = base twill repeat x number of twill lines); 16 shafts, 16 treadles, repeat 24 ends x 24 picks
- threading: `1-11, 1, 12, 13, 9, 10, 14, 6, 7, 15, 3, 4, 16, 12`
- tie-up: `1+2+6+7+8+12+13+15, 2+3+7+8+9+12+13+15, 3+4+8+9+10+13+15+16, 2+3+4+5+9+10+11+14, 1+2+3+5+6+10+11+14, 1+2+6+7+11+12+14+15, 1+5+6+7+8+12+13+16, 4+5+6+8+9+12+13+16, 3+4+5+9+10+13+14+16, 2+3+4+8+9+10+11+15, 1+2+3+7+8+9+11+15, 1+5+6+7+11+12+14+16, 4+5+6+10+11+12+14+16, 1+2+3+7+8+10+11+15, 4+5+7+8+9+12+13+16, 1+2+4+5+6+10+11+14`
- treadling: `1-11, 1, 12, 13, 9, 10, 14, 6, 7, 15, 3, 4, 16, 12`
- check: every thread interlaces; max warp float 4, max weft float 4; warp-up 50%; single cloth yes
- evidence: offsets chosen by search for shortest floats

#### `entwining-32-22` Entwining (plaited) 2/2 twill, 32x32
- DERIVED; Rule: POS p.75 (repeat = base twill repeat x number of twill lines); 16 shafts, 18 treadles, repeat 32 ends x 32 picks
- threading: `1-15, 1, 16, 14, 15, 12, 13, 10, 11, 8, 9, 6, 7, 4, 5, 2, 3, 16`
- tie-up: `1+4+5+8+9+12+13+16, 2+5+6+9+10+13+14+16, 2+3+6+7+10+11+14+15, 1+2+4+7+8+11+12+15, 3+4+6+9+10+13+14+16, 1+2+5+6+8+11+12+15, 3+4+7+8+10+13+14+16, 1+2+5+6+9+10+12+15, 3+4+7+8+11+12+14+16, 1+2+5+6+9+10+13+14, 3+4+7+8+11+12+15+16, 1+2+5+6+9+10+13+15, 3+4+7+8+11+13+14+16, 1+2+5+6+9+11+12+15, 3+4+7+9+10+13+14+16, 1+2+5+7+8+11+12+15, 3+5+6+9+10+13+14+16, 1+3+4+7+8+11+12+15`
- treadling: `1-4, 1, 5, 3, 6, 1, 7, 3, 8, 1, 9, 3, 10, 1, 11, 3, 12, 1, 13, 3, 14, 1, 15, 3, 16, 1, 17, 3, 18`
- check: every thread interlaces; max warp float 3, max weft float 2; warp-up 50%; single cloth yes
- evidence: offsets chosen by search for shortest floats

#### `entwining-32-44` Entwining (plaited) 4/4 twill, 32x32
- DERIVED; Rule: POS p.75 (repeat = base twill repeat x number of twill lines); 24 shafts, 18 treadles, repeat 32 ends x 32 picks
- threading: `1-15, 1, 16-18, 12, 13, 19, 20, 8, 9, 21, 22, 4, 5, 23, 24, 16`
- tie-up: `1+2+7+8+9+10+15+16+17+20+21+24, 1+2+3+8+9+10+11+16+17+18+21+22, 3+4+9+10+11+12+16+17+18+21+22+24, 4+5+10+11+12+13+17+18+21+22+23+24, 3+4+5+6+11+12+13+14+18+19+22+23, 2+3+4+5+6+7+12+13+14+15+19+20, 1+2+3+4+7+8+13+14+15+19+20+22, 1+2+3+8+9+14+15+16+19+20+21+22, 1+6+7+8+9+10+11+16+17+18+23+24, 5+6+7+8+11+12+16+17+18+20+23+24, 4+5+6+7+12+13+17+18+19+20+23+24, 2+3+4+5+10+11+12+13+14+15+21+22, 1+2+3+4+9+10+11+12+15+18+21+22, 1+6+7+8+9+14+15+16+19+20+23+24, 5+6+7+8+13+14+16+17+19+20+23+24, 1+2+3+4+9+10+13+14+15+19+21+22, 5+6+9+10+11+12+16+17+18+21+23+24, 1+2+5+6+7+8+13+14+15+19+20+23`
- treadling: `1-8, 1, 9-11, 5, 12, 13, 2, 1, 14, 15, 11, 5, 12, 16, 8, 1, 9, 17, 4-6, 18, 14`
- check: every thread interlaces; max warp float 5, max weft float 6; warp-up 50%; single cloth yes
- evidence: offsets chosen by search for shortest floats

#### `crepe-checker-8` Crepe, checkerboard of motif and its reversed complement, 8 shafts
- DERIVED; Rule: OEL pp.192-193 (transposition) ; 8 shafts, 5 treadles, repeat 8 ends x 8 picks
- threading: `1-8`
- tie-up: `1+2+4+6, 3+4+7+8, 2+3+5+8, 1+4+6+7, 2+5+6+8`
- treadling: `1-5, 2, 4, 3`
- check: every thread interlaces; max warp float 2, max weft float 2; warp-up 50%; single cloth yes
- note: motif found by search: shortest floats, least diagonal correlation

#### `crepe-checker-12` same, 12 shafts
- DERIVED; Rule: OEL pp.192-193 (transposition) ; 10 shafts, 9 treadles, repeat 12 ends x 12 picks
- threading: `1-8, 3, 4, 9, 10`
- tie-up: `4+5+7+9+10, 1+2+3+7+8, 4+5+6+9+10, 2+3+7+8+10, 2+4+5+6+10, 1+2+4+7+8, 1+4+5+6+9, 1+2+3+6+8, 4+6+8+9+10`
- treadling: `1-7, 2, 3, 8, 9, 6`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 50%; single cloth yes
- note: motif found by search: shortest floats, least diagonal correlation

#### `crepe-checker-16` same, 16 shafts
- DERIVED; Rule: OEL pp.192-193 (transposition) ; 16 shafts, 16 treadles, repeat 16 ends x 16 picks
- threading: `1-16`
- tie-up: `2+5+6+7+8+13+14+16, 4+5+9+10+11+14+15+16, 1+2+3+5+7+8+11+13, 3+5+6+9+10+13+15+16, 1+2+3+7+8+11+12+13, 1+3+4+5+6+9+10+15, 1+6+7+8+12+13+14+15, 1+2+3+4+8+10+11+12, 5+6+8+10+13+14+15+16, 1+2+3+6+7+8+12+13, 3+5+9+10+11+13+15+16, 1+2+5+7+8+11+13+14, 3+4+5+9+10+11+15+16, 1+2+7+9+11+12+13+14, 4+5+6+7+9+14+15+16, 2+3+4+9+10+11+12+16`
- treadling: `1-16`
- check: every thread interlaces; max warp float 4, max weft float 4; warp-up 50%; single cloth yes
- note: motif found by search: shortest floats, least diagonal correlation

#### `crepe-rotate-8` Crepe, motif in four rotated positions, 8 shafts
- DERIVED; Rule: WAT p.77 (motif turned in different directions); 8 shafts, 8 treadles, repeat 8 ends x 8 picks
- threading: `1-8`
- tie-up: `2+4+6+7, 1+3+5+8, 1+4+5+7, 2+3+6+8, 1+3+6+7, 2+4+5+8, 1+4+6+8, 2+3+5+7`
- treadling: `1-8`
- check: every thread interlaces; max warp float 2, max weft float 2; warp-up 50%; single cloth yes
- note: motif found by search: shortest floats, least diagonal correlation

#### `crepe-rotate-12` same, 12 shafts
- DERIVED; Rule: WAT p.77 (motif turned in different directions); 12 shafts, 12 treadles, repeat 12 ends x 12 picks
- threading: `1-12`
- tie-up: `1+2+5+8+9+12, 3+5+6+7+10+12, 2+3+7+8+10+11, 1+4+5+6+9, 1+3+7+9+11+12, 2+3+5+6+7+9+11, 2+4+6+7+8+10+11, 1+2+4+6+10+12, 4+7+8+9+12, 2+3+5+6+10+11, 1+3+6+7+8+10, 1+4+5+8+11+12`
- treadling: `1-12`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 50%; single cloth yes
- note: motif found by search: shortest floats, least diagonal correlation

#### `crepe-rotate-16` same, 16 shafts
- DERIVED; Rule: WAT p.77 (motif turned in different directions); 16 shafts, 16 treadles, repeat 16 ends x 16 picks
- threading: `1-16`
- tie-up: `2+4+5+6+7+9+10+15, 1+3+5+10+12+13+14+16, 2+4+6+7+8+9+12+15, 2+4+6+9+11+13+14+16, 2+3+6+7+8+9+11+15+16, 4+5+10+12+13+14+16, 1+2+6+7+8+10+12+14+16, 1+3+4+5+10+12+14, 3+5+7+12+13+14+16, 1+3+5+7+9+10+11+15+16, 1+3+4+5+7+12+13, 1+2+6+8+9+10+11+14+15, 1+3+4+6+8+11+13+15, 2+5+8+9+10+11+13+15, 1+3+4+5+7+12+14+16, 2+7+8+10+11+12+13+15`
- treadling: `1-16`
- check: every thread interlaces; max warp float 4, max weft float 4; warp-up 50%; single cloth yes
- note: motif found by search: shortest floats, least diagonal correlation

#### `crepe-satin-8` Crepe from 8-end satin (counter 3) with marks added at offsets (1, 2, 4)
- DERIVED; Rule: OEL p.185, WAT p.75 (add marks to a satin base); 8 shafts, 8 treadles, repeat 8 ends x 8 picks
- threading: `1-8`
- tie-up: `1+3+5+6, 1+4+6+8, 1+3+4+7, 2+4+6+7, 1+2+5+7, 2+4+5+8, 3+5+7+8, 2+3+6+8`
- treadling: `1-8`
- check: every thread interlaces; max warp float 3, max weft float 2; warp-up 50%; single cloth yes
- note: offsets = picks above each satin mark

#### `crepe-satin-10` Crepe from 10-end satin (counter 3) with marks added at offsets (1, 2, 5, 7)
- DERIVED; Rule: OEL p.185, WAT p.75 (add marks to a satin base); 10 shafts, 10 treadles, repeat 10 ends x 10 picks
- threading: `1-10`
- tie-up: `1+2+4+6+7, 1+3+4+8+9, 1+5+6+8+10, 2+3+5+7+8, 2+4+5+9+10, 1+2+6+7+9, 3+4+6+8+9, 1+3+5+6+10, 2+3+7+8+10, 4+5+7+9+10`
- treadling: `1-10`
- check: every thread interlaces; max warp float 3, max weft float 3; warp-up 50%; single cloth yes
- note: offsets = picks above each satin mark

#### `crepe-satin-12` Crepe from 12-end satin (counter 5) with marks added at offsets (1, 3, 4, 6, 9)
- DERIVED; Rule: OEL p.185, WAT p.75 (add marks to a satin base); 12 shafts, 12 treadles, repeat 12 ends x 12 picks
- threading: `1-12`
- tie-up: `1+4+5+7+8+10, 1+3+6+9+10+12, 2+3+5+6+8+11, 1+4+7+8+10+11, 1+3+4+6+9+12, 2+5+6+8+9+11, 1+2+4+7+10+11, 3+4+6+7+9+12, 2+5+8+9+11+12, 1+2+4+5+7+10, 3+6+7+9+10+12, 2+3+5+8+11+12`
- treadling: `1-12`
- check: every thread interlaces; max warp float 2, max weft float 2; warp-up 50%; single cloth yes
- note: offsets = picks above each satin mark

#### `crepe-satin-16` Crepe from 16-end satin (counter 7) with marks added at offsets (1, 3, 4, 6, 8, 11, 14)
- DERIVED; Rule: OEL p.185, WAT p.75 (add marks to a satin base); 16 shafts, 16 treadles, repeat 16 ends x 16 picks
- threading: `1-16`
- tie-up: `1+4+5+7+9+10+12+15, 1+3+6+8+11+12+14+16, 2+3+5+7+8+10+13+15, 1+4+6+9+10+12+14+15, 1+3+5+6+8+11+13+16, 2+4+7+8+10+12+13+15, 1+3+4+6+9+11+14+15, 2+5+6+8+10+11+13+16, 1+2+4+7+9+12+13+15, 3+4+6+8+9+11+14+16, 2+5+7+10+11+13+15+16, 1+2+4+6+7+9+12+14, 3+5+8+9+11+13+14+16, 2+4+5+7+10+12+15+16, 1+3+6+7+9+11+12+14, 2+3+5+8+10+13+14+16`
- treadling: `1-16`
- check: every thread interlaces; max warp float 2, max weft float 2; warp-up 50%; single cloth yes
- note: offsets = picks above each satin mark

#### `crepe-superpose-12` Crepe, 6-thread weave superposed on 4-thread sateen
- DERIVED; Rule: WAT p.77 (insertion of one weave over another; repeat = LCM); 12 shafts, 12 treadles, repeat 12 ends x 12 picks
- threading: `1-12`
- tie-up: `1+4+5+7+9+10, 2+3+5+7+8+11, 2+3+6+9+10+12, 1+4+7+8+10+12, 1+2+5+8+9+11, 3+6+7+9+11+12, 1+2+4+6+7+10, 2+4+5+8+11+12, 1+3+5+6+9+12, 1+3+4+7+10+11, 2+5+6+8+10+11, 3+4+6+8+9+12`
- treadling: `1-12`
- check: every thread interlaces; max warp float 2, max weft float 2; warp-up 50%; single cloth yes

## Exact drafts for true crepe, gothic, plaited/braided, pebble, snowflake, gebrochene

### Takeaway
Crepe (including oatmeal, granite, sponge) and plaited/braided are solved with public-domain drafts. Gothic, pebble, snowflake and gebrochene were not found as named public-domain drafts.

### Cited Findings
- Crepe: use `watson-77`, `watson-78`, `watson-79` (oatmeal), `watson-80` (granite), `watson-84` (sponge) and the `oelsner-*` crepes. 4-shaft: `oelsner-796`, `oelsner-797`. — [Watson](https://archive.org/details/TextileDesignAndColour), [Oelsner](https://archive.org/details/handbookofweaves00oelsiala)
- Plaited/braided/entwining: `oelsner-596` (16 shafts, 24x24, floats 4) is the clearest, then `oelsner-586`, `-588`, `-591`, `-592`, `-595`, `-599`, `watson-m`. — [Oelsner](https://archive.org/details/handbookofweaves00oelsiala)
- Snowflake: 8-shaft "Swedish Snowflake" is credited to Atwater, with a threading reworked by David Xenakis and a 4-shaft "Canadian Snowflake" compressed by Laura Fry's blog. — [Laura's Loom](https://laurasloom.blogspot.com/2018/04/all-about-twills.html?m=1). A search listing dated Atwater's publication to the August 1945 Shuttle Craft Bulletin and called snowflakes advancing twills ([Handwoven](https://handwovenmagazine.com/library/-4N55CLTQwCzPKA4xP9IpA/)); I saw this only in a search summary. 1945 is after 1930, so not copied.

### Inferences
- `snowflake-style-*` are my mirrored advancing twills, treadled as drawn. They share the idea, not the draft.
- `gebrochene-*` are irregularly reversed straight draws treadled as drawn. I take "gebrochene" to mean broken/zigzag twill of this kind; name match UNCERTAIN.
- The nearest public-domain relatives of "pebble weave" are the granites and sponge weaves (`watson-80`, `watson-84`).

### Gaps
- "Gothic twill": no source found defining it. No draft given rather than guess one.
- "Pebble weave" on a shaft loom: only a Handwoven 4-shaft project title surfaced in search results; no definition. The term more often means Andean complementary-warp pebble weave (from general knowledge, not sourced).

## Generation rules

### Takeaway
All the needed families reduce to short rules, implemented in the DERIVED drafts above.

### Cited Findings
- Networked: an initial is the smallest information fixing a threading; repeat it to make a network; the 4-end network extends to any multiple of 4 shafts; if the threading falls on the network, any 4-shaft structure can be woven; a pattern line is placed on the network; the peg plan is built by "cut and paste" of different structures; an advancing twill threading that falls off the network does not give pure structures. — [O'Connor](https://www2.cs.arizona.edu/patterns/weaving/webdocs/opr_nddw.pdf)
- Networked twill: each group of four warp threads uses shafts from a fixed set. — [Handwoven glossary](https://handwovenmagazine.com/refresh-your-weaving-knowledge-with-this-twill-glossary)
- Advancing: runs of two or more ends, each starting one shaft higher or lower than the last. — [Handwoven glossary](https://handwovenmagazine.com/refresh-your-weaving-knowledge-with-this-twill-glossary). Example 1-5, 2-6, 3-7 and so on, 8 shafts, 3/3/1/1 tie-up; a commenter found 5-end runs mostly work, 4-end sometimes, 3-end rarely. — [Leigh](https://leighsfiberjournal.blogspot.com/2007/11/advancing-twills-simple-definition.html)
- Broken: skip shafts or treadles at the turn. Extended point: pass through all shafts more than once before reversing. Turned twill = warp and weft emphasis blocks; twill damask usually = turned broken twill. — [Handwoven glossary](https://handwovenmagazine.com/refresh-your-weaving-knowledge-with-this-twill-glossary)
- Crepe from satin: draft the satin, add one or more points above, below or beside each satin point. Crepe from float groups: make a group of risers, arrange it in satin order, stitch any long floats. — [Oelsner p. 185-186](https://archive.org/details/handbookofweaves00oelsiala)
- Crepe by checkerboard: divide the repeat in four; balanced weave lower left; same weave reversed with risers and sinkers swapped lower right, starting from the last thread so the two break cleanly; upper half swaps the two. — [Oelsner p. 192-193](https://archive.org/details/handbookofweaves00oelsiala)
- Other crepe methods: rearrange warp order (same chain, new drawing-in), then filling order as well; interlock a weave with its reverse; superimpose two weaves; draft a weave in four turned positions on alternate threads. — [Oelsner p. 196-217](https://archive.org/details/handbookofweaves00oelsiala)
- Crepe with plain threads: odd ends weave plain, even ends carry floats in satin order; repeat = twice the sateen base. Superposition: repeat = LCM of the two weaves; use at least one irregular weave. — [Watson p. 76-77](https://archive.org/details/TextileDesignAndColour)
- Crepe quality: avoid stripes; keep all floats near equal length. — [Oelsner p. 175](https://archive.org/details/handbookofweaves00oelsiala)
- Undulating: offset the floats irregularly. A 2/2 twill stepped 1 can be combined with a longer-float twill (3/2/1/2) stepped 2, because the line thins when stepped 2. — [Oelsner p. 77-81](https://archive.org/details/handbookofweaves00oelsiala). Curved twill: run a regular twill on a curved draft; drawback is uneven float length. — [Watson p. 53-54](https://archive.org/details/TextileDesignAndColour)
- Curved twill, alternative: switch between 45 degree and steep twills without interrupting the run. — [Posselt p. 62](https://archive.org/details/technologyoftext1889poss2)
- Entwining/plaited: sets of twill lines meet a second set at right angles, each continuing where the other stops; shafts = base-twill repeat x number of lines (2/2 with 2 lines = 8; 3, 4, 5 lines = 12, 16, 20; 3/3 with 4 lines = 24). — [Posselt p. 75](https://archive.org/details/technologyoftext1889poss2)
- Interlacing diamonds: draw diamond base lines; from each crossing run marks right and left alternately; thicken lines to the wanted float; leave blanks at the crossings. — [Watson p. 61](https://archive.org/details/TextileDesignAndColour)
- Shaded twill: concatenate small twills whose floats grow or shrink (single: 5/1 4/2 3/3 2/4 1/5; double: up then down). — [Watson p. 47-48](https://archive.org/details/TextileDesignAndColour)
- Zigzag twills of any pattern: vary the distance run before reversing (Figs. 631-635). — [Oelsner p. 141](https://archive.org/details/handbookofweaves00oelsiala)
- Damask clean cut: the last warp and filling thread of one effect must work opposite to the first of the next; 5-end satin order 4, 1, 3, 5, 2; 8-end 3, 8, 5, 2, 7, 4, 1, 6; 10-end 7, 10, 3, 6, 9, 2, 5, 8, 1, 4. — [Posselt p. 29-30](https://archive.org/details/technologyoftext1889poss2)
- Satin: adjacent threads must never be stitched on the same pick; scatter stitchers as widely as possible. — [Oelsner](https://archive.org/details/handbookofweaves00oelsiala)

### Inferences
- Network snapping used here: end e (from 0) may use shafts s with s mod 4 = e mod 4; take the first such shaft at or above the pattern line, wrapping. Tie-up for N shafts: for d = (s - t) mod N, raise if d < N/2 and d mod 4 < 3, or d >= N/2 and d mod 4 = 0.
- Entwining generator: cell (x, y) on a B x B repeat, B a multiple of the base twill; u = x - y, v = x + y; if floor((u+q)/B) + floor(v/B) is even use the right twill of u, else the left twill of v; search q and the two phases for shortest floats. This reproduces Posselt's repeat sizes; the number of distinct shafts can come out lower than his figure (for example 4 for the 8x8) because identical ends are merged.
- Damask/turned block generator: weft block raises shaft i on pick p when (i*m mod n) = p; warp block is the complement of the mirrored weave (i replaced by n-1-i). Python check: at every warp-direction block boundary, zero cells where adjacent ends do the same thing, in all 10 damask and turned-twill drafts (weft-direction boundaries not separately checked).
- Crepe search: random motif, checkerboard or rotate, then keep shortest floats and least same-state correlation between neighbouring picks at shift -1, 0, +1.
- Regular satin counters use 1 < m < N-1 and gcd(m, N) = 1 (general knowledge, consistent with Watson's sateen rule, which I did not quote in full).
- The wide satins (12 shafts and up) have floats of N-1 and are for very fine setts. All other drafts have floats of 8 or less.

### Gaps
- Schlein's and Inouye's own texts were not read (book and class only); network rules come second-hand through O'Connor, who credits Schlein's 1994 book.
- No named source for advancing points; `advancing-point-*` apply the advancing definition to point units.
- M and W twill is only mentioned, not defined, in the glossary used; `mw-16` uses my own standard extended-point turn.
