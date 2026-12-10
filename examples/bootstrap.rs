//! Configure a fresh repository created from this template.
use clap::Parser;
use std::{
    collections::BTreeMap,
    env, fs,
    io::{self, IsTerminal, Write},
    path::{Path, PathBuf},
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

const HASH_FILE: &str = "scripts/template-hashes.txt";
const FILES: &[&str] = &[
    "Cargo.toml",
    "Cargo.lock",
    "src/lib.rs",
    "src/main.rs",
    "tests/cli.rs",
    "README.md",
    "installation.md",
    "LICENSE",
    "Makefile",
    "development.md",
    "examples/bootstrap.rs",
    "examples/template_test.rs",
    ".github/workflows/template.yml",
];
const DELETE: &[&str] = &[
    "examples/bootstrap.rs",
    "examples/template_test.rs",
    HASH_FILE,
    ".github/workflows/template.yml",
];

#[derive(Parser)]
struct Args {
    #[arg(long)]
    name: Option<String>,
    #[arg(long)]
    owner: Option<String>,
    #[arg(long)]
    author: Option<String>,
    #[arg(long)]
    email: Option<String>,
    #[arg(long)]
    description: Option<String>,
    /// Refresh fingerprints after intentional changes to the template.
    #[arg(long)]
    refresh_hashes: bool,
}

fn normalized(path: &str) -> Result<String, String> {
    fs::read_to_string(path)
        .map(|s| s.replace("\r\n", "\n"))
        .map_err(|e| format!("{path}: {e}"))
}

// Stable FNV-1a fingerprints detect unintended template edits, not malicious changes.
fn fingerprint(content: &str) -> u64 {
    content.bytes().fold(0xcbf29ce484222325u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
    })
}

fn prompt(value: Option<String>, name: &str) -> Result<String, String> {
    if let Some(value) = value {
        return Ok(value);
    }
    if !io::stdin().is_terminal() {
        return Err(format!("--{name} is required in non-interactive mode"));
    }
    print!("{name}: ");
    io::stdout().flush().map_err(|e| e.to_string())?;
    let mut result = String::new();
    io::stdin()
        .read_line(&mut result)
        .map_err(|e| e.to_string())?;
    Ok(result.trim().to_owned())
}

fn toml_string(s: &str) -> String {
    let mut output = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            c if c.is_control() => output.push_str(&format!("\\u{:04X}", c as u32)),
            c => output.push(c),
        }
    }
    output.push('"');
    output
}

fn valid_name(name: &str) -> bool {
    let reserved = [
        "as",
        "break",
        "const",
        "continue",
        "crate",
        "else",
        "enum",
        "extern",
        "false",
        "fn",
        "for",
        "if",
        "impl",
        "in",
        "let",
        "loop",
        "match",
        "mod",
        "move",
        "mut",
        "pub",
        "ref",
        "return",
        "self",
        "static",
        "struct",
        "super",
        "trait",
        "true",
        "type",
        "unsafe",
        "use",
        "where",
        "while",
        "async",
        "await",
        "dyn",
        "abstract",
        "become",
        "box",
        "do",
        "final",
        "macro",
        "override",
        "priv",
        "typeof",
        "unsized",
        "virtual",
        "yield",
        "try",
        "gen",
        "std",
        "core",
        "alloc",
        "proc_macro",
        "clap",
        "con",
        "prn",
        "aux",
        "nul",
    ];
    let normalized = name.replace('-', "_");
    let bytes = name.as_bytes();
    let windows_device = (name.starts_with("com") || name.starts_with("lpt"))
        && name.len() == 4
        && matches!(bytes[3], b'1'..=b'9');
    !bytes.is_empty()
        && bytes.len() <= 64
        && bytes[0].is_ascii_lowercase()
        && bytes
            .iter()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'-')
        && !name.ends_with('-')
        && !name.contains("--")
        && !reserved.contains(&normalized.as_str())
        && !windows_device
}

fn year() -> Result<u64, String> {
    let mut days = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_secs()
        / 86400;
    let mut year = 1970;
    loop {
        let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
        let length = if leap { 366 } else { 365 };
        if days < length {
            return Ok(year);
        }
        days -= length;
        year += 1;
    }
}

fn replace(content: &mut String, old: &str, new: &str, path: &str) -> Result<(), String> {
    if !content.contains(old) {
        return Err(format!("missing expected marker in {path}: {old}"));
    }
    *content = content.replace(old, new);
    Ok(())
}

fn run() -> Result<(), String> {
    let args = Args::parse();
    if args.refresh_hashes {
        let mut output = String::new();
        for path in FILES {
            output.push_str(&format!(
                "{:016x} {path}\n",
                fingerprint(&normalized(path)?)
            ));
        }
        fs::write(HASH_FILE, output).map_err(|e| e.to_string())?;
        println!("Updated template fingerprints. Run make template-test.");
        return Ok(());
    }
    let name = prompt(args.name, "name")?;
    let owner = prompt(args.owner, "owner")?;
    let author = prompt(args.author, "author")?;
    let email = prompt(args.email, "email")?;
    let description = prompt(args.description, "description")?;
    if !valid_name(&name) {
        return Err("invalid, reserved, or conflicting project name".into());
    }
    if owner.is_empty()
        || owner.len() > 39
        || owner.starts_with('-')
        || owner.ends_with('-')
        || !owner
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-')
    {
        return Err("invalid GitHub owner".into());
    }
    if [&author, &email, &description]
        .iter()
        .any(|s| s.trim().is_empty() || s.chars().any(char::is_control))
        || email.matches('@').count() != 1
        || email.starts_with('@')
        || email.ends_with('@')
        || email.chars().any(char::is_whitespace)
        || email.contains(['<', '>'])
    {
        return Err("author, email and description must be nonempty single-line values; email must be valid".into());
    }
    let recorded = normalized(HASH_FILE)?;
    let mut expected = BTreeMap::new();
    for line in recorded.lines() {
        let (hash, path) = line.split_once(' ').ok_or("invalid fingerprint file")?;
        if expected.insert(path, hash).is_some() {
            return Err("duplicate fingerprint".into());
        }
    }
    if expected.len() != FILES.len() {
        return Err("unexpected fingerprint file".into());
    }
    for path in FILES {
        let actual = format!("{:016x}", fingerprint(&normalized(path)?));
        if expected.get(path).copied() != Some(actual.as_str()) {
            return Err(format!(
                "{path} is missing or changed; restore the template before bootstrap"
            ));
        }
    }
    let mut updates = BTreeMap::new();
    for path in [
        "Cargo.toml",
        "Cargo.lock",
        "src/lib.rs",
        "src/main.rs",
        "tests/cli.rs",
        "README.md",
        "installation.md",
        "LICENSE",
        "Makefile",
        "development.md",
    ] {
        updates.insert(path, normalized(path)?);
    }
    let cargo = updates.get_mut("Cargo.toml").unwrap();
    replace(
        cargo,
        "\"simple-modern-rust\"",
        &toml_string(&name),
        "Cargo.toml",
    )?;
    replace(
        cargo,
        "\"Template Author <author@example.com>\"",
        &toml_string(&format!("{author} <{email}>")),
        "Cargo.toml",
    )?;
    replace(
        cargo,
        "\"A small Rust command-line application\"",
        &toml_string(&description),
        "Cargo.toml",
    )?;
    replace(
        cargo,
        "https://github.com/template-owner/simple-modern-rust",
        &format!("https://github.com/{owner}/{name}"),
        "Cargo.toml",
    )?;
    replace(
        updates.get_mut("Cargo.lock").unwrap(),
        "name = \"simple-modern-rust\"",
        &format!("name = {}", toml_string(&name)),
        "Cargo.lock",
    )?;
    for path in ["src/lib.rs", "src/main.rs"] {
        replace(
            updates.get_mut(path).unwrap(),
            "simple_modern_rust",
            &name.replace('-', "_"),
            path,
        )?;
    }
    for path in ["tests/cli.rs", "README.md", "installation.md"] {
        replace(
            updates.get_mut(path).unwrap(),
            "simple-modern-rust",
            &name,
            path,
        )?;
    }
    let readme = updates.get_mut("README.md").unwrap();
    replace(
        readme,
        "A small Rust command-line application.",
        &description,
        "README.md",
    )?;
    let marker = "\n## Create a project from this template\n";
    let index = readme.find(marker).ok_or("missing README setup marker")?;
    readme.truncate(index);
    readme.push('\n');
    replace(
        updates.get_mut("LICENSE").unwrap(),
        "Copyright (c) 2026 Template Author",
        &format!("Copyright (c) {} {author}", year()?),
        "LICENSE",
    )?;
    replace(
        updates.get_mut("Makefile").unwrap(),
        "template-test:\n\tcargo run --locked --example template_test\n\n",
        "",
        "Makefile",
    )?;
    replace(
        updates.get_mut("development.md").unwrap(),
        " The template maintainer can use `make template-test` to exercise bootstrap.",
        "",
        "development.md",
    )?;

    // Stage metadata in an isolated directory and verify it before touching the checkout.
    let stage = env::temp_dir().join(format!(
        "rust-bootstrap-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| e.to_string())?
            .as_nanos()
    ));
    fs::create_dir(&stage).map_err(|e| e.to_string())?;
    let validation = (|| -> Result<(), String> {
        fs::create_dir(stage.join("src")).map_err(|e| e.to_string())?;
        fs::write(stage.join("src/main.rs"), "fn main() {}\n").map_err(|e| e.to_string())?;
        for path in ["Cargo.toml", "Cargo.lock"] {
            fs::write(stage.join(path), &updates[path]).map_err(|e| e.to_string())?;
        }
        let status = Command::new("cargo")
            .args([
                "metadata",
                "--locked",
                "--offline",
                "--no-deps",
                "--format-version",
                "1",
            ])
            .current_dir(&stage)
            .stdout(std::process::Stdio::null())
            .status()
            .map_err(|e| e.to_string())?;
        if !status.success() {
            return Err("Cargo rejected generated metadata".into());
        }
        Ok(())
    })();
    let _ = fs::remove_dir_all(&stage);
    validation?;
    let mut originals = BTreeMap::<&str, Vec<u8>>::new();
    for path in updates.keys().copied().chain(DELETE.iter().copied()) {
        originals.insert(path, fs::read(path).map_err(|e| format!("{path}: {e}"))?);
    }
    let mut temporary = Vec::<PathBuf>::new();
    for path in updates.keys() {
        let tmp = PathBuf::from(format!("{path}.bootstrap-tmp"));
        if tmp.exists() {
            return Err(format!("temporary file already exists: {}", tmp.display()));
        }
    }
    let applied = (|| -> Result<(), String> {
        for (path, content) in &updates {
            let tmp = PathBuf::from(format!("{path}.bootstrap-tmp"));
            temporary.push(tmp.clone());
            fs::write(&tmp, content).map_err(|e| e.to_string())?;
            fs::rename(&tmp, path).map_err(|e| e.to_string())?;
        }
        for path in DELETE {
            fs::remove_file(path).map_err(|e| e.to_string())?;
        }
        Ok(())
    })();
    if let Err(error) = applied {
        let mut restore_errors = Vec::new();
        for (path, content) in originals {
            if let Err(e) = fs::write(path, content) {
                restore_errors.push(format!("{path}: {e}"));
            }
        }
        for path in temporary {
            if Path::new(&path).exists() {
                let _ = fs::remove_file(path);
            }
        }
        return Err(format!(
            "{error}; rollback errors: {}",
            restore_errors.join(", ")
        ));
    }
    println!(
        "Project configured. Review changes, check crate-name availability, and enable CI or publishing when ready."
    );
    Ok(())
}
fn main() {
    if let Err(e) = run() {
        eprintln!("bootstrap: {e}");
        std::process::exit(1);
    }
}
