use std::io::Write;
use std::process::{Command, Stdio};

#[test]
fn filters_urls_by_regex_pattern() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_urlmatch"))
        .arg(r"github\.com")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn urlmatch");

    {
        let stdin = child.stdin.as_mut().expect("stdin");
        writeln!(stdin, "https://github.com/user/repo").unwrap();
        writeln!(stdin, "https://gitlab.com/user/repo").unwrap();
        writeln!(stdin, "https://example.com/page").unwrap();
    }

    let output = child.wait_with_output().expect("wait");
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let stdout = String::from_utf8_lossy(&output.stdout);
    let lines: Vec<&str> = stdout.lines().filter(|l| !l.is_empty()).collect();
    assert_eq!(lines.len(), 1, "expected one matching line, got: {stdout:?}");
    assert!(lines[0].contains("github.com"));
}
