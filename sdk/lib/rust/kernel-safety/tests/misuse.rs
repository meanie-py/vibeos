//! Build and link a positive control before checking each compiler rejection.
use std::{fs, process::Command};

#[test]
fn scoped_view_requires_unsafe_and_cannot_be_mutated_or_saved() {
    let dir = std::env::temp_dir().join(format!("kernel-safety-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let rustc = || {
        let mut cmd = Command::new(std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into()));
        cmd.current_dir(&dir).args([
            "--edition=2021",
            "--emit=link",
            "--error-format=short",
            "--color=never",
        ]);
        cmd
    };
    let lib = rustc()
        .args(["--crate-name=kernel_safety", "--crate-type=rlib"])
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/src/lib.rs"))
        .output()
        .unwrap();
    assert!(
        lib.status.success(),
        "{}",
        String::from_utf8_lossy(&lib.stderr)
    );
    for (body, error) in [
        ("assert_eq!(unsafe { p.with_units(|s| s[0]) }, Ok(9));", None),
        ("let _ = p.with_units(|s| s.len());", Some("E0133")),
        ("let _ = unsafe { p.with_units(|s| s[0] = 0) };", Some("E0594")),
        ("let mut saved = None; unsafe { p.with_units(|s| saved = Some(s)) }.unwrap(); drop(saved);", Some("E0521")),
        // An identity closure produces an uncoded lifetime diagnostic. A named
        // function ties the output to the input and tests the same escape
        // against the callback's independent result type.
        ("fn view(s: &[u16]) -> &[u16] { s } let _ = unsafe { p.with_units(view) };", Some("E0308")),
    ] {
        fs::write(dir.join("client.rs"), format!(r#"
            fn main() {{
                let data = [9u16];
                let p = kernel_safety::UnicodeParts {{ buffer: data.as_ptr(), length: 2, maximum_length: 2 }};
                {body}
            }}"#)).unwrap();
        let build = rustc().args(["--extern", "kernel_safety=libkernel_safety.rlib", "client.rs"]).output().unwrap();
        let diagnostic = String::from_utf8_lossy(&build.stderr);
        if let Some(code) = error {
            assert!(
                !build.status.success() && diagnostic.contains(&format!("error[{code}]")),
                "expected {code} for {body}: {diagnostic}"
            );
        } else {
            assert!(build.status.success(), "{diagnostic}");
            assert!(Command::new(dir.join(format!("client{}", std::env::consts::EXE_SUFFIX))).status().unwrap().success());
        }
    }
    fs::remove_dir_all(dir).unwrap();
}
