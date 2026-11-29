use cirnet_project_manager::{
    EngineeringProject,
    format::{Limits, Manifest},
    tree::ProjectTree,
};

#[unsafe(no_mangle)]
pub extern "C" fn validate_and_project() -> u32 {
    let limits = Limits::default();
    let manifest = Manifest::new("portable", "WASM", vec!["electronics".into()]);
    let project = EngineeringProject::new(&manifest, &limits).unwrap();
    let tree = ProjectTree::new(&project);
    assert_eq!(project.manifest().project_id, "portable");
    assert!(tree.node(&project, &tree.root()).is_some());
    42
}
