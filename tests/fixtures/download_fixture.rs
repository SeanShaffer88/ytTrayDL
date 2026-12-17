//! Native yt-dlp-shaped fixture, explicitly compiled by manager regressions.
use std::{io::Write, time::Duration};
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|a| a == "writer") {
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&args[1])
            .unwrap();
        loop {
            file.write_all(b"tick\n").unwrap();
            file.flush().unwrap();
            std::thread::sleep(Duration::from_millis(5));
        }
    }
    let mode = args.last().unwrap();
    if mode == "fixture-fail" {
        eprintln!("ERROR: synthetic fixture failure");
        std::process::exit(3);
    } else if let Some(error) = match mode.as_str() {
        "fixture-unsupported" => Some("ERROR: Unsupported URL: https://example.invalid/test"),
        "fixture-no-ffmpeg" => Some("ERROR: Postprocessing: ffmpeg not found"),
        "fixture-merge-fail" => Some("ERROR: Postprocessing: Error merging formats"),
        "fixture-access" => Some("ERROR: Sign in to confirm you're not a bot"),
        _ => None,
    } {
        if mode == "fixture-merge-fail" {
            println!("[download] Destination: synthetic.audio.m4a");
            println!("[Merger] Merging formats into \"synthetic.mp4\"");
        }
        eprintln!("{error}");
        std::process::exit(3);
    } else if mode == "fixture-argv" {
        assert_eq!(args.iter().filter(|arg| *arg == "--").count(), 1);
        assert_eq!(args[args.len() - 2], "--");
        assert!(args.iter().any(|arg| arg == "--no-playlist"));
        println!("yttraydl:final:fixture.mp4");
    } else if mode == "probe-hang" {
        loop {
            std::thread::sleep(Duration::from_secs(1));
        }
    } else if mode == "probe-healthy" {
        println!(
            "{{\"id\":\"healthy\",\"url\":\"https://example.test/healthy\",\"title\":\"healthy\"}}"
        );
    } else if let Some(path) = mode.strip_prefix("tree:") {
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["writer", path])
            .spawn()
            .unwrap();
        while !std::path::Path::new(path).exists() {
            std::thread::sleep(Duration::from_millis(2));
        }
        println!("READY");
        std::io::stdout().flush().unwrap();
        let _ = child.wait();
    } else {
        println!("[download] Destination: video.f137.mp4");
        println!("[download] Destination: video.f140.m4a");
        println!("[Merger] Merging formats into \"video.mp4\"");
        if mode == "extract" {
            println!("[ExtractAudio] Destination: video.mp3");
        }
        // Force a split line, then a final marker without a trailing newline.
        print!("yttraydl:fi");
        std::io::stdout().flush().unwrap();
        print!(
            "nal:{}",
            if mode == "extract" {
                "video.mp3"
            } else {
                "video.mp4"
            }
        );
        std::io::stdout().flush().unwrap();
    }
}
