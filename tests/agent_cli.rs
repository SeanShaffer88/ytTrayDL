use serde_json::{json, Value};
use std::{fs, path::PathBuf, process::Command, time::SystemTime};

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "yttraydl-cli-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(root.join("ytTrayDL")).unwrap();
        let fixture = Self(root);
        // Cargo can supply a repository-relative test-binary path. The app
        // runs from a private directory, so place its tool fixture there too.
        let ytdlp = fixture
            .0
            .join(format!("yt-dlp{}", std::env::consts::EXE_SUFFIX));
        fs::copy(env!("CARGO_BIN_EXE_process_fixture"), &ytdlp).unwrap();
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
    fs::copy(env!("CARGO_BIN_EXE_process_fixture"), &ffmpeg).unwrap();
    fs::copy(env!("CARGO_BIN_EXE_process_fixture"), &ffplay).unwrap();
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
