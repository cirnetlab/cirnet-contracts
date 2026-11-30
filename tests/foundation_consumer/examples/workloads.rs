use cirnet_contracts_format_projection::{
    ImportBindings, ProjectionInput, ProjectionResource, plan_schematic_import, project,
};
use cirnet_contracts_native::{circuit_graph::migrate_legacy, validation::Registry};
use cirnet_project_manager::{
    ProjectSession,
    format::{
        CodecRegistry, Digest, DocumentRead, ProjectPath, decode_document,
        package::Compression,
        storage::Project,
        transaction::{ChangeSet, ResourceWrite, WriteMode},
    },
};
use serde_json::json;
use std::{
    fs,
    hint::black_box,
    io::Cursor,
    path::Path,
    time::{Duration, Instant},
};

#[path = "../../../../cirnet-project-manager/tests/support/authored_project.rs"]
mod fixture;

const BUDGET: u64 = 8 * 1024 * 1024;
const SAMPLES: usize = 25;

fn timed<T>(label: &str, mut run: impl FnMut(usize) -> T) {
    for sample in 0..3 {
        black_box(run(sample));
    }
    let mut times = Vec::with_capacity(SAMPLES);
    for sample in 3..SAMPLES + 3 {
        let now = Instant::now();
        let output = black_box(run(sample));
        times.push(now.elapsed());
        drop(output);
    }
    times.sort_unstable();
    let millis = |time: Duration| time.as_secs_f64() * 1_000.0;
    let median = times[SAMPLES / 2];
    println!(
        "{label},{:.4},{:.4},{:.1}",
        millis(median),
        millis(times[(SAMPLES * 95).div_ceil(100) - 1]),
        1.0 / median.as_secs_f64(),
    );
}

fn scale(session: &mut ProjectSession, circuits: usize) {
    if circuits == 1 {
        return;
    }
    let selected = session
        .read_projection_context(&["assembly"], BUDGET)
        .unwrap();
    let decode = |id: &str| {
        let (entry, snapshot) = selected
            .engineering_documents()
            .find(|(entry, _)| entry.id == id)
            .unwrap();
        let DocumentRead::Envelope(document) =
            decode_document(entry, &snapshot.bytes, selected.limits()).unwrap()
        else {
            panic!("fixture envelope");
        };
        document
    };
    let mut schematic = decode("schematic");
    let mut assembly = decode("assembly");
    let drawing = &mut schematic.payload["schematic"];
    let instances = drawing["instances"].as_array().unwrap().clone();
    let points = drawing["points"].as_array().unwrap()[..3].to_vec();
    for copy in 1..circuits {
        for (index, instance) in instances.iter().enumerate() {
            let mut instance = instance.clone();
            let id = instance["id"].as_str().unwrap();
            instance["id"] = json!(format!("{id}-{copy}"));
            instance["reference"] = json!(format!("U{}", 2 * copy + index + 1));
            drawing["instances"].as_array_mut().unwrap().push(instance);
        }
        let mut ids = Vec::new();
        for point in &points {
            let mut point = point.clone();
            let id = point["id"].as_str().unwrap();
            let id = format!("{id}-{copy}");
            let instance = point["pin"]["instance"].as_str().unwrap();
            point["pin"]["instance"] = json!(format!("{instance}-{copy}"));
            point["id"] = json!(&id);
            drawing["points"].as_array_mut().unwrap().push(point);
            ids.push(id);
        }
        drawing["nets"]
            .as_array_mut()
            .unwrap()
            .push(json!({"id": format!("signal-{copy}"), "points": ids}));
    }
    let schematic = schematic.to_bytes(session.limits()).unwrap();
    assembly.payload["assembly"]["instances"][1]["schematic"]["document"]["sha256"] =
        json!(Digest::of(&schematic));
    let assembly = assembly.to_bytes(session.limits()).unwrap();
    let old = session
        .read_set(&["assembly", "schematic", "library", "geometry"])
        .unwrap();
    let mut changes = ChangeSet::new(old.manifest_revision().clone());
    let mut manifest = session.manifest().clone();
    for (id, path, bytes) in [
        ("schematic", "scaled.cirsch", schematic),
        ("assembly", "scaled.cir3d", assembly),
    ] {
        let entry = manifest
            .documents
            .iter_mut()
            .find(|row| row.id == id)
            .unwrap();
        entry.path = ProjectPath::new(path).unwrap();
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
}

fn workload(circuits: usize, mode: Option<&str>) {
    let scratch = tempfile::tempdir().unwrap();
    let live = scratch.path().join("working");
    fs::create_dir(&live).unwrap();
    let path = live.join("fixture.cirproj");
    let mut session = fixture::populate(&path);
    scale(&mut session, circuits);
    let context = || {
        session
            .read_projection_context(&["assembly"], BUDGET)
            .unwrap()
    };
    let forward = |selected: &cirnet_project_manager::ProjectionContext| {
        let rows: Vec<_> = selected
            .resource_revisions()
            .map(|(id, revision)| ProjectionResource {
                id,
                revision,
                document: selected.document(id).map(|row| row.bytes.as_slice()),
            })
            .collect();
        project(ProjectionInput {
            circuit_id: "phase-one",
            manifest: selected.manifest(),
            manifest_revision: selected.read_context().manifest_revision(),
            schematic: "schematic",
            assembly: Some("assembly"),
            resources: &rows,
            limits: selected.limits(),
        })
        .unwrap()
        .graph
    };
    let selected = context();
    let graph = forward(&selected);
    let bytes = graph.to_bytes().unwrap();
    if mode == Some("--serialize") {
        assert_eq!(serde_json::to_vec(&graph).unwrap(), bytes);
        println!(
            "workload,circuits={circuits},exchange_bytes={},exchange_sha256={}",
            bytes.len(),
            Digest::of(&bytes).as_str(),
        );
        timed("serialize", |_| graph.to_bytes().unwrap());
        timed("validate_graph", |_| graph.validate().unwrap());
        timed("encode_json", |_| serde_json::to_vec(&graph).unwrap());
        return;
    }
    let (entry, authored) = selected
        .engineering_documents()
        .find(|(entry, _)| entry.id == "schematic")
        .unwrap();
    let plan = |bytes: &[u8]| {
        plan_schematic_import(
            bytes,
            entry,
            &authored.bytes,
            &ImportBindings::default(),
            selected.limits(),
        )
        .unwrap()
        .bytes
    };
    let native_bytes: usize = selected
        .engineering_documents()
        .map(|(_, doc)| doc.bytes.len())
        .sum();
    println!(
        "workload,circuits={circuits},native_bytes={native_bytes},exchange_bytes={},exchange_sha256={}",
        bytes.len(),
        Digest::of(&bytes).as_str(),
    );
    assert_eq!(plan(&bytes), authored.bytes);
    if mode == Some("--validate") {
        let project = Project::open(&path, *session.limits()).unwrap();
        timed("engineering_full", |_| {
            project.validate_engineering_full().unwrap()
        });
        timed("engineering_warm", |_| {
            project.validate_engineering().unwrap()
        });
        timed("graph_and_closure", |_| {
            session
                .manifest()
                .resource_graph(session.limits())
                .unwrap()
                .dependency_closure("assembly")
                .unwrap()
        });
        timed("serialize", |_| graph.to_bytes().unwrap());
        return;
    }
    timed("cold_open_and_context", |_| {
        let opened = ProjectSession::open(&path, *session.limits()).unwrap();
        black_box(
            opened
                .read_projection_context(&["assembly"], BUDGET)
                .unwrap(),
        );
    });
    timed("read_set", |_| {
        session
            .read_set(&["assembly", "schematic", "library", "geometry"])
            .unwrap()
    });
    timed("projection_context", |_| context());
    timed("forward", |_| forward(&selected));
    timed("serialize", |_| graph.to_bytes().unwrap());
    timed("reverse", |_| plan(&bytes));
    timed("end_to_end", |_| {
        plan(&forward(&context()).to_bytes().unwrap())
    });
    if mode == Some("--pipeline") {
        return;
    }
    timed("export", |sample| {
        session
            .export_package(
                scratch.path().join(format!("export-{sample}.cirpkg")),
                Compression::Stored,
            )
            .unwrap()
    });
    let archive = scratch.path().join("snapshot.cirpkg");
    let snapshot = session.capture_snapshot(&archive).unwrap();
    let archive_bytes = fs::read(&archive).unwrap();
    println!("package_bytes,{}", archive_bytes.len());
    timed("verify_package", |_| {
        ProjectSession::verify_package(Cursor::new(&archive_bytes), *session.limits()).unwrap()
    });
    timed("restore", |sample| {
        snapshot
            .snapshot
            .restore(
                scratch.path().join(format!("restore-{sample}")),
                scratch.path(),
            )
            .unwrap()
    });
}

fn main() {
    let mode = std::env::args().nth(1);
    assert!(
        matches!(
            mode.as_deref(),
            None | Some("--validate" | "--serialize" | "--pipeline")
        ),
        "expected --validate, --serialize or --pipeline"
    );
    let contracts = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let legacy = br#"{"schema_version":"1.0","circuit_id":"historical","modules":[{"id":"up","type":"SYSTEM"},{"id":"down","type":"SYSTEM"}],"connections":[{"source":"up.io","destination":"down.passive"}]}"#;
    println!("stage,median_ms,p95_ms,operations_per_second");
    if mode.is_none() {
        timed("cold_schema_and_legacy", |_| {
            migrate_legacy(&Registry::load(&contracts).unwrap(), legacy).unwrap()
        });
        let registry = Registry::load(&contracts).unwrap();
        timed("warm_legacy_and_serialize", |_| {
            migrate_legacy(&registry, legacy)
                .unwrap()
                .graph
                .to_bytes()
                .unwrap()
        });
    }
    for circuits in [1, 100, 1_000] {
        workload(circuits, mode.as_deref());
    }
}
