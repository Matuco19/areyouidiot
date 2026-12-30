mod common;

use std::fs;
use std::process::Stdio;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_TEMP: AtomicUsize = AtomicUsize::new(0);

#[test]
fn builtin_modules_can_be_imported_with_an_alias() {
    common::assert_stdout(
        "import:os as operating_system\nprint(type(operating_system), operating_system.name != null, len(operating_system.sep))\n",
        "module true 1\n",
    );
}

#[test]
fn local_modules_resolve_relative_to_the_importing_script() {
    let id = NEXT_TEMP.fetch_add(1, Ordering::Relaxed);
    let directory = std::env::temp_dir().join(format!("ayi-tests-{}-{id}", std::process::id()));
    fs::create_dir_all(&directory).expect("temporary test directory should be created");
    let module = directory.join("mathkit.ayi");
    let script = directory.join("main.ayi");
    fs::write(&module, "fn:twice(value)[ return value * 2 ]\n")
        .expect("module fixture should be written");
    fs::write(&script, "import:local.mathkit as m\nprint(m.twice(5))\n")
        .expect("script fixture should be written");

    let output = common::command()
        .arg(&script)
        .stdin(Stdio::null())
        .output()
        .expect("language executable should start");

    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "10\n");
    fs::remove_dir_all(directory).expect("temporary test directory should be removed");
}
