use std::io::Write;
use std::process::{Command, Output, Stdio};

// Runs the compiled `oxi` binary, optionally feeding it stdin
fn oxi(args: &[&str], stdin: Option<&str>) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_oxi"))
        .args(args)
        .stdin(if stdin.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();

    if let Some(input) = stdin {
        child
            .stdin
            .take()
            .unwrap()
            .write_all(input.as_bytes())
            .unwrap();
    }
    child.wait_with_output().unwrap()
}

#[test]
fn help_lists_the_subcommands() {
    let out = oxi(&["--help"], None);
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success());
    assert!(text.contains("run") && text.contains("chat"));
}

#[test]
fn version_flag_prints_the_version() {
    let out = oxi(&["--version"], None);
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).starts_with("oxi "));
}

#[test]
fn run_reads_the_prompt_from_stdin() {
    let out = oxi(&["run"], Some("hello\n"));
    assert!(out.status.success());
    assert_eq!(String::from_utf8_lossy(&out.stdout), "hello\n");
}

#[test]
fn run_fails_when_there_is_no_prompt() {
    let out = oxi(&["run"], None);
    assert!(!out.status.success());
}

#[test]
fn cwd_must_exist() {
    let out = oxi(&["--cwd", "/definitely/not/a/dir", "run", "hi"], None);
    assert!(!out.status.success());
}
