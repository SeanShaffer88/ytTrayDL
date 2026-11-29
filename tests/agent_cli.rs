use serde_json::{json, Value};
use std::{
    fs, io,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicU64, Ordering},
    time::SystemTime,
};

static NEXT_FIXTURE: AtomicU64 = AtomicU64::new(0);
const RESERVATION_ATTEMPTS: usize = 32;

fn reserve_root(parent: &Path, stamp: u128, next: &AtomicU64) -> io::Result<PathBuf> {
    for _ in 0..RESERVATION_ATTEMPTS {
        let ordinal = next.fetch_add(1, Ordering::Relaxed);
        let root = parent.join(format!(
            "yttraydl-cli-{}-{stamp}-{ordinal}",
            std::process::id()
        ));
        match fs::create_dir(&root) {
            Ok(()) => return Ok(root),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "could not reserve a fresh CLI fixture directory after 32 collisions",
    ))
}

fn copy_tool(destination: &Path) {
    let source = Path::new(env!("CARGO_BIN_EXE_process_fixture"));
    fs::copy(source, destination).unwrap_or_else(|error| {
        panic!(
            "copy tool fixture {} -> {} failed: {error}",
            source.display(),
            destination.display()
        )
    });
}

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let stamp = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = reserve_root(&std::env::temp_dir(), stamp, &NEXT_FIXTURE).unwrap();
        // Cleanup is armed only after exclusive ownership, including setup errors.
        let fixture = Self(root);
        fs::create_dir(fixture.0.join("ytTrayDL")).unwrap();
        // Cargo can supply a repository-relative test-binary path. The app
        // runs from a private directory, so place its tool fixture there too.
        let ytdlp = fixture
            .0
            .join(format!("yt-dlp{}", std::env::consts::EXE_SUFFIX));
        copy_tool(&ytdlp);
        let settings = json!({
            "ytdlp_path": ytdlp,
            "extra_args": "--exec unsupported",
            "cookies_from_browser": "unsupported",
        });
        fs::write(fixture.settings_path(), settings.to_string()).unwrap();
        fixture
    }

    fn settings_path(&self) -> PathBuf {
        self.0.join("ytTrayDL").join("settings.json")
    }

    fn command(&self, args: &[&str], code: i32) -> Value {
        let output = Command::new(env!("CARGO_BIN_EXE_yttraydl-cli"))
            .args(args)
            .env("APPDATA", &self.0)
            .current_dir(&self.0)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(code), "{output:?}");
        assert!(output.stderr.is_empty(), "{output:?}");
        serde_json::from_slice(&output.stdout).unwrap()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn local_ai_can_plan_inspect_and_download_without_tray_or_network() {
    let fixture = Fixture::new();
    let url = "https://example.test/media?a=1&b=2";
    let original = fs::read(fixture.settings_path()).unwrap();
    let plan = fixture.command(
        &["plan", url, "--preset", "p720", "--output", "Media Folder"],
        0,
    );
    assert_eq!(plan["result"]["url"], url);
    assert_eq!(plan["result"]["preset"], "p720");
    assert_eq!(plan["result"]["playlist"], false);
    assert_eq!(
        plan["result"]["output"],
        fixture.0.join("Media Folder").to_str().unwrap()
    );
    assert!(!fixture.0.join("Media Folder").exists());
    let metadata = fixture.command(&["inspect", url], 0);
    assert_eq!(metadata["result"]["title"], "Offline fixture");
    let download = fixture.command(&["download", url, "--output", "Media Folder"], 0);
    assert_eq!(
        download["result"]["files"],
        json!(["Media café.mp4", "Last.mp4"])
    );
    assert_eq!(
        fixture.command(&["inspect", "https://example.test/fail"], 4)["exitCode"],
        4
    );
    assert_eq!(fs::read_dir(fixture.0.join("ytTrayDL")).unwrap().count(), 1);
    assert_eq!(fs::read(fixture.settings_path()).unwrap(), original);
}

#[test]
fn reports_invalid_arguments_and_keeps_invalid_settings_untouched() {
    let fixture = Fixture::new();
    assert_eq!(
        fixture.command(&["plan", "file:///private"], 2)["ok"],
        false
    );
    assert_eq!(
        fixture.command(
            &["plan", "https://example.test", "--output", "--playlist"],
            2
        )["ok"],
        false
    );
    fs::write(fixture.settings_path(), "invalid").unwrap();
    assert_eq!(
        fixture.command(&["plan", "https://example.test"], 2)["ok"],
        false
    );
    assert_eq!(
        fs::read_to_string(fixture.settings_path()).unwrap(),
        "invalid"
    );
    assert_eq!(fixture.command(&["--help"], 0)["ok"], true);
}

#[test]
fn local_media_plans_and_playlist_inspection_do_not_open_a_tool() {
    let fixture = Fixture::new();
    fs::write(fixture.0.join("clip.mp4"), "synthetic path fixture").unwrap();
    let plan = fixture.command(
        &[
            "convert",
            "clip.mp4",
            "result.webm",
            "--profile",
            "webm",
            "--start",
            "0.1",
            "--end",
            "1.2",
            "--dry-run",
        ],
        0,
    );
    assert!(plan["result"]["output"]
        .as_str()
        .unwrap()
        .ends_with("result.webm"));
    assert_eq!(plan["result"]["dryRun"], true);
    assert!(!fixture.0.join("result.webm").exists());
    let bad = fixture.command(
        &[
            "convert",
            "clip.mp4",
            "result.mp4",
            "--start",
            "1",
            "--end",
            "0.5",
            "--dry-run",
        ],
        2,
    );
    assert_eq!(bad["ok"], false);
    fs::write(
        fixture.0.join("media.m3u"),
        "#EXTM3U\nclip.mp4\nhttps://example.invalid/media.mp4\n",
    )
    .unwrap();
    let list = fixture.command(&["playlist", "media.m3u"], 0);
    assert_eq!(list["result"]["files"].as_array().unwrap().len(), 1);
    assert_eq!(list["result"]["skipped"], 1);
    assert!(!fixture.0.join("result.webm").exists());
}

#[test]
fn playback_uses_an_owned_local_file_process_and_validates_volume() {
    let fixture = Fixture::new();
    let ffmpeg = fixture
        .0
        .join(format!("ffmpeg{}", std::env::consts::EXE_SUFFIX));
    let ffplay = fixture
        .0
        .join(format!("ffplay{}", std::env::consts::EXE_SUFFIX));
    copy_tool(&ffmpeg);
    copy_tool(&ffplay);
    fs::write(
        fixture.settings_path(),
        json!({ "ffmpeg_path": ffmpeg }).to_string(),
    )
    .unwrap();
    fs::write(fixture.0.join("clip.mp4"), "local path fixture").unwrap();
    assert_eq!(
        fixture.command(&["play", "clip.mp4", "--volume", "101"], 2)["ok"],
        false
    );
    assert_eq!(
        fixture.command(&["play", "clip.mp4", "--volume", "40"], 0)["result"]["completed"],
        true
    );
}

#[test]
fn simultaneous_fixed_clock_reservations_never_share_or_overwrite_a_root() {
    use std::{
        collections::HashSet,
        sync::{Arc, Barrier},
    };
    let parent = Fixture(reserve_root(&std::env::temp_dir(), 17, &NEXT_FIXTURE).unwrap());
    let foreign = parent
        .0
        .join(format!("yttraydl-cli-{}-23-0", std::process::id()));
    fs::create_dir(&foreign).unwrap();
    fs::write(foreign.join("sentinel"), b"preexisting directory").unwrap();
    let next = Arc::new(AtomicU64::new(0));
    let ready = Arc::new(Barrier::new(16));
    let roots = std::thread::scope(|scope| {
        let handles = (0..16)
            .map(|owner| {
                let next = Arc::clone(&next);
                let ready = Arc::clone(&ready);
                let base = &parent.0;
                scope.spawn(move || {
                    ready.wait();
                    let fixture = Fixture(reserve_root(base, 23, &next).unwrap());
                    fs::write(fixture.0.join("owner"), owner.to_string()).unwrap();
                    fixture
                })
            })
            .collect::<Vec<_>>();
        handles
            .into_iter()
            .map(|handle| handle.join().unwrap())
            .collect::<Vec<_>>()
    });
    assert_eq!(
        roots
            .iter()
            .map(|root| &root.0)
            .collect::<HashSet<_>>()
            .len(),
        16
    );
    for (owner, root) in roots.iter().enumerate() {
        assert_eq!(
            fs::read_to_string(root.0.join("owner")).unwrap(),
            owner.to_string()
        );
    }
    drop(roots);
    assert_eq!(
        fs::read(foreign.join("sentinel")).unwrap(),
        b"preexisting directory"
    );
    assert_eq!(fs::read_dir(&parent.0).unwrap().count(), 1);
}

#[test]
fn reservation_collisions_are_bounded_and_preserve_every_existing_directory() {
    let parent = Fixture(reserve_root(&std::env::temp_dir(), 31, &NEXT_FIXTURE).unwrap());
    for ordinal in 0..RESERVATION_ATTEMPTS {
        let root = parent
            .0
            .join(format!("yttraydl-cli-{}-37-{ordinal}", std::process::id()));
        fs::create_dir(&root).unwrap();
        fs::write(root.join("sentinel"), ordinal.to_string()).unwrap();
    }
    let next = AtomicU64::new(0);
    let error = reserve_root(&parent.0, 37, &next).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
    assert_eq!(next.load(Ordering::Relaxed), RESERVATION_ATTEMPTS as u64);
    for ordinal in 0..RESERVATION_ATTEMPTS {
        let root = parent
            .0
            .join(format!("yttraydl-cli-{}-37-{ordinal}", std::process::id()));
        assert_eq!(
            fs::read_to_string(root.join("sentinel")).unwrap(),
            ordinal.to_string()
        );
    }
}

#[test]
fn reservation_errors_other_than_collision_fail_immediately() {
    let parent = Fixture(reserve_root(&std::env::temp_dir(), 41, &NEXT_FIXTURE).unwrap());
    let next = AtomicU64::new(0);
    let missing = parent.0.join("missing parent");
    let error = reserve_root(&missing, 43, &next).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::NotFound);
    assert_eq!(next.load(Ordering::Relaxed), 1);
    assert!(!missing.exists());
}
