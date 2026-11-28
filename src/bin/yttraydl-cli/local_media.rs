use super::{ffmpeg, Failure};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    io::Read,
    path::{Path, PathBuf},
};
use yttraydl::{
    converter, player,
    process::{CancellationToken, ProcessSpec},
    tags,
};

pub(super) fn probe(input: &Path) -> Result<(PathBuf, tags::AudioTags), Failure> {
    let ffmpeg = ffmpeg()?;
    let ffprobe =
        tags::locate_ffprobe(&ffmpeg).ok_or_else(|| (3, "ffprobe was not found.".into()))?;
    let found =
        tags::inspect(&ffprobe, input, &CancellationToken::default()).map_err(|e| (4, e))?;
    Ok((ffmpeg, found))
}

pub(super) fn write_output(mut spec: ProcessSpec) -> Result<PathBuf, Failure> {
    let destination = PathBuf::from(
        spec.args
            .last()
            .ok_or_else(|| (4, "Missing media output.".into()))?,
    );
    // Even a local container can point at remote media. Only allow local inputs.
    for index in (0..spec.args.len()).rev() {
        if spec.args[index] == "-i" {
            spec.args.splice(
                index..index,
                ["-protocol_whitelist".into(), "file,pipe".into()],
            );
        }
    }
    converter::run_batch_with_progress(&[spec], &CancellationToken::default(), |_| {})
        .map_err(|e| (4, e))?;
    if !destination.is_file() {
        return Err((4, "The command did not create an output file.".into()));
    }
    Ok(destination)
}

#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
struct TagEdits {
    title: Option<String>,
    artist: Option<String>,
    album: Option<String>,
    album_artist: Option<String>,
    track: Option<String>,
    date: Option<String>,
    genre: Option<String>,
    lyrics: Option<String>,
}

pub(super) fn tag_copy(
    input: &str,
    output: &str,
    edits: &str,
    rest: &[String],
) -> Result<Value, Failure> {
    let replacement = match rest {
        [] => None,
        [flag, path] if flag == "--artwork" => Some(Path::new(path)),
        _ => return Err((2, "Expected only an optional --artwork FILE.".into())),
    };
    let mut bytes = Vec::new();
    const MAX_BYTES: u64 = 128 * 1024;
    std::fs::File::open(edits)
        .and_then(|file| file.take(MAX_BYTES + 1).read_to_end(&mut bytes))
        .map_err(|e| (2, format!("Cannot read tag edits: {e}")))?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err((2, "Tag edits are limited to 128 KiB.".into()));
    }
    let edits: TagEdits = serde_json::from_slice(&bytes)
        .map_err(|_| (2, "Invalid tag edits JSON or unsupported fields.".into()))?;
    let input = Path::new(input);
    let (ffmpeg, existing) = probe(input)?;
    let requested = tags::AudioTags {
        title: edits.title.unwrap_or_else(|| existing.title.clone()),
        artist: edits.artist.unwrap_or_else(|| existing.artist.clone()),
        album: edits.album.unwrap_or_else(|| existing.album.clone()),
        album_artist: edits
            .album_artist
            .unwrap_or_else(|| existing.album_artist.clone()),
        track: edits.track.unwrap_or_else(|| existing.track.clone()),
        date: edits.date.unwrap_or_else(|| existing.date.clone()),
        genre: edits.genre.unwrap_or_else(|| existing.genre.clone()),
        lyrics: edits.lyrics.unwrap_or_default(),
        ..Default::default()
    };
    let spec = tags::build_tagged_copy_with_artwork(
        &ffmpeg,
        input,
        Path::new(output),
        &requested,
        &existing,
        replacement,
    )
    .map_err(|e| (2, e))?;
    Ok(json!({ "output": write_output(spec)? }))
}

pub(super) fn export_artwork(input: &str, output: &str) -> Result<Value, Failure> {
    let input = Path::new(input);
    let (ffmpeg, tags) = probe(input)?;
    let artwork = tags
        .artwork
        .ok_or_else(|| (2, "No supported artwork was found.".into()))?;
    let spec = tags::build_artwork_export(&ffmpeg, input, Path::new(output), &artwork)
        .map_err(|e| (2, e))?;
    Ok(json!({ "output": write_output(spec)? }))
}

pub(super) fn play(input: &str, rest: &[String]) -> Result<Value, Failure> {
    let volume = match rest {
        [] => 100,
        [flag, value] if flag == "--volume" => value
            .parse::<u8>()
            .ok()
            .filter(|v| *v <= 100)
            .ok_or_else(|| (2, "Volume must be 0 through 100.".into()))?,
        _ => return Err((2, "Expected only an optional --volume 0-100.".into())),
    };
    let configured_ffmpeg = ffmpeg().ok();
    let ffplay = player::locate_ffplay(None, configured_ffmpeg.as_deref())
        .ok_or_else(|| (3, "ffplay was not found beside ffmpeg or on PATH.".into()))?;
    let spec = player::build_playback(&ffplay, Path::new(input), volume).map_err(|e| (2, e))?;
    player::play(&spec, &CancellationToken::default()).map_err(|e| (4, e))?;
    Ok(json!({ "completed": true, "input": input }))
}
