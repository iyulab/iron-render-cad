//! A change set and numbered balloons on one picture.
//!
//! The drawing is the first golden case (`tests/golden/`): a plate with four
//! holes. The second state is the same model with its JSON edited, and the
//! change set is what the change-set library says the difference is. What
//! must never happen is tested first: the original layer is exactly the
//! original render, the change layer is what the overlay draws, the balloon
//! layer is what a balloon picture draws -- and nothing is dropped without a
//! reason.

use iron_diff_cad::{diff, DiffOptions};
use iron_render_cad::{
    balloons_to_svg, notice_to_svg, overlay_to_svg, to_svg, Balloon, BalloonOptions, BalloonTarget,
    NotPlacedReason, NoticeOptions, OverlayOptions, ProposalColor, Scene, ToSvgOptions,
};
use serde_json::Value;
use uncad_model::model::{EntityId, Point2D};
use uncad_model::CadDatabase;

fn by_reference() -> DiffOptions {
    DiffOptions {
        matching: iron_diff_cad::Matching::Reference,
        ..DiffOptions::default()
    }
}

fn g1_json() -> Value {
    serde_json::from_str(include_str!("golden/g1.expected.json"))
        .expect("the golden model deserializes")
}

fn model(v: &Value) -> CadDatabase {
    serde_json::from_value(v.clone()).expect("an edited model deserializes")
}

/// Applies `edit` to every entity with reference ID `id`, wherever it sits.
fn edit(v: &mut Value, id: u64, edit: &dyn Fn(&mut Value)) {
    match v {
        Value::Object(map) => {
            let is_it = map
                .get("common")
                .and_then(|c| c.get("id"))
                .and_then(Value::as_str)
                == Some(id.to_string().as_str());
            if is_it {
                edit(v);
                return;
            }
            for child in map.values_mut() {
                self::edit(child, id, edit);
            }
        }
        Value::Array(items) => {
            for child in items {
                self::edit(child, id, edit);
            }
        }
        _ => {}
    }
}

/// The body `to_svg` writes: what sits between the root element's opening
/// tag (and the pattern definitions, if any) and its end.
fn body(document: &str) -> &str {
    let start = document.find("\n  ").unwrap() + 3;
    let rest = &document[start..];
    let rest = match rest.find("</defs>\n  ") {
        Some(i) if rest.starts_with("<defs>") => &rest[i + "</defs>\n  ".len()..],
        _ => rest,
    };
    rest.strip_suffix("\n</svg>").unwrap()
}

fn on(label: &str, id: u64) -> Balloon {
    Balloon::new(label, BalloonTarget::Entity(EntityId::new(id)))
}

fn centre_of(db: &CadDatabase, id: u64) -> Point2D {
    let scene = Scene::new(db, ToSvgOptions::default());
    let part = scene
        .parts()
        .iter()
        .find(|p| p.id == EntityId::new(id))
        .expect("a top-level entity");
    let r = part.extent.expect("it drew something");
    Point2D {
        x: (r.min_x + r.max_x) / 2.0,
        y: (r.min_y + r.max_y) / 2.0,
    }
}

/// The plate with the hole 289 made smaller and moved.
fn pair() -> (CadDatabase, CadDatabase) {
    let before_json = g1_json();
    let mut after_json = before_json.clone();
    edit(&mut after_json, 289, &|e| {
        e["radius"] = 4.0.into();
        e["center"]["x"] = 30.0.into();
    });
    (model(&before_json), model(&after_json))
}

fn section<'a>(svg: &'a str, id: &str) -> &'a str {
    let open = format!("<g id=\"{id}\">");
    let from = svg.find(&open).unwrap_or_else(|| panic!("no layer {id}"));
    let rest = &svg[from..];
    // The layers are siblings, each closed by the line `</g>` at column 0.
    let to = rest.find("\n</g>").expect("the layer closes");
    &rest[..to]
}

#[test]
fn the_original_layer_is_the_original_render_byte_for_byte() {
    let (before, after) = pair();
    let changes = diff(&before, &after, by_reference());
    let alone = to_svg(&before, ToSvgOptions::default()).svg;
    let notice = notice_to_svg(
        &before,
        &after,
        &changes,
        &[on("1", 289)],
        NoticeOptions::default(),
    );
    let original = format!("<g id=\"original\">\n  {}\n</g>", body(&alone));
    assert!(
        notice.svg.contains(&original),
        "the original layer differs from the original render"
    );
}

#[test]
fn the_change_layer_is_the_overlays_and_the_balloon_layer_is_a_balloon_pictures() {
    let (before, after) = pair();
    let changes = diff(&before, &after, by_reference());
    let balloons = [on("1", 289), on("2", 290)];

    let notice = notice_to_svg(
        &before,
        &after,
        &changes,
        &balloons,
        NoticeOptions::default(),
    );
    let overlay = overlay_to_svg(&before, &after, &changes, OverlayOptions::default());
    assert_eq!(notice.marked, overlay.marked);
    assert_eq!(notice.not_marked, overlay.not_marked);
    assert_eq!(
        section(&notice.svg, "changes"),
        section(&overlay.svg, "changes"),
        "the change layer is what the overlay draws"
    );

    // The balloons are placed against the state they point at: the same
    // places a balloon picture of `after` gives.
    let alone = balloons_to_svg(&after, &balloons, BalloonOptions::default());
    assert_eq!(notice.placed.len(), alone.placed.len());
    for (a, b) in notice.placed.iter().zip(&alone.placed) {
        assert_eq!(
            (a.index, &a.label, a.leader_end),
            (b.index, &b.label, b.leader_end)
        );
    }
    assert_eq!(notice.not_placed, alone.not_placed);
}

#[test]
fn a_balloon_on_a_changed_entity_stands_by_its_new_place() {
    let (before, after) = pair();
    let changes = diff(&before, &after, by_reference());
    let notice = notice_to_svg(
        &before,
        &after,
        &changes,
        &[on("1", 289)],
        NoticeOptions::default(),
    );
    let [placed] = notice.placed.as_slice() else {
        panic!("one balloon expected: {:?}", notice.placed)
    };
    let (was, now) = (centre_of(&before, 289), centre_of(&after, 289));
    assert!(
        (placed.leader_end.x - now.x).abs() < 1e-9,
        "{placed:?} vs {now:?}"
    );
    assert!((placed.leader_end.x - was.x).abs() > 1.0, "the hole moved");
}

#[test]
fn every_balloon_is_placed_or_reported_and_every_change_is_marked_or_reported() {
    let (before, after) = pair();
    let changes = diff(&before, &after, by_reference());
    let balloons = [
        on("1", 289),
        on("2", 99_999),
        Balloon::new(
            "3",
            BalloonTarget::Point(Point2D {
                x: f64::NAN,
                y: 0.0,
            }),
        ),
    ];
    let notice = notice_to_svg(
        &before,
        &after,
        &changes,
        &balloons,
        NoticeOptions::default(),
    );
    assert_eq!(
        notice.marked.len() + notice.not_marked.len(),
        changes.changes.len()
    );
    let indices: Vec<usize> = notice
        .placed
        .iter()
        .map(|p| p.index)
        .chain(notice.not_placed.iter().map(|n| n.index))
        .collect();
    assert_eq!(indices, [0, 1, 2], "no balloon is dropped silently");
    assert_eq!(notice.not_placed[0].reason, NotPlacedReason::NotTopLevel);
    assert_eq!(notice.not_placed[1].reason, NotPlacedReason::NoPoint);
}

#[test]
fn by_default_the_balloons_are_not_drawn_in_the_colour_of_the_changes() {
    let (before, after) = pair();
    let changes = diff(&before, &after, by_reference());
    let notice = notice_to_svg(
        &before,
        &after,
        &changes,
        &[on("1", 289)],
        NoticeOptions::default(),
    );
    assert_ne!(notice.proposal_color, notice.balloon_color);
    assert!(notice
        .svg
        .contains(&format!("#changes *{{stroke:{}", notice.proposal_color)));
    assert!(notice
        .svg
        .contains(&format!("#balloons *{{stroke:{}", notice.balloon_color)));

    // A colour given is drawn as given, even the same one.
    let given = NoticeOptions {
        balloon_color: ProposalColor::Given([0xe4, 0x00, 0x2b]),
        overlay: OverlayOptions {
            proposal_color: ProposalColor::Given([0xe4, 0x00, 0x2b]),
            ..OverlayOptions::default()
        },
        ..NoticeOptions::default()
    };
    let same = notice_to_svg(&before, &after, &changes, &[on("1", 289)], given);
    assert_eq!(same.proposal_color, same.balloon_color);
}

#[test]
fn a_balloon_outside_the_drawing_grows_the_view_and_the_picture_is_deterministic() {
    let (before, after) = pair();
    let changes = diff(&before, &after, by_reference());
    let far = Balloon::new(
        "9",
        BalloonTarget::Point(Point2D {
            x: 5_000.0,
            y: 5_000.0,
        }),
    );
    let first = notice_to_svg(
        &before,
        &after,
        &changes,
        std::slice::from_ref(&far),
        NoticeOptions::default(),
    );
    let second = notice_to_svg(&before, &after, &changes, &[far], NoticeOptions::default());
    assert_eq!(first.svg, second.svg);
    assert!(first.view_box.max_x >= 5_000.0 && first.view_box.max_y >= 5_000.0);
}
