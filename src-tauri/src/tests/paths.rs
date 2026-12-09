use super::*;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("waymark-paths-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn an_old_data_folder_is_moved_to_the_new_identifier_with_its_contents() {
    let root = scratch("move");
    let (old, new) = (root.join("com.old.app"), root.join("com.new.app"));
    fs::create_dir_all(old.join("core/sing-box/1.12.0")).unwrap();
    fs::write(old.join("data.json"), br#"{"profiles":[]}"#).unwrap();
    fs::write(old.join("core/sing-box/1.12.0/sing-box"), b"bin").unwrap();

    assert!(adopt_legacy_dir(&new, std::slice::from_ref(&old)).unwrap());

    assert_eq!(fs::read(new.join("data.json")).unwrap(), br#"{"profiles":[]}"#);
    assert!(new.join("core/sing-box/1.12.0/sing-box").is_file());
    assert!(!old.exists());
    let _ = fs::remove_dir_all(root);
}

#[test]
fn nothing_is_overwritten_when_the_new_folder_already_has_data() {
    let root = scratch("keep");
    let (old, new) = (root.join("old"), root.join("new"));
    fs::create_dir_all(&old).unwrap();
    fs::write(old.join("data.json"), b"old").unwrap();
    fs::create_dir_all(&new).unwrap();
    fs::write(new.join("data.json"), b"new").unwrap();

    assert!(!adopt_legacy_dir(&new, std::slice::from_ref(&old)).unwrap());
    assert_eq!(fs::read(new.join("data.json")).unwrap(), b"new");
    assert!(old.join("data.json").is_file(), "the old copy is left alone");
    let _ = fs::remove_dir_all(root);
}

#[test]
fn an_empty_new_folder_does_not_block_the_move_and_a_missing_old_one_is_fine() {
    let root = scratch("empty");
    let (old, new) = (root.join("old"), root.join("new"));
    assert!(!adopt_legacy_dir(&new, std::slice::from_ref(&old)).unwrap(), "no old folder");

    fs::create_dir_all(&old).unwrap();
    fs::write(old.join("data.json"), b"x").unwrap();
    fs::create_dir_all(&new).unwrap();
    assert!(adopt_legacy_dir(&new, std::slice::from_ref(&old)).unwrap());
    assert!(new.join("data.json").is_file());
    let _ = fs::remove_dir_all(root);
}

#[test]
fn when_several_old_folders_exist_the_first_listed_wins() {
    let root = scratch("order");
    let (newer, older, new) = (root.join("newer"), root.join("older"), root.join("new"));
    for (dir, text) in [(&newer, "newer"), (&older, "older")] {
        fs::create_dir_all(dir).unwrap();
        fs::write(dir.join("data.json"), text).unwrap();
    }
    assert!(adopt_legacy_dir(&new, &[newer.clone(), older.clone()]).unwrap());
    assert_eq!(fs::read(new.join("data.json")).unwrap(), b"newer");
    assert!(older.exists(), "the other old folder is left untouched");
    let _ = fs::remove_dir_all(root);
}

#[test]
fn the_last_runs_sing_box_log_is_kept_when_the_next_run_starts() {
    let dir = scratch("prevlog");
    let paths = AppPaths::new(dir.clone()).unwrap();
    fs::write(paths.log_file(), b"FATAL last words").unwrap();

    paths.reset_runtime_files().unwrap();

    assert_eq!(fs::read(dir.join("sing-box.log.prev")).unwrap(), b"FATAL last words");
    assert_eq!(fs::read(paths.log_file()).unwrap(), b"");
    let _ = fs::remove_dir_all(dir);
}

#[test]
#[cfg(unix)]
fn the_data_folder_and_the_log_are_owner_only() {
    use std::os::unix::fs::PermissionsExt;
    let root = scratch("private");
    let dir = root.join("data");
    let paths = AppPaths::new(dir.clone()).unwrap();
    assert_eq!(fs::metadata(&dir).unwrap().permissions().mode() & 0o777, 0o700);
    paths.reset_runtime_files().unwrap();
    assert_eq!(fs::metadata(paths.log_file()).unwrap().permissions().mode() & 0o777, 0o600);
    let _ = fs::remove_dir_all(root);
}
