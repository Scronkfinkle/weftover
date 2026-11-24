# Double weave, deflected double weave, compound and texture weaves

**How to read the drafts.** Tie-ups list rising shafts; point-paper marks in all sources used mean warp up, so no shed was inverted. Draft order is end 1 left, pick 1 bottom of the printed design. VERBATIM = the interlacement was read cell by cell from a public-domain plate (machine-sampled from the page scan, or read by eye for the small cord and pique plates), then reduced to a minimal threading. Sampled plates that print two or more repeats were compared repeat against repeat. DERIVED = generated from a rule stated here. Every draft was checked on the endlessly repeated cloth with `scratch/dct/build.py`: no uninterlaced thread; floats are the longest on either face; layers = strongly connected components of the over/under graph (1 = one cloth, 2 = two cloths that would separate). 78 drafts follow. Shaft numbering is by first appearance and can be relabelled freely. Where the weft has several tones, repeat the weft colour list.

## Waffle on 5-16 shafts; Brighton honeycomb; sponge weave; missing Swedish/Danish textures

### Takeaway
One-line rules reproduce the printed plates exactly: single-line waffle (Oelsner 743 and 744), Brighton honeycomb (Nisbet 228, 229, 230) and the sponge weave (Nisbet 232). All are safe to generate.

### Cited Findings
- Ordinary honeycomb (waffle) is worked on 4, 5, 6 or 7 shaft point drafts, with modified forms in which two threads make the ridge — [Oelsner 1915 p.161](https://archive.org/details/handbookofweaves00oelsiala)
- Waffle construction: point draft, reversed, then one diamond filled and the other left blank; the face floats more of one yarn. With warp up, a 6-shaft version has weft floats 9,7,5,3,1 and warp floats 7,5,3,1; equal floats need two more picks than ends — [Watson 1912 pp.78-79](https://archive.org/details/textiledesignan00watsgoog)
- Large waffles made with a single diagonal are loose; a double row of base marks firms them — [Watson 1912 p.79](https://archive.org/details/textiledesignan00watsgoog)
- Brighton honeycomb: straight draft, repeat a multiple of four, single diagonal crossed by a double one; warp diamonds in the left and right corners, weft diamonds top and bottom; longest float = N/2 - 1; two large and two small hollows per repeat; one-sided — [Watson 1912 p.81](https://archive.org/details/textiledesignan00watsgoog); smallest is 8 x 8 and swapping the spots puts the weave wrong side up — [Nisbet 1906 pp.86-87](https://archive.org/details/grammaroftextile00nisb). The same rules appear in [Tom Beaudet's notes](https://fiberarts.org/weavers/Tom_Beaudet/index.html) as "honeycomb on one side". Note: a [blog summary](https://fibres2fashion.blogspot.com/2012/02/ordinary-honey-comb-brighton-honey-comb.html) says "four cells, two large and two small", which agrees.
- Colour placement: coloured ends and picks on the long floats make a check on the ridges; placed in between they show as small spots at the cell bottoms — [Watson 1912 p.81](https://archive.org/details/textiledesignan00watsgoog)
- Sponge weave: a small diamond spot set on a satin base; 10 x 10 standard, larger versions on 26 and 34 — [Nisbet 1906 pp.87-89](https://archive.org/details/grammaroftextile00nisb); Watson also names the 10-thread sateen form "sponge" — [Watson 1912 p.75](https://archive.org/details/textiledesignan00watsgoog)
- Grecian / huck-principle cloths: in the 12 x 12 form only end 1 rises on odd picks 3-11, and odd ends 3-11 rise only on pick 1, so threads lie in four strata; reversing warp and weft effect gives stripes (24 x 12) and checks (24 x 24) — [Nisbet 1906 pp.90-93](https://archive.org/details/grammaroftextile00nisb)

**Generation rules (checked by script)**
- **W1 waffle, n shafts** (n >= 4): point threading and treadling 1..n..2 (2n-2 threads); treadle t raises shaft t and every shaft s >= t+2. Longest float 2n-3 both ways. Matches Oelsner 743 (n=6) and 744 (n=7) cell for cell. Practical to about 8 shafts; use W2 above that.
- **W2 firm waffle**: treadle t raises s where s-t is 0 or 2, s-t >= 4, or t-s = 2. Longest float 2n-7.
- **B1 Brighton, N = 4m** (N >= 8), x, y from 0: raise if x-y = N/2 (mod N), or x+y = N/2 or N/2+2 (mod N), or (x,y) lies within taxicab distance N/4-1 of one of (N/4, 1), (N/4+1, N/2), (3N/4, N/2+1), (3N/4+1, 0). Straight draw. Floats N/2-1. Reproduces the N = 8, 12, 16 plates with zero differing cells.
- **S1 sponge, radius r**: repeat N = 4r^2+4r+2; spot = taxicab ball of radius r; each pick the spot centre moves s = 2r+1 ends. r=1 gives 10 shafts, r=2 gives 26. Floats 2r+1; warp and weft balance exactly. The r=2 result differs from the scan of Nisbet 233 in 3 of 676 cells; rows in the scan show white cells where the plate prints its light-shaded spot centres, so these look like sampling misses, not design differences. r=3 needs 50 shafts. Nisbet's 34-thread form does not fit this series and was not transcribed.

- **waffle-6**: Waffle, 6 shafts. VERBATIM. 6 shafts, 6 treadles, 10 ends x 10 picks. Source: [Oelsner Fig. 743, p.161](https://archive.org/details/handbookofweaves00oelsiala); status: public domain (US, pre-1931).
  - threading `1-6, 5-2`
  - tieup `1+3+4+5+6, 2+4+5+6, 3+5+6, 4+6, 5, 6`
  - treadling `1-6, 5-2`
  - warp_colors `1`, weft_colors `2`
  - check: uninterlaced 0; longest warp float 9, weft float 9; separate layers 1
- **waffle-7**: Waffle, 7 shafts. VERBATIM. 7 shafts, 7 treadles, 12 ends x 12 picks. Source: [Oelsner Fig. 744, p.161](https://archive.org/details/handbookofweaves00oelsiala); status: public domain (US, pre-1931).
  - threading `1-7, 6-2`
  - tieup `1+3+4+5+6+7, 2+4+5+6+7, 3+5+6+7, 4+6+7, 5+7, 6, 7`
  - treadling `1-7, 6-2`
  - warp_colors `1`, weft_colors `2`
  - check: uninterlaced 0; longest warp float 11, weft float 11; separate layers 1
- **waffle-7-firm**: Firm waffle (double plain line), 7 shafts. VERBATIM. 7 shafts, 7 treadles, 12 ends x 12 picks. Source: [Oelsner Fig. 745, p.161](https://archive.org/details/handbookofweaves00oelsiala); status: public domain (US, pre-1931).
  - threading `1-7, 6-2`
  - tieup `2+4+5+6+7, 1+3+5+6+7, 2+4+6+7, 3+5+7, 4+6, 5+7, 6`
  - treadling `1-7, 6-2`
  - warp_colors `1`, weft_colors `2`
  - check: uninterlaced 0; longest warp float 9, weft float 9; separate layers 1
- **waffle-9**: Waffle, 9 shafts. DERIVED. 9 shafts, 9 treadles, 16 ends x 16 picks. Source: rule W1 (this file); status: generic structure, generated here; no draft copied.
  - threading `1-9, 8-2`
  - tieup `1+3+4+5+6+7+8+9, 2+4+5+6+7+8+9, 3+5+6+7+8+9, 4+6+7+8+9, 5+7+8+9, 6+8+9, 7+9, 8, 9`
  - treadling `1-9, 8-2`
  - warp_colors `1`, weft_colors `2`
  - check: uninterlaced 0; longest warp float 15, weft float 15; separate layers 1
- **waffle-10**: Waffle, 10 shafts. DERIVED. 10 shafts, 10 treadles, 18 ends x 18 picks. Source: rule W1 (this file); status: generic structure, generated here; no draft copied.
  - threading `1-10, 9-2`
  - tieup `1+3+4+5+6+7+8+9+10, 2+4+5+6+7+8+9+10, 3+5+6+7+8+9+10, 4+6+7+8+9+10, 5+7+8+9+10, 6+8+9+10, 7+9+10, 8+10, 9, 10`
  - treadling `1-10, 9-2`
  - warp_colors `1`, weft_colors `2`
  - check: uninterlaced 0; longest warp float 17, weft float 17; separate layers 1
- **waffle-12**: Waffle, 12 shafts. DERIVED. 12 shafts, 12 treadles, 22 ends x 22 picks. Source: rule W1 (this file); status: generic structure, generated here; no draft copied.
  - threading `1-12, 11-2`
  - tieup `1+3+4+5+6+7+8+9+10+11+12, 2+4+5+6+7+8+9+10+11+12, 3+5+6+7+8+9+10+11+12, 4+6+7+8+9+10+11+12, 5+7+8+9+10+11+12, 6+8+9+10+11+12, 7+9+10+11+12, 8+10+11+12, 9+11+12, 10+12, 11, 12`
  - treadling `1-12, 11-2`
  - warp_colors `1`, weft_colors `2`
  - check: uninterlaced 0; longest warp float 21, weft float 21; separate layers 1
- **waffle-16**: Waffle, 16 shafts. DERIVED. 16 shafts, 16 treadles, 30 ends x 30 picks. Source: rule W1 (this file); status: generic structure, generated here; no draft copied.
  - threading `1-16, 15-2`
  - tieup `1+3+4+5+6+7+8+9+10+11+12+13+14+15+16, 2+4+5+6+7+8+9+10+11+12+13+14+15+16, 3+5+6+7+8+9+10+11+12+13+14+15+16, 4+6+7+8+9+10+11+12+13+14+15+16, 5+7+8+9+10+11+12+13+14+15+16, 6+8+9+10+11+12+13+14+15+16, 7+9+10+11+12+13+14+15+16, 8+10+11+12+13+14+15+16, 9+11+12+13+14+15+16, 10+12+13+14+15+16, 11+13+14+15+16, 12+14+15+16, 13+15+16, 14+16, 15, 16`
  - treadling `1-16, 15-2`
  - warp_colors `1`, weft_colors `2`
  - check: uninterlaced 0; longest warp float 29, weft float 29; separate layers 1
- **waffle-12-firm**: Firm waffle, 12 shafts. DERIVED. 12 shafts, 12 treadles, 22 ends x 22 picks. Source: rule W2 (this file); status: generic structure, generated here; no draft copied.
  - threading `1-12, 11-2`
  - tieup `1+3+5+6+7+8+9+10+11+12, 2+4+6+7+8+9+10+11+12, 1+3+5+7+8+9+10+11+12, 2+4+6+8+9+10+11+12, 3+5+7+9+10+11+12, 4+6+8+10+11+12, 5+7+9+11+12, 6+8+10+12, 7+9+11, 8+10+12, 9+11, 10+12`
  - treadling `1-12, 11-2`
  - warp_colors `1`, weft_colors `2`
  - check: uninterlaced 0; longest warp float 17, weft float 17; separate layers 1
- **waffle-16-firm**: Firm waffle, 16 shafts. DERIVED. 16 shafts, 16 treadles, 30 ends x 30 picks. Source: rule W2 (this file); status: generic structure, generated here; no draft copied.
  - threading `1-16, 15-2`
  - tieup `1+3+5+6+7+8+9+10+11+12+13+14+15+16, 2+4+6+7+8+9+10+11+12+13+14+15+16, 1+3+5+7+8+9+10+11+12+13+14+15+16, 2+4+6+8+9+10+11+12+13+14+15+16, 3+5+7+9+10+11+12+13+14+15+16, 4+6+8+10+11+12+13+14+15+16, 5+7+9+11+12+13+14+15+16, 6+8+10+12+13+14+15+16, 7+9+11+13+14+15+16, 8+10+12+14+15+16, 9+11+13+15+16, 10+12+14+16, 11+13+15, 12+14+16, 13+15, 14+16`
  - treadling `1-16, 15-2`
  - warp_colors `1`, weft_colors `2`
  - check: uninterlaced 0; longest warp float 25, weft float 25; separate layers 1
- **honeycomb-turned-12**: Two-thread-ridge honeycomb, 6x6 half drop. VERBATIM. 12 shafts, 12 treadles, 12 ends x 12 picks. Source: [Oelsner Fig. 747, p.162](https://archive.org/details/handbookofweaves00oelsiala); status: public domain (US, pre-1931).
  - threading `1-12`
  - tieup `1+2+3+4+5+7+9+10+11, 2+3+4+6+8+10, 3+5+9, 2+4+10, 1+3+4+5+9+11, 2+3+4+5+6+8+9+10+12, 1+3+4+5+7+8+9+10+11, 2+4+8+9+10+12, 3+9+11, 4+8+10, 3+5+7+9+10+11, 2+3+4+6+8+9+10+11+12`
  - treadling `1-12`
  - warp_colors `1`, weft_colors `2`
  - check: uninterlaced 0; longest warp float 5, weft float 5; separate layers 1
- **honeycomb-16**: Half-drop honeycomb, 16. VERBATIM. 16 shafts, 16 treadles, 16 ends x 16 picks. Source: [Oelsner Fig. 748, p.161](https://archive.org/details/handbookofweaves00oelsiala); status: public domain (US, pre-1931).
  - threading `1-16`
  - tieup `1+2+3+4+5+6+7+9+11+12+13+14+15, 2+3+4+5+6+8+10+12+13+14, 3+4+5+7+11+13, 4+6+12, 3+5+13, 2+4+5+6+12+14, 1+3+4+5+6+7+11+12+13+15, 2+3+4+5+6+7+8+10+11+12+13+14+16, 1+3+4+5+6+7+9+10+11+12+13+14+15, 2+4+5+6+10+11+12+13+14+16, 3+5+11+12+13+15, 4+12+14, 5+11+13, 4+6+10+12+13+14, 3+4+5+7+9+11+12+13+14+15, 2+3+4+5+6+8+10+11+12+13+14+15+16`
  - treadling `1-16`
  - warp_colors `1`, weft_colors `2`
  - check: uninterlaced 0; longest warp float 7, weft float 7; separate layers 1
- **honeycomb-20**: Half-drop honeycomb, 20. VERBATIM. 20 shafts, 20 treadles, 20 ends x 20 picks. Source: [Oelsner Fig. 749, p.162](https://archive.org/details/handbookofweaves00oelsiala); status: public domain (US, pre-1931).
  - threading `1-20`
  - tieup `1+2+3+4+5+6+7+8+9+11+13+14+15+16+17+18+19, 2+3+4+5+6+7+8+10+12+14+15+16+17+18, 3+4+5+6+7+9+13+15+16+17, 4+5+6+8+14+16, 5+7+15, 4+6+16, 3+5+6+7+15+17, 2+4+5+6+7+8+14+15+16+18, 1+3+4+5+6+7+8+9+13+14+15+16+17+19, 2+3+4+5+6+7+8+9+10+12+13+14+15+16+17+18+20, 1+3+4+5+6+7+8+9+11+12+13+14+15+16+17+18+19, 2+4+5+6+7+8+12+13+14+15+16+17+18+20, 3+5+6+7+13+14+15+16+17+19, 4+6+14+15+16+18, 5+15+17, 6+14+16, 5+7+13+15+16+17, 4+5+6+8+12+14+15+16+17+18, 3+4+5+6+7+9+11+13+14+15+16+17+18+19, 2+3+4+5+6+7+8+10+12+13+14+15+16+17+18+19+20`
  - treadling `1-20`
  - warp_colors `1`, weft_colors `2`
  - check: uninterlaced 0; longest warp float 9, weft float 9; separate layers 1
- **honeycomb-plain-16**: Warp and weft lozenge floats on plain weave, 16. VERBATIM. 16 shafts, 16 treadles, 16 ends x 16 picks. Source: [Oelsner Fig. 750, p.162](https://archive.org/details/handbookofweaves00oelsiala); status: public domain (US, pre-1931).
  - threading `1-16`
  - tieup `8+10+12+14+16, 1+7+8+9+11+13+15, 1+2+6+7+8+10+12+14+16, 1+2+3+5+6+7+8+9+11+13+15, 1+2+3+4+6+7+8+10+12+14+16, 1+2+3+7+8+9+11+13+15, 1+2+8+10+12+14+16, 1+9+11+13+15, 2+4+6+8+16, 1+3+5+7+9+15+16, 2+4+6+8+9+10+14+15+16, 1+3+5+7+9+10+11+13+14+15+16, 2+4+6+8+9+10+11+12+14+15+16, 1+3+5+7+9+10+11+15+16, 2+4+6+8+9+10+16, 1+3+5+7+9`
  - treadling `1-16`
  - warp_colors `1`, weft_colors `2`
  - check: uninterlaced 0; longest warp float 7, weft float 7; separate layers 1
- **honeycomb-blocks-12**: Warp and weft float squares on plain, 12. VERBATIM. 6 shafts, 6 treadles, 12 ends x 12 picks. Source: [Oelsner Fig. 751, p.162](https://archive.org/details/handbookofweaves00oelsiala); status: public domain (US, pre-1931).
  - threading `1-4, 3, 4, 1, 2, 5, 6, 5, 6`
  - tieup `1+3+5, 2+4+6, 1+3+5+6, 2+4+5+6, 1+5, 2+6`
  - treadling `1-4, 3, 4, 1, 2, 5, 6, 5, 6`
  - warp_colors `1`, weft_colors `2`
  - check: uninterlaced 0; longest warp float 5, weft float 5; separate layers 1
- **brighton-8**: Brighton honeycomb, 8 shafts. VERBATIM. 8 shafts, 8 treadles, 8 ends x 8 picks. Source: [Nisbet Fig. 228, pp.86-87](https://archive.org/details/grammaroftextile00nisb); status: public domain (US, pre-1931).
  - threading `1-8`
  - tieup `1+3+5+7+8, 2+3+4+6+8, 3+5+7, 2+4+8, 1+3+4+5+7, 2+4+6+7+8, 1+3+7, 4+6+8`
  - treadling `1-8`
  - warp_colors `1`, weft_colors `2`
  - check: uninterlaced 0; longest warp float 3, weft float 3; separate layers 1
- **brighton-12**: Brighton honeycomb, 12 shafts. VERBATIM. 12 shafts, 12 treadles, 12 ends x 12 picks. Source: [Nisbet Fig. 229, pp.86-87](https://archive.org/details/grammaroftextile00nisb); status: public domain (US, pre-1931).
  - threading `1-12`
  - tieup `1+3+4+5+7+9+10+11+12, 2+3+4+5+6+8+10+11+12, 3+4+5+7+9+11, 4+6+10, 3+5+11, 2+4+5+6+10+12, 1+3+4+5+6+7+9+10+11, 2+4+5+6+8+9+10+11+12, 1+3+5+9+10+11, 4+10+12, 5+9+11, 4+6+8+10+11+12`
  - treadling `1-12`
  - warp_colors `1`, weft_colors `2`
  - check: uninterlaced 0; longest warp float 5, weft float 5; separate layers 1
- **brighton-16**: Brighton honeycomb, 16 shafts. VERBATIM. 16 shafts, 16 treadles, 16 ends x 16 picks. Source: [Nisbet Fig. 230, pp.86-87](https://archive.org/details/grammaroftextile00nisb); status: public domain (US, pre-1931).
  - threading `1-16`
  - tieup `1+3+4+5+6+7+9+11+12+13+14+15+16, 2+3+4+5+6+7+8+10+12+13+14+15+16, 3+4+5+6+7+9+11+13+14+15, 4+5+6+8+12+14, 5+7+13, 4+6+14, 3+5+6+7+13+15, 2+4+5+6+7+8+12+13+14+16, 1+3+4+5+6+7+8+9+11+12+13+14+15, 2+4+5+6+7+8+10+11+12+13+14+15+16, 1+3+5+6+7+11+12+13+14+15, 4+6+12+13+14+16, 5+13+15, 6+12+14, 5+7+11+13+14+15, 4+5+6+8+10+12+13+14+15+16`
  - treadling `1-16`
  - warp_colors `1`, weft_colors `2`
  - check: uninterlaced 0; longest warp float 7, weft float 7; separate layers 1
- **brighton-20**: Brighton honeycomb, 20 shafts. DERIVED. 20 shafts, 20 treadles, 20 ends x 20 picks. Source: rule B1 (this file); status: generic structure, generated here; no draft copied.
  - threading `1-20`
  - tieup `1+3+4+5+6+7+8+9+11+13+14+15+16+17+18+19+20, 2+3+4+5+6+7+8+9+10+12+14+15+16+17+18+19+20, 3+4+5+6+7+8+9+11+13+15+16+17+18+19, 4+5+6+7+8+10+14+16+17+18, 5+6+7+9+15+17, 6+8+16, 5+7+17, 4+6+7+8+16+18, 3+5+6+7+8+9+15+16+17+19, 2+4+5+6+7+8+9+10+14+15+16+17+18+20, 1+3+4+5+6+7+8+9+10+11+13+14+15+16+17+18+19, 2+4+5+6+7+8+9+10+12+13+14+15+16+17+18+19+20, 1+3+5+6+7+8+9+13+14+15+16+17+18+19, 4+6+7+8+14+15+16+17+18+20, 5+7+15+16+17+19, 6+16+18, 7+15+17, 6+8+14+16+17+18, 5+6+7+9+13+15+16+17+18+19, 4+5+6+7+8+10+12+14+15+16+17+18+19+20`
  - treadling `1-20`
  - warp_colors `1`, weft_colors `2`
  - check: uninterlaced 0; longest warp float 9, weft float 9; separate layers 1
- **brighton-24**: Brighton honeycomb, 24 shafts. DERIVED. 24 shafts, 24 treadles, 24 ends x 24 picks. Source: rule B1 (this file); status: generic structure, generated here; no draft copied.
  - threading `1-24`
  - tieup `1+3+4+5+6+7+8+9+10+11+13+15+16+17+18+19+20+21+22+23+24, 2+3+4+5+6+7+8+9+10+11+12+14+16+17+18+19+20+21+22+23+24, 3+4+5+6+7+8+9+10+11+13+15+17+18+19+20+21+22+23, 4+5+6+7+8+9+10+12+16+18+19+20+21+22, 5+6+7+8+9+11+17+19+20+21, 6+7+8+10+18+20, 7+9+19, 6+8+20, 5+7+8+9+19+21, 4+6+7+8+9+10+18+19+20+22, 3+5+6+7+8+9+10+11+17+18+19+20+21+23, 2+4+5+6+7+8+9+10+11+12+16+17+18+19+20+21+22+24, 1+3+4+5+6+7+8+9+10+11+12+13+15+16+17+18+19+20+21+22+23, 2+4+5+6+7+8+9+10+11+12+14+15+16+17+18+19+20+21+22+23+24, 1+3+5+6+7+8+9+10+11+15+16+17+18+19+20+21+22+23, 4+6+7+8+9+10+16+17+18+19+20+21+22+24, 5+7+8+9+17+18+19+20+21+23, 6+8+18+19+20+22, 7+19+21, 8+18+20, 7+9+17+19+20+21, 6+7+8+10+16+18+19+20+21+22, 5+6+7+8+9+11+15+17+18+19+20+21+22+23, 4+5+6+7+8+9+10+12+14+16+17+18+19+20+21+22+23+24`
  - treadling `1-24`
  - warp_colors `1`, weft_colors `2`
  - check: uninterlaced 0; longest warp float 11, weft float 11; separate layers 1
- **brighton-32**: Brighton honeycomb, 32 shafts. DERIVED. 32 shafts, 32 treadles, 32 ends x 32 picks. Source: rule B1 (this file); status: generic structure, generated here; no draft copied.
  - threading `1-32`
  - tieup `1+3+4+5+6+7+8+9+10+11+12+13+14+15+17+19+20+21+22+23+24+25+26+27+28+29+30+31+32, 2+3+4+5+6+7+8+9+10+11+12+13+14+15+16+18+20+21+22+23+24+25+26+27+28+29+30+31+32, 3+4+5+6+7+8+9+10+11+12+13+14+15+17+19+21+22+23+24+25+26+27+28+29+30+31, 4+5+6+7+8+9+10+11+12+13+14+16+20+22+23+24+25+26+27+28+29+30, 5+6+7+8+9+10+11+12+13+15+21+23+24+25+26+27+28+29, 6+7+8+9+10+11+12+14+22+24+25+26+27+28, 7+8+9+10+11+13+23+25+26+27, 8+9+10+12+24+26, 9+11+25, 8+10+26, 7+9+10+11+25+27, 6+8+9+10+11+12+24+25+26+28, 5+7+8+9+10+11+12+13+23+24+25+26+27+29, 4+6+7+8+9+10+11+12+13+14+22+23+24+25+26+27+28+30, 3+5+6+7+8+9+10+11+12+13+14+15+21+22+23+24+25+26+27+28+29+31, 2+4+5+6+7+8+9+10+11+12+13+14+15+16+20+21+22+23+24+25+26+27+28+29+30+32, 1+3+4+5+6+7+8+9+10+11+12+13+14+15+16+17+19+20+21+22+23+24+25+26+27+28+29+30+31, 2+4+5+6+7+8+9+10+11+12+13+14+15+16+18+19+20+21+22+23+24+25+26+27+28+29+30+31+32, 1+3+5+6+7+8+9+10+11+12+13+14+15+19+20+21+22+23+24+25+26+27+28+29+30+31, 4+6+7+8+9+10+11+12+13+14+20+21+22+23+24+25+26+27+28+29+30+32, 5+7+8+9+10+11+12+13+21+22+23+24+25+26+27+28+29+31, 6+8+9+10+11+12+22+23+24+25+26+27+28+30, 7+9+10+11+23+24+25+26+27+29, 8+10+24+25+26+28, 9+25+27, 10+24+26, 9+11+23+25+26+27, 8+9+10+12+22+24+25+26+27+28, 7+8+9+10+11+13+21+23+24+25+26+27+28+29, 6+7+8+9+10+11+12+14+20+22+23+24+25+26+27+28+29+30, 5+6+7+8+9+10+11+12+13+15+19+21+22+23+24+25+26+27+28+29+30+31, 4+5+6+7+8+9+10+11+12+13+14+16+18+20+21+22+23+24+25+26+27+28+29+30+31+32`
  - treadling `1-32`
  - warp_colors `1`, weft_colors `2`
  - check: uninterlaced 0; longest warp float 15, weft float 15; separate layers 1
- **sponge-10**: Sponge weave, 10 shafts. VERBATIM. 10 shafts, 10 treadles, 10 ends x 10 picks. Source: [Nisbet Fig. 232, p.87](https://archive.org/details/grammaroftextile00nisb); status: public domain (US, pre-1931).
  - threading `1-10`
  - tieup `1+2+4+8+10, 1+3+4+5+7, 4+6+7+8+10, 1+3+7+9+10, 2+3+4+6+10, 3+5+6+7+9, 2+6+8+9+10, 1+2+3+5+9, 2+4+5+6+8, 1+5+7+8+9`
  - treadling `1-10`
  - warp_colors `1`, weft_colors `2`
  - check: uninterlaced 0; longest warp float 3, weft float 3; separate layers 1
- **sponge-26**: Sponge weave, 26 shafts. VERBATIM. 26 shafts, 26 treadles, 26 ends x 26 picks. Source: [Nisbet Fig. 233, p.88 (rule S1; see diff)](https://archive.org/details/grammaroftextile00nisb); status: public domain (US, pre-1931).
  - threading `1-26`
  - tieup `1+2+3+5+6+7+11+17+21+22+23+25+26, 1+2+4+5+6+7+8+10+11+12+16+22+26, 1+5+6+7+9+10+11+12+13+15+16+17+21, 6+10+11+12+14+15+16+17+18+20+21+22+26, 1+5+11+15+16+17+19+20+21+22+23+25+26, 1+2+4+5+6+10+16+20+21+22+24+25+26, 1+3+4+5+6+7+9+10+11+15+21+25+26, 4+5+6+8+9+10+11+12+14+15+16+20+26, 5+9+10+11+13+14+15+16+17+19+20+21+25, 4+10+14+15+16+18+19+20+21+22+24+25+26, 1+3+4+5+9+15+19+20+21+23+24+25+26, 2+3+4+5+6+8+9+10+14+20+24+25+26, 3+4+5+7+8+9+10+11+13+14+15+19+25, 4+8+9+10+12+13+14+15+16+18+19+20+24, 3+9+13+14+15+17+18+19+20+21+23+24+25, 2+3+4+8+14+18+19+20+22+23+24+25+26, 1+2+3+4+5+7+8+9+13+19+23+24+25, 2+3+4+6+7+8+9+10+12+13+14+18+24, 3+7+8+9+11+12+13+14+15+17+18+19+23, 2+8+12+13+14+16+17+18+19+20+22+23+24, 1+2+3+7+13+17+18+19+21+22+23+24+25, 1+2+3+4+6+7+8+12+18+22+23+24+26, 1+2+3+5+6+7+8+9+11+12+13+17+23, 2+6+7+8+10+11+12+13+14+16+17+18+22, 1+7+11+12+13+15+16+17+18+19+21+22+23, 1+2+6+12+16+17+18+20+21+22+23+24+26`
  - treadling `1-26`
  - warp_colors `1`, weft_colors `2`
  - check: uninterlaced 0; longest warp float 5, weft float 5; separate layers 1
- **sponge-check-6**: Small sponge, 6 shafts. VERBATIM. 6 shafts, 6 treadles, 12 ends x 12 picks. Source: [Nisbet Fig. 239, p.89](https://archive.org/details/grammaroftextile00nisb); status: public domain (US, pre-1931).
  - threading `2x(1-6)`
  - tieup `2+4, 1+2+3+5, 2+6, 3+5, 2+4+5+6, 1+5`
  - treadling `2x(1-6)`
  - warp_colors `1`, weft_colors `2`
  - check: uninterlaced 0; longest warp float 3, weft float 3; separate layers 1
- **sponge-warp-10**: Warp-faced sponge, 10 shafts. VERBATIM. 10 shafts, 10 treadles, 10 ends x 10 picks. Source: [Nisbet Fig. 236, p.88](https://archive.org/details/grammaroftextile00nisb); status: public domain (US, pre-1931).
  - threading `1-10`
  - tieup `1+3+5+6+7+8+9, 2+3+4+6+7+8, 1+2+3+4+5+7+9, 2+3+4+8+9+10, 1+3+5+7+8+9+10, 4+5+6+8+9+10, 1+3+4+5+6+7+9, 1+2+4+5+6+10, 1+2+3+5+7+9+10, 1+2+6+7+8+10`
  - treadling `1-10`
  - warp_colors `1`, weft_colors `2`
  - check: uninterlaced 0; longest warp float 5, weft float 5; separate layers 1
- **honeycomb-effect-16a**: Open honeycomb effect, 16. VERBATIM. 16 shafts, 16 treadles, 16 ends x 16 picks. Source: [Nisbet Fig. 240, p.89](https://archive.org/details/grammaroftextile00nisb); status: public domain (US, pre-1931).
  - threading `1-16`
  - tieup `1+7+9+11+12+13, 2+6+7+8+10+12, 1+3+5+6+7+11, 1+2+4+6+12+16, 1+5+11+13+15+16, 6+10+11+12+14+16, 5+7+9+10+11+15, 4+5+6+8+10+16, 1+3+4+5+9+15, 2+4+10+14+15+16, 3+9+11+13+14+15, 4+8+9+10+12+14, 3+5+7+8+9+13, 2+3+4+6+8+14, 1+2+3+7+13+15, 2+8+12+13+14+16`
  - treadling `1-16`
  - warp_colors `1`, weft_colors `2`
  - check: uninterlaced 0; longest warp float 5, weft float 5; separate layers 1
- **honeycomb-effect-16b**: Honeycomb effect, 16. VERBATIM. 16 shafts, 16 treadles, 16 ends x 16 picks. Source: [Nisbet Fig. 241, p.89](https://archive.org/details/grammaroftextile00nisb); status: public domain (US, pre-1931).
  - threading `1-16`
  - tieup `2+3+4+6+7+8+10+11+12, 1+3+7+9+11+13, 1+2+8+9+10+12+13+14+16, 1+3+7+9+13+15, 2+3+4+6+7+8+14+15+16, 3+5+7+9+13+15, 4+5+6+8+9+10+12+13+14, 3+5+9+11+13+15, 2+3+4+10+11+12+14+15+16, 1+3+5+9+11+15, 1+2+4+5+6+8+9+10+16, 1+5+7+9+11+15, 6+7+8+10+11+12+14+15+16, 1+5+7+11+13+15, 1+2+4+5+6+12+13+14+16, 1+3+5+7+11+13`
  - treadling `1-16`
  - warp_colors `1`, weft_colors `2`
  - check: uninterlaced 0; longest warp float 5, weft float 5; separate layers 1
- **honeycomb-effect-16c**: Warp-ridged honeycomb effect, 16. VERBATIM. 16 shafts, 16 treadles, 16 ends x 16 picks. Source: [Nisbet Fig. 242, p.89](https://archive.org/details/grammaroftextile00nisb); status: public domain (US, pre-1931).
  - threading `1-16`
  - tieup `1+3+7+9+11+12+13+14+15, 2+3+4+6+8+10+12+13+14, 1+2+3+4+5+7+9+13+15, 2+3+4+8+9+10+12+14+16, 3+5+7+8+9+10+11+13+15, 2+4+6+8+9+10+14+15+16, 1+3+5+9+11+13+14+15+16, 4+5+6+8+10+12+14+15+16, 1+3+4+5+6+7+9+11+15, 2+4+5+6+10+11+12+14+16, 1+5+7+9+10+11+12+13+15, 1+2+4+6+8+10+11+12+16, 1+2+3+5+7+11+13+15+16, 1+2+6+7+8+10+12+14+16, 1+3+5+6+7+8+9+11+13, 2+4+6+7+8+12+13+14+16`
  - treadling `1-16`
  - warp_colors `1`, weft_colors `2`
  - check: uninterlaced 0; longest warp float 5, weft float 5; separate layers 1
- **huckaback-10**: Huckaback towelling, 10-thread. VERBATIM. 6 shafts, 6 treadles, 10 ends x 10 picks. Source: [Nisbet Figs. 237 and 245, pp.88-90](https://archive.org/details/grammaroftextile00nisb); status: public domain (US, pre-1931).
  - threading `1-3, 2, 1, 4-6, 5, 4`
  - tieup `2+4+6, 1+3, 2+3+4+6, 1+3+5, 4+6, 1+3+5+6`
  - treadling `1-3, 2, 1, 4-6, 5, 4`
  - warp_colors `1`, weft_colors `2`
  - check: uninterlaced 0; longest warp float 5, weft float 5; separate layers 1
- **grecian-12**: Grecian / huck-principle float cloth. VERBATIM. 3 shafts, 3 treadles, 12 ends x 12 picks. Source: [Nisbet Fig. 246, p.90](https://archive.org/details/grammaroftextile00nisb); status: public domain (US, pre-1931).
  - threading `1-3, 4x(2, 3), 2`
  - tieup `1+3, 2, 1`
  - treadling `1-3, 4x(2, 3), 2`
  - warp_colors `1`, weft_colors `2`
  - check: uninterlaced 0; longest warp float 11, weft float 11; separate layers 1
- **grecian-stripe**: Grecian stripe. VERBATIM. 4 shafts, 4 treadles, 24 ends x 12 picks. Source: [Nisbet Fig. 247, p.90](https://archive.org/details/grammaroftextile00nisb); status: public domain (US, pre-1931).
  - threading `1-3, 4x(2, 3), 2, 1, 5x(2, 4), 2`
  - tieup `2, 1+3, 2+3, 1+3+4`
  - treadling `1-3, 4x(2, 3), 4`
  - warp_colors `1`, weft_colors `2`
  - check: uninterlaced 0; longest warp float 11, weft float 11; separate layers 1
- **grecian-check**: Grecian check (counterchange). DERIVED. 4 shafts, 6 treadles, 24 ends x 24 picks. Source: [Nisbet Fig. 249 idea, p.92](https://archive.org/details/grammaroftextile00nisb); status: public domain (US, pre-1931).
  - threading `1-3, 4x(2, 3), 2, 1, 5x(2, 4), 2`
  - tieup `2, 1+3, 2+3, 1+3+4, 1+4, 2+4`
  - treadling `1-3, 4x(2, 3), 4, 1, 5x(5, 6), 4`
  - warp_colors `1`, weft_colors `2`
  - check: uninterlaced 0; longest warp float 11, weft float 11; separate layers 1

### Inferences
- `grecian-check` is built by applying the counterchange described for Nisbet Fig. 249 to the verbatim stripe. Its phase may differ from the plate.
- `sponge-10` was constructed by S1 from the shaded satin marks visible in Fig. 232; machine sampling differed in 2 cells because of that shading.
- Single-repeat plates (honeycomb-effect a/b/c, honeycomb-20) had no second repeat to compare; each sampled grid is exactly invariant under its own half-drop or satin step, which random misreading would break.
- 16-shaft W1 floats (29) are only of use as fine thread or for a simulator.

### Gaps
- `huckaback-10` is the plain 10-thread huckaback; compare it with the existing `huck-spot` before adding.
- No Swedish or Danish language source for vaffelbinding, dreja or other Nordic textures was opened. Oelsner 746, 752-755 were not used (skewed scan or over 24 threads).

## Pique and corduroy (ours uncertain); Bedford cord and velveteen

### Takeaway
Our `pique` matches the fast-back wadded welt in Watson (Fig. 104 H) with the wadded unit repeated twice, so it is correct. Our `corduroy` is not a standard one: it has one pile pick per ground pick and W-binds it. The documented velvet cords use two to four pile picks per ground pick, bound in plain order on two adjacent ends.

### Cited Findings
- Welt/pique: plain face cloth, 2 face ends to 1 stitching end, dented face-stitch-face; stitching ends on a separate heavily weighted beam; all stitching ends rise together on two consecutive face picks to make the cut; no more than about twelve unstitched picks between cuts — [Watson 1912 pp.96-97](https://archive.org/details/textiledesignan00watsgoog)
- Wadding picks (thicker, usually two at a place): all face ends up, stitching ends down. Loose-back = stitchers rise only at the cut; fast-back = stitchers also weave plain with some or all wadding picks — [Watson 1912 p.98](https://archive.org/details/textiledesignan00watsgoog)
- Waved pique: the stitching lifts are in two alternate groups; one group starts on the face pick after the other finishes; two wadding picks go between groups; 10, 8 or 6 face picks between waddings; 72 face and 36 stitching ends per inch — [Watson 1912 p.99](https://archive.org/details/textiledesignan00watsgoog)
- Oelsner agrees: pique is 2 face : 1 back in warp and 2 face : 1 stuffer : 1 back in weft, stitched by lifting the back warp over two adjacent face picks, back warp under more tension; face may be twill, back usually plain — [Oelsner 1915 pp.299-302](https://archive.org/details/handbookofweaves00oelsiala)
- Bedford cord: pairs of plain ends at intervals; cord ends rise on picks 1-2 in alternate cords and picks 3-4 in the others; plain weave fills the rest. Cord ends float over three, under one; wadding ends rise where the pick floats behind their cord and stay down where it weaves plain. An odd number of cord ends requires reversing alternate plain pairs. Each cord may be 6, 8, 10 ends etc. — [Watson 1912 pp.93-94](https://archive.org/details/textiledesignan00watsgoog)
- Corduroy: plain, 3- or 4-end twill ground; usually two pile picks to one ground pick in heavy cords, three to five in velvet cords on plain ground. Same binding in every cord = equal floats, cut off-centre; reversed binding in alternate cords = long and short floats, cut in the centre; either way tufts are J-shaped and round the rib — [Nisbet 1906 pp.153-156](https://archive.org/details/grammaroftextile00nisb)
- With 72 finished ends per inch Watson's cords give 12, 9, 7, 6 cords per inch; heavy twill-back cords use 28-36 ends per inch — [Watson 1913 pp.373-374](https://archive.org/details/advancedtextiled00watsrich)
- Velveteen: pile binds only on alternate ends so that cutting races form; a row of tufts per ground pick; longer floats give longer pile — [Watson 1913 pp.367-369](https://archive.org/details/advancedtextiled00watsrich). Moleskin is the same structure left uncut — [Watson 1913 p.372](https://archive.org/details/advancedtextiled00watsrich)
- Double corduroy rug: four-shaft threading like an advancing twill; one tabby, two pattern picks, one tabby, two pattern picks; floats cut on the loom every 3-4 in — [Handwoven, Crater Rug](https://handwovenmagazine.com/crater-rug-in-double-corduroy/) (copyrighted; idea only, exact draft not shown)

**Generation rules**
- **C1 velvet cord**: cord width c (even; 6-12), p pile picks per ground pick; ground picks alternate odd ends, even ends; pile picks alternate "end a" and "end a+1" only, continuing alternately across ground picks. Weft float c-1; even c keeps the plain ground joined. For c >= 6 this is 4 shafts (2 binders + rest by parity).
- **Q1 welt**: shafts 1, 2 face, 3 stitch (loose back) or 3, 4 stitch (fast back); ends `1, 3, 2, 1, 4, 2`. Face picks 1 / 2; wadding 1+2, or 1+2+3 / 1+2+4 fast-back; cut 1+stitch, 2+stitch. With w unstitched face picks, loose-back warp float on the back = w + waddings.
- **BC1 Bedford**: 2 plain shafts + 2 per cord group + 1 wadding shaft per group.

- **corduroy-velvet-3**: Velvet cord, three pile picks. VERBATIM. 4 shafts, 4 treadles, 6 ends x 8 picks. Source: [Nisbet Fig. 370, p.154](https://archive.org/details/grammaroftextile00nisb); status: public domain (US, pre-1931).
  - threading `1-4, 1, 2`
  - tieup `3, 4, 1+3, 2+4`
  - treadling `1, 2, 1, 3-1, 2, 4`
  - warp_colors `2`, weft_colors `3x(1), 2`
  - check: uninterlaced 0; longest warp float 7, weft float 5; separate layers 1
- **corduroy-velvet-4**: Velvet cord, reversed binding, four pile picks. VERBATIM. 6 shafts, 4 treadles, 20 ends x 10 picks. Source: [Nisbet Fig. 371, p.154](https://archive.org/details/grammaroftextile00nisb); status: public domain (US, pre-1931).
  - threading `1, 2, 1-4, 4x(1, 2), 5, 6, 1, 2, 1, 2`
  - tieup `3+6, 4+5, 1+3+5, 2+4+6`
  - treadling `1, 2, 1-3, 1, 2, 1, 2, 4`
  - warp_colors `2`, weft_colors `4x(1), 2`
  - check: uninterlaced 0; longest warp float 9, weft float 10; separate layers 1
- **corduroy-thickset**: Thickset cord, 2/1 twill ground. VERBATIM. 5 shafts, 5 treadles, 6 ends x 9 picks. Source: [Nisbet Fig. 373, p.156](https://archive.org/details/grammaroftextile00nisb); status: public domain (US, pre-1931).
  - threading `1-3, 1, 4, 5`
  - tieup `2+5, 3+4, 1+2+4, 2+3+4+5, 1+3+5`
  - treadling `1-3, 1, 2, 4, 1, 2, 5`
  - warp_colors `2`, weft_colors `1, 1, 2`
  - check: uninterlaced 0; longest warp float 5, weft float 3; separate layers 1
- **corduroy-twill**: Cord with 2/1 twill back. VERBATIM. 7 shafts, 5 treadles, 12 ends x 9 picks. Source: [Watson 1913 Fig. 390 P, p.374](https://archive.org/details/advancedtextiled00watsrich); status: public domain (US, pre-1931).
  - threading `1-5, 3, 6, 7, 3-5, 3`
  - tieup `1+2+4+5+6+7, 1+7, 2+6, 2+3+5+7, 1+3+4+6`
  - treadling `1-4, 2, 3, 5, 2, 3`
  - warp_colors `2`, weft_colors `2, 1, 1`
  - check: uninterlaced 0; longest warp float 5, weft float 6; separate layers 1
- **corduroy-10**: Plain-back cord, ten ends. VERBATIM. 4 shafts, 4 treadles, 10 ends x 8 picks. Source: [Watson 1913 Fig. 390 L, p.374](https://archive.org/details/advancedtextiled00watsrich); status: public domain (US, pre-1931).
  - threading `1-4, 3, 4, 3, 4, 3, 4`
  - tieup `1+3, 1, 2, 2+4`
  - treadling `1-3, 2, 4-2, 3`
  - warp_colors `2`, weft_colors `2, 1, 1, 1`
  - check: uninterlaced 0; longest warp float 7, weft float 9; separate layers 1
- **corduroy-12**: Plain-back wide cord, twelve ends. VERBATIM. 4 shafts, 4 treadles, 12 ends x 10 picks. Source: [Watson 1913 Fig. 390 M, p.374](https://archive.org/details/advancedtextiled00watsrich); status: public domain (US, pre-1931).
  - threading `1-4, 4x(3, 4)`
  - tieup `1+3, 1, 2, 2+4`
  - treadling `1-3, 2-4, 2, 3, 2, 3`
  - warp_colors `2`, weft_colors `2, 4x(1)`
  - check: uninterlaced 0; longest warp float 9, weft float 11; separate layers 1
- **velveteen**: Tabby-back velveteen. VERBATIM. 4 shafts, 5 treadles, 6 ends x 8 picks. Source: [Watson 1913 Fig. 384 G, p.368](https://archive.org/details/advancedtextiled00watsrich); status: public domain (US, pre-1931).
  - threading `1-3, 2, 4, 2`
  - tieup `1+3+4, 1, 3, 4, 2`
  - treadling `1-5, 2-4`
  - warp_colors `2`, weft_colors `2, 1, 1, 1`
  - check: uninterlaced 0; longest warp float 7, weft float 5; separate layers 1
- **moleskin**: Moleskin. VERBATIM. 6 shafts, 6 treadles, 6 ends x 9 picks. Source: [Watson 1913 Fig. 387 A, p.372](https://archive.org/details/advancedtextiled00watsrich); status: public domain (US, pre-1931).
  - threading `1-6`
  - tieup `1+3+4+6, 1, 3, 1+2+4+5, 5, 2+3+5+6`
  - treadling `1-5, 2, 6, 3, 5`
  - warp_colors `2`, weft_colors `2, 1, 1`
  - check: uninterlaced 0; longest warp float 5, weft float 5; separate layers 1
- **welt-loose-unwadded**: Welt, loose back, no wadding. VERBATIM. 3 shafts, 4 treadles, 6 ends x 8 picks. Source: [Watson 1912 Fig. 104 F, p.97](https://archive.org/details/textiledesignan00watsgoog); status: public domain (US, pre-1931).
  - threading `2x(1, 3, 2)`
  - tieup `1, 2, 1+3, 2+3`
  - treadling `1, 2, 1, 2, 1-4`
  - warp_colors `2, 1, 2`, weft_colors `2`
  - check: uninterlaced 0; longest warp float 6, weft float 2; separate layers 1
- **welt-loose**: Welt pique, loose back, wadded. VERBATIM. 3 shafts, 5 treadles, 6 ends x 10 picks. Source: [Watson 1912 Fig. 104 G, p.97](https://archive.org/details/textiledesignan00watsgoog); status: public domain (US, pre-1931).
  - threading `2x(1, 3, 2)`
  - tieup `1, 2, 1+2, 1+3, 2+3`
  - treadling `1-3, 1-3, 1, 2, 4, 5`
  - warp_colors `2, 1, 2`, weft_colors `2, 2, 1, 2, 2, 1, 4x(2)`
  - check: uninterlaced 0; longest warp float 8, weft float 2; separate layers 1
- **welt-fast**: Welt pique, fast back, wadded. VERBATIM. 4 shafts, 6 treadles, 6 ends x 10 picks. Source: [Watson 1912 Fig. 104 H, p.98](https://archive.org/details/textiledesignan00watsgoog); status: public domain (US, pre-1931).
  - threading `1, 3-1, 4, 2`
  - tieup `1, 2, 1+2+3, 1+2+4, 1+3+4, 2+3+4`
  - treadling `1-3, 1, 2, 4, 1, 2, 5, 6`
  - warp_colors `2, 1, 2`, weft_colors `2, 2, 1, 2, 2, 1, 4x(2)`
  - check: uninterlaced 0; longest warp float 5, weft float 5; separate layers 1
- **bedford-8**: Plain-face Bedford cord, eight ends. DERIVED. 6 shafts, 4 treadles, 16 ends x 4 picks. Source: [Watson 1912 text p.93 (design F)](https://archive.org/details/textiledesignan00watsgoog); status: public domain (US, pre-1931).
  - threading `1-3, 2, 3, 2-4, 1, 5, 6, 5, 6, 5, 6, 4`
  - tieup `1+2+3+6, 2+3+4+5, 1+3+5+6, 2+4+5+6`
  - treadling `1-4`
  - warp_colors `2`, weft_colors `2`
  - check: uninterlaced 0; longest warp float 3, weft float 7; separate layers 1
- **bedford-wadded**: Wadded Bedford cord. DERIVED. 8 shafts, 4 treadles, 20 ends x 4 picks. Source: [Watson 1912 text p.94](https://archive.org/details/textiledesignan00watsgoog); status: public domain (US, pre-1931).
  - threading `1-4, 2-4, 2, 3, 5, 1, 6-8, 6-8, 6, 7, 5`
  - tieup `1+2+3+4+7, 2+3+4+5+6, 1+3+6+7+8, 2+5+6+7+8`
  - treadling `1-4`
  - warp_colors `2x(3x(2), 1, 2, 2, 1, 3x(2))`, weft_colors `2`
  - check: uninterlaced 0; longest warp float 3, weft float 9; separate layers 1

### Inferences
- Structurally our existing corduroy is a "fast pile" cloth and not wrong as cloth; rename it or replace it with `corduroy-velvet-3` (6 ends, 4 shafts).
- `welt-loose-unwadded` follows plate F (8 picks). Pile wefts in corduroy drafts are colour 1, ground colour 2; pique wadding is colour 1.
- `bedford-8`/`bedford-wadded` were generated from Watson's text because the plate was missing from the scan. Wadding positions within the cord are my choice.

### Gaps
- Watson Fig. 105 (waved pique) is blank in the Google scan, so no exact draft. Warp velvet and terry drafts were not extracted (Watson 1913 chapters exist). Cord designs Q, R, S of Fig. 390 not transcribed.

## Shadow weave: Atwater and Powell conversion; rep with more blocks; jin and turned taquete

### Takeaway
Atwater to Powell is a pure relabelling of shafts and treadles, so the cloth is identical; the general 2n-shaft rule below was asserted cell for cell on 6, 8, 12 and 16 shafts.

### Cited Findings
- Atwater places each light shadow on the opposite shaft (1-2-3-4 becomes 1-3-2-4-3-1-4-2); Powell puts each dark end and its shadow on adjacent shafts, forward pairs 1-2, 3-4, 5-6, 7-8, reversed pairs 2-1, 4-3, 6-5, 8-7, with a three-thread block at each change of direction — [Gist Yarn](https://www.gistyarn.com/blogs/how-to-weave/designing-your-own-shadow-weave-pattern)
- On four shafts the conversion swaps shafts 2 and 3 in threading and tie-up, and treadles 2 and 3 — [Handwoven, All you need for shadow weave](https://handwovenmagazine.com/all-you-need-for-shadow-weave/) (seen as a search extract)
- Atwater pairs on four shafts: dark 1/light 3, dark 2/light 4, dark 3/light 1, dark 4/light 2; structure is plain weave with two-thread skips. Eight shafts give four independent blocks, or eight linked ones with reversed pairs — [Handwoven, Shadow weave as a block weave](https://handwovenmagazine.com/the-draft-shadow-weave-as-a-block-weave). That page lists Powell blocks A 1-2, B 3-4, C 4-3, D 2-1; the relabelling gives C 2-1, D 4-3. Both sets hold the same four pairs; only the block letters differ.
- Warp rep threads its two colours on shafts as far apart as possible (1 with 3, 2 with 4), same source.
- Jin: "the top half of a tie-up in Jin needs to lift the opposite of the bottom half" (Bonnie Inouye comment) — [Syne Mitchell](https://synemitchell.com/2021/09/26/weaving-in-a-parallel-universe-linda-hartshorns-workshop/)
- Turned taquete on 8 shafts, four blocks: A 1-2-3-4, B 5-6-7-8, C 2-1-4-3, D 6-5-8-7; grounds 1+2+5+6 and 3+4+7+8; pattern treadles AB 1+3+6+8, BC 1+3+5+7, CD 2+4+5+7, AD 2+4+6+8; order ground, P, other ground, P; author found other pattern tie-ups failed — [Banner Mountain Textiles](https://bannermountaintextiles.blogspot.com/search/label/jin) (copyrighted blog; only the structural block rule is used, profile and treadling here are ours)
- Turned taquete = taquete draft turned 90 degrees, warp-faced, one shuttle — [Handwoven](https://handwovenmagazine.com/try-turned-taquete/); weft usually finer than warp — [Handwoven](https://handwovenmagazine.com/new-silk-book)

**Rules**
- **SH1 Atwater, 2n shafts**: for design line d, thread d (dark), d+n (light), mod 2n; treadle t raises t..t+n-1 (mod 2n); treadle as drawn in; 1 dark, 1 light in both directions.
- **SH2 Atwater to Powell**: shaft and treadle k -> 2k-1 if k <= n, else 2(k-n). Apply to threading, to tie-up rows, to treadle columns and to treadling. Inverse: odd k -> (k+1)/2, even k -> n+k/2. For n=2 it is exactly the 2/3 swap.
- **R1 rep, 4 shafts**: blocks 1-3, 2-4, 3-1, 4-2; blocks A/C and B/D are always opposites. Thick sheds 1+2, 2+3, 3+4, 1+4; thin pick = complement.
- **R2 rep, 2 shafts per block**: block b on 2b-1 (dark), 2b (light); thick pick raises the dark shaft of chosen blocks and the light shaft of the others; thin pick = complement. Blocks are independent: 4 on 8 shafts, 8 on 16. Keep at least two thick/thin pairs per row and shift the thin pick at a block change to avoid two picks in the same shed.
- **T1 turned taquete, independent blocks**: 4 shafts per block, colours alternating; grounds = (1,2 of every block) and (3,4 of every block); pattern pick raises 1+3 in blocks showing colour 1, and 2+4 elsewhere; order g1, P, g2, P.
- **T2 c colours**: 2c shafts per block; grounds are the first c and the last c; pattern raises the two ends of one colour per block. The pattern pick passes under one end in c.
- **J1 jin on N = 2m shafts**: thread parallel d, d+m, colours 1, 2; pattern shed contains exactly one of k and k+m for each k (halves complement); tabby odd/even after every pattern pick. For a twill tie-up {t+k : k in K}, K must satisfy the same complement test; m must be even so d and d+m fall in the same tabby for clean results.

- **shadow-6-atwater**: Shadow weave, 6 shafts, Atwater. DERIVED. 6 shafts, 6 treadles, 20 ends x 20 picks. Source: rule SH1 (this file); status: generic structure, generated here; no draft copied.
  - threading `1, 4, 2, 5, 3, 6, 4, 1, 5, 2, 6, 3, 5, 2, 4, 1, 3, 6, 2, 5`
  - tieup `1+2+3, 2+3+4, 3+4+5, 4+5+6, 1+5+6, 1+2+6`
  - treadling `1, 4, 2, 5, 3, 6, 4, 1, 5, 2, 6, 3, 5, 2, 4, 1, 3, 6, 2, 5`
  - warp_colors `1, 2`, weft_colors `1, 2`
  - check: uninterlaced 0; longest warp float 2, weft float 2; separate layers 1
- **shadow-6-powell**: Shadow weave, 6 shafts, Powell. DERIVED. 6 shafts, 6 treadles, 20 ends x 20 picks. Source: rule SH2 (same cloth as Atwater, asserted) (this file); status: generic structure, generated here; no draft copied.
  - threading `1-6, 2, 1, 4, 3, 6-1, 5, 6, 3, 4`
  - tieup `1+3+5, 2+4+6, 2+3+5, 1+4+6, 2+4+5, 1+3+6`
  - treadling `1-6, 2, 1, 4, 3, 6-1, 5, 6, 3, 4`
  - warp_colors `1, 2`, weft_colors `1, 2`
  - check: uninterlaced 0; longest warp float 2, weft float 2; separate layers 1
- **shadow-8-powell**: Shadow weave, 8 shafts, Powell. DERIVED. 8 shafts, 8 treadles, 28 ends x 28 picks. Source: rule SH2 (same cloth as Atwater, asserted) (this file); status: generic structure, generated here; no draft copied.
  - threading `1-8, 2, 1, 4, 3, 6, 5, 8-1, 7, 8, 5, 6, 3, 4`
  - tieup `1+3+5+7, 2+4+6+8, 2+3+5+7, 1+4+6+8, 2+4+5+7, 1+3+6+8, 2+4+6+7, 1+3+5+8`
  - treadling `1-8, 2, 1, 4, 3, 6, 5, 8-1, 7, 8, 5, 6, 3, 4`
  - warp_colors `1, 2`, weft_colors `1, 2`
  - check: uninterlaced 0; longest warp float 2, weft float 2; separate layers 1
- **shadow-12-atwater**: Shadow weave, 12 shafts, Atwater. DERIVED. 12 shafts, 12 treadles, 44 ends x 44 picks. Source: rule SH1 (this file); status: generic structure, generated here; no draft copied.
  - threading `1, 7, 2, 8, 3, 9, 4, 10, 5, 11, 6, 12, 7, 1, 8, 2, 9, 3, 10, 4, 11, 5, 12, 6, 11, 5, 10, 4, 9, 3, 8, 2, 7, 1, 6, 12, 5, 11, 4, 10, 3, 9, 2, 8`
  - tieup `1+2+3+4+5+6, 2+3+4+5+6+7, 3+4+5+6+7+8, 4+5+6+7+8+9, 5+6+7+8+9+10, 6+7+8+9+10+11, 7+8+9+10+11+12, 1+8+9+10+11+12, 1+2+9+10+11+12, 1+2+3+10+11+12, 1+2+3+4+11+12, 1+2+3+4+5+12`
  - treadling `1, 7, 2, 8, 3, 9, 4, 10, 5, 11, 6, 12, 7, 1, 8, 2, 9, 3, 10, 4, 11, 5, 12, 6, 11, 5, 10, 4, 9, 3, 8, 2, 7, 1, 6, 12, 5, 11, 4, 10, 3, 9, 2, 8`
  - warp_colors `1, 2`, weft_colors `1, 2`
  - check: uninterlaced 0; longest warp float 2, weft float 2; separate layers 1
- **shadow-12-powell**: Shadow weave, 12 shafts, Powell. DERIVED. 12 shafts, 12 treadles, 44 ends x 44 picks. Source: rule SH2 (same cloth as Atwater, asserted) (this file); status: generic structure, generated here; no draft copied.
  - threading `1-12, 2, 1, 4, 3, 6, 5, 8, 7, 10, 9, 12-1, 11, 12, 9, 10, 7, 8, 5, 6, 3, 4`
  - tieup `1+3+5+7+9+11, 2+4+6+8+10+12, 2+3+5+7+9+11, 1+4+6+8+10+12, 2+4+5+7+9+11, 1+3+6+8+10+12, 2+4+6+7+9+11, 1+3+5+8+10+12, 2+4+6+8+9+11, 1+3+5+7+10+12, 2+4+6+8+10+11, 1+3+5+7+9+12`
  - treadling `1-12, 2, 1, 4, 3, 6, 5, 8, 7, 10, 9, 12-1, 11, 12, 9, 10, 7, 8, 5, 6, 3, 4`
  - warp_colors `1, 2`, weft_colors `1, 2`
  - check: uninterlaced 0; longest warp float 2, weft float 2; separate layers 1
- **shadow-16-atwater**: Shadow weave, 16 shafts, Atwater. DERIVED. 16 shafts, 16 treadles, 60 ends x 60 picks. Source: rule SH1 (this file); status: generic structure, generated here; no draft copied.
  - threading `1, 9, 2, 10, 3, 11, 4, 12, 5, 13, 6, 14, 7, 15, 8, 16, 9, 1, 10, 2, 11, 3, 12, 4, 13, 5, 14, 6, 15, 7, 16, 8, 15, 7, 14, 6, 13, 5, 12, 4, 11, 3, 10, 2, 9, 1, 8, 16, 7, 15, 6, 14, 5, 13, 4, 12, 3, 11, 2, 10`
  - tieup `1+2+3+4+5+6+7+8, 2+3+4+5+6+7+8+9, 3+4+5+6+7+8+9+10, 4+5+6+7+8+9+10+11, 5+6+7+8+9+10+11+12, 6+7+8+9+10+11+12+13, 7+8+9+10+11+12+13+14, 8+9+10+11+12+13+14+15, 9+10+11+12+13+14+15+16, 1+10+11+12+13+14+15+16, 1+2+11+12+13+14+15+16, 1+2+3+12+13+14+15+16, 1+2+3+4+13+14+15+16, 1+2+3+4+5+14+15+16, 1+2+3+4+5+6+15+16, 1+2+3+4+5+6+7+16`
  - treadling `1, 9, 2, 10, 3, 11, 4, 12, 5, 13, 6, 14, 7, 15, 8, 16, 9, 1, 10, 2, 11, 3, 12, 4, 13, 5, 14, 6, 15, 7, 16, 8, 15, 7, 14, 6, 13, 5, 12, 4, 11, 3, 10, 2, 9, 1, 8, 16, 7, 15, 6, 14, 5, 13, 4, 12, 3, 11, 2, 10`
  - warp_colors `1, 2`, weft_colors `1, 2`
  - check: uninterlaced 0; longest warp float 2, weft float 2; separate layers 1
- **shadow-16-powell**: Shadow weave, 16 shafts, Powell. DERIVED. 16 shafts, 16 treadles, 60 ends x 60 picks. Source: rule SH2 (same cloth as Atwater, asserted) (this file); status: generic structure, generated here; no draft copied.
  - threading `1-16, 2, 1, 4, 3, 6, 5, 8, 7, 10, 9, 12, 11, 14, 13, 16-1, 15, 16, 13, 14, 11, 12, 9, 10, 7, 8, 5, 6, 3, 4`
  - tieup `1+3+5+7+9+11+13+15, 2+4+6+8+10+12+14+16, 2+3+5+7+9+11+13+15, 1+4+6+8+10+12+14+16, 2+4+5+7+9+11+13+15, 1+3+6+8+10+12+14+16, 2+4+6+7+9+11+13+15, 1+3+5+8+10+12+14+16, 2+4+6+8+9+11+13+15, 1+3+5+7+10+12+14+16, 2+4+6+8+10+11+13+15, 1+3+5+7+9+12+14+16, 2+4+6+8+10+12+13+15, 1+3+5+7+9+11+14+16, 2+4+6+8+10+12+14+15, 1+3+5+7+9+11+13+16`
  - treadling `1-16, 2, 1, 4, 3, 6, 5, 8, 7, 10, 9, 12, 11, 14, 13, 16-1, 15, 16, 13, 14, 11, 12, 9, 10, 7, 8, 5, 6, 3, 4`
  - warp_colors `1, 2`, weft_colors `1, 2`
  - check: uninterlaced 0; longest warp float 2, weft float 2; separate layers 1
- **rep-8**: Rep, four independent blocks, 8 shafts. DERIVED. 8 shafts, 8 treadles, 48 ends x 48 picks. Source: rule R2 (this file); status: generic structure, generated here; no draft copied.
  - threading `4x(1, 2), 4x(3, 4), 4x(5, 6), 4x(7, 8), 4x(5, 6), 4x(3, 4)`
  - tieup `1+4+6+8, 2+3+5+7, 2+3+6+8, 1+4+5+7, 2+4+5+8, 1+3+6+7, 2+4+6+7, 1+3+5+8`
  - treadling `4x(1, 2), 4x(3, 4), 4x(5, 6), 4x(7, 8), 4x(5, 6), 4x(3, 4)`
  - warp_colors `1, 2`, weft_colors `1, 2`
  - check: uninterlaced 0; longest warp float 2, weft float 2; separate layers 1
- **rep-8-frames**: Rep, four blocks combined in frames. DERIVED. 8 shafts, 8 treadles, 48 ends x 34 picks. Source: rule R2 (this file); status: generic structure, generated here; no draft copied.
  - threading `4x(1, 2), 4x(3, 4), 4x(5, 6), 4x(7, 8), 4x(5, 6), 4x(3, 4)`
  - tieup `1+3+5+7, 2+4+6+8, 1+4+6+8, 2+3+5+7, 1+4+5+8, 2+3+6+7, 1+4+6+7, 2+3+5+8`
  - treadling `1, 2, 1-4, 3, 4, 3-6, 5, 6, 5-8, 7, 8, 7, 8, 5, 6, 5, 6, 5, 6, 3, 4, 3, 4, 3, 4`
  - warp_colors `1, 2`, weft_colors `1, 2`
  - check: uninterlaced 0; longest warp float 2, weft float 2; separate layers 1
- **rep-16**: Rep, eight independent blocks, 16 shafts. DERIVED. 16 shafts, 16 treadles, 84 ends x 84 picks. Source: rule R2 (this file); status: generic structure, generated here; no draft copied.
  - threading `1, 2, 1, 2, 1-4, 3, 4, 3-6, 5, 6, 5-8, 7, 8, 7-10, 9, 10, 9-12, 11, 12, 11-14, 13, 14, 13-16, 15, 16, 15, 16, 13, 14, 13, 14, 13, 14, 11, 12, 11, 12, 11, 12, 9, 10, 9, 10, 9, 10, 7, 8, 7, 8, 7, 8, 5, 6, 5, 6, 5, 6, 3, 4, 3, 4, 3, 4`
  - tieup `1+3+6+8+9+12+14+16, 2+4+5+7+10+11+13+15, 2+3+5+8+10+11+14+16, 1+4+6+7+9+12+13+15, 2+4+5+7+10+12+13+16, 1+3+6+8+9+11+14+15, 2+4+6+7+9+12+14+15, 1+3+5+8+10+11+13+16, 1+4+6+8+9+11+14+16, 2+3+5+7+10+12+13+15, 2+3+6+8+10+11+13+16, 1+4+5+7+9+12+14+15, 2+4+5+8+10+12+13+15, 1+3+6+7+9+11+14+16, 1+4+6+7+10+12+14+15, 2+3+5+8+9+11+13+16`
  - treadling `1, 2, 1, 2, 1-4, 3, 4, 3-6, 5, 6, 5-8, 7, 8, 7-10, 9, 10, 9-12, 11, 12, 11-14, 13, 14, 13-16, 15, 16, 15, 16, 13, 14, 13, 14, 13, 14, 11, 12, 11, 12, 11, 12, 9, 10, 9, 10, 9, 10, 7, 8, 7, 8, 7, 8, 5, 6, 5, 6, 5, 6, 3, 4, 3, 4, 3, 4`
  - warp_colors `1, 2`, weft_colors `1, 2`
  - check: uninterlaced 0; longest warp float 2, weft float 2; separate layers 1
- **rep-4-four**: Rep, four linked blocks, 4 shafts. DERIVED. 4 shafts, 4 treadles, 48 ends x 32 picks. Source: rule R1 (this file); status: generic structure, generated here; no draft copied.
  - threading `4x(1, 3), 4x(2, 4), 4x(3, 1), 4x(4, 2), 4x(3, 1), 4x(2, 4)`
  - tieup `1+2, 3+4, 2+3, 1+4`
  - treadling `4x(1, 2), 4x(3, 4), 4x(2, 1), 4x(4, 3)`
  - warp_colors `1, 2`, weft_colors `1, 2`
  - check: uninterlaced 0; longest warp float 2, weft float 2; separate layers 1
- **turned-taquete-8-four**: Turned taquete, four linked blocks, 8 shafts. DERIVED. 8 shafts, 6 treadles, 96 ends x 96 picks. Source: [Banner Mountain Textiles block rule](https://bannermountaintextiles.blogspot.com/search/label/jin); status: generic structure, generated here; no draft copied.
  - threading `4x(1-4), 4x(5-8), 4x(2, 1, 4, 3), 4x(6, 5, 8, 7), 4x(2, 1, 4, 3), 4x(5-8)`
  - tieup `1+2+5+6, 3+4+7+8, 1+3+6+8, 1+3+5+7, 2+4+5+7, 2+4+6+8`
  - treadling `4x(1, 6, 2, 6), 4x(1, 3, 2, 3), 4x(1, 4, 2, 4), 4x(1, 5, 2, 5), 4x(1, 4, 2, 4), 4x(1, 3, 2, 3)`
  - warp_colors `1, 2`, weft_colors `3`
  - check: uninterlaced 0; longest warp float 3, weft float 2; separate layers 1
- **turned-taquete-16-four**: Turned taquete, four independent blocks, 16 shafts. DERIVED. 16 shafts, 10 treadles, 72 ends x 96 picks. Source: rule T1 (this file); status: generic structure, generated here; no draft copied.
  - threading `3x(1-4), 3x(5-8), 3x(9-12), 3x(13-16), 3x(9-12), 3x(5-8)`
  - tieup `1+2+5+6+9+10+13+14, 3+4+7+8+11+12+15+16, 1+3+6+8+10+12+14+16, 1+3+5+7+10+12+14+16, 2+4+5+7+9+11+14+16, 2+4+6+8+9+11+13+15, 2+4+6+8+10+12+13+15, 1+3+6+8+10+12+13+15, 1+3+6+8+9+11+14+16, 2+4+5+7+10+12+13+15`
  - treadling `3x(1, 3, 2, 3), 3x(1, 4, 2, 4), 3x(1, 5, 2, 5), 3x(1, 6, 2, 6), 3x(1, 7, 2, 7), 3x(1, 8, 2, 8), 3x(1, 9, 2, 9), 3x(1, 10, 2, 10)`
  - warp_colors `1, 2`, weft_colors `3`
  - check: uninterlaced 0; longest warp float 3, weft float 2; separate layers 1
- **turned-taquete-3color**: Turned taquete, three warp colours, two blocks, 12 shafts. DERIVED. 12 shafts, 5 treadles, 48 ends x 48 picks. Source: rule T2 (this file); status: generic structure, generated here; no draft copied.
  - threading `4x(1-6), 4x(7-12)`
  - tieup `1+2+3+7+8+9, 4+5+6+10+11+12, 1+4+8+11, 2+5+9+12, 3+6+7+10`
  - treadling `4x(1, 3, 2, 3), 4x(1, 4, 2, 4), 4x(1, 5, 2, 5)`
  - warp_colors `1-3`, weft_colors `4`
  - check: uninterlaced 0; longest warp float 3, weft float 4; separate layers 1
- **jin-12**: Jin, 12 shafts. DERIVED. 12 shafts, 14 treadles, 44 ends x 44 picks. Source: rule J1 (halves complement) (this file); status: generic structure, generated here; no draft copied.
  - threading `1, 7, 2, 8, 3, 9, 4, 10, 5, 11, 6, 12, 7, 1, 8, 2, 9, 3, 10, 4, 11, 5, 12, 6, 11, 5, 10, 4, 9, 3, 8, 2, 7, 1, 6, 12, 5, 11, 4, 10, 3, 9, 2, 8`
  - tieup `1+3+5+7+9+11, 2+4+6+8+10+12, 1+2+3+4+5+6, 2+3+4+5+6+7, 3+4+5+6+7+8, 4+5+6+7+8+9, 5+6+7+8+9+10, 6+7+8+9+10+11, 7+8+9+10+11+12, 1+8+9+10+11+12, 1+2+9+10+11+12, 1+2+3+10+11+12, 1+2+3+4+11+12, 1+2+3+4+5+12`
  - treadling `3, 1, 4, 2, 5, 1, 6, 2, 7, 1, 8, 2, 9, 1, 10, 2, 11, 1, 12, 2, 13, 1, 14, 2, 13, 1, 12, 2, 11, 1, 10, 2, 9, 1, 8, 2, 7, 1, 6, 2, 5, 1, 4, 2`
  - warp_colors `1, 2`, weft_colors `3`
  - check: uninterlaced 0; longest warp float 3, weft float 2; separate layers 1
- **jin-16**: Jin, 16 shafts. DERIVED. 16 shafts, 18 treadles, 60 ends x 60 picks. Source: rule J1 (halves complement) (this file); status: generic structure, generated here; no draft copied.
  - threading `1, 9, 2, 10, 3, 11, 4, 12, 5, 13, 6, 14, 7, 15, 8, 16, 9, 1, 10, 2, 11, 3, 12, 4, 13, 5, 14, 6, 15, 7, 16, 8, 15, 7, 14, 6, 13, 5, 12, 4, 11, 3, 10, 2, 9, 1, 8, 16, 7, 15, 6, 14, 5, 13, 4, 12, 3, 11, 2, 10`
  - tieup `1+3+5+7+9+11+13+15, 2+4+6+8+10+12+14+16, 1+2+3+4+5+6+7+8, 2+3+4+5+6+7+8+9, 3+4+5+6+7+8+9+10, 4+5+6+7+8+9+10+11, 5+6+7+8+9+10+11+12, 6+7+8+9+10+11+12+13, 7+8+9+10+11+12+13+14, 8+9+10+11+12+13+14+15, 9+10+11+12+13+14+15+16, 1+10+11+12+13+14+15+16, 1+2+11+12+13+14+15+16, 1+2+3+12+13+14+15+16, 1+2+3+4+13+14+15+16, 1+2+3+4+5+14+15+16, 1+2+3+4+5+6+15+16, 1+2+3+4+5+6+7+16`
  - treadling `3, 1, 4, 2, 5, 1, 6, 2, 7, 1, 8, 2, 9, 1, 10, 2, 11, 1, 12, 2, 13, 1, 14, 2, 15, 1, 16, 2, 17, 1, 18, 2, 17, 1, 16, 2, 15, 1, 14, 2, 13, 1, 12, 2, 11, 1, 10, 2, 9, 1, 8, 2, 7, 1, 6, 2, 5, 1, 4, 2`
  - warp_colors `1, 2`, weft_colors `3`
  - check: uninterlaced 0; longest warp float 3, weft float 2; separate layers 1
- **jin-16-fancy**: Jin, 16 shafts, shaded tie-up. DERIVED. 16 shafts, 18 treadles, 60 ends x 60 picks. Source: rule J1 (this file); status: generic structure, generated here; no draft copied.
  - threading `1, 9, 2, 10, 3, 11, 4, 12, 5, 13, 6, 14, 7, 15, 8, 16, 9, 1, 10, 2, 11, 3, 12, 4, 13, 5, 14, 6, 15, 7, 16, 8, 15, 7, 14, 6, 13, 5, 12, 4, 11, 3, 10, 2, 9, 1, 8, 16, 7, 15, 6, 14, 5, 13, 4, 12, 3, 11, 2, 10`
  - tieup `1+3+5+7+9+11+13+15, 2+4+6+8+10+12+14+16, 1+2+3+5+12+14+15+16, 1+2+3+4+6+13+15+16, 1+2+3+4+5+7+14+16, 1+2+3+4+5+6+8+15, 2+3+4+5+6+7+9+16, 1+3+4+5+6+7+8+10, 2+4+5+6+7+8+9+11, 3+5+6+7+8+9+10+12, 4+6+7+8+9+10+11+13, 5+7+8+9+10+11+12+14, 6+8+9+10+11+12+13+15, 7+9+10+11+12+13+14+16, 1+8+10+11+12+13+14+15, 2+9+11+12+13+14+15+16, 1+3+10+12+13+14+15+16, 1+2+4+11+13+14+15+16`
  - treadling `3, 1, 4, 2, 5, 1, 6, 2, 7, 1, 8, 2, 9, 1, 10, 2, 11, 1, 12, 2, 13, 1, 14, 2, 15, 1, 16, 2, 17, 1, 18, 2, 17, 1, 16, 2, 15, 1, 14, 2, 13, 1, 12, 2, 11, 1, 10, 2, 9, 1, 8, 2, 7, 1, 6, 2, 5, 1, 4, 2`
  - warp_colors `1, 2`, weft_colors `3`
  - check: uninterlaced 0; longest warp float 3, weft float 2; separate layers 1

### Inferences
- Jin rule on tabby parity is our derivation, tested at 12 and 16 shafts (m = 6, 8).
- The 8-block/8-shaft Powell form is the 16-thread straight case of SH2 with n=4.

### Gaps
- Sites listing complete rep treadling rules were not reached (one 404); R1 and R2 rest on the Handwoven warp-rep statement plus structure checks. No four-colour jin source found.

## Deflected double weave and double weave: verified forms, block and float planning

### Takeaway
Every two-colour DDW draft with two shafts per block is fixed by two binary matrices: which warp blocks of the other colour lie over each weft block. Floats equal group width + 1 when groups are even, whatever the matrix or shaft count.

### Cited Findings
- DDW alternates groups of at least four ends of one layer with groups of the other; for differential shrinkage, six, eight or more of the non-shrinking yarn alternate with two shrinking ends — [Handwoven, Determining sett](https://handwovenmagazine.com/determining-sett-for-deflected-doubleweave/)
- Sett 1 1/4 to 1 1/2 times the single-layer sett (10/2 cotton: 24 becomes 30-36); 6/6 or 8/8 groups move toward full double density; sample — same source
- DDW blocks are usually threaded odd-even on pairs of shafts, and a skeleton tie-up can make connections and pockets — [Handwoven, Layers of design](https://handwovenmagazine.com/idea-gallery-layers-of-design/) (search extract)
- It offers more blocks than conventional doubleweave — [Handwoven, van der Hoogt](https://handwovenmagazine.com/deflected-doubleweave-by-madelyn-van-der-hoogt) (article itself not read)
- Conventional double weave needs four shafts per block, hence two blocks on eight — [Arizona handout listing](https://www2.cs.arizona.edu/patterns/weaving/webdocs/opr_8s.pdf) (search extract)

**Rules**
- **D1 DDW**: p colour-1 blocks and q colour-2 blocks, two shafts each (2(p+q) shafts). On a weft of colour 1, block i, pick parity e: raise shaft e of every colour-1 block (plain weave with its own colour throughout) plus both shafts of each colour-2 block j with M1[i][j]=1. Colour-2 wefts likewise with M2. Give every row and column of M1 and M2 both a 0 and a 1, or that thread never changes side. M2 = complement of M1 makes the same colour win on both warp and weft crossings; M2 = M1 sets warp and weft figures against each other. Treadle in the same group order as threaded.
- **Float planning**: even group of g ends between neighbours of the other colour gives a float of g+1 (4 -> 5, 6 -> 7, checked); two groups of the other colour threaded side by side add their widths. The wide group in a 6/2 plan gives 7. Keep groups even so plain weave joins across gaps.
- **DW1 double weave blocks**: 4 shafts per block (odd dark, even light); dark pick raises one dark shaft in each block, plus both lights where light is on top; light pick raises one light plus both darks where dark is on top. k blocks need 4k shafts, independent.
- **DW2 multi-width plain, L layers**: 2L shafts, straight draw; a pick in layer m raises all shafts of layers above plus one of its own. Order down 1..L with the first shaft, back up L..1 with the second, so the weft folds at each edge. Sett L times; the fold side alternates. Use 4L shafts for twill layers.

- **ddw-6**: Deflected double weave, 6 shafts. DERIVED. 6 shafts, 6 treadles, 16 ends x 16 picks. Source: rule D1 (this file); status: generic structure, generated here; no draft copied.
  - threading `1, 2, 1-4, 3-6, 5, 6, 3, 4, 3, 4`
  - tieup `1+3+4+5, 2+3+4+6, 3+5+6, 4+5+6, 1+5, 2+6`
  - treadling `1, 2, 1-4, 3-6, 5, 6, 3, 4, 3, 4`
  - warp_colors `2x(1, 1, 1, 1, 2, 2, 2, 2)`, weft_colors `2x(1, 1, 1, 1, 2, 2, 2, 2)`
  - check: uninterlaced 0; longest warp float 5, weft float 5; separate layers 1
- **ddw-12-opposed**: DDW, 12 shafts, opposed faces. DERIVED. 12 shafts, 12 treadles, 24 ends x 24 picks. Source: rule D1 (this file); status: generic structure, generated here; no draft copied.
  - threading `1, 2, 1-4, 3-6, 5-8, 7-10, 9-12, 11, 12`
  - tieup `1+3+4+5+9, 2+3+4+6+10, 3+5+6+7+11, 4+5+6+8+12, 1+5+7+8+9, 2+6+7+8+10, 3+7+9+10+11, 4+8+9+10+12, 1+5+9+11+12, 2+6+10+11+12, 1+2+3+7+11, 1+2+4+8+12`
  - treadling `1, 2, 1-4, 3-6, 5-8, 7-10, 9-12, 11, 12`
  - warp_colors `3x(1, 1, 1, 1, 2, 2, 2, 2)`, weft_colors `3x(1, 1, 1, 1, 2, 2, 2, 2)`
  - check: uninterlaced 0; longest warp float 5, weft float 5; separate layers 1
- **ddw-16-twill**: DDW, 16 shafts, 2/2 block twill straight. DERIVED. 16 shafts, 16 treadles, 32 ends x 32 picks. Source: rule D1 (this file); status: generic structure, generated here; no draft copied.
  - threading `1, 2, 1-4, 3-6, 5-8, 7-10, 9-12, 11-14, 13-16, 15, 16`
  - tieup `1+3+4+5+7+8+9+13, 2+3+4+6+7+8+10+14, 1+2+3+5+6+7+11+15, 1+2+4+5+6+8+12+16, 1+5+7+8+9+11+12+13, 2+6+7+8+10+11+12+14, 3+5+6+7+9+10+11+15, 4+5+6+8+9+10+12+16, 1+5+9+11+12+13+15+16, 2+6+10+11+12+14+15+16, 3+7+9+10+11+13+14+15, 4+8+9+10+12+13+14+16, 1+3+4+5+9+13+15+16, 2+3+4+6+10+14+15+16, 1+2+3+7+11+13+14+15, 1+2+4+8+12+13+14+16`
  - treadling `1, 2, 1-4, 3-6, 5-8, 7-10, 9-12, 11-14, 13-16, 15, 16`
  - warp_colors `4x(1, 1, 1, 1, 2, 2, 2, 2)`, weft_colors `4x(1, 1, 1, 1, 2, 2, 2, 2)`
  - check: uninterlaced 0; longest warp float 5, weft float 5; separate layers 1
- **ddw-16-cross**: DDW, 16 shafts, crossed diagonal. DERIVED. 16 shafts, 8 treadles, 32 ends x 32 picks. Source: rule D1 (this file); status: generic structure, generated here; no draft copied.
  - threading `1, 2, 1-4, 3-6, 5-8, 7-10, 9-12, 11-14, 13-16, 15, 16`
  - tieup `1+3+4+5+9+13+15+16, 2+3+4+6+10+14+15+16, 3+5+6+7+9+10+11+15, 4+5+6+8+9+10+12+16, 1+5+7+8+9+11+12+13, 2+6+7+8+10+11+12+14, 1+2+3+7+11+13+14+15, 1+2+4+8+12+13+14+16`
  - treadling `1, 2, 1-4, 3-6, 5-8, 7, 8, 5, 6, 5-8, 7, 8, 1, 2, 1-4, 3, 4`
  - warp_colors `4x(1, 1, 1, 1, 2, 2, 2, 2)`, weft_colors `4x(1, 1, 1, 1, 2, 2, 2, 2)`
  - check: uninterlaced 0; longest warp float 5, weft float 5; separate layers 1
- **ddw-16-cross-point**: DDW, 16 shafts, crossed diagonal, point. DERIVED. 16 shafts, 8 treadles, 56 ends x 56 picks. Source: rule D1 (this file); status: generic structure, generated here; no draft copied.
  - threading `1, 2, 1-4, 3-6, 5-8, 7-10, 9-12, 11-14, 13-16, 15, 16, 13, 14, 13, 14, 11, 12, 11, 12, 9, 10, 9, 10, 7, 8, 7, 8, 5, 6, 5, 6, 3, 4, 3, 4`
  - tieup `1+3+4+5+9+13+15+16, 2+3+4+6+10+14+15+16, 3+5+6+7+9+10+11+15, 4+5+6+8+9+10+12+16, 1+5+7+8+9+11+12+13, 2+6+7+8+10+11+12+14, 1+2+3+7+11+13+14+15, 1+2+4+8+12+13+14+16`
  - treadling `1, 2, 1-4, 3-6, 5-8, 7, 8, 5, 6, 5-8, 7, 8, 1, 2, 1-4, 3, 4, 1, 2, 1, 2, 7, 8, 7, 8, 5, 6, 5-8, 7, 8, 5, 6, 5, 6, 3, 4, 3, 4`
  - warp_colors `7x(1, 1, 1, 1, 2, 2, 2, 2)`, weft_colors `7x(1, 1, 1, 1, 2, 2, 2, 2)`
  - check: uninterlaced 0; longest warp float 5, weft float 5; separate layers 1
- **ddw-8-differential**: DDW for differential shrinkage, 6/2 groups. DERIVED. 8 shafts, 8 treadles, 16 ends x 16 picks. Source: rule D1 + Handwoven ratio (this file); status: generic structure, generated here; no draft copied.
  - threading `1, 2, 1, 2, 1-6, 5, 6, 5-8`
  - tieup `1+3+4+5, 2+3+4+6, 3+5+6+7, 4+5+6+8, 1+5+7+8, 2+6+7+8, 1+2+3+7, 1+2+4+8`
  - treadling `1, 2, 1, 2, 1-6, 5, 6, 5-8`
  - warp_colors `2x(1, 1, 1, 1, 1, 1, 2, 2)`, weft_colors `2x(1, 1, 1, 1, 1, 1, 2, 2)`
  - check: uninterlaced 0; longest warp float 7, weft float 7; separate layers 1
- **ddw-8-six**: DDW, 8 shafts, six-end groups. DERIVED. 8 shafts, 8 treadles, 24 ends x 24 picks. Source: rule D1 (this file); status: generic structure, generated here; no draft copied.
  - threading `1, 2, 1, 2, 1-4, 3, 4, 3-6, 5, 6, 5-8, 7, 8, 7, 8`
  - tieup `1+3+4+5, 2+3+4+6, 1+2+3+7, 1+2+4+8, 1+5+7+8, 2+6+7+8, 3+5+6+7, 4+5+6+8`
  - treadling `1, 2, 1, 2, 1-4, 3, 4, 3-6, 5, 6, 5-8, 7, 8, 7, 8`
  - warp_colors `2x(1, 1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 2)`, weft_colors `2x(1, 1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 2)`
  - check: uninterlaced 0; longest warp float 7, weft float 7; separate layers 1
- **ddw-24**: DDW, 24 shafts, block twill. DERIVED. 24 shafts, 24 treadles, 48 ends x 48 picks. Source: rule D1 (this file); status: generic structure, generated here; no draft copied.
  - threading `1, 2, 1-4, 3-6, 5-8, 7-10, 9-12, 11-14, 13-16, 15-18, 17-20, 19-22, 21-24, 23, 24`
  - tieup `1+3+4+5+7+8+9+11+12+13+17+21, 2+3+4+6+7+8+10+11+12+14+18+22, 3+7+11+13+14+15+17+18+19+21+22+23, 4+8+12+13+14+16+17+18+20+21+22+24, 1+5+7+8+9+11+12+13+15+16+17+21, 2+6+7+8+10+11+12+14+15+16+18+22, 1+2+3+7+11+15+17+18+19+21+22+23, 1+2+4+8+12+16+17+18+20+21+22+24, 1+5+9+11+12+13+15+16+17+19+20+21, 2+6+10+11+12+14+15+16+18+19+20+22, 1+2+3+5+6+7+11+15+19+21+22+23, 1+2+4+5+6+8+12+16+20+21+22+24, 1+5+9+13+15+16+17+19+20+21+23+24, 2+6+10+14+15+16+18+19+20+22+23+24, 1+2+3+5+6+7+9+10+11+15+19+23, 1+2+4+5+6+8+9+10+12+16+20+24, 1+3+4+5+9+13+17+19+20+21+23+24, 2+3+4+6+10+14+18+19+20+22+23+24, 3+5+6+7+9+10+11+13+14+15+19+23, 4+5+6+8+9+10+12+13+14+16+20+24, 1+3+4+5+7+8+9+13+17+21+23+24, 2+3+4+6+7+8+10+14+18+22+23+24, 3+7+9+10+11+13+14+15+17+18+19+23, 4+8+9+10+12+13+14+16+17+18+20+24`
  - treadling `1, 2, 1-4, 3-6, 5-8, 7-10, 9-12, 11-14, 13-16, 15-18, 17-20, 19-22, 21-24, 23, 24`
  - warp_colors `6x(1, 1, 1, 1, 2, 2, 2, 2)`, weft_colors `6x(1, 1, 1, 1, 2, 2, 2, 2)`
  - check: uninterlaced 0; longest warp float 5, weft float 5; separate layers 1
- **ddw-32**: DDW, 32 shafts, block twill. DERIVED. 32 shafts, 32 treadles, 64 ends x 64 picks. Source: rule D1 (this file); status: generic structure, generated here; no draft copied.
  - threading `1, 2, 1-4, 3-6, 5-8, 7-10, 9-12, 11-14, 13-16, 15-18, 17-20, 19-22, 21-24, 23-26, 25-28, 27-30, 29-32, 31, 32`
  - tieup `1+3+4+5+7+8+9+11+12+13+15+16+17+21+25+29, 2+3+4+6+7+8+10+11+12+14+15+16+18+22+26+30, 3+7+11+15+17+18+19+21+22+23+25+26+27+29+30+31, 4+8+12+16+17+18+20+21+22+24+25+26+28+29+30+32, 1+5+7+8+9+11+12+13+15+16+17+19+20+21+25+29, 2+6+7+8+10+11+12+14+15+16+18+19+20+22+26+30, 1+2+3+7+11+15+19+21+22+23+25+26+27+29+30+31, 1+2+4+8+12+16+20+21+22+24+25+26+28+29+30+32, 1+5+9+11+12+13+15+16+17+19+20+21+23+24+25+29, 2+6+10+11+12+14+15+16+18+19+20+22+23+24+26+30, 1+2+3+5+6+7+11+15+19+23+25+26+27+29+30+31, 1+2+4+5+6+8+12+16+20+24+25+26+28+29+30+32, 1+5+9+13+15+16+17+19+20+21+23+24+25+27+28+29, 2+6+10+14+15+16+18+19+20+22+23+24+26+27+28+30, 1+2+3+5+6+7+9+10+11+15+19+23+27+29+30+31, 1+2+4+5+6+8+9+10+12+16+20+24+28+29+30+32, 1+5+9+13+17+19+20+21+23+24+25+27+28+29+31+32, 2+6+10+14+18+19+20+22+23+24+26+27+28+30+31+32, 1+2+3+5+6+7+9+10+11+13+14+15+19+23+27+31, 1+2+4+5+6+8+9+10+12+13+14+16+20+24+28+32, 1+3+4+5+9+13+17+21+23+24+25+27+28+29+31+32, 2+3+4+6+10+14+18+22+23+24+26+27+28+30+31+32, 3+5+6+7+9+10+11+13+14+15+17+18+19+23+27+31, 4+5+6+8+9+10+12+13+14+16+17+18+20+24+28+32, 1+3+4+5+7+8+9+13+17+21+25+27+28+29+31+32, 2+3+4+6+7+8+10+14+18+22+26+27+28+30+31+32, 3+7+9+10+11+13+14+15+17+18+19+21+22+23+27+31, 4+8+9+10+12+13+14+16+17+18+20+21+22+24+28+32, 1+3+4+5+7+8+9+11+12+13+17+21+25+29+31+32, 2+3+4+6+7+8+10+11+12+14+18+22+26+30+31+32, 3+7+11+13+14+15+17+18+19+21+22+23+25+26+27+31, 4+8+12+13+14+16+17+18+20+21+22+24+25+26+28+32`
  - treadling `1, 2, 1-4, 3-6, 5-8, 7-10, 9-12, 11-14, 13-16, 15-18, 17-20, 19-22, 21-24, 23-26, 25-28, 27-30, 29-32, 31, 32`
  - warp_colors `8x(1, 1, 1, 1, 2, 2, 2, 2)`, weft_colors `8x(1, 1, 1, 1, 2, 2, 2, 2)`
  - check: uninterlaced 0; longest warp float 5, weft float 5; separate layers 1
- **triple-width**: Triple-width plain weave, 6 shafts. DERIVED. 6 shafts, 6 treadles, 6 ends x 6 picks. Source: rule DW2 (this file); status: generic structure, generated here; no draft copied.
  - threading `1-6`
  - tieup `1, 1+2+3, 1+2+3+4+5, 1+2+3+4+6, 1+2+4, 2`
  - treadling `1-6`
  - warp_colors `1`, weft_colors `2`
  - check: uninterlaced 0; longest warp float 5, weft float 5; separate layers 3
- **quad-width**: Quadruple-width plain weave, 8 shafts. DERIVED. 8 shafts, 8 treadles, 8 ends x 8 picks. Source: rule DW2 (this file); status: generic structure, generated here; no draft copied.
  - threading `1-8`
  - tieup `1, 1+2+3, 1+2+3+4+5, 1+2+3+4+5+6+7, 1+2+3+4+5+6+8, 1+2+3+4+6, 1+2+4, 2`
  - treadling `1-8`
  - warp_colors `1`, weft_colors `2`
  - check: uninterlaced 0; longest warp float 7, weft float 7; separate layers 4
- **double-width-twill**: Double-width 2/2 twill, 8 shafts. DERIVED. 8 shafts, 8 treadles, 8 ends x 8 picks. Source: rule DW2 (this file); status: generic structure, generated here; no draft copied.
  - threading `1-8`
  - tieup `1+3, 1+2+3+4+5+7, 1+3+4+5+6+7, 3+5, 5+7, 1+3+5+6+7+8, 1+2+3+5+7+8, 1+7`
  - treadling `1-8`
  - warp_colors `1`, weft_colors `2`
  - check: uninterlaced 0; longest warp float 6, weft float 5; separate layers 2
- **double-blocks-12**: Double weave, three blocks, 12 shafts. DERIVED. 12 shafts, 12 treadles, 48 ends x 48 picks. Source: rule DW1 (this file); status: generic structure, generated here; no draft copied.
  - threading `3x(1-4), 3x(5-8), 3x(9-12), 3x(5-8)`
  - tieup `1+5+6+8+9+10+12, 1+2+3+6+10, 3+6+7+8+10+11+12, 1+3+4+8+12, 1+2+4+5+9+10+12, 2+5+6+7+10, 2+3+4+7+10+11+12, 4+5+7+8+12, 1+2+4+5+6+8+9, 2+6+9+10+11, 2+3+4+6+7+8+11, 4+8+9+11+12`
  - treadling `3x(1-4), 3x(5-8), 3x(9-12), 3x(5-8)`
  - warp_colors `1, 2`, weft_colors `1, 2`
  - check: uninterlaced 0; longest warp float 3, weft float 3; separate layers 1
- **double-blocks-16**: Double weave, four blocks, 16 shafts. DERIVED. 16 shafts, 16 treadles, 48 ends x 32 picks. Source: rule DW1 (this file); status: generic structure, generated here; no draft copied.
  - threading `1-4, 1-8, 5-12, 9-16, 13-16, 9-12, 9-12, 5-8, 5-8`
  - tieup `1+5+6+8+9+13+14+16, 1+2+3+6+9+10+11+14, 3+6+7+8+11+14+15+16, 1+3+4+8+9+11+12+16, 1+5+9+10+12+13+14+16, 1+2+3+5+6+7+10+14, 3+7+10+11+12+14+15+16, 1+3+4+5+7+8+12+16, 1+2+4+5+9+10+12+13, 2+5+6+7+10+13+14+15, 2+3+4+7+10+11+12+15, 4+5+7+8+12+13+15+16, 1+2+4+5+6+8+9+13, 2+6+9+10+11+13+14+15, 2+3+4+6+7+8+11+15, 4+8+9+11+12+13+15+16`
  - treadling `1-4, 1-8, 5-12, 9-16, 13-16`
  - warp_colors `1, 2`, weft_colors `1, 2`
  - check: uninterlaced 0; longest warp float 3, weft float 3; separate layers 1
- **double-blocks-32**: Double weave, eight blocks, 32 shafts. DERIVED. 32 shafts, 32 treadles, 112 ends x 64 picks. Source: rule DW1 (this file); status: generic structure, generated here; no draft copied.
  - threading `1-4, 1-8, 5-12, 9-16, 13-20, 17-24, 21-28, 25-32, 29-32, 25-28, 25-28, 21-24, 21-24, 17-20, 17-20, 13-16, 13-16, 9-12, 9-12, 5-8, 5-8`
  - tieup `1+5+9+10+12+13+14+16+17+18+20+21+22+24+25+26+28+29, 1+2+3+5+6+7+10+14+18+22+26+29+30+31, 3+7+10+11+12+14+15+16+18+19+20+22+23+24+26+27+28+31, 1+3+4+5+7+8+12+16+20+24+28+29+31+32, 1+2+4+5+9+13+14+16+17+18+20+21+22+24+25+29+30+32, 2+5+6+7+9+10+11+14+18+22+25+26+27+30, 2+3+4+7+11+14+15+16+18+19+20+22+23+24+27+30+31+32, 4+5+7+8+9+11+12+16+20+24+25+27+28+32, 1+2+4+5+6+8+9+13+17+18+20+21+25+26+28+29+30+32, 2+6+9+10+11+13+14+15+18+21+22+23+26+30, 2+3+4+6+7+8+11+15+18+19+20+23+26+27+28+30+31+32, 4+8+9+11+12+13+15+16+20+21+23+24+28+32, 1+2+4+5+6+8+9+10+12+13+17+21+22+24+25+26+28+29+30+32, 2+6+10+13+14+15+17+18+19+22+26+30, 2+3+4+6+7+8+10+11+12+15+19+22+23+24+26+27+28+30+31+32, 4+8+12+13+15+16+17+19+20+24+28+32, 1+2+4+5+6+8+9+10+12+13+17+21+25+26+28+29+30+32, 2+6+10+13+14+15+17+18+19+21+22+23+26+30, 2+3+4+6+7+8+10+11+12+15+19+23+26+27+28+30+31+32, 4+8+12+13+15+16+17+19+20+21+23+24+28+32, 1+2+4+5+6+8+9+13+14+16+17+18+20+21+25+29+30+32, 2+6+9+10+11+14+18+21+22+23+25+26+27+30, 2+3+4+6+7+8+11+14+15+16+18+19+20+23+27+30+31+32, 4+8+9+11+12+16+20+21+23+24+25+27+28+32, 1+2+4+5+9+10+12+13+14+16+17+18+20+21+22+24+25+29, 2+5+6+7+10+14+18+22+25+26+27+29+30+31, 2+3+4+7+10+11+12+14+15+16+18+19+20+22+23+24+27+31, 4+5+7+8+12+16+20+24+25+27+28+29+31+32, 1+5+6+8+9+10+12+13+14+16+17+18+20+21+22+24+25+26+28+29, 1+2+3+6+10+14+18+22+26+29+30+31, 3+6+7+8+10+11+12+14+15+16+18+19+20+22+23+24+26+27+28+31, 1+3+4+8+12+16+20+24+28+29+31+32`
  - treadling `1-4, 1-8, 5-12, 9-16, 13-20, 17-24, 21-28, 25-32, 29-32`
  - warp_colors `1, 2`, weft_colors `1, 2`
  - check: uninterlaced 0; longest warp float 3, weft float 3; separate layers 1

### Inferences
- Layer counts of 3, 4 and 2 for the multi-width drafts are correct by intent: the layers join only at weft turns, which the repeated-cloth test does not see.
- `ddw-8-six` is the classic form at larger group size; `ddw-16-twill` uses our library's colour-1 matrix but a different colour-2 phase.

### Gaps
- No published DDW draft was copied: all the DDW drafts found are in copyrighted magazines or books.

## Distorted-weft honeycomb and the remaining families

### Takeaway
Distorted-weft honeycomb extends to more blocks by a simple rule.

### Cited Findings
- It is a block weave: one section weaves plain while the other weaves floats, then they exchange; a heavy outline weft goes in for a row or two — [Schacht, Honeycomb](https://schachtspindle.com/pattern-3-honeycomb/) (copyrighted; idea only)

**Rule H1**: block b on shafts 2b-1, 2b. Cell picks: one shaft of each weaving block plus every shaft of the resting blocks (weft floats behind). Two tabby picks of thick weft between cells. Weft back float = resting width + 1; choose sets of weaving blocks so it stays short.

- **honeycomb-6-three**: Distorted-weft honeycomb, three blocks. DERIVED. 6 shafts, 8 treadles, 18 ends x 24 picks. Source: rule H1 (this file); status: generic structure, generated here; no draft copied.
  - threading `1, 2, 1, 2, 1-4, 3, 4, 3-6, 5, 6, 5, 6`
  - tieup `1+3+5, 2+4+6, 1+3+4+5+6, 2+3+4+5+6, 1+2+3+5+6, 1+2+4+5+6, 1+2+3+4+5, 1+2+3+4+6`
  - treadling `1-4, 3, 4, 3, 4, 1, 2, 5, 6, 5, 6, 5, 6, 1, 2, 7, 8, 7, 8, 7, 8`
  - warp_colors `2`, weft_colors `3x(1, 1, 2, 2, 2, 2, 2, 2)`
  - check: uninterlaced 0; longest warp float 7, weft float 13; separate layers 1
- **honeycomb-8-four**: Distorted-weft honeycomb, four blocks, 8 shafts. DERIVED. 8 shafts, 10 treadles, 24 ends x 32 picks. Source: rule H1 (this file); status: generic structure, generated here; no draft copied.
  - threading `1, 2, 1, 2, 1-4, 3, 4, 3-6, 5, 6, 5-8, 7, 8, 7, 8`
  - tieup `1+3+5+7, 2+4+6+8, 1+3+5+6+7+8, 2+4+5+6+7+8, 1+2+3+5+7+8, 1+2+4+6+7+8, 1+2+3+4+5+7, 1+2+3+4+6+8, 1+3+4+5+6+7, 2+3+4+5+6+8`
  - treadling `1-4, 3, 4, 3, 4, 1, 2, 5, 6, 5, 6, 5, 6, 1, 2, 7, 8, 7, 8, 7, 8, 1, 2, 9, 10, 9, 10, 9, 10`
  - warp_colors `2`, weft_colors `4x(1, 1, 2, 2, 2, 2, 2, 2)`
  - check: uninterlaced 0; longest warp float 7, weft float 13; separate layers 1

### Inferences
- Warp ridge ribs over a fine tensioned end (2 slack : 1 tight) make an imitation pique; plates D-I in [Watson 1912 p.88](https://archive.org/details/textiledesignan00watsgoog) are warp ribs of 2 or 3 ends against one.

### Gaps
- Not covered by new drafts: krokbragd and boundweave variants, rag/rug weaves, colour-and-weave, plain/rib/basket variants, echo (the library already has many), warp velvet. [Griswold's "Variations on a Shadow Weave"](https://www2.cs.arizona.edu/patterns/weaving/webdocs/gre_shad.pdf) describes an 8-shaft palindromic anchor construction, but its draft comes from a commercial software library (Painter), so it was not transcribed.
