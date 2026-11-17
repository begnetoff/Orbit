use orbit_core::{
    actions::{self, Outcome, Params, Platform},
    config::{Config, History},
    context::{Context, Kind},
    geometry::Radial,
    io::{self, Cancellation},
    scripts::CommandSpec,
    workflow::{Step, Workflow},
};
use std::{fs, path::PathBuf};
struct NoPlatform;
impl Platform for NoPlatform {
    fn execute(&self, id: &str, _: &Context, _: &Params) -> anyhow::Result<Outcome> {
        anyhow::bail!("Unsupported: {id}")
    }
}
fn run(id: &str, c: &Context, p: &Params) -> anyhow::Result<Outcome> {
    actions::execute(id, c, p, &Cancellation::default(), false, &NoPlatform)
}
#[test]
fn registry_unique_and_unknown_fails() {
    let r = actions::registry();
    let ids: std::collections::HashSet<_> = r.iter().map(|a| a.id).collect();
    assert_eq!(ids.len(), r.len());
    assert!(r.len() > 50);
    assert!(run("nope", &Context::default(), &Params::new()).is_err());
}
#[test]
fn safe_unicode_duplicate_collision_and_hash() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("Привет world.txt");
    fs::write(&p, b"abc").unwrap();
    let c = Context {
        files: vec![p.clone()],
        ..Default::default()
    };
    let a = run("file.duplicate", &c, &Params::new()).unwrap();
    let b = run("file.duplicate", &c, &Params::new()).unwrap();
    assert_ne!(a.outputs, b.outputs);
    assert_eq!(fs::read(p).unwrap(), b"abc");
    assert_eq!(
        run("file.sha256", &c, &Params::new())
            .unwrap()
            .clipboard
            .unwrap(),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}
#[test]
fn atomic_output_never_overwrites_and_cleans_failure() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("out");
    fs::write(&p, "original").unwrap();
    assert!(io::atomic_output(&p, &Default::default(), |_| Ok(())).is_err());
    assert_eq!(fs::read_to_string(&p).unwrap(), "original");
    let q = d.path().join("fail");
    assert!(io::atomic_output(&q, &Default::default(), |_| anyhow::bail!("bad codec")).is_err());
    assert!(!q.exists());
    assert_eq!(fs::read_dir(d.path()).unwrap().count(), 1);
}
#[test]
fn cancellation_stops_before_output() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("a");
    fs::write(&p, "a").unwrap();
    let cancel = Cancellation::default();
    cancel.cancel();
    assert!(io::copy(&p, &d.path().join("b"), &cancel).is_err());
    assert!(!d.path().join("b").exists());
}
#[test]
fn context_detects_images_text_and_missing_files() {
    assert_eq!(
        orbit_core::context::kind(&PathBuf::from("a.PNG")),
        Kind::Image
    );
    assert_eq!(
        orbit_core::context::kind(&PathBuf::from("a.json")),
        Kind::Text
    );
    assert!(
        Context {
            files: vec![PathBuf::from("/unlikely/missing")],
            ..Default::default()
        }
        .require_files()
        .is_err()
    );
}
#[test]
fn config_roundtrip_migration_import_and_history() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("settings.json");
    let mut c = Config::default();
    c.commands.insert(
        "unsafe".into(),
        CommandSpec {
            trusted: true,
            ..Default::default()
        },
    );
    c.save(&p).unwrap();
    assert_eq!(Config::load(&p).unwrap(), c);
    assert!(!Config::import(&p).unwrap().commands["unsafe"].trusted);
    let mut json = serde_json::to_value(&c).unwrap();
    json["schema"] = 0.into();
    fs::write(&p, serde_json::to_vec(&json).unwrap()).unwrap();
    assert_eq!(Config::load(&p).unwrap().schema, 1);
    assert!(p.with_extension("v0.backup.json").exists());
    let mut history = History::default();
    history.record(&c);
    c.profiles[0].sectors[0].label = "Edited".into();
    history.undo(&mut c);
    assert_eq!(c.profiles[0].sectors[0].label, "Explorer");
    history.redo(&mut c);
    assert_eq!(c.profiles[0].sectors[0].label, "Edited");
    assert!(c.switch(200).is_err());
    c.switch(1).unwrap();
    assert_eq!(c.active, 1);
}
#[test]
fn config_validation_rejects_bad_values_and_future_schema() {
    let mut c = Config {
        schema: 999,
        ..Default::default()
    };
    assert!(c.validate().is_err());
    c.schema = 1;
    c.radial = Radial {
        outer: f32::NAN,
        ..Default::default()
    };
    assert!(c.validate().is_err());
}
#[test]
fn confirmation_required_and_batch_partial_failure() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("a.txt");
    fs::write(&p, "a").unwrap();
    let c = Context {
        files: vec![p.clone(), d.path().to_path_buf()],
        ..Default::default()
    };
    assert!(run("file.delete", &c, &Params::new()).is_err());
    assert!(p.exists());
    let r = run("file.duplicate", &c, &Params::new()).unwrap();
    assert_eq!(r.outputs.len(), 1);
    assert_eq!(r.failures.len(), 1);
}
#[test]
fn real_image_conversion_resize_and_source_preserved() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("image.png");
    image::RgbImage::from_pixel(32, 16, image::Rgb([32, 64, 128]))
        .save(&p)
        .unwrap();
    let original = fs::read(&p).unwrap();
    let c = Context {
        files: vec![p.clone()],
        ..Default::default()
    };
    for id in [
        "image.webp",
        "image.jpeg",
        "image.bmp",
        "image.gray",
        "image.rotate",
    ] {
        let r = run(id, &c, &Params::new()).unwrap();
        assert!(r.failures.is_empty(), "{:?}", r.failures);
        image::open(&r.outputs[0]).unwrap();
    }
    let r = run(
        "image.resize",
        &c,
        &[("width".into(), "8".into()), ("height".into(), "8".into())].into(),
    )
    .unwrap();
    assert_eq!(image::image_dimensions(&r.outputs[0]).unwrap(), (8, 4));
    assert_eq!(fs::read(p).unwrap(), original);
}
#[test]
fn text_conversions_are_real_and_errors_reported() {
    assert_eq!(actions::transform("text.upper", "Grüße").unwrap(), "GRÜSSE");
    assert!(actions::transform("text.json", "broken").is_err());
    let j = actions::transform("text.csv-json", "name,value\nA,3\n").unwrap();
    let c = actions::transform("text.json-csv", &j).unwrap();
    assert!(c.contains("name,value"));
    assert!(
        actions::transform("text.markdown-html", "# Title")
            .unwrap()
            .contains("<h1>Title</h1>")
    );
    let b = actions::transform("text.base64", "Привет").unwrap();
    assert_eq!(actions::transform("text.unbase64", &b).unwrap(), "Привет");
}
#[test]
fn zip_roundtrip_and_traversal_rejected() {
    use std::io::Write;
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("a.txt");
    fs::write(&p, "hello").unwrap();
    let c = Context {
        files: vec![p],
        ..Default::default()
    };
    let r = run("file.zip", &c, &Params::new()).unwrap();
    let out = run(
        "file.unzip",
        &Context {
            files: r.outputs,
            ..Default::default()
        },
        &Params::new(),
    )
    .unwrap();
    assert_eq!(
        fs::read_to_string(out.outputs[0].join("a.txt")).unwrap(),
        "hello"
    );
    let bad = d.path().join("bad.zip");
    let mut zip = zip::ZipWriter::new(fs::File::create(&bad).unwrap());
    zip.start_file("../escape", zip::write::SimpleFileOptions::default())
        .unwrap();
    zip.write_all(b"bad").unwrap();
    zip.finish().unwrap();
    let r = run(
        "file.unzip",
        &Context {
            files: vec![bad],
            ..Default::default()
        },
        &Params::new(),
    )
    .unwrap();
    assert_eq!(r.failures.len(), 1);
    assert!(!d.path().join("escape").exists());
}
#[test]
fn workflow_chains_outputs_and_stops_on_failure() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("a.txt");
    fs::write(&p, "hello").unwrap();
    let w = Workflow {
        steps: vec![
            Step {
                action: "file.duplicate".into(),
                params: Params::new(),
                continue_on_error: false,
                use_outputs: true,
                only_if_files_exist: true,
            },
            Step {
                action: "text.upper".into(),
                params: Params::new(),
                continue_on_error: false,
                use_outputs: true,
                only_if_files_exist: false,
            },
        ],
    };
    let mut progress = vec![];
    let r = w
        .execute(
            &Config::default(),
            &Context {
                files: vec![p],
                ..Default::default()
            },
            &Default::default(),
            false,
            &NoPlatform,
            |i, _| progress.push(i),
        )
        .unwrap();
    assert!(r.failures.is_empty());
    assert_eq!(
        fs::read_to_string(r.outputs.last().unwrap()).unwrap(),
        "HELLO"
    );
    assert_eq!(progress, vec![0, 1, 2]);
    let mut bad = w;
    bad.steps[0].action = "workflow:self".into();
    assert!(bad.validate().is_err());
}
#[test]
fn argument_expansion_preserves_boundaries_and_requires_trust() {
    let c = Context {
        files: vec![PathBuf::from("a b;$(no).txt"), PathBuf::from("quote\".txt")],
        text: "secret".into(),
    };
    let s = CommandSpec {
        args: vec![
            "{files}".into(),
            "--input={file}".into(),
            "{clipboard}".into(),
        ],
        ..Default::default()
    };
    let a = s.expand(&c).unwrap();
    assert_eq!(a.len(), 4);
    assert_eq!(a[0], "a b;$(no).txt");
    assert_eq!(a[2], "--input=a b;$(no).txt");
    assert!(s.execute(&c, &Default::default(), true).is_err());
}
#[test]
fn fuzzy_search_and_password() {
    assert!(actions::fuzzy_score("ft", "File Tools").is_some());
    assert!(actions::fuzzy_score("xyz", "File Tools").is_none());
    let a = actions::transform("text.password", "").unwrap();
    let b = actions::transform("text.password", "").unwrap();
    assert_eq!(a.len(), 24);
    assert_ne!(a, b);
}
#[test]
fn rename_collision_preserves_both_files() {
    let d = tempfile::tempdir().unwrap();
    let a = d.path().join("a");
    let b = d.path().join("b");
    fs::write(&a, "A").unwrap();
    fs::write(&b, "B").unwrap();
    let r = actions::execute(
        "file.rename",
        &Context {
            files: vec![a.clone()],
            ..Default::default()
        },
        &[("name".into(), "b".into())].into(),
        &Default::default(),
        true,
        &NoPlatform,
    );
    assert!(r.is_err());
    assert_eq!(fs::read_to_string(a).unwrap(), "A");
    assert_eq!(fs::read_to_string(b).unwrap(), "B");
}
#[cfg(unix)]
#[test]
fn trusted_command_runs_literal_arguments_and_timeout_terminates() {
    let spec = CommandSpec {
        program: "/usr/bin/printf".into(),
        args: vec!["%s".into(), "a b;$(should-not-run)".into()],
        trusted: true,
        ..Default::default()
    };
    assert_eq!(
        spec.execute(&Context::default(), &Default::default(), true)
            .unwrap(),
        "a b;$(should-not-run)"
    );
    let timeout = CommandSpec {
        program: "/bin/sleep".into(),
        args: vec!["5".into()],
        timeout_secs: 1,
        trusted: true,
        ..Default::default()
    };
    let start = std::time::Instant::now();
    assert!(
        timeout
            .execute(&Context::default(), &Default::default(), true)
            .is_err()
    );
    assert!(start.elapsed() < std::time::Duration::from_secs(3));
}
#[test]
fn text_file_conversion_preserves_source_and_workflow_partial_errors_are_visible() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("data.json");
    fs::write(&p, "{\"a\":1}").unwrap();
    let c = Context {
        files: vec![p.clone()],
        ..Default::default()
    };
    let result = run("text.json", &c, &Params::new()).unwrap();
    assert!(
        fs::read_to_string(&result.outputs[0])
            .unwrap()
            .contains("\n")
    );
    assert_eq!(fs::read_to_string(&p).unwrap(), "{\"a\":1}");
    let w = Workflow {
        steps: vec![
            Step {
                action: "image.png".into(),
                params: Params::new(),
                continue_on_error: false,
                use_outputs: false,
                only_if_files_exist: false,
            },
            Step {
                action: "file.delete".into(),
                params: Params::new(),
                continue_on_error: false,
                use_outputs: false,
                only_if_files_exist: false,
            },
        ],
    };
    let out = w
        .execute(
            &Config::default(),
            &c,
            &Default::default(),
            true,
            &NoPlatform,
            |_, _| {},
        )
        .unwrap();
    assert_eq!(out.failures.len(), 1);
    assert!(p.exists());
    assert!(out.message.contains("Stopped"));
}
