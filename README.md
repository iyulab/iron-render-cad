# iron-render-cad

Deterministic rendering for CAD drawings: turns a drawing model into SVG or PNG, and draws a change set on top of the original as an overlay (a redline).

Built as a tool to be handed to an agent. It contains no AI of its own, and it is just as useful without an agent.

## What it does

- **Render** — drawing model → SVG / PNG.
- **Overlay** — (drawing model, change set) → the original with proposed or actual changes marked on top. The original geometry is drawn unchanged; the changes are a separate layer.
- **Give an agent something to look at** — when a semantic description is not enough, a rendered view is the fallback.

Input is expressed in the [uncad-model](https://github.com/iyulab/uncad-model) entity model; change sets come from [iron-diff-cad](https://github.com/iyulab/iron-diff-cad).

## What it is not

- Not a verifier. A render is for humans and for fallback viewing; it is never evidence that an edit is correct. Use the numeric diff for that.
- Not a file parser, and not a CAD file writer. It produces pictures, not drawings.
- Not an interactive viewer or UI component.
- Not an ML library. It performs no inference.

## Status

0.x. `to_svg` and `to_png` render a `uncad_model::CadDatabase` (model space, paper space or everything) -- `layout_to_svg` and `layout_to_png` one paper layout as its sheet, with the model shown through its viewports -- report the entity types they could not draw, the block references that drew nothing, what the bounds on the file's numbers left out and how much the drawing itself hides (layers off, frozen or not plotted, invisible entities) and which entities the picture's frame leaves out and why, and are deterministic byte for byte. A `Scene` keeps one render, one part per top-level entity with the box of the world it covers, and writes a document of any window from any subset of those parts -- tiles of a large plan without walking it once per tile -- and draws any `View` of it, a grid of pixels laid over the world that also says which world point each pixel shows, and says where each of its texts lands with a given set of fonts. A malformed drawing may cost a missing entity and a note saying so, never the process. `overlay_to_svg` draws a change set on top of the original: the original layer exactly as `to_svg` draws it, and above it, in one proposal colour (given, or chosen to stand out from the original's own colours), what each entity became, what was removed (dashed) and a revision cloud around every change; a change whose counterpart is undecided gets a dashed cloud and no geometry, and a change the picture cannot show is reported with the reason. `balloons_to_svg` draws numbered balloons on top of the original, the same way: the original layer exactly as `to_svg` draws it, and above it a circle with the caller's label and a leader for each balloon, placed deterministically clear of the original's texts and of each other; a balloon is never left out for lack of room (it is drawn overlapping and reported), and one that cannot be drawn is reported with the reason. `notice_to_svg` puts both on one picture: the original, the change layer, and balloons that point at the entities of the second state and sit by the place the change layer draws them, in a colour apart from the changes. The design principles are
in [docs/principles.md](docs/principles.md); what is approximated and what is unverified is in
[docs/CAVEATS.md](docs/CAVEATS.md).

```rust
let db: uncad_model::CadDatabase = /* from a parser, or from its JSON */;
let svg = iron_render_cad::to_svg(&db, iron_render_cad::ToSvgOptions::default());
std::fs::write("drawing.svg", svg.svg)?;
println!("not drawn: {:?}", svg.unsupported_types);
let png = iron_render_cad::to_png(&db, iron_render_cad::ToPngOptions::default())?;
std::fs::write("drawing.png", png.png)?;
```

Render once, draw many pictures of it -- here one tile, and where each text landed:

```rust
use iron_render_cad::{Background, Fonts, Rect, Scene, ToSvgOptions, View};

let scene = Scene::new(&db, ToSvgOptions::default());
let tile = Rect::new(0.0, 0.0, 100.0, 100.0);
let view = View::of(tile, 10.0).expect("a positive scale"); // 1000 x 1000 px
let png = scene.png(&view, 1.25, &Fonts::System, Background::White, |part| {
    part.unbounded || part.extent.is_some_and(|e| e.intersects(&tile))
})?;
for text in scene.text_boxes(&Fonts::System)? {
    println!("{:?} {:?} {:?}", text.path, text.text, text.measured);
}
```

Draw an edit on top of the drawing it was made to -- the change set comes from
[iron-diff-cad](https://github.com/iyulab/iron-diff-cad):

```rust
use iron_render_cad::{overlay_to_svg, OverlayOptions};

let changes = iron_diff_cad::diff(&before, &after, iron_diff_cad::DiffOptions::default());
let overlay = overlay_to_svg(&before, &after, &changes, OverlayOptions::default());
std::fs::write("redline.svg", &overlay.svg)?;
for m in &overlay.not_marked {
    println!("change {} ({:?}) not drawn: {:?}", m.entry, m.id, m.reason);
}
```

Number things on a drawing -- the labels are yours, the renderer places the circles:

```rust
use iron_render_cad::{balloons_to_svg, Balloon, BalloonOptions, BalloonTarget};

let balloons = [
    Balloon::new("1", BalloonTarget::Entity(hole_id)),
    Balloon::new("1.1", BalloonTarget::Point(uncad_model::model::Point2D { x: 40.0, y: 12.5 })),
];
let numbered = balloons_to_svg(&drawing, &balloons, BalloonOptions::default());
std::fs::write("balloons.svg", &numbered.svg)?;
for n in &numbered.not_placed {
    println!("balloon {} not drawn: {:?}", n.index, n.reason);
}
```

## License

MIT
