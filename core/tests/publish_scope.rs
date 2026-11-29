mod support;

use formportal_core::{CoreError, Portal};
use support::*;

fn refused_before_sign_in(portal: &Portal, file: &std::path::Path) -> String {
    match portal.publish(file) {
        Err(CoreError::Invalid(text)) => text,
        other => panic!("{} was not refused: {other:?}", file.display()),
    }
}

#[test]
fn only_files_inside_a_files_folder_can_be_published() {
    let dir = Scratch::new("publish-scope");
    let root = dir.path().join("root");
    let portal = Portal::new(&root);
    let projects = dir.path().join("projects");
    std::fs::create_dir_all(projects.join(".hidden")).unwrap();
    std::fs::create_dir_all(dir.path().join("elsewhere")).unwrap();
    let outside = dir.path().join("elsewhere/notes.txt");
    std::fs::write(&outside, "kept here").unwrap();
    let hidden = projects.join(".hidden/key.txt");
    std::fs::write(&hidden, "kept here").unwrap();
    let climbing = projects.join("../elsewhere/notes.txt");
    #[cfg(unix)]
    let linked = projects.join("linked.txt");
    #[cfg(unix)]
    std::os::unix::fs::symlink(&outside, &linked).unwrap();

    for file in [&outside, &hidden, &climbing] {
        assert!(refused_before_sign_in(&portal, file).contains("is not in one of your folders in Files"), "{}", file.display());
    }
    portal.add_folder(&projects, true, false).unwrap();
    #[cfg_attr(not(unix), allow(unused_mut))]
    let mut after = vec![&outside, &hidden, &climbing];
    #[cfg(unix)]
    after.push(&linked);
    for file in after {
        assert!(refused_before_sign_in(&portal, file).contains("is not in one of your folders in Files"), "{}", file.display());
    }
    assert!(!root.join("shares.json").exists());
}
