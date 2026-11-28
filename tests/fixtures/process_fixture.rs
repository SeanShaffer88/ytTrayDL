//! Controlled regression fixture. Release packaging must not ship it.
use std::{
    io::{self, Write},
    time::Duration,
};
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        // Shell-free fake ffprobe/ffmpeg for trim fallback tests. The fake
        // copy writes a partial then fails; the re-encoder writes a new file.
        Some("-v") => {
            println!("{{\"streams\":[{{\"codec_type\":\"video\",\"codec_name\":\"h264\"}}]}}")
        }
        Some("-nostdin") => {
            use std::fs::OpenOptions;
            let path = args.last().unwrap();
            let mut file = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(path)
                .unwrap();
            if args.windows(2).any(|w| w == ["-c", "copy"]) {
                file.write_all(b"partial copy").unwrap();
                std::process::exit(7);
            }
            file.write_all(b"reencoded").unwrap();
        }
        Some("binary") => {
            for _ in 0..128 {
                io::stdout().write_all(&[0xa5; 8192]).unwrap();
            }
        }
        Some("hang") => loop {
            std::thread::sleep(Duration::from_secs(1));
        },
        Some("stdoutcap") => {
            for _ in 0..1000 {
                println!("bounded stdout");
            }
        }
        Some("stderrcap") => {
            for _ in 0..1000 {
                eprintln!("bounded stderr");
            }
        }
        #[cfg(unix)]
        Some("escapedpipe") => {
            use std::os::unix::process::CommandExt;
            let mut command = std::process::Command::new(std::env::current_exe().unwrap());
            command.arg("pipeholder").arg(&args[1]);
            unsafe {
                command.pre_exec(|| {
                    if libc::setsid() == -1 {
                        return Err(io::Error::last_os_error());
                    }
                    Ok(())
                });
            }
            let mut child = command.spawn().unwrap();
            while !std::path::Path::new(&args[1]).exists() {
                std::thread::sleep(Duration::from_millis(2));
            }
            println!("READY");
            io::stdout().flush().unwrap();
            // Remain alive until cancellation; the escaped child has a finite
            // lifetime and an explicit completion marker for test cleanup.
            let _ = child.wait();
        }
        #[cfg(unix)]
        Some("pipeholder") => {
            std::fs::write(&args[1], b"ready").unwrap();
            std::thread::sleep(Duration::from_secs(2));
            // Close inherited pipes before acknowledging fixture cleanup.
            unsafe {
                libc::close(libc::STDOUT_FILENO);
                libc::close(libc::STDERR_FILENO);
            }
            std::fs::write(format!("{}.done", args[1]), b"done").unwrap();
        }
        Some("flood") => {
            let stderr = std::thread::spawn(|| {
                let b = vec![b'E'; 8192];
                loop {
                    if io::stderr().write_all(&b).is_err() {
                        break;
                    }
                }
            });
            let b = vec![b'O'; 8192];
            loop {
                if io::stdout().write_all(&b).is_err() {
                    break;
                }
            }
            let _ = stderr.join();
        }
        Some("tree") => {
            let mut child = std::process::Command::new(std::env::current_exe().unwrap())
                .arg("writer")
                .arg(&args[1])
                .spawn()
                .unwrap();
            while !std::path::Path::new(&args[1]).exists() {
                std::thread::sleep(Duration::from_millis(2));
            }
            println!("READY");
            io::stdout().flush().unwrap();
            let _ = child.wait();
        }
        Some("writer") => {
            let mut f = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&args[1])
                .unwrap();
            loop {
                f.write_all(b"tick\n").unwrap();
                f.flush().unwrap();
                std::thread::sleep(Duration::from_millis(5));
            }
        }
        Some("lines") => {
            for _ in 0..1000 {
                println!("bounded line");
                eprintln!("bounded error");
            }
        }
        Some("orphan") => {
            let child = std::process::Command::new(std::env::current_exe().unwrap())
                .arg("writer")
                .arg(&args[1])
                .spawn()
                .unwrap();
            while !std::path::Path::new(&args[1]).exists() {
                std::thread::sleep(Duration::from_millis(2));
            }
            // Deliberately transfer cleanup to the supervisor to exercise an
            // exited root whose descendant still owns both output pipes.
            std::mem::forget(child);
            println!("root exiting");
        }
        Some("argv") => println!("{}", serde_json::to_string(&args[1..]).unwrap()),
        Some("late") => {
            println!("final output");
            eprintln!("diagnostic");
        }
        Some("--ignore-config") => {
            assert_eq!(args[1], "--no-plugin-dirs");
            assert!(!args
                .iter()
                .any(|arg| arg == "--cookies-from-browser" || arg == "--exec"));
            assert_eq!(args[args.len() - 2], "--");
            if args.last().unwrap().ends_with("/fail") {
                // A failing subprocess can still emit valid JSON.
                println!("{{}}");
                eprintln!("fixture failure");
                std::process::exit(7);
            }
            if args.iter().any(|arg| arg == "--dump-single-json") {
                println!("{{\"title\":\"Offline fixture\"}}");
            } else {
                assert!(args.iter().any(|arg| arg == "--no-overwrites"));
                assert!(args.iter().any(|arg| arg == "--no-playlist"));
                print!("yttraydl:fi");
                io::stdout().flush().unwrap();
                std::thread::sleep(Duration::from_millis(30));
                print!("nal:Media café.mp4\r\nyttraydl:final:Last.mp4");
            }
        }
        Some("-hide_banner") if args.iter().any(|arg| arg == "ytTrayDL Playback") => {
            assert!(args
                .windows(2)
                .any(|pair| pair[0] == "-volume" && pair[1] == "40"));
            assert!(args
                .windows(2)
                .any(|pair| pair[0] == "-protocol_whitelist" && pair[1] == "file,crypto,data"));
            assert!(args.last().unwrap().ends_with("clip.mp4"));
        }
        Some("exit") => std::process::exit(7),
        _ => std::process::exit(2),
    }
}
