# Colour palettes (`tri::palette`)

Issue #492 (user's idea, 2026-11-15): build **moodboards** from one's photos and
reference images. Extract each image's palette, find images with close palettes or that
contain a colour, gather them.

The module computes on one image; the cache per source and the background computation
are described below, the interface comes next.

## A palette

`Palette`: an image's main colours (`Swatch`), from the most to the least present, each
with its **share** of the image (shares add up to 1). Colours are in **OKLab** (Björn
Ottosson, 2020): a perceptual space, where equal gaps look roughly equal, which makes
distances and the merging of close colours meaningful. `Swatch::srgb` gives the colour to
write (`#rrggbb`, clipped to sRGB), `Swatch::working` the colour to show like the cached
images, and `Swatch::hue_chroma` its place on a colour wheel (hue, chroma).

Images come in tri's working space (Rec.2020 primaries, sRGB curve, see
[colour.md](colour.md)); OKLab is computed from linear light.

## Extraction (`extract`)

1. A grid of at most `side × side` points is read from the image (96 × 96 by default):
   the palette does not depend on details.
2. **k-means by hue family** (`to_family`, like the large view, feedback of 2026-12-09:
   the panel and searches kept the old computation; computation version 5, family
   settings in the cache key), starts from `cluster_best_halves`, each colour the mean of
   its points; crumbs under `crumbs`. Before: 2. **k-means** with `colors` centres (6), `iterations` passes (12). Started **without
   randomness** (same image, same palette, from one run to the next): the point nearest
   the mean, then each time the point halfway, cumulatively, through the squared
   distances to the centres already taken (a deterministic k-means++).
   **Isolated hues** (`keep_distinct_hues`, feedback of 2026-12-09): k-means counts
   areas; a red hat (5 % of the image) cost less melted into the brown of the shadows than
   two sweater tones merged, and vanished. While saturated points (chroma at least
   `mono_toned_chroma`) of one hue, more than `distinct_gap` (0.1 in a, b) from their
   colour and weighing at least `distinct_share` (2 %) of the image remain, they take the
   place of the colour cheapest to remove, then k-means runs again. Also applies to the
   large view, "Auto" and perceived colours; without an isolated hue nothing changes
   (checked on 64 varied photos).
   "Auto" does not stop while an isolated hue has no colour (`auto_count`: a 5 % hat's
   gain on the error stayed under the threshold).

**Hue families** (`to_family`, colours view, feedback of 2026-12-09): a pinkish skin, of
the hat's hue but light and barely saturated, went with the khaki sweater, closer in
OKLab; the eye sorts it with the red. The colours view's k-means therefore run in a space
where **hue** counts first: full as soon as the colour leaves the greys (chroma beyond
`family_grey`, 0.015, ramp `family_ramp`), plus `family_chroma` times the chroma, lightness
counted `family_lightness` times (0.5); greys have no hue there (their noise no longer
splits them). On the portrait: 2 colours, violet and khaki; 3, plus red (hat and skin); 4,
the skin apart; 5, black. Rendered colours are the OKLab mean of each one's points. An
extra start by halves along the principal axis (`halves_centres`): the farthest-point
start took an isolated pixel. In the interface, the large view (manual and "Auto",
`posterize_shaded`) and "Masses" also go through the families; "Auto" measures its error
there (`auto_count`). The box's **"Shadows"** checkbox (`shadow_space`, trial of
2026-12-09) goes back to the shadows space of 2026-12-06 (`to_shade`), to compare.
"Masses" with raised lightness (`masses_lightness` > 1) is a value study: shadows space,
without hue reservation.
The large view's **perceived colours** (`posterize_perceived`) also go through the
families (k-means weighted by salience, plus the start by halves).
"Auto" then drops its crumbs (`drop_crumbs`): a colour under `crumbs` (the mixed pixels
of an edge, in JPEG) gives its pixels to the nearest kept colour; settling ambiguous
pixels (`settle_ambiguous`) only serves in the shadows space (with families, it gave the
skin back to khaki).
Greys stop at `family_grey` (0.015, feedback of 2026-12-09: at 0.03 a pale wooden table,
0.028, passed for grey and "Auto" saw one colour on a pale photo; at 0.01 the noise of
blacks came before the skin again). With families, "Auto" adds a colour while a
`distinct_share` part of the points has a hue more than `family_gap` (0.4, families
space) from its colour's, or a lightness more than `family_light_gap` (0.35, OKLab; feedback of 2026-12-09: an
almost black dog, 7%, stayed melted into the light colours; at 0.3, a sweater's stripes
added colours) from its colour's (`unrendered_share`); its crumbs are under `crumbs` (1%: at 2%, a 2% sweater
vanished).
3. Colours closer than `merge` (0.03, barely distinguishable side by side) are merged;
   those under `min_share` (2 %) are removed, shares computed again.

A few milliseconds per image.

## Distance (`distance`)

Cost of moving one palette's shares onto the other's ("Earth Mover's Distance"), in
OKLab units: 0 for two identical palettes, ~0.1 already quite different. Computed by
serving the closest pairs of colours first: a greedy approach, exact in simple cases,
never smaller than the true one, and instant over thousands of palettes (the exact
computation would need a transport solver for a gain invisible when culling).
Symmetric; an empty palette is at infinite distance. Hue and saturation (a, b) count
`chroma_weight` times (2) against lightness (feedback of 2026-11-21: with equal weights, a
brown photo on a dark background looked as close to a purple photo on a dark background
as the other purple ones).

## Similar colours (`rank_similar`)

The items under the threshold, closest first; those whose palette is not computed yet
kept at the end, those without a possible palette removed. Slider start and end:
`similar_threshold` (0.12), `similar_max` (0.5).

## Share of a colour (`Palette::share_near`)

The share of the image whose colour is within a radius of a given colour: "has enough of
this blue". Search distance (`search_distance`, feedback of 2026-12-09: a picked ochre
found portraits on a violet background, without yellow, their orange skin shadows and
beard being close in OKLab): the lightness, saturation and hue gaps separated, counted
`colour_lightness` (1), `colour_chroma` (8) and `colour_hue` (20) times, the last two
softened as saturation rises (divided by 1 + `colour_damping` (12) × the mean chroma, as in
CIEDE2000: without it, two very saturated blues two degrees apart were 0.095 apart). The
hue gap is proportional to saturation: two neighbouring greys stay close (0.045; the
hue-families space, tried first, set them 0.22 apart and an almost grey colour no longer
found its photo). Same tolerance scales: a lighter, darker or brighter ochre stays at
0.12–0.26; an orange skin goes from 0.13 to 0.50, a grey beard from 0.2 to 0.45, orange
from 0.17 to 0.53: out even at the slider's end (0.4). Coverage bins are measured from a
point halfway between their centre and their point nearest the searched colour
(`cover_point`): from the centre, their gap, magnified by these weights, exceeded the
starting tolerance. "Contains this colour" uses `Palette::nearest` instead: the distance of the closest
palette colour, specks under `colour_min_share` (0.02) ignored; tolerance `colour_radius`
(0.1), `colour_radius_max` (0.4).

**Several colours** (`Palette::colours_cost`, `ColourQuery`, #492): `None` if one of the
colours is further than the tolerance; otherwise, absolute search, the mean of the
distances (a single colour: its distance, the previous order); hierarchical, each colour
weighs `colour_hierarchy` (0.4) times the previous one and its cost is 1 − its share of
the image (`share_near`) plus `colour_proximity` (0.25) × its distance relative to the
tolerance. Measured on 2026-11-23 on 300 photos of a session (`--find`): with the
distance on an equal footing and 0.6, the order barely changed when swapping the colours
(an image with 7 % of the first colour in 5th place); presence first and 0.4 put first
the images where the first colour covers the most.

## Fine coverage (`Coverage`)

Feedback of 2026-11-21 (video): skin in shadow, orange and saturated, was blended into an
average palette colour, much less saturated; picked on the photo, the colour did not find
the photo. Each palette therefore also keeps its sample points counted in small OKLab
cells (L by steps of 0.04; a and b by steps of 0.016, from -0.32 to 0.32). "Contains this
colour" (`Palette::nearest`) measures the distance within which at least
`colour_coverage` of the image lies (0.5 %: a picked highlight is enough) (`Coverage::reach`), and `share_near` the real share
of nearby pixels (`Coverage::share_within`). Measured on a session (131 images): ~1.2 KB
per palette (0.4 to 3 KB). A palette from an earlier version (without coverage) is
computed again.

## Cache

`Palette::to_bytes` / `from_bytes`: computation version (`VERSION`, 2), number of colours,
then L, a, b and share of each, then the coverage (number of points, of cells, then cell
and points as u16). Another version is refused (computed again).

## Sources (user's decision, 2026-11-21)

Three sources, for three uses, chosen in the palette interface:

1. **camera JPEG** (embedded in the RAW, or the JPEG itself): someone shooting JPEG and
   not touching them;
2. **raw LibRaw data**: a "scientific" look at the data, outside any processing;
3. **finished renders** (developments): moodboard research.

One palette per image **and per source** in the cache (`Level::Palette(Source)`,
`palette::Source`: `Camera`, `Raw`, `Developed(software)`), taken from the image it comes
from (`preview::palette_input`): the **thumbnail** (camera JPEG of a RAW, downscaled flat
image), tri's **RAW render**, or the **software's render**. Its key includes that image's:
remade (render settings changed, development edited in darktable), the palette is too.
`SourceKind` is the user's choice (`camera`, `raw`, `developed`); `SourceKind::source_for`
translates it for each image: a flat image has no raw data (its image, the camera
source), a finished render only exists for a development of the list.

`preview::compute_palette` computes (the source image first, if missing),
`preview::palette` reads the cache. Background computation: see
[scheduler.md](scheduler.md).

## Interface

"Colours" section of the right panel (source, band, wheel and colours of the selected
image), searches in the Filter section (similar colours, colour); see [gui.md](gui.md).
Sources (`SourceKind`): `camera`, `raw`, or a program (`darktable`…) for its
developments; the former `developed` reads back as `darktable`.

## Stacking by palette

The user's idea (2026-11-21), after a trial on a real session: mixing the palette into
the burst signature added no cut (between neighbours of one session, 0.01 to 0.03). As a
**criterion of its own** ("Stack: by palette (series)", under "Stack automatically",
kept per folder: `similarity::folder_by_palette`), it separates **series** (one light, one
background) rather than bursts. `stack_links`: the distance of neighbouring palettes
divided by `[colours] stack_scale` (0.5, capped at 1) takes the signatures' scale, which
the stacks slider and its computed centre are set on; **without the time** (a series is
one light, not one moment: fully left, everything joins); an unknown palette cuts. Without a chosen palette source, the camera JPEG.

## Command line

`tri <folder> --colours [--source camera|raw|darktable|…]`: each image, its `#rrggbb`
colours and their share, stored in the cache as in the interface. Finished renders: only
those already made by the interface (no software launched from the command line). With
`--find "#d0a080,#6a7a80"` (the most important first) and `--hierarchical` (or `--mean`,
the average colour, `Palette::mean`, compared with the first one): then the
images that contain all these colours, best first, with their cost and the share of each
colour (tolerance: `--threshold`, otherwise `colour_radius`). With `--posterize K --to
FOLDER`: each image in K colours (`palette::posterize`; 1: its average colour), written in
sRGB (`NAME-pK.jpg`).

**Posterize** (`palette::posterize`, #492, 2026-11-23): the image's k main colours (the
k-means of `palette::extract`, factored into `cluster`, without merging close colours or
dropping specks), then each pixel replaced by the closest (OKLab; a pixel already seen is
not converted again); k = 1, the average colour. Returns the image and its colours, pixel
shares decreasing. About 10 ms for a thumbnail.
In **perceived colours** (`posterize_with(…, true)`, experiment): the image in OKLab, a
and b blurred over a square of `perceived_surround` (0.2) of the long side (two passes of
running means, `box_blur`) give the surround's hue; each pixel loses the
`perceived_adaptation` share of it (0.8; the eye adapting to the dominant light), then a
and b are multiplied by a **decreasing** saturation: `perceived_saturation` (1.4) at
`perceived_saturation_colours` (4) colours, the extra varying as (4 / k) ^
`perceived_saturation_falloff` (0.5) — 1.8 for 1 colour, 1.28 for 8, the whole image
(step 0) left as is (feedback of 2026-11-23: removing the dominant light took colour away from
everything else, "infinitely more natural" but dull; then "the more colours, the less
correction"); in the
k-means (weighted, `cluster_weighted`), a point weighs `1 + perceived_salience × gap to its
surround / 0.1`. On the user's photo under violet light, the face comes out orange from 2
colours (pinkish beige in raw values).

**Masses** (`masses`, the user's idea, 2026-11-24: a clear map of the photo, for
composition, without the details): on the posterized image, each (4-connected) patch
smaller than `min_area` (share of the image) takes the label most present around its
border, smallest first (`absorb_small`, two passes); then a majority filter of radius
`smooth` (share of the long side: a running mean per colour, `box_blur`, the pixel takes the
most present) smooths the edges, and patches that became too small again are taken. Shares
are computed again. Before that, the split into colours (`posterize_with`) counts
lightness `posterize_lightness` times against hue (1: OKLab as is; more: a value study,
light areas together), and its k-means start from two points, its own and centres as far
apart as possible (`cluster_best`, `spread_centres`), the better one kept: with one only, a
light shirt stayed stuck with the dark background (local minimum). With lightness weighing
more, the rendered colours stay those of the hue-only split, each mass taking the closest
(`steady_colours`): only the masses' extent follows the slider (feedback of 2026-11-24: the
colour changed).

**Number of colours found** (`merge_colours`, the user's idea, 2026-12-06: clearly
different colours stay apart, close ones join): with the image reduced to the most colours,
the two closest colours (`shade_distance`) are merged while they stay under a threshold, the
merged colour being the average weighted by shares. The number left is the one the photo
asks for; masses apply afterwards. Trial of 2026-12-06 on six of the user's photos
(`examples/masses_auto.rs`, from 8 colours, thresholds 0.06 to 0.20): at 0.15, a gradient
sky gives 2 masses (sky, silhouette), a plain blue background a single grey against the
face, portraits 4 or 5 readable masses; at 0.20, neighbouring clothes merge.
`shade_distance` (feedback of 2026-12-06): the lightness gap, and that of the hues `a`, `b`
relative to lightness (`L` + 0.1), at the OKLab scale around L = 0.6. In OKLab, a navy
jumper and a dark yellow background were only 0.05 apart, both dark, and merged (a single
mass on the darktable development, darker than the camera JPEG); the eye sees them as
clearly different. With this measure, the photo gives its three areas (navy, yellow, pink)
at 0.15, even 2 EV darker.
Colours are also chosen in that space for "Auto" (`posterize_shaded`): on another,
darker photo, blue and yellow already fell into the same colour before the merge, the 8
colours spent on the face. Its k-means get a third start, by splitting (`split_centres`:
the costliest group gets a second centre), large masses split first; the two other starts
stayed stuck with one centre on each light colour. Then for every step of the large
colours, chosen by hand too (same feedback: reducing, the jumper and the background, both
dark, fell into one brown); cached palettes (`extract`) do not change.
**"Auto": the elbow and gradients** (`auto_colours`, `auto_count`, `merge_soft`,
2026-12-06). Merging by colour alone (`merge_colours`, above) failed on a dark Greycard
render of the user's: the navy jumper and the yellow background were only 0.152 apart, and
linked by their shadows (an intermediate black 0.06 from one, 0.09 from the other), the
merge chained through it. No colour threshold kept them apart without breaking something
else; the silhouette score, tried too, preferred 2 colours (dark / light) for any portrait.
Two rules, with no colour threshold:

1. **The elbow**: from 1 to `max` colours (`posterize_shaded` on the image reduced to
   `auto_side`), one more colour is kept while it reduces the mean gap between the image
   and its reduction by at least `auto_gain` (40 %). A large mass of two hues costs a lot
   until it is split: at a fixed 4 colours, the reduction already separated jumper and
   background. Measured gains: portraits 55–65 % up to 3, then 25–30 %.
2. **Gradients**: a gradient keeps "paying" for each colour (sky: 61, 65, 48 %). Two
   neighbouring colours are joined if they blend: on either side of their border, the real
   pixels **2 % of the long side away** (right at the border they always look alike, even
   at a real edge: 0.22–0.26 at 3 colours) differ by less than `auto_soft` (0.38) times
   their colours' gap, along a real border (at least a quarter of the long side: a face
   brushing a jumper over 60 pixels does not count). Measured: sky bands 0.34; real edges
   0.42 (brown wall and knitted jumper) to 0.87.

Result on the seven trial photos: 3 colours for portraits (on the dark render, navy, yellow
and pink finally apart), 3 for the blue background and orange face, the sky in two blues
and its silhouette.

**Automatic masses smoothing** (`auto_smooth`, the user's idea, 2026-12-06: the aim is
large flat areas that sketch the image; he set the smoothing to the strongest and left the
two other sliders, not intuitive): a single setting, the smoothing, the minimum patch size
following it (`masses_area_per_smooth` times it, 1.25: the former starting values). In
"Auto", the strongest smoothing up to `masses_smooth_max` that keeps every colour, by
bisection (8 tries) on the image reduced by nearest neighbour (no new colour; smoothing and
size are shares of the image, valid at any size). Trial on the seven photos: the strongest
(0.02) kept every colour each time, in 5 to 6 ms.

**Ambiguous pixels** (`settle_ambiguous`, the user's idea, 2026-12-06: the dark, vignetted
edge of a yellow background took the jumper's navy; surrounded by yellow, it should lean
yellow): a pixel is sure when its gap to its colour is at most
`[gui.colours_view] settle_ratio` (0.5) times the gap to the second; the colours of sure
pixels spread step by step into the ambiguous ones, each taking only one of its two closest
colours. By region it would not have done: that edge touched the jumper and made one region
with it. Trial on the same photos: background edges and dark hair join the background rather
than the jumper, backgrounds more continuous; red braces a little less marked.

**Cached perceived palette** (2026-11-24): next to the measured palette, the cache keeps
its perceived-colour version (`Palette::perceived`, `extract_perceived`: the same
computation at step `colors`, then merges and specks as in `extract`, with its coverage).
The image is first reduced to `perceived_side` (512 px): the computation covers every
pixel, and the surround is measured as a share of the image. Both palettes make a single
entry, in the cache and in the search index (`VERSION` 3: earlier palettes are computed
again once); the key also counts the `perceived_*` settings. `Palette::view(perceived)`
gives one or the other. In the interface, the eye of the Colours section applies to
everything: the panel's palette, the large colours, "Colour", "Similar colours", the
binoculars and stacking by palette (redone when it toggles). On the command line,
`--perceived` applies to the printed palettes and `--find`.

## Settings `[colours]`

`colors`, `side`, `iterations`, `merge`, `min_share` (see `doc/config.example.en.toml`).

## Tests

Synthetic colour bands: two colours and their shares, same image same palette, close
colours merged and specks removed, ordered and symmetric distances, share of a colour,
binary round trip, hue of red and chroma of grey, sRGB ↔ OKLab round trip.
