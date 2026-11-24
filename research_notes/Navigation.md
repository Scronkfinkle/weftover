# Navigation, labels and getting out of things

Question: the user found the "Weaves" button unintuitive and "felt generally lost leaving menus". **[S]** = sourced. **[C]** = observed
in our code. **[I]** = my inference. No usability test was run; the causes suggested for her complaint are inference.

Read by extract unless marked (snippet) = seen only as a search summary. Extracts came through a summarizer, so check
wording before quoting anywhere.
## 1. What the app does now [C]
| Place | Form | Ways out | Returns to |
|---|---|---|---|
| Weave library (`gallery.rs`) | big modal | bare X top right, Esc, click outside | editor or start screen, whichever is behind |
| Huck designer (`huck.rs`) | modal, 890 wide | "Close" lower right, Esc, click outside | never the library, even when opened from it |
| 3D (`cloth3d.rs`) | full screen | primary "Done" top right, Esc | draft, **or** library/designer if opened there |
| Dialogs (`dialogs.rs`) | small modal | Cancel / Close / OK, Esc, click outside | the screen behind |
| Draft to start screen (`panels.rs`) | - | only File > Start screen | one way: `Leave::Home` in `app.rs` loads the sample over her draft |

Specific faults:
- Four exit words (X, Close, Done, OK) in three positions for "leave this".
- 3D "Done" hover always says "Back to the draft". From the library or the huck designer, Done goes back there instead. From the start
  screen there is no draft.
- "Draw your own…" in the library closes it; leaving the designer does not return.
- Window title is the file name on every editor overlay; "Weftover" on home. It never names the library, designer or 3D.
- No browser Back handling (`web.rs`); only an unload question.
- Same thing has several names: button "Weaves", "weave library" (hover, start card), "Weave…" (selection bar), "weave" as a verb
  elsewhere ("Wove it as").
- "Keep…" looks like a dialog but switches to the Blocks tab, where the action is "Save". The tab called "Details" is `cloth_tab`;
  "Cloth" is a view.
- 13 icon-only controls in the editor bars (top 8: draw, select, undo, redo, flip, minus, plus, fit; block bar 5); names only on hover.
  Icon buttons 32 px, controls 30 px, body 15.5, small 13. No text size setting.
- "3D" is a format, not a task; purpose is only in the hover text.
## 2. Findings: exits and wayfinding
- [S] The bare X is ambiguous between cancel and close; prefer explicit text buttons, and save intermediate work.
  https://www.nngroup.com/articles/cancel-vs-close/
- [S] Users misjudge whether dismissing closes a layer or the whole stack, tap outside by accident, and press Back on overlays that
  look like pages. Back should close the overlay. https://www.nngroup.com/articles/accidental-overlay-dismissal/
- [S] A view that looks different enough counts as a new page, and browser Back should leave it, even with a prominent Close.
  https://baymard.com/blog/back-button-expectations
- [S] Apple: Cancel/Close leaves without saving; Done means completed or saved; Back goes to a parent or previous step. Do not rely on
  Done alone. Closing one sheet should not reveal another. https://developer.apple.com/design/human-interface-guidelines/sheets
- [S] Apple: give an obvious dismissal, title every modal with its task, avoid an "app within your app", dismiss one modal before
  showing another. https://developer.apple.com/design/human-interface-guidelines/modality
- [S] GOV.UK: back link at top; plain "Back" for simple journeys, "Go back to [page]" in many-area systems; restore the earlier state.
  https://design-system.service.gov.uk/components/back-link/
- [S] Full-screen overlays disorient: people think they are on a new page. Cancel, Back and Close are the emergency exits (snippet).
  https://www.nngroup.com/articles/user-control-and-freedom/
- [S] Breadcrumbs show hierarchy, not history, and are unneeded in one- or two-level products; show the current section clearly
  instead. https://www.nngroup.com/articles/breadcrumbs/
- [S] Show users where they are; same function, same name and relative order; warn before context changes.
  https://www.w3.org/WAI/older-users/developing/
- [I] We are two levels deep, three at most. A constant header, "< Back to [place]" left and a title saying where you are, beats
  breadcrumbs. Nothing to confirm in the library, so "Done" is the wrong word there and in 3D.
## 3. Findings: modal, full screen or side panel
- [S] Modals suit short direct exchanges. They hide context, make people forget what they were doing, and fit badly when other
  information is needed or steps are many. https://www.nngroup.com/articles/modal-nonmodal-dialog/
- [S] Apple suggests full screen for in-depth content, and a nonmodal panel when people repeatedly give input and observe results
  (modality and sheets pages above).
- [I] Our library has search, filters, 15 families, cards, a detail pane and two child screens: an app within the app. Two fits: **full
  screen with a back header** (start screen, browsing) or **side panel** (trying weaves on a selection). Full screen first: it is what
  3D already does, so one pattern covers everything. Side panel is a later, larger bet, and three columns do not fit beside the draft.
## 4. Findings: labels
- [S] Jargon, branded or vague words weaken information scent; labels must be specific without context.
  https://www.nngroup.com/articles/information-scent/
- [S] Lead commands with verbs that tell the result; ellipsis only for commands needing more input; avoid OK.
  https://www.nngroup.com/articles/ui-copy/
- [S] Icons need visible text labels at all times; hover labels raise cost and fail on touch.
  https://www.nngroup.com/articles/icon-usability/
- [S] Text labels can help older adults understand icons, though some studies find they add visual load (mixed; snippet).
  https://pmc.ncbi.nlm.nih.gov/articles/PMC9026834/
- [S] Older participants had more trouble with existing mobile icons; semantically close ones helped (Leung et al. 2011; snippet).
  https://www.cs.ubc.ca/labs/edapt/papers/leung2011.pdf
- [I] So: label the few that change work or place; keep zoom as plain + and -.
## 5. Findings: what weavers call these things
- [S] Handwoven's library filters include **"Weave Structure"**, beside shafts, treadles and loom type.
  https://library.longthreadmedia.com/library?brand=hw
- [S] Editor Madelyn van der Hoogt: "If I were allowed only one weave structure..."
  https://handwovenmagazine.com/the-best-weave-structure-is-doubleweave
- [S] A weaver blogger's project list asks "What weave structure will you use?"; she then looks for "a pattern I like" (Tien Chiu).
  https://tienchiu.com/2008/12/thinking-it-through/
- [S] Schacht: weave structure is "the pattern in which weft goes under and over warp".
  https://schachtspindle.com/blogs/faqs/weaving-terms
- [S] Guilds: Portland's group studies "a structure or group of structures", first **"Tied Weaves"**.
  https://portlandhandweaversguild.org/hga-coe-study-group/ Triangle studies "one weave structure at a time" (snippet).
  https://www.triangleweavers.org/studygroups.html
- [S] "Draft" = the diagram for setting up and weaving.
  https://schachtspindle.com/blogs/faqs/what-is-a-weaving-draft-and-how-do-i-use-it Draft collections are called drafts; "a structure
  or draft they like" treats the two as different. https://handwovenmagazine.com/weave-a-wonderland-of-wifs-handweaving-net/
- [S] "Pattern" is used for books, designs, project instructions (with warp end counts) and overshot pattern weft (Schacht FAQ above;
  https://www.gistyarn.com/blogs/how-to-weave/understanding-block-weaves-vs-unit-weaves).
- [S] "Block" already means a group of similarly threaded ends in block weaves (same page).
- Gap: no useful forum threads found. The sample is magazine, shop, guild and one blogger.

| Word | Verdict [I] |
|---|---|
| **Weave structures** | Best: most attested, means what we list, no clash |
| Weaves | Real, but mostly inside a name ("tied weaves"); as a button it reads as a verb |
| Drafts | Means the document she is editing here; would collide |
| Patterns | Friendly and searched for, but has three meanings; use as a search word |
| Library | Place, not content; fine in "weave structure library", weak alone |

[I] Our "Blocks" (saved pieces) collides with block weaves and with "block" = selection. "Saved pieces" or "My pieces" is safer; ask
her.
## 6. Findings: older adults, onboarding, empty states
- [S] WCAG 2.2: 24 px minimum (AA), 44 px enhanced (AAA). Our bar controls (30-32 px) sit between; draft cells were not checked.
  https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum.html
  https://www.w3.org/WAI/WCAG22/Understanding/target-size-enhanced.html
- [S] For small icons, older users took over twice as long and made over five times the positioning errors (an earlier study by the same authors); bigger targets help but
  cost space (Worden et al., CHI 97). https://sites.cc.gatech.edu/gvu/people/faculty/hudson/papers/older_adults/cursors_paper.html
- [S] Small type and targets recur in senior testing, and users often blame themselves for errors.
  https://www.nngroup.com/articles/usability-for-senior-citizens/
- [S] Older readers preferred 14 pt to 12 pt; in one study the gain in perceived legibility was clear for men, little for women
  (snippet). https://portfolio.erau.edu/en/publications/examining-perceptions-of-online-text-size-and-typeface-legibility/ W3C
  older-user guidance asks for resizing to 200% (link above).
- [S] Preference for trial and error falls with age; over half of older respondents preferred a manual (Leung 2012; snippet).
  https://www.cs.ubc.ca/labs/edapt/papers/leung2012.pdf Fear of mistakes and poor recovery hold people back (snippet).
  https://arxiv.org/abs/2209.09596
- [S] Upfront tutorials are skipped and do not improve performance; help at the moment does.
  https://www.nngroup.com/articles/onboarding-tutorials/
- [S] Empty states: say what belongs here, how to fill it, give a direct link.
  https://www.nngroup.com/articles/empty-state-interface-design/
- [I] She is expert in craft: never simplify weaving terms, only computer terms.
## 7. Ranked changes (all [I], resting on the sections named)
1. **One exit, same place, named.** Library, huck designer and 3D get the same top bar: left "< Back to my draft" / "Back to weave
   structures" / "Back to start", then a title. Remove X, "Close", "Done" there. Esc does the same. Name computed from the real
   destination. (s1, s2) New helper in `crates/app/src/theme.rs`; use in `gallery.rs`, `huck.rs`, `cloth3d.rs`.
2. **Always return to where she came from.** Opening the huck designer from the library must reopen it on leaving, with search, family
   and scroll kept. Fix 3D's false hover. Keep one small stack of places, not separate open flags. (s2) `app.rs`, `gallery.rs`,
   `huck.rs`, `cloth3d.rs`; test in `tests.rs`.
3. **Rename "Weaves" to "Weave structures"** everywhere: top bar, library title, search label, "All weave structures", tie-up link,
   start card ("Start from a weave structure"). Selection bar "Weave…" becomes "Change weave structure…". Accept "pattern" in search.
   (s4, s5) `panels.rs`, `gallery.rs`, `home.rs`; search in `crates/core/src/structures/`.
4. **Make the library full screen, not a floating box**, and drop click-outside-to-leave there and in the huck designer. Show "Choosing
   for: Ends 1-16, Picks 1-16" or "whole draft" under the title. (s2, s3) `gallery.rs`, `huck.rs`.
5. **Visible, safe way home.** Put "Start screen" at the left of the top bar and, on the start screen, "Back to [draft name]" with the
   draft still open. `Leave::Home` should not replace the draft or ask to save merely for looking. (s1, s2, s6) `panels.rs`, `home.rs`,
   `app.rs`.
6. **Visible words on key buttons.** Draw, Select, Undo, Redo, "Underside", "Whole draft" get icon + text; "3D" becomes "See in 3D".
   Block-bar icons get words; the bar already scrolls, so consider two rows. Free room in the top bar first. (s4) `theme.rs`,
   `panels.rs`, `gallery.rs`, `huck.rs`.
7. **Text size and larger targets.** View > Text size (Normal, Large, Larger) via egui zoom factor, saved; controls 30 to 40 px, small
   text at least 14. (s6) `theme.rs`, `panels.rs`, `app.rs`.
8. **Browser Back and Alt+Left do what "Back" does.** Push a history entry per place on web; unsaved work must still be protected. (s2)
   `web.rs`, `app.rs`.
9. **Say the result on buttons.** "Use in the selection" / "Use in this draft" / "Use everywhere" become "Weave the selection this
   way", "Weave the whole draft this way"; "Start a draft" / "Start a new draft" become one wording. Keep Undo in the toast. Dialogs:
   "Create draft", "Change size"; drop "OK". (s4) `gallery.rs`, `huck.rs`, `dialogs.rs`.
10. **"Keep…" becomes "Save this piece"**, focuses the name field; rename Blocks tab to match. (s4, s5) `panels.rs`, `blocks.rs`.
11. **Help at the spot.** Keep the bottom-bar hint; add a one-line hint per tool and a Help > "How do I…" page in weaving tasks. No
   tour. Empty Blocks tab gets "Select cloth now", switching to Select. (s6) `panels.rs`, `blocks.rs`, `dialogs.rs`.
12. **Title and highlight where you are**: window title "Weave structures - Weftover", "See in 3D - name". (s2) `app.rs`.
## 8. Check with her (10 minutes, no hints)
- "You want to try huck lace on this towel. What would you press?" (first click)
- Open 3D from a structure, then get back to the draft; from the huck designer too.
- Ask what she calls the list, before showing it. Her word beats this table.

Skipped or unreadable: Material dialog page (script only), WCAG2ICT (partly read).
