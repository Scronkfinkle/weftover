# Openly licensed and public-domain weaving-draft archives, and their licensing

Retrieved 2026-11-24. Not legal advice; primary sources are cited where reachable. No archive was bulk-downloaded (a few OCR texts and about 25 page images from the Internet Archive, a few PDFs). "Background" = model knowledge, not sourced here.

## 1. What do the archives' terms allow, and what is in them?

### Takeaway
I found no large, clearly open archive of WIF files. The bulk-safe route is transcribing drafts from specific pre-1931 books. handweaving.net (75,000+ drafts) publishes no redistribution grant that I could find; Griswold's compiled pattern collection frees *individual* patterns but expressly forbids reuse of all or substantial parts. GitHub yields only a handful of openly licensed WIFs.

### Cited Findings

| Archive | Size / format | License or terms found | Automated access | Families | Verdict |
|---|---|---|---|---|---|
| handweaving.net | "over 75,000" drafts in 74 collections, over 60,000 from Griswold scans; web, WIF; [Handwoven](https://handwovenmagazine.com/handweaving-net-from-the-beginning-and-into-the-future/) | No terms-of-use route exists in the site's route table (privacy-policy, about, help and subscription do); no license/copyright grant in the About, Help, Privacy, Subscription or DraftDetail page code; [About](https://handweaving.net/about), [site](https://handweaving.net/). Subscription-gated | robots.txt is `Allow: /` ([robots](https://handweaving.net/robots.txt)), but that is not a reuse license | Dobby, twill, historic notebooks, Griswold crackle, etc. | **Do not include in bulk without written permission from Kris Bruland** |
| Griswold On-Line Digital Archive (cs.arizona.edu) | 459 books, 4,720 articles, 347 monographs, 1,322 periodicals, 398 patents, 198 webdocs; scanned PDF; [index](https://www2.cs.arizona.edu/patterns/weaving/) | No sitewide license on index. Contents mixed: handweaving.net says every document was "either out of copyright or shared with the permission of its author or publisher" (e.g. Collingwood's 1968 *Techniques of Rug Weaving*) ([archive story](https://handweaving.net/textile-documents/about.html)). So permission to *host* is not permission to us | robots.txt disallows only unrelated paths ([robots](https://www2.cs.arizona.edu/robots.txt)); one-off reads fine | Everything; lace | Use only item-by-item after checking publication date |
| Griswold pattern-book PDFs, e.g. `gre_opb_0` (compiled from Oelsner, Donat, Posselt...) | Pattern PDFs; WIFs at handweaving.net | "All of the patterns in this collection come from old weaving books long free of copyright. Individual patterns may be used freely without permission or attribution." Also: "Other uses of all or substantial parts of this collection without express written permission is prohibited." [PDF](https://www2.cs.arizona.edu/patterns/weaving/webdocs/gre_opb_0.pdf) | as above | Dobby drawdowns by ends/shafts | **Singles yes; bulk no** (go to the original books instead) |
| Internet Archive scans | see section 2 | Per-item metadata: `NOT_IN_COPYRIGHT`, Public Domain Mark, or LoC "unaware of any copyright restrictions". Users must ensure use is non-infringing and lawful; [IA rights help](https://help.archive.org/help/rights/) | IA itself publishes a [wget bulk tutorial](https://blog.archive.org/2012/04/26/downloading-in-bulk-using-wget/) (advises <~10,000 items; notes the commands bypass datanode robots files). [robots](https://archive.org/robots.txt) disallows only /control/ and /report/. Terms page needs JavaScript; current text NOT read | All | **Best source; per-title check** |
| Wikimedia Commons, Category:Weaving patterns | 368 files, 5 subcategories; images ([API](https://commons.wikimedia.org/wiki/Category:Weaving_patterns)) | Per-file. The Cooper Hewitt *Weaver's Draft Book (Germany), 1805* (CH 18394477, dozens of pages) is marked Public domain ([sample file](https://commons.wikimedia.org/wiki/File:Weaver%27s_Draft_Book_(Germany),_1805_(CH_18394477-15).jpg)); a *Pattern Book (Germany), 1760* (CH 18438135) set exists too. Also an 1826 Swedish *Mönster-bok* and EB1911 figures | API permitted; [robots](https://commons.wikimedia.org/robots.txt) bans abusive speed and named mirroring bots | German 1805 block/diaper graphs, twill, satin, plain | Good, but hand transcription; check each tag |
| Cooper Hewitt metadata | [GitHub](https://github.com/cooperhewitt/collection) | Dataset CC0; README says images "are not covered by the same license" | yes (git) | metadata only | No drafts in it |
| Smithsonian Open Access | [dev tools](https://www.si.edu/openaccess/devtools) (via search summary): weekly JSON on GitHub, API | CC0 for designated assets, incl. commercial use; FAQ caveat that CC0 covers copyright only | API/S3 provided; but si.edu and dashboard.si.edu returned 403 to my fetcher, so I stopped | draft books, coverlets (photos) | Permitted but not drafts as such |
| The Met | policy page returned 429, stopped | not verified | Met API v1 search was retired 2026-10-01, v1.1 replaces it ([API message](https://collectionapi.metmuseum.org/public/collection/v1/search?q=weaver)) | mostly photos | Not verified |
| Antique Pattern Library | scanned PDFs incl. Falcot, Donat Jacquard, Hooper; [weaving page](https://www.antiquepatternlibrary.org/html/warm/weaving.htm) | Scans claimed under CC BY-NC-SA (2.5 in PDFs), no sale ([site](https://www.antiquepatternlibrary.org/), search summary); some items are "with kind permission" of the current owner | robots: Crawl-delay 10 ([robots](https://www.antiquepatternlibrary.org/robots.txt)) | Jacquard, tablet, small looms | Do not ship scans; prefer another scan of same PD title |
| DigitaltMuseum (SE/NO) | object records, weave samples and draft books | Varies per record: an 1872 *vävbok* is CC BY-NC-ND ([record](https://digitaltmuseum.se/011023834820/vavbok)); search also showed CC BY-SA and CC0 sample records | not checked | Swedish/Norwegian | Item-by-item; NC-ND excludes it |
| Finland (Finna / Heritage Agency) | images | Heritage Agency pictures CC BY 4.0 ([Museovirasto](https://www.museovirasto.fi/en/blog/high-resolution-pictures-made-freely-accessible-why)); other Finna records vary | not checked | no draft set found | Unproven |
| Denmark | nothing found | - | - | - | Gap |
| Complex Weavers | study-group materials, library | Author (explicitly incl. of a "WIF") keeps rights; other use, "particularly any use for profit", needs written permission from the author; [CW policy](https://www.complex-weavers.org/member-resources/study-groups/complex-weavers-study-group-copyright-policy-and-guidelines-for-sharing/) | - | - | **No** |
| Handwoven/Long Thread library | WIFs | personal use, no distribution without written approval ([example page](https://handwovenmagazine.com/library/63253643/), search summary) | - | huck lace projects exist | **No** |

GitHub repositories (API metadata and tree checked, not cloned):
- [Macawe/weaving](https://github.com/Macawe/weaving): CC0 and described "WIF files", but contains **zero** WIFs (README and LICENSE only).
- [JGalego/WIFViewer](https://github.com/JGalego/WIFViewer): MIT, 10 sample WIFs (basket, dobby-liftplan, herringbone, houndstooth, plain, point-twill-diamond, rainbow-stripes, satin-5, sinking-shed-3-1, twill). Nothing new versus existing_ids except as importer fixtures.
- [r-owen/dtx_to_wif](https://github.com/r-owen/dtx_to_wif): MIT-text license, 63 WIF/DTX test files, many deliberately malformed; importer tests, not patterns.
- [WIF-Format/WIFStandard](https://github.com/WIF-Format/WIFStandard): CC BY 4.0, 1 WIF (`v1.1/twill-color-and-weave.wif`). The companion website repo is CC BY-ND 4.0.
- [erys/wif-weave](https://github.com/erys/wif-weave): 2 WIFs, Anti-Capitalist Software License 1.4 (user-restricted, not open source); avoid.
- [steves165/weave-patterner](https://github.com/steves165/weave-patterner) (MIT) and [RemiNelson/Wifferalls](https://github.com/RemiNelson/Wifferalls) (AGPL-3.0): no WIFs in tree.

### Inferences
- Silence on handweaving.net means no license, not permission. Its robots.txt covers crawling only. The drafts' underlying books are often PD, so the same patterns can be taken directly from the scans without touching its database.
- A repository's MIT license only conveys what its author owned; provenance of individual WIFs in app repos is unstated.

### Gaps
- handweaving.net may show terms only at sign-up/inside an account; not seen. The safe step is emailing the owner.
- GitHub *code* search for `extension:wif` needs login (local gh token invalid), so WIF-bearing repos whose name/description lacks weaving words were missed.
- Met, si.edu FAQ, IA current terms, Finna and Danish archives not read in full.

## 2. Which pre-1931 books have transcribable drafts, and where?

### Takeaway
All listed titles published before 1931 are US public domain by date. The most machine-transcribable is Bronson 1817, which spells out threading, tie-up and treading in prose. Watson and Nisbet have genuine huck grids. OCR cannot read point-paper, so the industrial pattern books need image work.

### Cited Findings
- US rule: works published before 1931 are PD by expiration (as of 1 Jan 2026), foreign works subject to a special-case footnote; 1931-63 works PD if not renewed; unpublished works with unknown death date or anonymous, 120 years from creation ([Cornell chart](https://guides.library.cornell.edu/copyright/publicdomain)). 1930 works entered on 1 Jan 2026 ([LoC](https://blogs.loc.gov/copyright/2025/12/lifecycle-of-copyright-1930-works-in-the-public-domain/)).

| Book | Full text / scan | Status marker | Draft form |
|---|---|---|---|
| Bronson, *Domestic Manufacturer's Assistant*, 1817 | [domesticmanufact00bron](https://archive.org/details/domesticmanufact00bron) (Getty) | PD by date | About 35 numbered drafts: bird's eye, ticking, herringbone, diapers, dimity, coverlets, damask diaper. Complete threading + tie-up + treading; many also in prose |
| Oelsner/Dale, *Handbook of Weaves*, 1915 | [handbookofweaves00oelsiala](https://archive.org/details/handbookofweaves00oelsiala), [gri_33125001409818](https://archive.org/details/gri_33125001409818) | NOT_IN_COPYRIGHT | Point-paper drawdowns; OCR gives no grids. "Lace or mock leno weaves" p.166ff. OCR has no "huck". Use the 1915 scan, not the 1952 Dover |
| Posselt, *Dictionary of Weaves*, 1914 | [dictionaryofweav00poss](https://archive.org/details/dictionaryofweav00poss), [pea_patt](https://archive.org/details/pea_patt) | NOT_IN_COPYRIGHT / PD Mark | Dobby drawdowns |
| Posselt, *Technology of Textile Design* | [technologyoftext00poss](https://archive.org/details/technologyoftext00poss) (1888, LoC) | no known restrictions | Grids + drawing-in drafts; search hit for huck on Commons copy of [1905 ed.](https://archive.org/details/technologyoftext00poss_0) |
| Watson, *Textile Design and Colour*, 1921 (2nd) and 1912 | [TextileDesignAndColour](https://archive.org/details/TextileDesignAndColour), [1912](https://archive.org/details/textiledesignan00watsgoog) | PD Mark / NOT_IN_COPYRIGHT | Huckaback p.82 fig. 85 (12 figures A-L), honeycomb, Brighton, mock leno, barley-corn, crepes |
| Watson, *Advanced Textile Design*, 1913 | [advancedtextiled00watsrich](https://archive.org/details/advancedtextiled00watsrich) | NOT_IN_COPYRIGHT | double cloths, backed, gauze |
| Nisbet, *Grammar of Textile Design*, 1906 | [grammaroftextile00nisb](https://archive.org/details/grammaroftextile00nisb) | NOT_IN_COPYRIGHT | Huck-a-back pp.90-93 figs 245-251; Grecian figs 252-265; sponge, honeycomb |
| Ashenhurst, *Design in Textile Fabrics* | [1885 gri](https://archive.org/details/gri_33125001412119), [1907](https://archive.org/details/DesignInTextileFabrics) | NOT_IN_COPYRIGHT / PD Mark | Grids; "Hucks" mentioned |
| Ashenhurst, *Weaving and Designing* 1879 | [practicaltreatis00ashe](https://archive.org/details/practicaltreatis00ashe) | PD by date | Grids |
| Kastanek/Dale, *Manual of Weave Construction*, 1903 | [manualofweavecon00kast](https://archive.org/details/manualofweavecon00kast) | LoC no known restrictions | Systematic twill/satin derivations |
| Worst, *Foot-Power Loom Weaving*, 1918/1920 | [footpowerloomwea01wors](https://archive.org/details/footpowerloomwea01wors), [loomweafootpower00worsrich](https://archive.org/details/loomweafootpower00worsrich), [1920](https://archive.org/details/footpowerloomwea00worsrich) | LoC / NOT_IN_COPYRIGHT | Figure drafts in Swedish notation (text explains: pressing a treadle draws harnesses **down**, i.e. tie-up marks sink). No occurrence of huck or Bronson in the 1918 OCR. Worst's *How to Weave Linens* (1926) not found on IA |
| Hall, *Book of Hand-Woven Coverlets*, 1912 | [bookofhandwovenc00hall](https://archive.org/details/bookofhandwovenc00hall) | NOT_IN_COPYRIGHT | Mostly narrative/photos (draft content not checked) |
| Atwater, *Shuttle-Craft Courses in Weaving*, 1922 | [cu31924059796890](https://archive.org/details/cu31924059796890) | PD by date | 24-page prospectus; lists draft names, not drafts |
| Atwater, *Shuttle-Craft Book*, 1928 | [shuttlecraftbook028554mbp](https://archive.org/details/shuttlecraftbook028554mbp) | US PD by date (1928 text only; 1939, 1951 and 1972 printings need checking) | Overshot, S&W, Bronson etc. (contents not inspected) |
| Landes, *Book of Patterns*, 1925-26 | [HathiTrust record](https://catalog.hathitrust.org/Record/009151739); [Arizona](https://www2.cs.arizona.edu/patterns/weaving/books.html) hosts the 1977 Southern California reprint "without a copyright notice" | 1925-26 issue US PD by date; new 1977 matter: doubt (no-notice publication may be PD, background) | profile/overshot threading drafts by Atwater |
| Donat, *Large Book of Textile Patterns*, ca. 1895 | [Arizona books](https://www2.cs.arizona.edu/patterns/weaving/books.html) (colour, 341 pp., and b/w). Griswold cites an edition dated 1901 | PD by date | Very large drawdown atlas |
| Donat, *Die farbige Gewebemusterung*, 1907 | [diefarbigegewebe00dona](https://archive.org/details/diefarbigegewebe00dona) | PD by date | colour-and-weave (this is the 1907 title I found; not a "1907 atlas" of the 1895 book) |
| Donat, *Bindungs-Lexikon für Schaftweberei* | [bindungslexikonf00dona](https://archive.org/details/bindungslexikonf00dona) | IA date "1800" is an error (author b. 1863); verify imprint before relying on it | shaft weaves |
| Lumscher, *Neu hervorkommendes Weber Kunst und Bild Buch*, 1709/1720/1727/1736 | [1709 Clark](https://archive.org/details/MAB.31962000742217Images), [1736](https://archive.org/details/neuhervorkommend00lums) | PD by date | woodcut tie-ups, many shafts; has an 18th-c. successor line to Ziegler |
| Frickinger, *Weber-Bild-Buch*, 1740/1767/1783 | [1740](https://archive.org/details/MAB.31962000742761Images), [1783](https://archive.org/details/weberbildbuchals00fric), Arizona 1767 | PD by date | many-shaft diaper/damask |
| Palmgren, *Praktisk Vävbok*, 1923/1926 | [part 2](https://archive.org/details/praktisk-vavbok), [part 1](https://archive.org/details/praktisk-vavbok-innehallande-farglagd) | US PD by date; author d. 1943 per IA metadata so EU life+70 expired end 2013 | Swedish household weaves, likely lace weaves; colour text. Inspect next |
| Woodhouse/Milne, *Jute and Linen Weaving*, 1914; Textile Design (Am. School of Corr.) 1909 | [jutelinenweaving00woodiala](https://archive.org/details/jutelinenweaving00woodiala), [textiledesignwor00amer](https://archive.org/details/textiledesignwor00amer) | PD by date | linen/huck plausible; not inspected |

- Ziegler 1677 was **not** found on IA (search by creator and title) nor on the Arizona books page.
- Griswold reports Atwater's books (not her monographs) were renewed, and that Watson's 2nd ed. 1921 was the latest PD one as of his writing ([Webside 1](https://www2.cs.arizona.edu/patterns/weaving/periodicals/webside01.pdf)); pre-1931 expiry has since overtaken renewal.

Doubts:
- **EU/life+70.** Atwater died 5 Sep 1956 ([Wikipedia](https://www.wikipedia.org/wiki/Mary_Meigs_Atwater)), so her text stays protected in life+70 states through 31 Dec 2026. (Rule-of-shorter-term could help a US work; not researched.) Death dates for Worst, Watson, Nisbet, Dale, Donat not verified. These affect text/plates as works; bare structures are a different question (section 3).
- **Non-first editions and reprints** (Dover 1952 Oelsner, 1947-75 Watson/Grosicki, 1974 Worst) may contain later protected matter; use the dated scans above.
- **Manuscript draft books**: unpublished rules apply; Griswold flags that works first published before 2003 can have separate terms ([Webside 2](https://www2.cs.arizona.edu/patterns/weaving/periodicals/webside02.pdf)).

### Sample drafts (from permitted items only)
Shaft numbering and "rise" as requested. Bronson's "pulls down" was complemented to rising shafts. All Bronson: [domesticmanufact00bron](https://archive.org/details/domesticmanufact00bron), 1817, US PD. All Watson: [TextileDesignAndColour](https://archive.org/details/TextileDesignAndColour), 1921, p.82 fig. 85, PD Mark (US).

1. **Devon (6-pick) huck** - Watson fig. 85 A, healds C, plan E. 4 shafts, 10 ends x 6 picks. VERBATIM threading and lift plan (read off the image; A, C and E agree with each other, assuming black = warp up). Tie-up/treadle packaging DERIVED.
   - Threading: `1, 3, 1, 3, 1, 4, 2, 4, 2, 4`
   - Tie-up: `3+4, 1+2+3, 1+2, 2+3+4`
   - Treadling: `1, 2, 1, 3, 4, 3`
   - Watson notes plain cloth comes from 1+2 against 3+4; reed denting alternates two and three ends.
2. **10-pick huck (fine)** - Watson fig. 85 B, plan F; same threading. VERBATIM lift plan / DERIVED packaging. Same structure is described by Nisbet (fig. 245, 10x10).
   - Threading: `1, 3, 1, 3, 1, 4, 2, 4, 2, 4`
   - Tie-up: `3+4, 1+2+3, 1+2, 2+3+4`
   - Treadling: `1, 2, 1, 2, 1, 3, 4, 3, 4, 3`
3. **Huck variation, 8 ends x 8 picks** - Watson fig. 85 H. Drawdown VERBATIM, reduction to 3 shafts DERIVED.
   - Threading: `2x(1, 2), 2x(1, 3)`
   - Tie-up: `2+3, 1+2, 1+3`
   - Treadling: `1, 2, 1, 2, 1, 3, 1, 3`
4. **Honeycomb-huckaback, 18 x 18** - Watson fig. 85 K. Drawdown VERBATIM, threading DERIVED on the huck draft.
   - Threading: `4x(1, 3), 1, 4x(4, 2), 4`
   - Tie-up: `3+4, 1+2+3, 1+2, 2+3+4`
   - Treadling: `4x(1, 2), 1, 4x(3, 4), 3`
   - Floats of up to 9 threads; sett/scale accordingly.
5. **Herring Bone** - Bronson No. 5, p.57. VERBATIM (text prose), complemented.
   - Threading: `1-4`
   - Tie-up: `3+4, 1+4, 1+2, 2+3`
   - Treadling: `1, 2, 3, 4, 3, 2, 1, 4`
6. **Six Shaft Twill** (3/3) - Bronson No. 6, p.58. VERBATIM, complemented.
   - Threading: `1-6`
   - Tie-up: `1+2+3, 2+3+4, 3+4+5, 4+5+6, 1+5+6, 1+2+6`
   - Treadling: `1-6`
7. **Elastic Cord** - Bronson No. 4, p.56 (A,B,C,D = 1,2,3,4; draw A,C,B,D). VERBATIM, complemented; figures 4-6 are smudged so those three are UNCERTAIN though consistent with 6 treadles.
   - Threading: `1, 3, 2, 4`
   - Tie-up: `3+4, 1+2, 1, 2, 3, 4`
   - Treadling: `1, 2, 1, 2, 3, 4, 5, 6`
8. **Bird Eyes** - Bronson No. 1, p.54. Lifts VERBATIM; threading UNCERTAIN at the repeat (seven figures printed: A,B,C,D,C,B,A).
   - Threading: `1-4, 3, 2, 1` (printed; repeat join unclear)
   - Tie-up (E,F,G,H): `2+3, 2+4, 3+4, 1+2`
   - Treadling: `1, 4, 1, 3, 2, 4, 2, 3`
9. **Diamonds and Squares for Diaper** (spot-Bronson type, 6 shafts) - Bronson No. 9, p.61. Front wing F=1, E=2, D=3, C=4, B=5, A=6. Threading VERBATIM; treadling: sequence I,G,I,G,J,G,J,G,K,G,K,G,L,G,L,G in prose ("and so on") plus the treading figure for the rest (VERBATIM/figure). Tie-up DERIVED, assignment of H-L UNCERTAIN: it reproduces the stated totals (15 long cords down, 21 up) if G lowers A-E and each of H-L lowers F plus one wing.
   - Threading: `2x(2, 1), 2x(3, 1), 2x(4, 1), 2x(5, 1), 2x(6, 1), 2x(5, 1), 2x(4, 1), 2x(3, 1)`
   - Tie-up (G,H,I,J,K,L): `1, 3+4+5+6, 2+4+5+6, 2+3+5+6, 2+3+4+6, 2+3+4+5`
   - Treadling: `2x(3, 1), 2x(4, 1), 2x(5, 1), 2x(6, 1), 2x(5, 1), 2x(4, 1), 2x(3, 1), 2x(2, 1)`

### Inferences
- Bronson alone could give around 30 authentic, unambiguously PD drafts with threading, tie-up and treading; drafts with "half the threads on the front wing" (its p.51 lists Nos. 8, 9, 10, 12, 13, 14, 16, 18, 19, 22, 23, 25, 28) are the spot-Bronson family.
- Point-paper books need only drawdowns digitised; threading and tie-up can be computed (always DERIVED).

### Gaps
- No Ziegler 1677 scan located; Donat edition dates conflict (1895 vs 1901). HathiTrust and Google Books not searched beyond Landes. Hall, Palmgren and Atwater 1928 draft content not inspected.

## 3. Are individual drafts copyrightable in the US and EU?

### Takeaway
No source found squarely rules on weaving drafts. US authority points strongly against protection of a bare threading/tie-up/treadling as a method or of a common geometric arrangement, while protecting drawings, text, and an original complex design. The EU leaves the question to the "own intellectual creation" test and adds a database right that matters for EU-made archives.

### Cited Findings
US:
- 17 U.S.C. 102(b) excludes "any idea, procedure, process, system, method of operation..."; the Compendium lists "ideas, procedures, processes, or methods for doing, making, or building things" and says registration of a description is limited to expression; 313.3(B) covers merger - [Compendium ch. 300, 313.3(A)-(B)](https://www.copyright.gov/comp3/chap300/ch300-copyrightable-authorship.pdf).
- Compendium 920.1, the nearest text: "drawings and text in a pattern book may be copyrightable... textual instructions, technical diagrams that demonstrate cutting, stitching, **weaving**, or other techniques"; but registration "does not extend to any useful article that may be created with the pattern" - [ch. 900](https://www.copyright.gov/comp3/chap900/ch900-visual-art.pdf). Note this cuts both ways: a *diagram as drawn* may be protected.
- 906.1: common geometric shapes unprotected, unless their use is sufficiently creative as a whole; unusual arrangements can qualify (wrapping-paper example) - [ch. 900](https://www.copyright.gov/comp3/chap900/ch900-visual-art.pdf). Textile fabric designs can be registered (ch. 900 lists textile fabrics among useful articles/fabric design examples).
- Compilations: routine, standard, obvious or exhaustive selection/arrangement is not registrable; "a mechanical weaving process that randomly produces irregular shapes" is an example of an unregistrable claim - [ch. 300](https://www.copyright.gov/comp3/chap300/ch300-copyrightable-authorship.pdf). Same chapter quotes *Feist* (499 U.S. 340): facts are not copyrightable; compilations only for original selection/arrangement.
- [Circular 33](https://www.copyright.gov/circs/circ33.pdf): "mere listing of ingredients... or a simple set of directions, is uncopyrightable" (recipes); creative explanation may be protected.
- 17 U.S.C. 113(b): copyright in a work portraying a useful article gives no greater rights in making that article than under law in effect 31 Dec 1977 - [LII](https://www.law.cornell.edu/uscode/text/17/113).
- Opinion, not authority: Griswold (not a lawyer, he says) argued a WIF "cannot be protected by copyright except for possible notes and comments", but the pattern/drawdown may be - [Webside 6](https://www2.cs.arizona.edu/patterns/weaving/periodicals/webside06.pdf). A columnist likewise says most drafts are "commonly known" but warns of grey areas - [Handwoven](https://handwovenmagazine.com/weaving-and-copyrights/).

EU:
- CJEU *Brompton*, C-833/18 (para. 24): no originality where realisation is "dictated by technical considerations, rules or other constraints which have left no room for creative freedom"; para. 26: technical influence does not bar protection if free and creative choices remain; para. 27: components differentiated only by technical function cannot be protected (idea/expression merge) - [judgment](https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:62018CJ0833) (paragraph paraphrases via fetch tool).
- Database Directive 96/9/EC: Art. 3 - copyright in selection/arrangement that is the author's own intellectual creation, not extending to contents; Art. 7(1) - sui generis right for substantial investment in obtaining, verifying or presenting; 7(5) - repeated systematic extraction of insubstantial parts barred where it conflicts with normal exploitation; Art. 10 - 15 years, renewed by substantial new investment; Art. 11 - only makers who are nationals/habitual residents of, or companies formed in, the Community - [Directive](https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:31996L0009).
- DSM Directive 2019/790 Art. 14: faithful reproductions of visual art whose term has expired attract no copyright or related right unless original - [Directive](https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32019L0790). Limited to works of visual art; applying it to weaving-book plates is an inference.

### Inferences
- Traditional structures (huck, twills, M's and O's, Bronson) : lowest risk everywhere. Modern named designs (large network/echo/figurative drafts): treat as possibly protected; exclude unless licensed.
- handweaving.net's maker is in Washington State ([About](https://handweaving.net/about)), so Art. 11 suggests no EU sui generis right, but US contract/compilation claims and norms remain; a Nordic museum database could hold the right.
- Re-keying a draft in our own notation, with own names and descriptions, avoids copying the drawing or text.

### Gaps
- No case law directly on weaving drafts found. UK law (separate database right) not researched. No lawyer opinion.

## 4. Where are openly licensed huck lace WIFs?

### Takeaway
I found none. GitHub repository search for "huck lace weaving" returned 0, and the openly licensed WIF sets contain no huck; huck lace WIFs located by search were personal-use or commercial.

### Cited Findings
- [GitHub search API](https://api.github.com/search/repositories?q=huck+lace+weaving): total_count 0. [WIFViewer samples](https://github.com/JGalego/WIFViewer) and [dtx_to_wif tests](https://github.com/r-owen/dtx_to_wif): no huck by filename.
- Commons search "weave draft huck lace": 8 hits, the only weaving one being Posselt's 1905 book PDF ([Commons](https://commons.wikimedia.org/wiki/Special:Search?search=weave+draft+huck+lace&ns6=1)).
- Handwoven huck WIFs/ebook: free-of-charge or paywalled but personal use ([example](https://handwovenmagazine.com/library/63253643/)); [Valley Yarns #265](https://www.yarn.com/products/valley-yarns-265-heirloom-linen-pillowcase-wif) is commercial.
- PD huck *grids*: Watson p.82, Nisbet pp.90-93 (above). Atwater's 1941 articles on Bronson weave and "Cotton Towelling" in *Weaver* are hosted at [Arizona](https://www2.cs.arizona.edu/patterns/weaving/topic_patterns.html) but post-1930: PD only if not renewed, unverified.

### Inferences
- Best path: author huck lace drafts ourselves from the PD huck unit (Watson A/B: shafts 1/2 tabby side, 3/4 pattern side) and release the WIFs under CC0.

### Gaps
- handweaving.net's huck holdings not enumerated (subscription). Code-level WIF search on GitHub/GitLab not possible unauthenticated.
