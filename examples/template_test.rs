//! Exercise bootstrap and a generated project in a disposable directory.
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{Command, Output},
    time::{SystemTime, UNIX_EPOCH},
};

struct Temp(PathBuf);
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn copy_tree(src: &Path, dst: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        if [".git", "target", "__pycache__"]
            .iter()
            .any(|x| entry.file_name() == *x)
        {
            continue;
        }
        let dest = dst.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_tree(&entry.path(), &dest)?;
        } else if entry.file_type()?.is_file() {
            fs::copy(entry.path(), dest)?;
        }
    }
    Ok(())
}
fn run(dir: &Path, program: &str, args: &[&str], success: bool) -> Output {
    let out = Command::new(program)
        .args(args)
        .current_dir(dir)
        .output()
        .expect("execute command");
    assert_eq!(
        out.status.success(),
        success,
        "{program} {args:?}\n{}\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    out
}
fn bootstrap(dir: &Path, name: &str, success: bool) {
    run(
        dir,
        "cargo",
        &[
            "run",
            "--locked",
            "--example",
            "bootstrap",
            "--",
            "--name",
            name,
            "--owner",
            "example-owner",
            "--author",
            "Ada \"A\" Lovelace",
            "--email",
            "ada@example.org",
            "--description",
            "A \"quoted\" greeting",
        ],
        success,
    );
}
fn main() {
    let root = env::current_dir().expect("current directory");
    let dir = Temp(env::temp_dir().join(format!(
            "template-test-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        )));
    let project = dir.0.join("project");
    copy_tree(&root, &project).expect("copy template");
    let main = project.join("src/main.rs");
    let original = fs::read(&main).unwrap();
    for name in [
        "../bad",
        "std",
        "core",
        "clap",
        "con",
        "com1",
        &"a".repeat(65),
    ] {
        bootstrap(&project, name, false);
        assert_eq!(fs::read(&main).unwrap(), original);
    }
    let temp = project.join("Cargo.toml.bootstrap-tmp");
    fs::write(&temp, "existing user data").unwrap();
    bootstrap(&project, "hello-world", false);
    assert_eq!(fs::read_to_string(&temp).unwrap(), "existing user data");
    fs::remove_file(temp).unwrap();
    fs::write(&main, "modified").unwrap();
    bootstrap(&project, "hello-world", false);
    assert_eq!(fs::read(&main).unwrap(), b"modified");
    fs::write(&main, original).unwrap();
    let manifest = project.join("Cargo.toml");
    let content = fs::read_to_string(&manifest).unwrap();
    fs::write(&manifest, content.replace('\n', "\r\n")).unwrap();
    bootstrap(&project, "hello-world", true);
    assert!(!project.join("examples/bootstrap.rs").exists());
    assert!(!project.join("examples/template_test.rs").exists());
    assert!(!project.join(".github/workflows/template.yml").exists());
    assert!(fs::read_to_string(&main).unwrap().contains("hello_world"));
    assert!(
        fs::read_to_string(manifest)
            .unwrap()
            .contains("A \\\"quoted\\\" greeting")
    );
    run(&project, "make", &["check"], true);
    run(&project, "make", &["build"], true);
    let package = run(
        &project,
        "cargo",
        &["package", "--list", "--locked", "--allow-dirty"],
        true,
    );
    let listing = String::from_utf8(package.stdout).unwrap();
    assert!(listing.contains("src/main.rs") && listing.contains("Cargo.lock"));
    let output = run(&project, "cargo", &["run", "--locked", "--", "Ada"], true);
    assert_eq!(
        String::from_utf8(output.stdout).unwrap().trim(),
        "Hello, Ada!"
    );
    println!("Generated project and failure paths passed.");
}
