use std::collections::BTreeSet;

fn capture_manifest() -> Vec<&'static str> {
    let script = include_str!("../../../scripts/capture_ui.ps1");
    let manifest_line = script
        .lines()
        .find(|line| line.contains("[string[]]$Scenes"))
        .expect("capture script declares its scene manifest");
    manifest_line.split('"').skip(1).step_by(2).collect()
}

#[test]
fn capture_script_manifest_is_unique_and_every_scene_has_an_explicit_builder() {
    let source = concat!(
        include_str!("../../../src/game/capture_scenes_campaign.rs"),
        include_str!("../../../src/game/capture_scenes_tactical.rs")
    );
    let scenes = capture_manifest();
    assert!(scenes.len() > 1, "capture manifest lists its scenes");
    assert_eq!(
        scenes.iter().copied().collect::<BTreeSet<_>>().len(),
        scenes.len(),
        "capture manifest contains duplicate scene names"
    );
    for scene in scenes {
        assert!(
            source.contains(&format!("\"{scene}\" =>"))
                || source.contains(&format!("\"{scene}\" |")),
            "capture scene '{scene}' falls through to the tactical default"
        );
    }
}

#[test]
fn acceptance_documents_only_name_scenes_the_harness_captures() {
    let matrix = include_str!("../../../docs/verification/UI_GRAPHICS_ACCEPTANCE_MATRIX.md");
    let documented = matrix
        .lines()
        .filter_map(|line| {
            let marker = "`ui_";
            let start = line.find(marker)? + marker.len();
            let end = line[start..].find(".png`")? + start;
            Some(&line[start..end])
        })
        .collect::<BTreeSet<_>>();
    let manifest = capture_manifest().into_iter().collect::<BTreeSet<_>>();
    let stale = documented.difference(&manifest).collect::<Vec<_>>();
    assert!(
        stale.is_empty(),
        "capture matrix names unknown scenes: {stale:?}"
    );

    let inventory = include_str!("../../../docs/verification/FINAL_CAPTURE_INVENTORY.md");
    let inventoried = inventory
        .lines()
        .filter_map(|line| {
            let marker = "| `ui_";
            let start = line.find(marker)? + marker.len();
            let end = line[start..].find(".png`")? + start;
            Some(&line[start..end])
        })
        .collect::<BTreeSet<_>>();
    let stale = inventoried.difference(&manifest).collect::<Vec<_>>();
    assert!(
        stale.is_empty(),
        "capture inventory names unknown scenes: {stale:?}"
    );
}
