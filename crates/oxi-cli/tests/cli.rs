use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};

// Runs the compiled `oxi` binary, optionally feeding it stdin. The data directory is always
// redirected so tests never write logs into the real user directory.
fn oxi_in(data_dir: &Path, envs: &[(&str, &str)], args: &[&str], stdin: Option<&str>) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_oxi"))
        .args(args)
        .env("OXI_DATA_DIR", data_dir)
        .env_remove("OXI_LOG")
        .envs(envs.iter().copied())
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

fn oxi(args: &[&str], stdin: Option<&str>) -> Output {
    let data_dir = tempfile::tempdir().unwrap();
    oxi_in(data_dir.path(), &[], args, stdin)
}

// Concatenates every log file written under the data directory
fn read_logs(data_dir: &Path) -> String {
    let Ok(entries) = std::fs::read_dir(data_dir.join("logs")) else {
        return String::new();
    };
    entries
        .map(|entry| std::fs::read_to_string(entry.unwrap().path()).unwrap())
        .collect()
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

#[test]
fn oxi_log_writes_debug_logs_to_the_data_directory() {
    let data_dir = tempfile::tempdir().unwrap();
    let out = oxi_in(
        data_dir.path(),
        &[("OXI_LOG", "debug")],
        &["run", "hi"],
        None,
    );

    assert!(out.status.success());
    // Logs go to a file, so the output a script parses stays clean
    assert_eq!(String::from_utf8_lossy(&out.stdout), "hi\n");
    assert!(out.stderr.is_empty());
    assert!(read_logs(data_dir.path()).contains("starting oxi"));
}

#[test]
fn verbose_flag_enables_debug_logs() {
    let data_dir = tempfile::tempdir().unwrap();
    oxi_in(data_dir.path(), &[], &["--verbose", "run", "hi"], None);
    assert!(read_logs(data_dir.path()).contains("starting oxi"));
}

#[test]
fn default_level_skips_debug_lines() {
    let data_dir = tempfile::tempdir().unwrap();
    oxi_in(data_dir.path(), &[], &["run", "hi"], None);
    assert!(!read_logs(data_dir.path()).contains("starting oxi"));
}
