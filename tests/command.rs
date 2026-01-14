use std::process::Command;

fn run(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_maze-press"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn booklet_matches_the_print_sample() {
    let output = run(&["14", "16", "999", "--frontier", "--book", "4"]);
    assert!(output.status.success());
    assert_eq!(output.stdout, include_bytes!("../examples/club-night.html"));
}
#[test]
fn compare_methods() {
    for (flag, row) in [
        (None, "103\t62\t9\t22\t25"),
        (Some("--frontier"), "35\t17\t18\t63\t19"),
    ] {
        let mut args = vec!["24", "9", "42", "--stats"];
        args.extend(flag);
        let output = run(&args);
        assert!(output.status.success());
        assert_eq!(
            String::from_utf8(output.stdout).unwrap().lines().last(),
            Some(row)
        );
    }
}
#[test]
fn invalid_options_never_write_partial_output() {
    for args in [
        &["14", "16", "999", "--solve", "--book", "4"][..],
        &["14", "16", "999", "--book"],
        &["14", "16", "999", "--book", "0"],
        &["2", "2", "4", "--book", "10"],
        &["14", "-1", "12"],
        &["14", "16", "999", "--frontier", "--frontier"],
    ] {
        let out = run(args);
        assert_eq!(out.status.code(), Some(2));
        assert!(out.stdout.is_empty());
    }
}
