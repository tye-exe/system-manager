use crate::{Config, command_builder::Executer, flake_check, options::ToSwitch, switch};
use camino::Utf8Path;

#[test]
fn system_switch() {
    let mut output = Vec::new();

    switch(
        &Config {
            identity: "test_identity".into(),
            nix_path: Utf8Path::new("/path/to/flake.nix").into(),
        },
        &[ToSwitch::System { offline: false }],
        true,
        Executer::new(true, &mut output),
    )
    .expect("Unable to run test commands.");

    let binding = String::from_utf8(output).expect("Output contained non-utf8 chars.");
    let mut outputs = binding.split_terminator('\n');

    assert_eq!(
        outputs.next().unwrap(),
        "echo 'Sudo perms required for system rebuild.'"
    );
    assert_eq!(
        outputs.next().unwrap(),
        "sudo echo 'Sudo perms given for system rebuild.'"
    );
    assert_eq!(
        outputs.next().unwrap(),
        "nix flake update --flake /path/to/flake.nix"
    );
    assert_eq!(
        outputs.next().unwrap(),
        "sudo nixos-rebuild --option experimental-features 'nix-command flakes pipe-operators' switch --flake /path/to/flake.nix#test_identity"
    );

    assert!(outputs.next().is_none());
}

#[test]
fn system_switch_no_update() {
    let mut output = Vec::new();

    switch(
        &Config {
            identity: "test_identity".into(),
            nix_path: Utf8Path::new("/path/to/flake.nix").into(),
        },
        &[ToSwitch::System { offline: false }],
        false,
        Executer::new(true, &mut output),
    )
    .expect("Unable to run test commands.");

    let binding = String::from_utf8(output).expect("Output contained non-utf8 chars.");
    let mut outputs = binding.split_terminator('\n');

    assert_eq!(
        outputs.next().unwrap(),
        "echo 'Sudo perms required for system rebuild.'"
    );
    assert_eq!(
        outputs.next().unwrap(),
        "sudo echo 'Sudo perms given for system rebuild.'"
    );
    assert_eq!(
        outputs.next().unwrap(),
        "sudo nixos-rebuild --option experimental-features 'nix-command flakes pipe-operators' switch --flake /path/to/flake.nix#test_identity"
    );

    assert!(outputs.next().is_none());
}

#[test]
fn home_switch() {
    let mut output = Vec::new();

    switch(
        &Config {
            identity: "test_identity".into(),
            nix_path: Utf8Path::new("/path/to/flake.nix").into(),
        },
        &[ToSwitch::Home],
        true,
        Executer::new(true, &mut output),
    )
    .expect("Unable to run test commands.");

    let binding = String::from_utf8(output).expect("Output contained non-utf8 chars.");
    let mut outputs = binding.split_terminator('\n');

    assert_eq!(
        outputs.next().unwrap(),
        "nix flake update --flake /path/to/flake.nix"
    );
    assert_eq!(
        outputs.next().unwrap(),
        "home-manager switch --flake /path/to/flake.nix#test_identity"
    );

    assert!(outputs.next().is_none());
}

#[test]
fn home_switch_no_update() {
    let mut output = Vec::new();

    switch(
        &Config {
            identity: "test_identity".into(),
            nix_path: Utf8Path::new("/path/to/flake.nix").into(),
        },
        &[ToSwitch::Home],
        false,
        Executer::new(true, &mut output),
    )
    .expect("Unable to run test commands.");

    let binding = String::from_utf8(output).expect("Output contained non-utf8 chars.");
    let mut outputs = binding.split_terminator('\n');

    assert_eq!(
        outputs.next().unwrap(),
        "home-manager switch --flake /path/to/flake.nix#test_identity"
    );

    assert!(outputs.next().is_none());
}

#[test]
fn check_non_undefined() {
    let temp_dir = tempfile::tempdir().expect("Unable to get temporary directory");
    let path = temp_dir.path();

    let mut path_buf = path.to_path_buf();
    path_buf.push("hardware-confs");
    std::fs::create_dir(&path_buf).expect("Unable to create 'hardware-confs' dir");

    path_buf.push("test.nix");
    std::fs::write(&path_buf, "file").expect("Able to write fake hardware-confs");

    let mut output = Vec::new();

    flake_check(
        Executer::new(true, &mut output),
        Config {
            identity: "test".into(),
            nix_path: Utf8Path::from_path(path).unwrap().into(),
        },
    )
    .expect("Error running nix check");

    let binding = String::from_utf8(output).expect("Output contained non-utf8 chars.");
    let mut outputs = binding.split_terminator('\n');

    assert_eq!(
        outputs.next().unwrap(),
        format!(
            "cd {} && git add hardware-confs/undefined.nix",
            path.display()
        )
    );

    assert_eq!(
        outputs.next().unwrap(),
        format!("cd {} && nix flake check --keep-going", path.display())
    );

    assert_eq!(
        outputs.next().unwrap(),
        format!(
            "cd {} && git add hardware-confs/undefined.nix",
            path.display()
        )
    );

    assert!(outputs.next().is_none(), "No extra outputs");

    let mut path_buf = path.to_path_buf();
    path_buf.push("hardware-confs");
    path_buf.push("undefined.nix");
    let exists = std::fs::exists(path_buf).expect("Able to check file exists");
    assert!(!exists, "undefined.nix wasn't deleted");
}

#[test]
fn check_with_undefined() {
    let temp_dir = tempfile::tempdir().expect("Unable to get temporary directory");
    let path = temp_dir.path();

    std::fs::create_dir(path.join("hardware-confs"))
        .expect("Unable to create 'hardware-confs' dir");

    std::fs::write(path.join("hardware-confs/undefined.nix"), "file")
        .expect("Unable to write undefined hardware-conf");

    let mut output = Vec::new();

    flake_check(
        Executer::new(true, &mut output),
        Config {
            identity: "undefined".into(),
            nix_path: Utf8Path::from_path(path).unwrap().into(),
        },
    )
    .expect("Error running nix check");

    let binding = String::from_utf8(output).expect("Output contained non-utf8 chars.");
    let mut outputs = binding.split_terminator('\n');

    assert_eq!(
        outputs.next().unwrap(),
        format!("cd {} && nix flake check --keep-going", path.display())
    );

    assert!(outputs.next().is_none(), "No extra outputs");

    let exists = std::fs::exists(path.join("hardware-confs/undefined.nix"))
        .expect("Able to check file exists");
    assert!(exists, "undefined.nix was deleted");
}
