use cirnet_contracts_format_projection::{
    ImportBindings, ProjectionInput, ProjectionResource, plan_schematic_import, project,
};
#[path = "../../../../cirnet-project-manager/tests/support/authored_project.rs"]
mod fixture;

use cirnet_contracts_native::{
    circuit_graph::{CircuitGraphV13, Provenance, migrate_legacy},
    validation::Registry,
    wire_json,
};
use cirnet_project_manager::{
    ProjectSession,
    format::{
        CodecRegistry, Digest, Limits, ProjectPath,
        package::Compression,
        transaction::{ChangeSet, ResourceWrite, WriteMode},
    },
};
use serde_json::json;
use std::{
    fs,
    io::{Cursor, Write},
    ops::ControlFlow,
    path::Path,
};

#[test]
fn exact_project_to_validated_exchange_and_reverse_plan() {
    let scratch = tempfile::tempdir().unwrap();
    let working = scratch.path().join("working");
    fs::create_dir(&working).unwrap();
    let manifest_path = working.join("fixture.cirproj");
    let mut session = fixture::populate(&manifest_path);
    let historical = scratch.path().join("historical.cirpkg");
    let snapshot = session.capture_snapshot(&historical).unwrap();
    let contracts = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let registry = Registry::load(&contracts).unwrap();
    let (graph, new_schematic, new_assembly, old_schematic_revision, old) = {
        let selected = session
            .read_projection_context(&["schematic", "assembly"], 32768)
            .unwrap();
        let rows: Vec<_> = selected
            .resource_revisions()
            .map(|(id, revision)| ProjectionResource {
                id,
                revision,
                document: selected
                    .document(id)
                    .map(|snapshot| snapshot.bytes.as_slice()),
            })
            .collect();
        let run = |rows: &[ProjectionResource<'_>]| {
            project(ProjectionInput {
                circuit_id: "exchanged-bench",
                manifest: selected.manifest(),
                manifest_revision: selected.read_context().manifest_revision(),
                schematic: "schematic",
                assembly: Some("assembly"),
                resources: rows,
                limits: selected.limits(),
            })
        };
        let result = run(&rows).unwrap();
        let graph = result.graph;
        let bytes = graph.to_bytes().unwrap();
        assert_eq!(graph, CircuitGraphV13::parse(&bytes).unwrap());
        assert_eq!(run(&rows).unwrap().graph.to_bytes().unwrap(), bytes);
        assert!(
            registry
                .validate(
                    "CircuitGraphV13",
                    "structural",
                    &wire_json::parse(&bytes).unwrap()
                )
                .is_ok()
        );
        assert_eq!(graph.nets[0].terminals.len(), 3);
        assert_eq!(graph.buses.as_ref().unwrap()[0].members[0].net, "signal");
        assert_eq!(
            graph.instances[0].placements.as_ref().unwrap()[0].position_nm[0],
            "9007199254740993"
        );
        assert_eq!(
            graph.instances[0].ports[0].direction.as_deref(),
            Some("inout")
        );
        assert_eq!(
            graph.instances[0].ports[1].direction.as_deref(),
            Some("passive")
        );
        assert_eq!(
            graph.memory.as_ref().unwrap()[0].words.as_ref().unwrap()[1],
            "ffffffffffffffff"
        );
        let physical = graph.physical.as_ref().unwrap();
        assert_eq!(physical.boards[0].contacts[0].node.as_deref(), Some("rail"));
        assert_eq!(physical.boards[0].contacts[1].node.as_deref(), Some("rail"));
        assert_eq!(physical.boards[0].contacts[2].node.as_deref(), None);
        assert_eq!(
            physical.mounts[0].leads.as_ref().unwrap()[0].points_mm[1],
            [0., 2., 0.]
        );

        let bad_digest = Digest::of(b"wrong");
        for id in ["library", "geometry"] {
            let wrong: Vec<_> = rows
                .iter()
                .map(|row| {
                    if row.id == id {
                        ProjectionResource {
                            revision: &bad_digest,
                            ..*row
                        }
                    } else {
                        *row
                    }
                })
                .collect();
            assert!(run(&wrong).is_err());
        }
        assert!(run(&rows[..rows.len() - 1]).is_err());
        let mut corrupted = selected.document("schematic").unwrap().bytes.clone();
        corrupted[0] ^= 1;
        let mixed: Vec<_> = rows
            .iter()
            .map(|row| {
                if row.id == "schematic" {
                    ProjectionResource {
                        document: Some(&corrupted),
                        ..*row
                    }
                } else {
                    *row
                }
            })
            .collect();
        assert!(run(&mixed).is_err());
        assert!(session.read_projection_context(&["assembly"], 1).is_err());

        let (target, drawing) = selected
            .engineering_documents()
            .find(|(entry, _)| entry.id == "schematic")
            .unwrap();
        let plan = plan_schematic_import(
            &bytes,
            target,
            &drawing.bytes,
            &ImportBindings::default(),
            selected.limits(),
        )
        .unwrap();
        assert_eq!(plan.original, bytes);
        assert_eq!(plan.bytes, drawing.bytes);
        let mut edited = graph.clone();
        edited.controls.as_mut().unwrap()[0].value = "0".into();
        let edited_bytes = edited.to_bytes().unwrap();
        let plan = plan_schematic_import(
            &edited_bytes,
            target,
            &drawing.bytes,
            &ImportBindings::default(),
            selected.limits(),
        )
        .unwrap();
        assert_ne!(plan.bytes, drawing.bytes);

        let old_graph = br#"{"schema_version":"1.0","circuit_id":"ancient","modules":[{"id":"up","type":"SYSTEM"},{"id":"down","type":"SYSTEM"}],"connections":[{"source":"up.io","destination":"down.passive"}]}"#;
        let legacy = migrate_legacy(&registry, old_graph)
            .unwrap()
            .graph
            .to_bytes()
            .unwrap();
        assert!(
            plan_schematic_import(
                &legacy,
                target,
                &drawing.bytes,
                &ImportBindings::default(),
                selected.limits()
            )
            .is_err()
        );
        let mut bindings = ImportBindings::default();
        bindings
            .instances
            .extend([("up", "source"), ("down", "sink")]);
        bindings.nets.insert("legacy-net-1", "signal");
        let historical = plan_schematic_import(
            &legacy,
            target,
            &drawing.bytes,
            &bindings,
            selected.limits(),
        )
        .unwrap();
        assert!(
            historical
                .issues
                .iter()
                .any(|issue| issue.code == "DIRECTED_EDGES_PRESERVED")
        );

        let (entry, assembly) = selected
            .engineering_documents()
            .find(|(entry, _)| entry.id == "assembly")
            .unwrap();
        let cirnet_project_manager::format::DocumentRead::Envelope(mut assembly) =
            cirnet_project_manager::format::decode_document(
                entry,
                &assembly.bytes,
                selected.limits(),
            )
            .unwrap()
        else {
            panic!("assembly")
        };
        assembly.payload["assembly"]["instances"][1]["schematic"]["document"]["sha256"] =
            json!(Digest::of(&plan.bytes));
        let assembly = assembly.to_bytes(selected.limits()).unwrap();
        if let Some(path) = std::env::var_os("CIRNET_INTEGRATED_GRAPH") {
            fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(path)
                .unwrap()
                .write_all(&bytes)
                .unwrap();
        }
        let old = session
            .read_set(&["assembly", "schematic", "library", "geometry"])
            .unwrap();
        (graph, plan.bytes, assembly, drawing.revision.clone(), old)
    };
    let mut changes = ChangeSet::new(old.manifest_revision().clone());
    let mut manifest = session.manifest().clone();
    for (id, bytes, dest) in [
        ("schematic", &new_schematic, "next.cirsch"),
        ("assembly", &new_assembly, "next.cir3d"),
    ] {
        let entry = manifest
            .documents
            .iter_mut()
            .find(|row| row.id == id)
            .unwrap();
        entry.path = ProjectPath::new(dest).unwrap();
        changes.write(ResourceWrite::new(
            id,
            entry.path.clone(),
            WriteMode::Replace,
            Cursor::new(bytes),
        ));
    }
    changes.set_manifest(manifest);
    session
        .apply_changes(changes, &old, &CodecRegistry::new())
        .unwrap();
    assert!(session.validate_read_set(&old).is_err());
    assert!(ProjectSession::open(&manifest_path, *session.limits()).is_ok());
    let selected = session
        .read_projection_context(&["assembly"], 32768)
        .unwrap();
    let rows: Vec<_> = selected
        .resource_revisions()
        .map(|(id, revision)| ProjectionResource {
            id,
            revision,
            document: selected
                .document(id)
                .map(|snapshot| snapshot.bytes.as_slice()),
        })
        .collect();
    let next = project(ProjectionInput {
        circuit_id: "exchanged-bench",
        manifest: selected.manifest(),
        manifest_revision: selected.read_context().manifest_revision(),
        schematic: "schematic",
        assembly: Some("assembly"),
        resources: &rows,
        limits: selected.limits(),
    })
    .unwrap()
    .graph;
    let Provenance::Native { resources, .. } = &next.provenance else {
        panic!("project provenance");
    };
    assert_ne!(
        resources
            .iter()
            .find(|row| row.id == "schematic")
            .unwrap()
            .sha256,
        old_schematic_revision.as_str()
    );
    assert_ne!(graph.provenance, next.provenance);
    assert_eq!(next.controls.as_ref().unwrap()[0].value, "0");

    let package = scratch.path().join("current.cirpkg");
    session
        .export_package(&package, Compression::Stored)
        .unwrap();
    let bytes = fs::read(&package).unwrap();
    ProjectSession::verify_package(Cursor::new(&bytes), Limits::default()).unwrap();
    let mut import =
        ProjectSession::verify_import(Cursor::new(&bytes), scratch.path(), Limits::default())
            .unwrap();
    let imported = scratch.path().join("imported");
    import
        .publish(&imported, |_| ControlFlow::Continue(()))
        .unwrap();
    let opened = ProjectSession::open(imported.join("project.cirproj"), Limits::default()).unwrap();
    assert_eq!(
        opened.read_document("schematic").unwrap().bytes,
        new_schematic
    );
    assert_eq!(
        opened.read_document("assembly").unwrap().bytes,
        new_assembly
    );
    assert_eq!(
        fs::read(imported.join("model.glb")).unwrap(),
        fixture::GEOMETRY
    );

    let restored = snapshot
        .snapshot
        .restore(scratch.path().join("restored"), scratch.path())
        .unwrap();
    for id in ["schematic", "assembly", "library"] {
        assert_eq!(
            restored.session.read_document(id).unwrap().bytes,
            old.document(id).unwrap().bytes
        );
    }
    assert!(
        restored
            .session
            .read_projection_context(&["assembly"], 32768)
            .is_ok()
    );
    fs::write(historical, b"corrupt").unwrap();
    assert!(matches!(
        snapshot
            .snapshot
            .restore(scratch.path().join("rejected"), scratch.path()),
        Err(cirnet_project_manager::Error::Format(
            cirnet_project_manager::format::Error::Integrity(_)
        ))
    ));
}
