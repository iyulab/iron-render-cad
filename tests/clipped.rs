//! A block reference clipped to a boundary is cut to it -- an SVG clip path in the
//! block's own coordinates -- where the clip is known not to be inverted and is a
//! boundary on one placement in a flat plane. Every other clip leaves the block
//! drawn whole and the result says that the clip is not applied: `INSERT_CLIPPED`
//! where the reader did not read the inversion, `INSERT_CLIPPED_UNSUPPORTED` where
//! the clip is inverted, has a clipping plane, sits on a grid or in a tilted plane.
//! A clip that is switched off is no clip.

mod common;

use std::collections::BTreeMap;

use iron_render_cad::{to_svg, Space, ToSvgOptions};
use uncad_model::model::{
    Entity, EntityCommon, InsertClip, InsertEntity, LineEntity, Point2D, Point3D, Ref,
};
use uncad_model::tables::Tables;
use uncad_model::{CadDatabase, ReadDiagnostics};

fn common(id: u64) -> EntityCommon {
    common::common_on(id, "0", 7)
}

fn xyz(x: f64, y: f64) -> Point3D {
    Point3D { x, y, z: 0.0 }
}

fn insert(id: u64, block_name: Ref<String>) -> Entity {
    Entity::Insert(InsertEntity {
        common: common(id),
        block_name,
        insertion_point: xyz(0.0, 0.0),
        scale: Point3D {
            x: 1.0,
            y: 1.0,
            z: 1.0,
        },
        rotation: 0.0,
        attribs: Vec::new(),
        extrusion: Point3D {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
        array: None,
        clip: None,
    })
}

fn drawing(entities: Vec<Entity>) -> CadDatabase {
    let mut block_records = BTreeMap::new();
    block_records.insert(
        "DOOR".to_string(),
        common::block_record(
            "DOOR",
            vec![Entity::Line(LineEntity {
                common: common(0x70),
                start_point: xyz(0.0, 0.0),
                end_point: xyz(1.0, 1.0),
            })],
        ),
    );
    block_records.insert(
        "LONG".to_string(),
        common::block_record(
            "LONG",
            vec![Entity::Line(LineEntity {
                common: common(0x72),
                start_point: xyz(0.0, 0.0),
                end_point: xyz(100.0, 100.0),
            })],
        ),
    );
    block_records.insert(
        "TWICE".to_string(),
        common::block_record(
            "TWICE",
            vec![insert(0x71, Ref::Resolved("NOWHERE".to_string()))],
        ),
    );
    block_records.insert(
        "EMPTY".to_string(),
        common::block_record("EMPTY", Vec::new()),
    );
    CadDatabase {
        entities,
        tables: Tables {
            block_records,
            ..Tables::default()
        },
        header: Default::default(),
        read_diagnostics: ReadDiagnostics::default(),
    }
}

fn all() -> ToSvgOptions {
    ToSvgOptions {
        space: Space::All,
        ..ToSvgOptions::default()
    }
}

fn clipped(id: u64, enabled: bool) -> Entity {
    let Entity::Insert(mut i) = insert(id, Ref::Resolved("DOOR".to_string())) else {
        unreachable!()
    };
    i.clip = Some(InsertClip {
        boundary: vec![Point2D { x: 0.25, y: 0.25 }, Point2D { x: 0.75, y: 0.75 }],
        extrusion: Point3D {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
        origin: xyz(0.0, 0.0),
        enabled,
        front_distance: None,
        back_distance: None,
        inverse_insert_matrix: [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0],
        clip_matrix: [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0],
        inverted: None,
    });
    Entity::Insert(i)
}

#[test]
fn a_clipped_block_is_drawn_whole_and_the_result_says_the_clip_is_not_applied() {
    let result = to_svg(&drawing(vec![clipped(1, true)]), all());
    assert_eq!(result.svg.matches("<line ").count(), 1, "the block's line");
    assert!(
        result
            .unsupported_types
            .iter()
            .any(|u| u == "INSERT_CLIPPED"),
        "{:?}",
        result.unsupported_types
    );
}

#[test]
fn a_clip_that_is_switched_off_is_no_clip() {
    let result = to_svg(&drawing(vec![clipped(1, false)]), all());
    assert_eq!(result.svg.matches("<line ").count(), 1);
    assert!(
        !result
            .unsupported_types
            .iter()
            .any(|u| u == "INSERT_CLIPPED"),
        "{:?}",
        result.unsupported_types
    );
}

// --- the clip is applied where it is known to apply ---------------------

/// A clipped reference of the block `DOOR` with its clip adjusted by `adjust`; the reader
/// found no inversion record (`Some(false)`).
fn clipped_with(id: u64, adjust: impl FnOnce(&mut InsertEntity, &mut InsertClip)) -> Entity {
    let Entity::Insert(mut i) = clipped(id, true) else {
        unreachable!()
    };
    let mut clip = i.clip.take().expect("clipped() sets a clip");
    clip.inverted = Some(false);
    adjust(&mut i, &mut clip);
    i.clip = Some(clip);
    Entity::Insert(i)
}

fn unsupported(result: &iron_render_cad::ToSvgResult, name: &str) -> bool {
    result.unsupported_types.iter().any(|u| u == name)
}

/// The numbers of the clip path's `d` attribute, and the `id` it carries.
fn clip_path(svg: &str) -> Option<(String, Vec<f64>)> {
    let start = svg.find("<clipPath id=\"")? + "<clipPath id=\"".len();
    let id = svg[start..].split('"').next()?.to_string();
    let d = svg[start..].split("d=\"").nth(1)?.split('"').next()?;
    let numbers = d
        .split(|c: char| c == ' ' || c.is_ascii_alphabetic())
        .filter(|s| !s.is_empty())
        .map(|s| s.parse::<f64>().expect("a number"))
        .collect();
    Some((id, numbers))
}

fn view_box(svg: &str) -> [f64; 4] {
    let start = svg.find("viewBox=\"").expect("a viewBox") + "viewBox=\"".len();
    let values: Vec<f64> = svg[start..]
        .split('"')
        .next()
        .unwrap()
        .split_whitespace()
        .map(|v| v.parse().unwrap())
        .collect();
    [values[0], values[1], values[2], values[3]]
}

#[test]
fn a_clip_known_not_to_be_inverted_cuts_the_block_to_its_boundary() {
    let result = to_svg(&drawing(vec![clipped_with(1, |_, _| {})]), all());
    let (id, numbers) = clip_path(&result.svg).expect("a clip path");
    assert!(
        result.svg.contains(&format!("clip-path=\"url(#{id})\"")),
        "{}",
        result.svg
    );
    // The rectangle's two corners are made four, in the block's coordinates (y is written flipped).
    assert_eq!(
        numbers,
        vec![0.25, -0.25, 0.75, -0.25, 0.75, -0.75, 0.25, -0.75],
        "{}",
        result.svg
    );
    assert!(!unsupported(&result, "INSERT_CLIPPED"));
    assert!(!unsupported(&result, "INSERT_CLIPPED_UNSUPPORTED"));
}

#[test]
fn the_boundary_is_carried_into_the_block_by_the_filters_inverse_of_the_placement() {
    // A reference turned a quarter turn: the world point (X, Y) is the block's (Y, -X).
    let result = to_svg(
        &drawing(vec![clipped_with(1, |i, clip| {
            i.rotation = std::f64::consts::FRAC_PI_2;
            clip.boundary = vec![Point2D { x: 0.0, y: 0.0 }, Point2D { x: 1.0, y: 2.0 }];
            clip.inverse_insert_matrix =
                [0.0, 1.0, 0.0, 0.0, -1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0];
        })]),
        all(),
    );
    let (_, numbers) = clip_path(&result.svg).expect("a clip path");
    // Corners (0,0) (1,0) (1,2) (0,2) of the boundary -> (0,0) (0,-1) (2,-1) (2,0) in the block; y flipped when written.
    let expected = [0.0, 0.0, 0.0, 1.0, 2.0, 1.0, 2.0, 0.0];
    assert_eq!(numbers.len(), expected.len(), "{}", result.svg);
    for (got, want) in numbers.iter().zip(expected) {
        assert!(
            (got - want).abs() < 1e-9,
            "{numbers:?} against {expected:?}"
        );
    }
}

#[test]
fn a_polygon_boundary_is_taken_as_it_is() {
    let result = to_svg(
        &drawing(vec![clipped_with(1, |_, clip| {
            clip.boundary = vec![
                Point2D { x: 0.0, y: 0.0 },
                Point2D { x: 1.0, y: 0.0 },
                Point2D { x: 0.5, y: 1.0 },
            ];
        })]),
        all(),
    );
    let (_, numbers) = clip_path(&result.svg).expect("a clip path");
    assert_eq!(
        numbers,
        vec![0.0, 0.0, 1.0, 0.0, 0.5, -1.0],
        "{}",
        result.svg
    );
}

#[test]
fn what_the_clip_hides_is_no_part_of_the_frame() {
    // The block's line runs from (0, 0) to (100, 100); the boundary keeps (40 .. 60) of it.
    let long = |i: &mut InsertEntity, clip: &mut InsertClip| {
        i.block_name = Ref::Resolved("LONG".to_string());
        clip.boundary = vec![Point2D { x: 40.0, y: 40.0 }, Point2D { x: 60.0, y: 60.0 }];
    };
    let cut = to_svg(&drawing(vec![clipped_with(1, long)]), all());
    let whole = to_svg(
        &drawing(vec![clipped_with(1, |i, clip| {
            long(i, clip);
            clip.inverted = None;
        })]),
        all(),
    );
    let (cut, whole) = (view_box(&cut.svg), view_box(&whole.svg));
    assert!(
        cut[2] < whole[2] * 0.5 && cut[3] < whole[3] * 0.5,
        "the frame follows the boundary: {cut:?} against {whole:?}"
    );
}

#[test]
fn a_boundary_the_block_does_not_reach_leaves_the_frame_to_the_rest() {
    let far = |_: &mut InsertEntity, clip: &mut InsertClip| {
        clip.boundary = vec![
            Point2D { x: 100.0, y: 100.0 },
            Point2D { x: 101.0, y: 101.0 },
        ];
    };
    let rest = insert(2, Ref::Resolved("DOOR".to_string()));
    let with_far = to_svg(&drawing(vec![clipped_with(1, far), rest.clone()]), all());
    let alone = to_svg(&drawing(vec![rest]), all());
    // Nothing of the clipped block is inside the boundary: it leaves no extent, so the frame is the rest's.
    assert!(with_far.svg.contains("clip-path="), "{}", with_far.svg);
    assert_eq!(view_box(&with_far.svg), view_box(&alone.svg));
    assert!(!unsupported(&with_far, "INSERT_CLIPPED"));
}

#[test]
fn an_inverted_clip_is_not_applied_and_is_named_unsupported() {
    let result = to_svg(
        &drawing(vec![clipped_with(1, |_, clip| clip.inverted = Some(true))]),
        all(),
    );
    assert!(!result.svg.contains("<clipPath"), "{}", result.svg);
    assert_eq!(result.svg.matches("<line ").count(), 1);
    assert!(unsupported(&result, "INSERT_CLIPPED_UNSUPPORTED"));
    assert!(!unsupported(&result, "INSERT_CLIPPED"));
}

#[test]
fn a_clipping_plane_is_not_applied_and_is_named_unsupported() {
    for adjust in [
        (|clip: &mut InsertClip| clip.front_distance = Some(1.0)) as fn(&mut InsertClip),
        |clip: &mut InsertClip| clip.back_distance = Some(1.0),
    ] {
        let result = to_svg(
            &drawing(vec![clipped_with(1, |_, clip| adjust(clip))]),
            all(),
        );
        assert!(!result.svg.contains("<clipPath"), "{}", result.svg);
        assert!(unsupported(&result, "INSERT_CLIPPED_UNSUPPORTED"));
    }
}

#[test]
fn a_clipped_grid_is_not_applied_and_is_named_unsupported() {
    let result = to_svg(
        &drawing(vec![clipped_with(1, |i, _| {
            i.array = Some(uncad_model::model::InsertArray {
                columns: 2,
                rows: 1,
                column_spacing: 2.0,
                row_spacing: 0.0,
            });
        })]),
        all(),
    );
    assert!(!result.svg.contains("<clipPath"), "{}", result.svg);
    assert_eq!(result.svg.matches("<line ").count(), 2, "both cells, whole");
    assert!(unsupported(&result, "INSERT_CLIPPED_UNSUPPORTED"));
}

#[test]
fn a_boundary_that_is_not_a_boundary_is_not_applied_and_is_named_unsupported() {
    let result = to_svg(
        &drawing(vec![clipped_with(1, |_, clip| {
            clip.boundary = vec![Point2D { x: 0.5, y: 0.5 }];
        })]),
        all(),
    );
    assert!(!result.svg.contains("<clipPath"), "{}", result.svg);
    assert!(unsupported(&result, "INSERT_CLIPPED_UNSUPPORTED"));
}

#[test]
fn a_clip_whose_inversion_was_not_read_is_drawn_whole_under_the_older_name() {
    let result = to_svg(&drawing(vec![clipped(1, true)]), all());
    assert!(!result.svg.contains("<clipPath"), "{}", result.svg);
    assert!(unsupported(&result, "INSERT_CLIPPED"));
    assert!(!unsupported(&result, "INSERT_CLIPPED_UNSUPPORTED"));
}

#[test]
fn a_clip_that_is_applied_survives_the_png() {
    let result = to_svg(&drawing(vec![clipped_with(1, |_, _| {})]), all());
    // The raster path goes through the same SVG; the clip path must not stop it drawing.
    let png = iron_render_cad::svg_to_png(&result.svg, 1.0);
    assert!(png.is_ok(), "{:?}", png.err());
}
