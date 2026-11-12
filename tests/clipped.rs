//! A block reference clipped to a boundary is drawn whole -- the drawing does not
//! cut a block at a boundary -- and the result says that the clip is not applied;
//! a clip that is switched off is no clip.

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
