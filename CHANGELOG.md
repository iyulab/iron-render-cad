# Changelog

Notable changes to this project are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versioning follows
[Semantic Versioning](https://semver.org/). While the crate is in 0.x, a breaking change
bumps the minor version.

## [Unreleased]

### Added

- `notice_to_svg`: the change layer of `overlay_to_svg` and the balloon layer of `balloons_to_svg`
  on one picture. Three layers over the first state -- the original, the changes, and numbered
  balloons -- where the balloons point at entities of the second state and sit by the place the change
  layer draws them. The balloon colour is chosen apart from the change colour when neither is given.
  Every change is marked or reported and every balloon placed or reported, as for the two functions
  alone; `NoticeOptions` and `NoticeResult` carry both. The layers are those the two functions write
  (`balloons_to_svg` and `overlay_to_svg` output is unchanged).

### Changed

- **Output change:** a block reference clipped to a boundary (`InsertEntity::clip`) is cut to it where
  the clip is applied, known not to be inverted (`InsertClip::inverted` is `Some(false)`), and has no
  front or back clipping plane, on a single placement in a plane parallel to the world's. The block's
  group carries an SVG clip path -- the boundary in the block's own coordinates, which is the boundary
  carried by the filter's inverse of the reference's placement (two vertices are a rectangle's opposite
  corners) -- and what the clip hides is no part of the extent the picture is framed on. PNG output goes
  through the same SVG. Every other applied clip leaves the block drawn whole and says so in
  `unsupported_types`: `INSERT_CLIPPED_UNSUPPORTED` for an inverted clip, a clipping plane, a boundary
  that is not a boundary, a grid of placements or a tilted plane, and `INSERT_CLIPPED` where the reader
  did not read the inversion (`inverted` is `None`: not known to be applicable). A clip that is switched
  off is no clip.

- **Output change:** a block reference with a grid (a multiple insert, `InsertEntity::array`) draws its
  block in every cell, the spacing turned with the reference and not scaled by it; it drew the first
  placement only. The picture and its extent grow to hold the cells. A reference stopped by the nesting
  or expansion caps stops its remaining cells with it and is reported once; a grid with no cell draws
  nothing and is named `INSERT_EMPTY_GRID` in `unsupported_types`, and one whose spacing is not a number
  is not drawn. Needs the `uncad-model` release that adds `InsertEntity::array`.

- **Output change:** on a light paper (`Paper::Light`, the default), a pen color whose contrast against
  white is below 3:1 (WCAG 2 relative luminance) is drawn darker, its hue kept, until it reaches 3:1, so
  that it stays legible: ACI 2 yellow `#ffff00` is now `#9a9a00`, ACI 3 green `#00ff00` is `#00ad00`,
  ACI 4 cyan `#00ffff` is `#00a5a5`, ACI 9 `#c0c0c0` is `#949494`. 63 of the ACI colors 1-255 are
  affected; white is still drawn black, and colors that already have 3:1 -- red, blue, magenta, mid
  grays -- are byte for byte what they were. Lines, text and fills (hatch solid and pattern fills,
  gradient first stops) use the same corrected color. Applies to SVG and PNG alike, at every
  color-producing path, and an overlay's automatic proposal color is chosen against the colors as drawn.
  The judgement and the correction are integer arithmetic over a table of 8-bit sRGB levels, so the
  drawn color is the same on every platform. `Paper::Dark` is unchanged. `Paper::ink` now does the darkening too; drawing an already drawn color
  again still changes nothing.

### Added

- `ToSvgResult::darkened` and `ToPngResult::darkened` (and `Scene::darkened`): how many times the render
  met an entity whose own color it darkened for contrast. Zero on a dark paper.

## [0.16.0] - 2026-11-05

### Changed

- **Breaking:** entity IDs are decimal strings in the change sets and models read, and in the reports
  of the marks drawn (`"via": ["269"]`, not numbers), following `uncad-model`.

- Built on `iron-diff-cad` 0.14.0 and `uncad-model` 0.12.0.

## [0.15.0] - 2026-11-02

### Changed

- Built on `resvg` 0.49 (was 0.48). The 343 tests of this crate pass unchanged, and the golden drawings render
  to the same PNG bytes as before. Text anchored to its end or run right to left follows the new version's
  measurement of the text run, which the golden drawings do not exercise.

- Built on `iron-diff-cad` 0.13.0 and `uncad-model` 0.11.0. The model's and the diff's types are part of this
  crate's interface, so a program that uses this crate with either moves them to the new versions together.

## [0.14.0] - 2026-10-30

### Changed

- Built on `iron-diff-cad` 0.12.0.

## [0.13.0] - 2026-10-30

### Added

- `balloons_to_svg`: numbered balloons drawn on top of the original. The caller supplies each balloon's label (written as given, so `5.1` is as good as `5`) and what it points at -- an entity (the leader ends at the centre of the box the entity covers; an entity inside a block definition gets one balloon at every top-level reference that places the block) or a point in drawing units. The original layer is `to_svg`'s render byte for byte; the balloon layer is one colour, chosen against the original's colours as for a redline. Balloons are placed in input order, each at the first of eight directions and three distances from its target whose circle clears the original's texts and the balloons already placed; when none does, it is drawn at the first and reported `crowded`, so a number never disappears from the picture. A balloon marked `Dropped` is drawn dashed. A balloon that cannot be drawn is reported by name (`NotPlacedReason`). New types: `Balloon`, `BalloonTarget`, `BalloonState`, `BalloonSize`, `BalloonOptions`, `BalloonResult`, `PlacedBalloon`, `NotPlaced`, `NotPlacedReason`.

### Changed

- Built on `iron-diff-cad` 0.11.0 and `uncad-model` 0.10.0.

## [0.12.0] - 2026-10-27

### Changed

- Built on `iron-diff-cad` 0.10.0.

## [0.11.0] - 2026-10-22

### Added

- `ToSvgOptions::screen_stroke`: every stroke drawn that many CSS pixels wide on screen whatever the zoom, the way a CAD viewer draws lines. The document carries one style rule right after its root tag giving every element `vector-effect: non-scaling-stroke` and that `stroke-width`; without it a stroke is a fraction of the drawing's size, which a viewer scales with the picture and which is under a pixel when the whole drawing is shown. An overlay drawn with it carries the same rule.
- An overlay marks a change to an entity inside a block definition where every top-level INSERT places it, directly or through other blocks: one mark per reference, carrying the reference in the new `Mark::via`, with the entity alone drawn and clouded there. Such a change was reported as `NOT_TOP_LEVEL` and not drawn; that reason now remains only for a block no top-level INSERT reaches.
- `Mark::share`: how large a mark's change is in the picture -- the longer side of the box its cloud is drawn around, before the margin, over the picture's. A caller that knows the picture's size in pixels can tell a mark too small to see and frame the changes instead.
- A change inside a block that a top-level INSERT reaches but that is drawn in neither state is reported as `NOTHING_DRAWN`, not `NOT_TOP_LEVEL`.
- An overlay can choose its proposal colour: `ProposalColor::Auto` takes the first of `PROPOSAL_CANDIDATES` (red, purple, blue, green, orange -- each at least `CONFLICT_DELTA_E` from the others) that no colour of the original comes close to, or, when every candidate clashes, the one whose clashing colours the original paints with least. The original is drawn once: which colours it uses does not depend on the proposal colour. `OverlayResult::proposal_color` reports the colour drawn, `#rrggbb`.

### Changed

- `OverlayOptions::proposal_color` is a `ProposalColor` -- `Auto` (the default) or `Given([u8; 3])` -- instead of an sRGB triple. Write `ProposalColor::Given(rgb)` for a colour of your own. The default draws in the same red as before unless the original uses colours close to it, in which case the changes are drawn in the next candidate that stands out, where before they were drawn in the red and the clash reported.
- Built on `iron-diff-cad` 0.9.1.

### Fixed

- A 3DSOLID, REGION or mesh with no edge to draw -- a body whose faces close without one, such as a whole torus or sphere -- no longer reports its type as unsupported while every other entity of that type is drawn. It is listed by reference ID in the new `edgeless` (on `ToSvgResult`, `ToPngResult` and `Scene`), and `unsupported_types` keeps only the types the renderer has nothing to draw for.
- A layout without usable limits whose plot settings give the paper in pixels, or in no stated unit, is no longer sized as if the paper were in millimetres. The paper's size is stored in millimetres, but a pixel paper has no length in the layout's units without the raster device's resolution, and a layout that states no unit does not say what its millimetres are; such a sheet is now framed on its paper entities (`sheet: None`), as one that states no paper.
- An overlay no longer draws a changed DIMENSION or ACAD_TABLE from the block the file made for its old record. When a change edits the record itself (any field outside `common`), the block still shows the old values, and drawing it in the proposal colour presented them as the change. Such a change is now clouded only, and its mark carries `not_drawn: BLOCK_OUT_OF_DATE` (new `Mark::not_drawn` and `NotDrawnReason`). A change to `common` fields only is drawn as before.

## [0.10.0] - 2026-10-07

### Changed

- Built on `iron-diff-cad` 0.9.0 and `uncad-model` 0.9.0.

## [0.9.0] - 2026-10-07

### Changed

- A POINT is drawn as the drawing's header says points are shown (`$PDMODE`, `$PDSIZE`): a dot,
  nothing, a plus, a cross or a tick, with a circle and a square around it, at the stated size --
  in drawing units, or as a fraction of the picture's height. Before, every point was a small
  cross; it still is where the header does not state the mode.

- Built on `iron-diff-cad` 0.8.0 and `uncad-model` 0.8.0.

## [0.8.0] - 2026-10-07

### Changed

- A MULTILEADER's arrowheads are drawn at the size its model record carries
  (`MultiLeaderEntity::arrow_size`); 0 draws none. Only a MULTILEADER whose arrow size is not
  known is drawn at the default size and named in `unsized_arrowheads` -- before, every
  MULTILEADER was.

- Built on `iron-diff-cad` 0.7.0 and `uncad-model` 0.7.0.

## [0.7.0] - 2026-10-07

### Added

- `ToSvgResult::unsized_arrowheads` (and `ToPngResult::unsized_arrowheads`): the LEADERs and
  MULTILEADERs whose arrowheads are drawn at a default size, the file not stating theirs.

### Changed

- A LEADER's arrowhead is drawn at its arrow size (DIMASZ) times its overall scale (DIMSCALE), each
  as its own overrides set it or else as the dimension style it names states it -- a scale left
  unwritten, or 0, is 1. An arrow size of 0 draws no arrowhead. Where neither the leader nor its
  style states the arrow size, the arrowhead is drawn at the former fixed size and the leader is
  named in `unsized_arrowheads`; so is every MULTILEADER, whose arrow size the model does not carry.
- Built on `uncad-model` 0.6.0 and `iron-diff-cad` 0.6.0.

## [0.6.1] - 2026-10-05

### Added

- Every SVG document -- a render, a sheet and a redline overlay -- states on its root the world point
  its coordinates are written relative to, as `data-origin="x y"` (`0 0` for a drawing near the
  world origin, a point near its middle for one far from it). A reader that has only the file can
  take a point of the picture back to the drawing: the SVG user unit `(u, v)` is the drawing point
  `(x + u, y - v)`. The same value as `origin` on the render's result.

## [0.6.0] - 2026-10-05

### Changed

- Built on `uncad-model` 0.5.0 (a table's grid). A table is still drawn through its block.
- Built on `iron-diff-cad` 0.5.0.

## [0.5.0] - 2026-10-04

### Added

- A MULTILEADER draws what it points out: its text as an MTEXT with the same fields is drawn (the
  same element -- placement by attachment point, lines spaced by the stated factor, rotation from
  the stated direction, the text recorded under the multileader's ID), or its block, placed as a
  block reference places one, the block's base point on the location. A leader note was drawn as a
  bare line before.
- `ToSvgResult::undefined_leaders` (and `ToPngResult::undefined_leaders`): the LEADERs and
  MULTILEADERs left out because the file does not define their curve, by reference ID.

### Changed

- A LEADER whose path is a spline, or whose path the file does not state, is no longer drawn
  as straight segments: the program that draws a spline leader fits the curve through the
  points, so the file defines no curve to draw. It is left out and reported.
- A MULTILEADER's lines follow its `line_type`: straight lines are drawn as before, lines of
  no type are not drawn (arrowheads included), and spline lines or lines of a type the model
  does not know are left out and reported. Its doglegs, which are straight, are still drawn.
- Built on `uncad-model` 0.4.0 (a multileader's line type and content; the header's drawing
  identifiers) and `iron-diff-cad` 0.4.0.

## [0.4.0] - 2026-10-02

### Added

- `Paper` (`ToSvgOptions::paper`): the page a drawing is drawn on. `Paper::Light`, the default,
  is the output so far, byte for byte -- no background, pure white drawn black. `Paper::Dark`
  starts the document with a black rectangle covering its view, keeps pure white white (ACI 7
  shows white, as on a dark model space) and draws a resolved pure black white instead; every
  other color is what the file says. It applies to every render: `to_svg`, `to_png` (whose
  untouched pixels are then opaque black whatever `Background` says), a layout's sheet, a
  `Scene`'s documents and pictures, and both layers of `overlay_to_svg` -- the proposal color
  is drawn as given.

### Changed

- **Breaking:** the `color` module's functions take the page they draw on: `aci_to_hex`,
  `true_color_to_hex`, `layer_color_hex` and `resolve_color` have a `paper: Paper` argument.
  `Paper::Light` gives what they returned before.

## [0.3.0] - 2026-10-02

### Fixed

- A multileader's lines are drawn on to their leader root's last point, and each root's dogleg
  is drawn from there. A leader line of a single vertex -- the usual case -- drew nothing before.

### Changed

- **Breaking:** built on `uncad-model` 0.3.0 and `iron-diff-cad` 0.3.0 (a drawing's
  `header`; a multileader's leader roots). Upgrade them together.

## [0.2.0] - 2026-09-29

### Changed

- **Breaking:** builds against the `uncad-model` release that carries polyline bulges, entity
  planes, layouts and images (and an `iron-diff-cad` built on it). Upgrade both together; a
  `CadDatabase` from `uncad-model` 0.1 is no longer accepted.
- **Breaking:** `ToSvgOptions::outlier_trim` is replaced by `crop: Crop`: `Crop::Cluster` is
  `outlier_trim: true`, `Crop::Everything` is `false`. The default is now `Crop::Guarded` with
  nothing stated: a block reference scaled thousands of times that touches the drawing no longer
  becomes the picture, and what the guard sets aside is named in `ToSvgResult::crop` and not
  drawn. Pass `Crop::Cluster` for the 0.1.0 frame. `ToSvgOptions` also gains
  `cap_height` and `include_hidden`; struct literals must set them or use `..Default::default()`.
- **Breaking:** `ToPngOptions::scale` is replaced by `size: PngSize`; `PngSize::Scale(s)` is the
  old `scale: s`. `ToPngOptions` gains `stroke_px`, `max_edge`, `fonts` and `background`, and is
  no longer `Copy` (a custom font is owned bytes): clone it where it was copied.
- **Breaking:** `ToSvgResult` and `ToPngResult` gain fields (the reports under Added, and
  `origin`, `view_box`, `view`); code that builds or exhaustively destructures them must follow.
- `to_png` draws on opaque white by default; `Background::Transparent` gives the 0.1.0 output.
  `svg_to_png` stays transparent.
- Entities the drawing hides -- marked invisible, invisible attributes, the DEFPOINTS layer, a
  layer that is off, frozen or not plotted -- are left out and counted in `hidden`;
  `include_hidden` draws them faded instead.
- Text is written at `font-size = height / cap_height`, so capitals come out as tall as the CAD
  text height, and MTEXT lines are 5/3 of the height apart. Every `<text>` carries an `id` naming
  the path of reference IDs that drew it.
- A drawing more than 32768 units from the world origin is written relative to a point near its
  own middle (`ToSvgResult::origin`), so single-precision rasterizing does not quantize it.
- One render expands at most 100,000 block references (was 1,000,000), and a PNG side is at most
  `max_edge` pixels (default 8192, also applied by `svg_to_png`); a larger request fails with
  `PngError::TooLarge` before anything is allocated.
- The host's system fonts are scanned once per process and shared, not on every PNG call.
- The `regex` dependency is gone; `serde` and `iron-diff-cad` are new dependencies.

### Added

- `OverlayResult::proposal_color_conflicts`: the colors the original layer paints with that are
  within `CONFLICT_DELTA_E` (CIELAB ΔE 30) of the proposal color, with how often each is used and
  how close it is, nearest first. A drawing already drawn in red hides changes drawn in red; the
  report says so, and `OverlayOptions::proposal_color` picks another color.
- `ToSvgResult::undefined_arcs` (and the same field on `ToPngResult`): the ARCs that are not
  drawn because their start and end angles are equal. The format does not say whether such an
  arc is the whole circle or nothing.
- `overlay_to_svg`: draws an `iron-diff-cad` change set on top of the original drawing -- each
  added, modified or removed entity in a proposal colour with a revision cloud -- and reports
  every change as marked or not marked with the reason (`OverlayOptions`, `OverlayFrame`).
- `layout_to_svg` and `layout_to_png`: a paper layout drawn as its sheet, the model shown
  through each viewport at its scale and twist, clipped to its frame, without the layers
  frozen in it (`LayoutError`, `SheetSource`, `ViewportReport`).
- `Scene`: render once and assemble many -- one `Part` per top-level entity with its world box,
  `Scene::svg` for any window and subset of parts, `Scene::png` for any `View`, and
  `Scene::text_boxes`, where each text's glyphs land in a given font.
- `View`, the pixel grid a PNG covers, with `world_to_px` and `px_to_world`; `ToPngResult::view`
  says which world point each pixel of a PNG shows.
- `Crop::Guarded`, which sets aside outliers far larger or farther than the rest of the drawing,
  and `Crop::Window`, an exact world rectangle; `ToSvgResult::crop` names what the frame leaves out,
  and `OverlayResult::left_out` what an overlay's original layer does not draw.
  `LeftOutReason::is_set_aside` tells an entity the crop did not draw from one outside the view.
- The `limits` module: every number from the file that becomes an allocation or a loop bound is
  capped, and what a cap left out is reported in `ToSvgResult::limits` (`LimitReport`).
- `ToSvgResult::unresolved_block_refs`: the block references whose block the model does not hold.
- `PngSize::FitLongEdge`, `ToPngOptions::stroke_px` (strokes in output pixels),
  `Fonts::Custom` (render with these fonts only) and `Background`.
- `PngError::TooLarge`, `PngError::RenderPanic` (a rasterizer panic returned as an error) and
  `PngError::Layout`.
- IMAGE is drawn as a dashed outline of its clip boundary or frame instead of being reported as
  unsupported.

### Fixed

- A MULTILEADER's lines are drawn on to their root's last leader line point, and each root's
  dogleg from there (`uncad-model`'s `MultiLeaderEntity::drawn_lines` and `doglegs`). A
  multileader whose lines are a single vertex each -- the usual case -- drew nothing and was
  not reported. The arrowhead sits where a line starts, as a LEADER's does; it was drawn at
  the line's other end.
- A feature control frame (TOLERANCE) is drawn with its MTEXT codes read: the symbol-font
  switch `{\Fgdt;j}` is no longer drawn as text. `%%v`, which has no reading here, stays as
  written.
- An ARC whose angles are a whole turn apart (0 and 360 degrees) is drawn as the whole circle.
  Before, the SVG arc command, whose two ends were the same point, drew nothing. An ARC whose
  angles are more than a turn apart counts only the arc it draws in the extent, not the whole
  circle. Arc and ellipse sweeps now come from `uncad-model`, so every consumer of the model
  measures the same arc.
- Curves: a partial ELLIPSE is drawn as its arc, not a whole ellipse; a SPLINE along the curve
  its knots and weights define, not its control polygon; polyline and HATCH bulges as arcs,
  not chords; a HATCH spline edge along its NURBS curve.
- Planes: CIRCLE, ARC, ELLIPSE, polylines, TEXT, ATTRIB, SOLID, TRACE, HATCH and INSERT are drawn
  where their extrusion puts them, so a mirrored part is no longer on the wrong side of the y
  axis; a clockwise HATCH arc or ellipse edge is no longer mirrored.
- Placement: a block's base point lands on the insertion point; geometry on layer 0 in a block
  takes the reference's layer; a nested block reference's attribute values are drawn, once.
- Text: TEXT and ATTRIB are placed by their justification, width factor and oblique
  angle, and MTEXT by its attachment point; `%%` codes, `\U+` escapes and MTEXT codes (stacks,
  blank paragraphs) are drawn as what they mean instead of stripped or shown raw.
- An MLINE is drawn at its own scale; a TOLERANCE with no height at its dimension style's; a flat
  REGION or 3D solid in plan, not isometrically; only the 3DFACE edges the file does not hide.
- A LEADER's arrowhead, and a LIGHT's line to its target, are drawn only where the file states
  them (a light aims when it is distant or spot).
- Extents: an ARC, a partial ELLIPSE and a rotated CIRCLE measure their own boxes, an MTEXT its
  block, and an MLINE its offset lines; a POINT is a cross sized in stroke widths, not a dot that
  vanishes below a pixel.
- RAY and XLINE are drawn only as far as the picture goes, instead of a segment long enough to
  overflow the rasterizer.
- An entity with non-numeric coordinates, or one reaching past 1e15 units, is left out and
  reported instead of distorting or breaking the picture.
- A character XML forbids is written as U+FFFD, and a label containing `@@` can no longer
  corrupt the document.

## [0.1.0] - 2026-09-22

Initial release. `to_svg` and `to_png` render a `uncad_model::CadDatabase` -- model space, paper
space or everything -- to SVG or PNG, byte for byte deterministic; `svg_to_png` rasterizes an
SVG already built. Each render reports the entity types it could not draw and the block
references that drew nothing. Options cover padding, stroke width, the space drawn, outlier
trimming and the PNG scale. The overlay (a change set drawn on top of the original) was not yet
implemented.
