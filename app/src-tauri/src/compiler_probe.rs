use serde_json::Value;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

const MANIFEST: &str = include_str!("../Cargo.toml");
const LOCK: &[u8] = include_bytes!("../Cargo.lock");

fn project_manifest(manifest: &str) -> Result<String, String> {
    fn split<'a>(input: &'a str, header: &str) -> Result<(&'a str, &'a str), String> {
        input
            .split_once(header)
            .ok_or_else(|| format!("missing or out-of-order manifest section {}", header.trim()))
    }

    // Cargo resolves all dependencies into the copied lockfile, including
    // those behind an impossible target condition. Only build what probes use.
    let manifest = manifest.replace("\r\n", "\n");
    let (package, rest) = split(&manifest, "\n[lib]\n")?;
    let (build, rest) = split(rest, "\n[dependencies]\n")?;
    let (_, build) = split(build, "\n[build-dependencies]")?;
    let (dependencies, platform) = split(rest, "\n[target.")?;
    let (_, dev) = split(platform, "\n[dev-dependencies]")?;
    let (platform, _) = split(platform, "\n[profile.release]\n")?;
    let active = ["rusqlite", "serde", "sha2", "uuid"];
    let mut found = [false; 4];
    let mut selected = String::new();
    let mut inactive = String::new();
    for line in dependencies
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
    {
        let (name, value) = line
            .split_once('=')
            .ok_or_else(|| format!("expected one dependency assignment per line: {line}"))?;
        let name = name.trim();
        let value = value.trim();
        if name.is_empty() || !(value.starts_with('"') || value.starts_with('{')) {
            return Err(format!(
                "expected a version or inline dependency table: {line}"
            ));
        }
        let destination =
            if let Some(index) = active.iter().position(|&dependency| dependency == name) {
                found[index] = true;
                &mut selected
            } else {
                &mut inactive
            };
        destination.push_str(line);
        destination.push('\n');
    }
    for (name, found) in active.into_iter().zip(found) {
        if !found {
            return Err(format!(
                "missing probe dependency `{name}` in [dependencies]"
            ));
        }
    }
    Ok(format!(
        "{package}\nbuild = false\nautobins = false\nautoexamples = false\nautotests = false\nautobenches = false\n\
         [lib]\nname = \"app_lib\"\npath = \"probe.rs\"\n\
         [dependencies]\n{selected}\n[target.'cfg(any())'.dependencies]\n{inactive}\n\
         [target.'cfg(any())'.build-dependencies]{build}\n[target.{platform}\n[dev-dependencies]{dev}\n"
    ))
}

pub(crate) struct CompilerProbe {
    root: PathBuf,
    target: PathBuf,
    test_cfg: bool,
    manifest: String,
}

impl CompilerProbe {
    pub(crate) fn new(root: &Path, test_cfg: bool) -> Self {
        let root = root.canonicalize().unwrap();
        let target = std::env::var_os("MNO_COMPILER_PROBE_CACHE").map_or_else(
            || root.join("target"),
            |path| PathBuf::from(path).join("probe-target"),
        );
        std::fs::create_dir_all(&target).unwrap();
        let target = target.canonicalize().unwrap();
        let executable = std::env::current_exe().unwrap().canonicalize().unwrap();
        assert!(
            !executable.starts_with(&target),
            "compiler probe cache contains the running test executable: {target:?}"
        );

        let manifest = project_manifest(MANIFEST).unwrap_or_else(|error| {
            panic!("cannot project Cargo.toml for compiler probes: {error}")
        });
        std::fs::write(root.join("Cargo.lock"), LOCK).unwrap();
        Self {
            root,
            target,
            test_cfg,
            manifest,
        }
    }

    pub(crate) fn compile(&self, fixture: &str, probe: &str) -> Compilation {
        // A unique Cargo target identity prevents a shared build cache from
        // treating different snippets as fresh after rapid rewrites.
        let crate_name = format!("probe_{}", uuid::Uuid::new_v4().simple());
        let source = self.root.join(format!("{crate_name}.rs"));
        let manifest = self.manifest.replacen(
            "name = \"app_lib\"\npath = \"probe.rs\"",
            &format!("name = \"{crate_name}\"\npath = \"{crate_name}.rs\""),
            1,
        );
        std::fs::write(self.root.join("Cargo.toml"), manifest).unwrap();
        let text = format!("{fixture}\n{probe}");
        std::fs::write(&source, &text).unwrap();
        let mut cargo = Command::new(env!("CARGO"));
        cargo
            .current_dir(&self.root)
            .args(["check", "--locked", "--message-format=json"])
            .arg(if self.test_cfg { "--tests" } else { "--lib" })
            .arg("--target-dir")
            .arg(&self.target)
            .env("CARGO_BUILD_BUILD_DIR", &self.target)
            .env_remove("CARGO_MAKEFLAGS")
            .env_remove("MAKEFLAGS")
            .env_remove("MFLAGS");
        Compilation {
            output: cargo.output(),
            source,
            probe_start: fixture.len() + 1,
            probe: probe.into(),
        }
    }
}

pub(crate) struct Compilation {
    output: io::Result<std::process::Output>,
    source: PathBuf,
    probe_start: usize,
    probe: String,
}

impl Compilation {
    fn check(&self, expected: Option<(&str, &str)>) -> Result<(), String> {
        let output = self.output.as_ref().map_err(ToString::to_string)?;
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        let failure = || {
            format!(
                "unexpected Cargo result for {expected:?} in {:?} ({}):\n{stderr}\n{stdout}",
                self.probe, output.status
            )
        };
        let messages: Vec<Value> = stdout
            .lines()
            .map(serde_json::from_str)
            .collect::<Result<_, _>>()
            .map_err(|_| failure())?;
        let finished = messages
            .last()
            .filter(|message| message["reason"] == "build-finished");
        if expected.is_none() {
            return if output.status.success() && finished.is_some_and(|m| m["success"] == true) {
                Ok(())
            } else {
                Err(failure())
            };
        }
        if output.status.code() != Some(101) || !finished.is_some_and(|m| m["success"] == false) {
            return Err(failure());
        }
        let (expected, anchor) = expected.unwrap();
        let mut locations = self.probe.match_indices(anchor);
        let (start, _) = locations.next().expect("expected probe operation");
        assert!(
            !anchor.is_empty() && locations.next().is_none(),
            "empty or ambiguous probe operation: {anchor:?}"
        );
        let start = self.probe_start + start;
        let anchor = start..start + anchor.len();

        // Inherited rustc flags such as --remap-path-prefix can cause a false
        // failure if the diagnostic path no longer identifies this probe file.
        let root = self.source.parent().unwrap();
        let same_file = |path: &str, expected: &Path| {
            let path = root.join(path);
            path == expected || path.canonicalize().is_ok_and(|path| path == expected)
        };
        let manifest = root.join("Cargo.toml");
        let mut matched = false;
        for message in messages
            .iter()
            .filter(|m| m["reason"] == "compiler-message")
        {
            let diagnostic = &message["message"];
            if diagnostic["level"] != "error" {
                continue;
            }
            if !message["manifest_path"]
                .as_str()
                .is_some_and(|path| same_file(path, &manifest))
                || !message["target"]["src_path"]
                    .as_str()
                    .is_some_and(|path| same_file(path, &self.source))
            {
                return Err(failure());
            }
            let spans = diagnostic["spans"].as_array().ok_or_else(failure)?;
            let code = diagnostic["code"]["code"].as_str();
            let text = diagnostic["message"].as_str().unwrap_or_default();
            if code.is_none()
                && ((spans.is_empty() && text.starts_with("aborting due to "))
                    || text == "one or more lifetime errors were found in this item")
            {
                continue;
            }
            let overlaps_anchor = |span: &Value| {
                let Some(file) = span["file_name"].as_str() else {
                    return false;
                };
                let (Some(start), Some(end)) =
                    (span["byte_start"].as_u64(), span["byte_end"].as_u64())
                else {
                    return false;
                };
                let (start, end) = (start as usize, end as usize);
                same_file(file, &self.source)
                    && start >= self.probe_start
                    && end <= self.probe_start + self.probe.len()
                    && start < anchor.end
                    && end > anchor.start
            };
            let mut at_anchor = false;
            let mut related = false;
            for span in spans.iter().filter(|span| span["is_primary"] == true) {
                at_anchor |= overlaps_anchor(span);
                // A related error may point inside an expansion of panic!(),
                // but an expansion cannot supply the required primary span.
                let mut origin = span;
                while !origin.is_null() {
                    related |= overlaps_anchor(origin);
                    origin = &origin["expansion"]["span"];
                }
            }
            let diagnosis = if expected.starts_with('E') {
                code == Some(expected)
            } else {
                text.contains(expected)
            };
            if !related {
                return Err(failure());
            }
            matched |= at_anchor && diagnosis;
        }
        if matched { Ok(()) } else { Err(failure()) }
    }

    #[track_caller]
    pub(crate) fn assert_success(&self) {
        self.check(None).unwrap_or_else(|error| panic!("{error}"));
    }

    #[cfg(target_os = "macos")]
    #[track_caller]
    pub(crate) fn assert_named_error(&self, name: &str, expected: &str, operation: &str) {
        self.check(Some((expected, operation)))
            .unwrap_or_else(|error| panic!("{name}: {error}"));
    }

    #[track_caller]
    pub(crate) fn assert_error(&self, expected: &str, anchor: &str) {
        self.check(Some((expected, anchor)))
            .unwrap_or_else(|error| panic!("{error}"));
    }
}

#[test]
fn compiler_probe_validates_results_and_diagnostic_locations() {
    let dir = tempfile::tempdir().unwrap();
    let compiler = CompilerProbe::new(dir.path(), false);

    compiler.compile("", "fn valid() {}").assert_success();

    let negative = "fn forbidden() { 1_u8.missing_method(); }";
    let intended = "missing_method";
    let result = compiler.compile("", negative);
    result.assert_error("E0599", intended);
    assert!(result.check(None).is_err());
    assert!(result.check(Some(("E0599", "forbidden"))).is_err());
    // Alternate positive and negative snippets to catch stale case artifacts.
    compiler.compile("", "fn valid() {}").assert_success();
    compiler
        .compile("", negative)
        .assert_error("E0599", intended);

    let dependency = compiler.compile("", "use missing_dependency::Thing;");
    assert!(
        dependency
            .check(Some(("E0599", "missing_dependency")))
            .is_err()
    );

    let other_operation = compiler.compile(
        "",
        "fn forbidden() { 1_u8.count_ones(); 2_u16.missing_method(); }",
    );
    other_operation.assert_error("E0599", "2_u16.missing_method()");
    assert!(
        other_operation
            .check(Some(("E0599", "1_u8.count_ones()")))
            .is_err()
    );

    let broken_fixture = compiler.compile("fn fixture() { 1_u8.missing_method(); }", negative);
    assert!(broken_fixture.check(Some(("E0599", intended))).is_err());

    std::fs::write(dir.path().join("unrelated.rs"), negative).unwrap();
    let wrong_file = compiler.compile("mod unrelated;", negative);
    assert!(wrong_file.check(Some(("E0599", intended))).is_err());

    // Cargo fails before rustc can compile the intended negative case.
    std::fs::write(dir.path().join("Cargo.lock"), "[broken").unwrap();
    let cargo_failure = compiler.compile("", negative);
    assert!(cargo_failure.check(Some(("E0599", intended))).is_err());
}

#[test]
fn compiler_probe_manifest_projection_checks_its_input() {
    let projected = project_manifest(MANIFEST).unwrap();
    let lf = MANIFEST.replace("\r\n", "\n");
    let crlf = lf.replace('\n', "\r\n");
    assert_eq!(project_manifest(&lf).unwrap(), projected);
    assert_eq!(project_manifest(&crlf).unwrap(), projected);
    assert!(projected.contains("build = false\nautobins = false"));
    assert!(projected.contains("[target.'cfg(any())'.build-dependencies]"));
    assert!(
        project_manifest(&MANIFEST.replace("[lib]", "[example]"))
            .unwrap_err()
            .contains("[lib]")
    );
    assert!(
        project_manifest(&MANIFEST.replace("sha2 =", "other ="))
            .unwrap_err()
            .contains("`sha2`")
    );
    assert!(
        project_manifest(&MANIFEST.replace("sha2 =", "sha2\n="))
            .unwrap_err()
            .contains("one dependency assignment")
    );
}
