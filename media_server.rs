// Rusty Player Local HTTP Range Streaming Server:
// - Serves the embedded Liquid Glass HTML5/CSS3 UI and app icon over 127.0.0.1
// - Streams local video & audio files with HTTP 206 Partial Content byte ranges
//   for instant 0ms seeking and native GPU hardware video decoding (0 lag!)
// - Provides an automatic FFmpeg live fragmented-MP4 remux/transcode fallback
//   (`/transcode/<id>?start=<secs>`) for non-web containers/codecs (MKV, AVI, WMV, AC3, DTS).

use crate::tools::{configure_background_cmd, find_tool, inspect_media};
use parking_lot::Mutex;
use serde::Serialize;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::thread;

const UI_HTML: &str = include_str!("ui/index.html");
const LOGO_PNG: &[u8] = include_bytes!("assets/icon.png");

#[derive(Clone, Debug, Serialize)]
pub struct RegisteredMedia {
    pub id: u64,
    pub title: String,
    pub file_name: String,
    pub path: String,
    pub is_video: bool,
    pub needs_transcode: bool,
    pub duration_secs: f64,
    pub format_label: String,
    pub url: String,
    pub transcode_url: String,
}

struct MediaRecord {
    path: PathBuf,
    mime: &'static str,
    can_copy_video: bool,
}

pub struct MediaServer {
    pub port: u16,
    next_id: AtomicU64,
    records: Arc<Mutex<HashMap<u64, MediaRecord>>>,
}

impl MediaServer {
    pub fn start() -> std::io::Result<Arc<Self>> {
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let port = listener.local_addr()?.port();
        let records = Arc::new(Mutex::new(HashMap::new()));

        let server = Arc::new(Self {
            port,
            next_id: AtomicU64::new(1),
            records: Arc::clone(&records),
        });

        let recs_clone = Arc::clone(&records);
        thread::Builder::new()
            .name("rusty-media-http".into())
            .spawn(move || {
                for stream in listener.incoming().flatten() {
                    let recs = Arc::clone(&recs_clone);
                    let _ = thread::spawn(move || {
                        let _ = handle_connection(stream, &recs);
                    });
                }
            })?;

        Ok(server)
    }

    pub fn base_url(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    pub fn register_file(&self, path: &Path) -> RegisteredMedia {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let file_name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("Media")
            .to_string();
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();

        let is_video_ext = matches!(
            ext.as_str(),
            "mp4"
                | "mkv"
                | "webm"
                | "avi"
                | "mov"
                | "wmv"
                | "flv"
                | "ts"
                | "m4v"
                | "mpg"
                | "mpeg"
                | "ogv"
                | "gif"
        );
        let needs_transcode_ext = matches!(ext.as_str(), "mkv" | "avi" | "wmv" | "flv" | "ts" | "mpg" | "mpeg");
        let mime = guess_http_mime(&ext);

        // Quick metadata probe only when transcode may be needed or to grab title/duration
        let mut title = file_name.clone();
        let mut duration_secs = 0.0;
        let mut is_video = is_video_ext;
        let mut can_copy_video = false;
        let mut format_label = ext.to_uppercase();

        if needs_transcode_ext {
            if let Ok(meta) = inspect_media(path) {
                duration_secs = meta.duration_secs;
                is_video = meta.has_video;
                if let Some(t) = meta.title {
                    if !t.trim().is_empty() {
                        title = t;
                    }
                }
                if !meta.format_name.is_empty() {
                    format_label = meta.format_name.to_uppercase();
                }
                can_copy_video = meta.streams.iter().any(|s| {
                    s.codec_type == "video"
                        && matches!(s.codec_name.as_str(), "h264" | "vp9" | "av1")
                });
            }
        }

        self.records.lock().insert(
            id,
            MediaRecord {
                path: path.to_path_buf(),
                mime,
                can_copy_video,
            },
        );

        let base = self.base_url();
        RegisteredMedia {
            id,
            title,
            file_name,
            path: path.display().to_string(),
            is_video,
            needs_transcode: needs_transcode_ext,
            duration_secs,
            format_label,
            url: format!("{}/media/{}", base, id),
            transcode_url: format!("{}/transcode/{}", base, id),
        }
    }
}

fn guess_http_mime(ext: &str) -> &'static str {
    match ext {
        "mp4" | "m4v" => "video/mp4",
        "webm" => "video/webm",
        "mov" => "video/quicktime",
        "ogv" => "video/ogg",
        "mkv" => "video/x-matroska",
        "avi" => "video/x-msvideo",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "flac" => "audio/flac",
        "ogg" | "oga" => "audio/ogg",
        "opus" => "audio/opus",
        "m4a" | "aac" => "audio/mp4",
        "aiff" | "aif" => "audio/aiff",
        "gif" => "image/gif",
        "webp" => "image/webp",
        _ => "application/octet-stream",
    }
}

fn handle_connection(
    mut stream: TcpStream,
    records: &Arc<Mutex<HashMap<u64, MediaRecord>>>,
) -> std::io::Result<()> {
    let _ = stream.set_nodelay(true);
    let mut reader = BufReader::new(stream.try_clone()?);

    let mut request_line = String::new();
    if reader.read_line(&mut request_line)? == 0 {
        return Ok(());
    }
    let parts: Vec<&str> = request_line.split_whitespace().collect();
    if parts.len() < 2 {
        return Ok(());
    }
    let method = parts[0];
    let target = parts[1];

    let mut range_header: Option<String> = None;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line)? == 0 {
            break;
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            break;
        }
        if let Some((k, v)) = trimmed.split_once(':') {
            if k.eq_ignore_ascii_case("range") {
                range_header = Some(v.trim().to_string());
            }
        }
    }

    if method == "OPTIONS" {
        let resp = "HTTP/1.1 204 No Content\r\nAccess-Control-Allow-Origin: *\r\nAccess-Control-Allow-Methods: GET, HEAD, OPTIONS\r\nAccess-Control-Allow-Headers: Range\r\nConnection: close\r\n\r\n";
        stream.write_all(resp.as_bytes())?;
        return Ok(());
    }

    let (path_only, query) = target.split_once('?').unwrap_or((target, ""));

    if path_only == "/" || path_only == "/index.html" {
        let body = UI_HTML.as_bytes();
        let header = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
            body.len()
        );
        stream.write_all(header.as_bytes())?;
        if method != "HEAD" {
            stream.write_all(body)?;
        }
        return Ok(());
    }

    if path_only == "/logo.png" {
        let header = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: image/png\r\nContent-Length: {}\r\nCache-Control: public, max-age=86400\r\nConnection: close\r\n\r\n",
            LOGO_PNG.len()
        );
        stream.write_all(header.as_bytes())?;
        if method != "HEAD" {
            stream.write_all(LOGO_PNG)?;
        }
        return Ok(());
    }

    if let Some(id_str) = path_only.strip_prefix("/media/") {
        if let Ok(id) = id_str.parse::<u64>() {
            let rec = {
                let guard = records.lock();
                guard.get(&id).map(|r| (r.path.clone(), r.mime))
            };
            if let Some((file_path, mime)) = rec {
                return serve_file_range(&mut stream, method, &file_path, mime, range_header.as_deref());
            }
        }
        return send_404(&mut stream);
    }

    if let Some(id_str) = path_only.strip_prefix("/transcode/") {
        if let Ok(id) = id_str.parse::<u64>() {
            let rec = {
                let guard = records.lock();
                guard.get(&id).map(|r| (r.path.clone(), r.can_copy_video))
            };
            if let Some((file_path, can_copy_video)) = rec {
                let start_secs = parse_query_f64(query, "start").unwrap_or(0.0).max(0.0);
                return serve_ffmpeg_fmp4(&mut stream, &file_path, can_copy_video, start_secs);
            }
        }
        return send_404(&mut stream);
    }

    send_404(&mut stream)
}

fn parse_query_f64(query: &str, key: &str) -> Option<f64> {
    for pair in query.split('&') {
        if let Some((k, v)) = pair.split_once('=') {
            if k == key {
                return v.parse::<f64>().ok();
            }
        }
    }
    None
}

fn send_404(stream: &mut TcpStream) -> std::io::Result<()> {
    stream.write_all(
        b"HTTP/1.1 404 Not Found\r\nContent-Length: 9\r\nConnection: close\r\n\r\nNot Found",
    )
}

/// High-throughput zero-lag HTTP 206 Partial Content local file streamer.
fn serve_file_range(
    stream: &mut TcpStream,
    method: &str,
    path: &Path,
    mime: &str,
    range_header: Option<&str>,
) -> std::io::Result<()> {
    let mut file = match File::open(path) {
        Ok(f) => f,
        Err(_) => return send_404(stream),
    };
    let file_len = file.metadata()?.len();
    if file_len == 0 {
        let hdr = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: 0\r\nAccept-Ranges: bytes\r\nAccess-Control-Allow-Origin: *\r\nConnection: close\r\n\r\n",
            mime
        );
        return stream.write_all(hdr.as_bytes());
    }

    let (status_line, start, end) = if let Some(range) = range_header {
        if let Some(spec) = range.strip_prefix("bytes=") {
            let first = spec.split(',').next().unwrap_or("");
            let (s_str, e_str) = first.split_once('-').unwrap_or(("", ""));
            let start = s_str.parse::<u64>().unwrap_or(0).min(file_len - 1);
            let end = if e_str.is_empty() {
                file_len - 1
            } else {
                e_str.parse::<u64>().unwrap_or(file_len - 1).min(file_len - 1)
            };
            let end = end.max(start);
            ("HTTP/1.1 206 Partial Content", start, end)
        } else {
            ("HTTP/1.1 200 OK", 0, file_len - 1)
        }
    } else {
        ("HTTP/1.1 200 OK", 0, file_len - 1)
    };

    let content_len = end - start + 1;
    let header = if status_line.contains("206") {
        format!(
            "{}\r\nContent-Type: {}\r\nContent-Length: {}\r\nContent-Range: bytes {}-{}/{}\r\nAccept-Ranges: bytes\r\nAccess-Control-Allow-Origin: *\r\nConnection: close\r\n\r\n",
            status_line, mime, content_len, start, end, file_len
        )
    } else {
        format!(
            "{}\r\nContent-Type: {}\r\nContent-Length: {}\r\nAccept-Ranges: bytes\r\nAccess-Control-Allow-Origin: *\r\nConnection: close\r\n\r\n",
            status_line, mime, content_len
        )
    };

    stream.write_all(header.as_bytes())?;
    if method == "HEAD" {
        return Ok(());
    }

    file.seek(SeekFrom::Start(start))?;
    let mut remaining = content_len;
    let mut buf = vec![0u8; 256 * 1024];
    while remaining > 0 {
        let to_read = (remaining as usize).min(buf.len());
        let n = file.read(&mut buf[..to_read])?;
        if n == 0 {
            break;
        }
        if stream.write_all(&buf[..n]).is_err() {
            break;
        }
        remaining -= n as u64;
    }
    Ok(())
}

/// Streams a fragmented MP4 via FFmpeg for exotic containers/codecs (MKV, AVI, WMV, AC3, DTS).
/// Uses zero-CPU `-c:v copy` whenever the source video is already H.264/VP9/AV1!
fn serve_ffmpeg_fmp4(
    stream: &mut TcpStream,
    path: &Path,
    can_copy_video: bool,
    start_secs: f64,
) -> std::io::Result<()> {
    let Some(ffmpeg) = find_tool("ffmpeg") else {
        return send_404(stream);
    };

    let mut cmd = Command::new(ffmpeg);
    configure_background_cmd(&mut cmd);
    cmd.args(["-threads", "0"]);
    if start_secs > 0.05 {
        cmd.args(["-ss", &format!("{:.3}", start_secs)]);
    }
    cmd.arg("-i").arg(path);
    if can_copy_video {
        cmd.args(["-c:v", "copy"]);
    } else {
        cmd.args([
            "-c:v",
            "libx264",
            "-preset",
            "ultrafast",
            "-tune",
            "zerolatency",
            "-crf",
            "22",
            "-pix_fmt",
            "yuv420p",
        ]);
    }
    cmd.args([
        "-c:a",
        "aac",
        "-b:a",
        "192k",
        "-ac",
        "2",
        "-movflags",
        "frag_keyframe+empty_moov+default_base_moof",
        "-f",
        "mp4",
        "-loglevel",
        "quiet",
        "pipe:1",
    ])
    .stdout(Stdio::piped())
    .stderr(Stdio::null());

    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(_) => return send_404(stream),
    };
    let Some(mut stdout) = child.stdout.take() else {
        let _ = child.kill();
        let _ = child.wait();
        return send_404(stream);
    };

    let hdr = "HTTP/1.1 200 OK\r\nContent-Type: video/mp4\r\nAccess-Control-Allow-Origin: *\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n";
    if stream.write_all(hdr.as_bytes()).is_err() {
        let _ = child.kill();
        let _ = child.wait();
        return Ok(());
    }

    let mut buf = vec![0u8; 64 * 1024];
    loop {
        match stdout.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => {
                if stream.write_all(&buf[..n]).is_err() {
                    break;
                }
            }
        }
    }

    let _ = child.kill();
    let _ = child.wait();
    Ok(())
}
