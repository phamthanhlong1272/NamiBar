//! Kiểm tra, tải xuống và cài đặt bản cập nhật mới từ GitHub Releases.
//!
//! Ưu tiên dùng `curl.exe` tích hợp sẵn trong `System32` để hỗ trợ Happy Eyeballs,
//! tự động thử lại bằng IPv4 (`-4`) khi tuyến IPv6 lỗi/chậm, phát hiện nghẽn tốc độ
//! và tiếp tục tải dở (`-C -`); dự phòng về `WinRT HttpClient` dạng streaming.

use crate::events::{AppEvent, EventSink};
use crate::services::http;
use notchneik_core::updater::{
    is_newer, parse_latest_redirect_url, parse_release_json, ReleaseInfo, UpdateStatus, LATEST_RELEASE_API, RELEASES_URL,
};
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// This fork has no release feed. Never install upstream packages over NamiBar.
pub const ENABLED: bool = false;

const USER_AGENT: &str = concat!(
    "NotchNeik/",
    env!("CARGO_PKG_VERSION"),
    " (Windows; +https://github.com/toolbykien/NotchNeik)"
);
const MAX_ASSET_BYTES: u64 = 128 * 1024 * 1024;
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
const PROGRESS_INTERVAL: Duration = Duration::from_millis(80);
/// Mã thoát của curl khi máy chủ không hỗ trợ hoặc từ chối range request (`-C -`).
const CURL_RANGE_ERROR: i32 = 33;

fn last_check_path() -> PathBuf {
    crate::paths::cache_dir().join("update_check.txt")
}

/// Đọc thời điểm Unix giây của lần kiểm tra cập nhật thành công gần nhất.
pub fn read_last_check() -> Option<i64> {
    fs::read_to_string(last_check_path()).ok()?.trim().parse::<i64>().ok()
}

fn write_last_check(unix_s: i64) {
    let path = last_check_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::write(path, unix_s.to_string());
}

fn current_arch() -> &'static str {
    #[cfg(target_arch = "aarch64")]
    {
        "arm64"
    }
    #[cfg(not(target_arch = "aarch64"))]
    {
        "x64"
    }
}

/// Trả về đường dẫn tuyệt đối tới `curl.exe` tích hợp trong `System32` (không dò PATH).
fn system_curl() -> Option<PathBuf> {
    let root = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
    let path = PathBuf::from(root).join("System32").join("curl.exe");
    path.is_file().then_some(path)
}

/// Tách phần thân và mã HTTP 3 chữ số ở cuối output của `curl -w "\n%{http_code}"`.
fn split_curl_status(raw: &[u8]) -> Option<(u16, String)> {
    let text = String::from_utf8_lossy(raw);
    let trimmed = text.trim_end_matches(['\r', '\n']);
    let (body, code_str) = trimmed.rsplit_once('\n').unwrap_or(("", trimmed));
    let code_str = code_str.trim();
    if code_str.len() != 3 || !code_str.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let status = code_str.parse::<u16>().ok()?;
    Some((status, body.to_string()))
}

fn friendly_curl_error(code: Option<i32>) -> String {
    match code {
        Some(6) => "server not found".to_string(),
        Some(7) => "could not connect".to_string(),
        Some(28) => "timed out".to_string(),
        Some(33) => "resume rejected".to_string(),
        Some(35) | Some(60) => "secure connection failed".to_string(),
        Some(52) | Some(56) => "connection reset".to_string(),
        Some(22) => "HTTP error".to_string(),
        Some(c) => format!("download failed (curl {c})"),
        None => "download interrupted".to_string(),
    }
}

fn curl_get_text(curl: &Path, url: &str, force_ipv4: bool, connect_s: u32, max_s: u32) -> Result<(u16, String), String> {
    let mut cmd = Command::new(curl);
    cmd.args(["-sSL"]);
    if force_ipv4 {
        cmd.arg("-4");
    }
    let connect_arg = connect_s.to_string();
    let max_arg = max_s.to_string();
    cmd.args([
        "--connect-timeout",
        &connect_arg,
        "--max-time",
        &max_arg,
        "-A",
        USER_AGENT,
        "-H",
        "Accept: application/vnd.github+json",
        "-w",
        "\n%{http_code}",
        url,
    ])
    .creation_flags(CREATE_NO_WINDOW)
    .stdin(Stdio::null())
    .stderr(Stdio::null());

    let out = cmd.output().map_err(|e| format!("curl exec: {e}"))?;
    if !out.status.success() {
        return Err(friendly_curl_error(out.status.code()));
    }
    split_curl_status(&out.stdout).ok_or_else(|| "invalid server response".to_string())
}

fn curl_resolve_latest_redirect(curl: &Path, force_ipv4: bool) -> Result<ReleaseInfo, String> {
    let mut cmd = Command::new(curl);
    cmd.args(["-sIL"]);
    if force_ipv4 {
        cmd.arg("-4");
    }
    cmd.args([
        "--connect-timeout",
        "8",
        "--max-time",
        "15",
        "-A",
        USER_AGENT,
        "-o",
        "NUL",
        "-w",
        "%{url_effective}",
        RELEASES_URL,
    ])
    .creation_flags(CREATE_NO_WINDOW)
    .stdin(Stdio::null())
    .stderr(Stdio::null());

    let out = cmd.output().map_err(|e| format!("curl redirect: {e}"))?;
    if !out.status.success() {
        return Err(friendly_curl_error(out.status.code()));
    }
    let final_url = String::from_utf8_lossy(&out.stdout);
    parse_latest_redirect_url(final_url.trim(), current_arch())
}

/// Kiểm tra phiên bản mới nhất trên GitHub Releases trên luồng nền.
/// Nếu `silent` là `true` (tự động kiểm tra ngầm), chỉ thông báo UI khi có bản mới.
pub fn check_for_updates(sink: EventSink, silent: bool) {
    if !ENABLED {
        return;
    }
    let _ = std::thread::Builder::new().name("notchneik-update-check".into()).spawn(move || {
        if silent {
            crate::services::background_thread();
        }
        let _com = http::MtaGuard::new();
        let status = match fetch_latest() {
            Ok(Some(info)) if is_newer(env!("CARGO_PKG_VERSION"), &info.version) => {
                write_last_check(crate::clock::unix_now());
                Some(UpdateStatus::Available(info))
            }
            Ok(_) => {
                write_last_check(crate::clock::unix_now());
                (!silent).then_some(UpdateStatus::UpToDate)
            }
            Err(err) => {
                if silent {
                    crate::pdebug!("update: silent check failed ({err})");
                    None
                } else {
                    Some(UpdateStatus::Error { message: err, retry: None })
                }
            }
        };
        if let Some(status) = status {
            sink.send(AppEvent::Update(status));
        }
    });
}

fn fetch_latest() -> Result<Option<ReleaseInfo>, String> {
    let curl = system_curl();
    let mut last_err: Option<String> = None;

    let response = if let Some(ref curl_path) = curl {
        match curl_get_text(curl_path, LATEST_RELEASE_API, false, 8, 15) {
            Ok(r) => Some(r),
            Err(e) => {
                crate::pdebug!("update: check attempt 1 failed ({e}), retrying IPv4");
                last_err = Some(e);
                match curl_get_text(curl_path, LATEST_RELEASE_API, true, 10, 20) {
                    Ok(r) => Some(r),
                    Err(e2) => {
                        crate::pdebug!("update: check attempt 2 (IPv4) failed ({e2}), falling back to WinRT");
                        last_err = Some(e2);
                        None
                    }
                }
            }
        }
    } else {
        None
    };

    let (status, body) = match response {
        Some(pair) => pair,
        None => {
            let client = http::Client::new(USER_AGENT).map_err(|e| e.to_string())?;
            match client.get(LATEST_RELEASE_API, Duration::from_secs(15)) {
                Ok(resp) => (resp.status, resp.body),
                Err(e) => return Err(last_err.unwrap_or_else(|| e.to_string())),
            }
        }
    };

    match status {
        200 => parse_release_json(&body, current_arch()).map(Some),
        404 => Ok(None),
        403 => {
            if let Some(ref curl_path) = curl {
                if let Ok(info) = curl_resolve_latest_redirect(curl_path, false).or_else(|_| curl_resolve_latest_redirect(curl_path, true))
                {
                    return Ok(Some(info));
                }
            }
            Err("HTTP 403".to_string())
        }
        other => Err(format!("HTTP {other}")),
    }
}

/// Tải bản phát hành mới, giải nén và chạy script PowerShell thay thế exe sau khi thoát.
pub fn download_and_install(sink: EventSink, info: ReleaseInfo) {
    if !ENABLED {
        return;
    }
    let Some(asset_url) = info.asset_url.clone() else {
        crate::shell::open_url(&info.html_url);
        sink.send(AppEvent::Update(UpdateStatus::Available(info)));
        return;
    };
    let version = info.version.clone();
    let expected_size = info.asset_size;
    let _ = std::thread::Builder::new().name("notchneik-update-install".into()).spawn(move || {
        let _com = http::MtaGuard::new();
        match install_from_url(&asset_url, &version, expected_size, &sink) {
            Ok(()) => sink.send(AppEvent::Update(UpdateStatus::ReadyToInstall { version })),
            Err(err) => {
                crate::pwarn!("update: install failed ({err})");
                sink.send(AppEvent::Update(UpdateStatus::Error {
                    message: err,
                    retry: Some(info),
                }));
            }
        }
    });
}

/// Trả về đường dẫn tuyệt đối tới `powershell.exe` tích hợp trong `System32` (dự phòng về `PATH`).
fn system_powershell() -> PathBuf {
    let root = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
    let path = PathBuf::from(root)
        .join("System32")
        .join("WindowsPowerShell")
        .join("v1.0")
        .join("powershell.exe");
    if path.is_file() {
        path
    } else {
        PathBuf::from("powershell.exe")
    }
}

fn ps_quote(s: &str) -> String {
    s.replace('\'', "''")
}

/// Ghi script `.ps1` theo UTF-8 có BOM để Windows PowerShell 5.1 đọc đúng đường dẫn Unicode/tiếng Việt.
fn write_ps1_utf8_bom(path: &Path, content: &str) -> std::io::Result<()> {
    let mut buf = Vec::with_capacity(3 + content.len());
    buf.extend_from_slice(&[0xEF, 0xBB, 0xBF]);
    buf.extend_from_slice(content.as_bytes());
    fs::write(path, buf)
}

fn find_exe(dir: &Path) -> Option<PathBuf> {
    let entries = fs::read_dir(dir).ok()?;
    let mut subdirs = Vec::new();
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_file() && p.extension().is_some_and(|e| e.eq_ignore_ascii_case("exe")) {
            return Some(p);
        }
        if p.is_dir() {
            subdirs.push(p);
        }
    }
    for sub in subdirs {
        let Ok(children) = fs::read_dir(sub) else { continue };
        for entry in children.flatten() {
            let p = entry.path();
            if p.is_file() && p.extension().is_some_and(|e| e.eq_ignore_ascii_case("exe")) {
                return Some(p);
            }
        }
    }
    None
}

/// Dọn các tệp sao lưu tạm `<exe>.old*` còn sót lại sau khi cập nhật thành công.
pub fn cleanup_old_exe() {
    let Ok(exe) = std::env::current_exe() else { return };
    let (Some(dir), Some(name)) = (exe.parent(), exe.file_name().and_then(|n| n.to_str())) else {
        return;
    };
    cleanup_old_exe_in(dir, name);
}

fn cleanup_old_exe_in(dir: &Path, exe_name: &str) {
    let prefix = format!("{exe_name}.old").to_ascii_lowercase();
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let p = entry.path();
        if !p.is_file() {
            continue;
        }
        let Some(fname) = p.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if fname.to_ascii_lowercase().starts_with(&prefix) {
            let _ = fs::remove_file(p);
        }
    }
}

fn build_apply_scripts(
    pid: u32,
    src: &Path,
    dst: &Path,
    update_dir: &Path,
    log_path: &Path,
    elevated_script: &Path,
    ps_exe: &Path,
) -> (String, String) {
    let src_q = ps_quote(&src.to_string_lossy());
    let dst_q = ps_quote(&dst.to_string_lossy());
    let dir_q = ps_quote(&update_dir.to_string_lossy());
    let log_q = ps_quote(&log_path.to_string_lossy());
    let elev_q = ps_quote(&elevated_script.to_string_lossy());
    let ps_q = ps_quote(&ps_exe.to_string_lossy());

    let helpers = r#"function Write-UpdateLog {
    param([string]$Message)
    try {
        $dir = Split-Path -Parent $logPath
        if ($dir -and -not (Test-Path -LiteralPath $dir)) {
            New-Item -ItemType Directory -Path $dir -Force | Out-Null
        }
        $ts = Get-Date -Format 'yyyy-MM-dd HH:mm:ss'
        Add-Content -LiteralPath $logPath -Value "$ts $Message" -Encoding UTF8 -ErrorAction SilentlyContinue
    } catch {}
}

function Replace-File {
    param([string]$Source, [string]$Dest)
    try {
        Copy-Item -LiteralPath $Source -Destination $Dest -Force -ErrorAction Stop
        return 'ok'
    } catch {
        $ex = $_.Exception
        if ($ex -is [System.UnauthorizedAccessException] -or ($ex.InnerException -is [System.UnauthorizedAccessException])) {
            Write-UpdateLog "copy denied: $($ex.Message)"
            return 'denied'
        }
        Write-UpdateLog "copy failed: $($ex.Message); trying rename-swap"
    }
    $backup = "$Dest.old.$PID"
    try {
        if (Test-Path -LiteralPath $backup) {
            Remove-Item -LiteralPath $backup -Force -ErrorAction SilentlyContinue
        }
        Move-Item -LiteralPath $Dest -Destination $backup -Force -ErrorAction Stop
        try {
            Copy-Item -LiteralPath $Source -Destination $Dest -Force -ErrorAction Stop
        } catch {
            $copyErr = $_.Exception.Message
            Write-UpdateLog "swap copy failed: $copyErr; rolling back"
            Move-Item -LiteralPath $backup -Destination $Dest -Force -ErrorAction SilentlyContinue
            return 'retry'
        }
        Remove-Item -LiteralPath $backup -Force -ErrorAction SilentlyContinue
        return 'ok'
    } catch {
        $ex = $_.Exception
        if ($ex -is [System.UnauthorizedAccessException] -or ($ex.InnerException -is [System.UnauthorizedAccessException])) {
            Write-UpdateLog "swap denied: $($ex.Message)"
            return 'denied'
        }
        Write-UpdateLog "swap failed: $($ex.Message)"
        return 'retry'
    }
}"#;

    let main_script = format!(
        "$targetPid = {pid}\n\
         $src = '{src_q}'\n\
         $dst = '{dst_q}'\n\
         $updateDir = '{dir_q}'\n\
         $logPath = '{log_q}'\n\
         $elevatedScript = '{elev_q}'\n\
         $psExe = '{ps_q}'\n\
         {helpers}\n\
         Write-UpdateLog \"apply start pid=$targetPid src=$src dst=$dst\"\n\
         $deadline = (Get-Date).AddSeconds(20)\n\
         while ((Get-Date) -lt $deadline) {{\n\
             if (-not (Get-Process -Id $targetPid -ErrorAction SilentlyContinue)) {{ break }}\n\
             Start-Sleep -Milliseconds 200\n\
         }}\n\
         $copied = $false\n\
         for ($i = 0; $i -lt 10; $i++) {{\n\
             $res = Replace-File -Source $src -Dest $dst\n\
             if ($res -eq 'ok') {{\n\
                 $copied = $true\n\
                 Write-UpdateLog \"replaced without elevation (attempt $($i + 1))\"\n\
                 break\n\
             }}\n\
             if ($res -eq 'denied') {{\n\
                 break\n\
             }}\n\
             Start-Sleep -Milliseconds 250\n\
         }}\n\
         if (-not $copied) {{\n\
             Write-UpdateLog 'invoking elevated helper script'\n\
             try {{\n\
                 $p = Start-Process -FilePath $psExe -Verb RunAs -WindowStyle Hidden -PassThru -Wait -ArgumentList @('-NoProfile', '-NonInteractive', '-ExecutionPolicy', 'Bypass', '-File', $elevatedScript)\n\
                 if ($p -and $p.ExitCode -eq 0) {{\n\
                     $copied = $true\n\
                     Write-UpdateLog 'elevated replace succeeded'\n\
                 }} else {{\n\
                     $code = if ($p) {{ $p.ExitCode }} else {{ 'none' }}\n\
                     Write-UpdateLog \"elevated replace failed (exit=$code)\"\n\
                 }}\n\
             }} catch {{\n\
                 Write-UpdateLog \"elevated launch cancelled or failed: $($_.Exception.Message)\"\n\
             }}\n\
         }}\n\
         Write-UpdateLog \"apply result copied=$copied; relaunching $dst\"\n\
         $workDir = Split-Path -Parent $dst\n\
         if (Test-Path -LiteralPath $dst) {{\n\
             try {{\n\
                 if ($workDir) {{\n\
                     Start-Process -FilePath $dst -WorkingDirectory $workDir | Out-Null\n\
                 }} else {{\n\
                     Start-Process -FilePath $dst | Out-Null\n\
                 }}\n\
             }} catch {{\n\
                 Write-UpdateLog \"relaunch failed: $($_.Exception.Message)\"\n\
             }}\n\
         }}\n\
         Remove-Item -LiteralPath $updateDir -Recurse -Force -ErrorAction SilentlyContinue\n"
    );

    let elevated_script_body = format!(
        "$src = '{src_q}'\n\
         $dst = '{dst_q}'\n\
         $logPath = '{log_q}'\n\
         {helpers}\n\
         Write-UpdateLog \"elevated start src=$src dst=$dst\"\n\
         $stoppedHelper = $false\n\
         try {{\n\
             $procs = Get-CimInstance Win32_Process -Filter \"CommandLine LIKE '%--capture-helper%'\" -ErrorAction SilentlyContinue\n\
             foreach ($proc in $procs) {{\n\
                 if ($proc.ExecutablePath -and ($proc.ExecutablePath -ieq $dst)) {{\n\
                     Write-UpdateLog \"stopping capture helper pid=$($proc.ProcessId)\"\n\
                     Stop-Process -Id $proc.ProcessId -Force -ErrorAction SilentlyContinue\n\
                     $stoppedHelper = $true\n\
                 }}\n\
             }}\n\
             if ($stoppedHelper) {{\n\
                 Start-Sleep -Milliseconds 400\n\
             }}\n\
         }} catch {{\n\
             Write-UpdateLog \"stop capture helper failed: $($_.Exception.Message)\"\n\
         }}\n\
         $copied = $false\n\
         for ($i = 0; $i -lt 15; $i++) {{\n\
             $res = Replace-File -Source $src -Dest $dst\n\
             if ($res -eq 'ok') {{\n\
                 $copied = $true\n\
                 Write-UpdateLog \"elevated replace ok (attempt $($i + 1))\"\n\
                 break\n\
             }}\n\
             Start-Sleep -Milliseconds 250\n\
         }}\n\
         if ($copied -and $stoppedHelper) {{\n\
             try {{\n\
                 $schtasks = Join-Path $env:SystemRoot 'System32\\schtasks.exe'\n\
                 & $schtasks /Run /TN NotchNeikCaptureHelper | Out-Null\n\
                 Write-UpdateLog 'restarted NotchNeikCaptureHelper task'\n\
             }} catch {{\n\
                 Write-UpdateLog \"restart NotchNeikCaptureHelper failed: $($_.Exception.Message)\"\n\
             }}\n\
         }}\n\
         if ($copied) {{ exit 0 }} else {{ exit 1 }}\n"
    );

    (main_script, elevated_script_body)
}

fn cleanup_stale_parts(update_dir: &Path, keep_name: &str) {
    let Ok(entries) = fs::read_dir(update_dir) else { return };
    for entry in entries.flatten() {
        let p = entry.path();
        let is_part = p.extension().is_some_and(|e| e.eq_ignore_ascii_case("part"));
        let keep = p.file_name().is_some_and(|n| n == keep_name);
        if is_part && !keep {
            let _ = fs::remove_file(p);
        }
    }
}

fn download_with_curl(
    curl: &Path,
    url: &str,
    part_path: &Path,
    version: &str,
    expected_size: Option<u64>,
    force_ipv4: bool,
    sink: &EventSink,
) -> Result<u64, (Option<i32>, String)> {
    let mut cmd = Command::new(curl);
    cmd.args(["-fSL"]);
    if force_ipv4 {
        cmd.arg("-4");
    }
    cmd.args([
        "--connect-timeout",
        "10",
        "--speed-time",
        "15",
        "--speed-limit",
        "2048",
        "-C",
        "-",
        "-A",
        USER_AGENT,
        "-o",
    ])
    .arg(part_path)
    .arg(url)
    .creation_flags(CREATE_NO_WINDOW)
    .stdin(Stdio::null())
    .stdout(Stdio::null())
    .stderr(Stdio::null());

    let mut child = cmd.spawn().map_err(|e| (None, format!("curl spawn: {e}")))?;
    let mut last_bytes = fs::metadata(part_path).map(|m| m.len()).unwrap_or(0);
    let mut last_emit = Instant::now() - PROGRESS_INTERVAL;

    let status = loop {
        match child.try_wait() {
            Ok(Some(st)) => break st,
            Ok(None) => {
                let now_bytes = fs::metadata(part_path).map(|m| m.len()).unwrap_or(0);
                let now = Instant::now();
                if now_bytes > last_bytes && now.duration_since(last_emit) >= PROGRESS_INTERVAL {
                    last_bytes = now_bytes;
                    last_emit = now;
                    sink.send(AppEvent::Update(UpdateStatus::Downloading {
                        version: version.to_string(),
                        downloaded: now_bytes,
                        total: expected_size,
                    }));
                }
                std::thread::sleep(PROGRESS_INTERVAL);
            }
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err((None, format!("curl wait: {e}")));
            }
        }
    };

    if !status.success() {
        let code = status.code();
        return Err((code, friendly_curl_error(code)));
    }
    let final_size = fs::metadata(part_path).map(|m| m.len()).unwrap_or(0);
    Ok(final_size)
}

fn download_archive(url: &str, version: &str, expected_size: Option<u64>, part_path: &Path, sink: &EventSink) -> Result<u64, String> {
    // Nếu tệp `.part` cũ lớn hơn kích thước mong đợi thì xóa để tải lại sạch.
    if let (Ok(meta), Some(exp)) = (fs::metadata(part_path), expected_size) {
        if meta.len() > exp {
            let _ = fs::remove_file(part_path);
        }
    }

    let mut last_err: Option<String> = None;
    if let Some(curl) = system_curl() {
        let attempts = [(false, 0u64), (true, 500u64), (true, 800u64)];
        for (idx, (force_ipv4, delay_ms)) in attempts.into_iter().enumerate() {
            if delay_ms > 0 {
                std::thread::sleep(Duration::from_millis(delay_ms));
            }
            match download_with_curl(&curl, url, part_path, version, expected_size, force_ipv4, sink) {
                Ok(size) if size > 0 && size <= MAX_ASSET_BYTES && expected_size.is_none_or(|exp| size == exp) => {
                    return Ok(size);
                }
                Ok(size) => {
                    let msg = if size == 0 {
                        "empty archive".to_string()
                    } else if size > MAX_ASSET_BYTES {
                        let _ = fs::remove_file(part_path);
                        format!("response too large ({size} bytes)")
                    } else {
                        format!("incomplete archive ({size} bytes)")
                    };
                    crate::pwarn!("update: curl attempt {} returned {msg}", idx + 1);
                    last_err = Some(msg);
                }
                Err((code, msg)) => {
                    crate::pwarn!("update: curl attempt {} failed ({msg})", idx + 1);
                    if code == Some(CURL_RANGE_ERROR) {
                        let _ = fs::remove_file(part_path);
                    }
                    last_err = Some(msg);
                }
            }
        }
    }

    // Dự phòng về WinRT HttpClient streaming nếu không có curl hoặc curl đều thất bại.
    let client = http::Client::new(USER_AGENT).map_err(|e| last_err.clone().unwrap_or_else(|| e.to_string()))?;
    let progress_sink = sink.clone();
    let progress_ver = version.to_string();
    let throttle = Arc::new(Mutex::new((Instant::now() - PROGRESS_INTERVAL, 0u64)));
    let (status, bytes) = client
        .get_bytes_with_progress(url, Duration::from_secs(180), MAX_ASSET_BYTES, move |downloaded, total| {
            let resolved_total = total.or(expected_size);
            let done = resolved_total.is_some_and(|t| t > 0 && downloaded >= t);
            let should_send = {
                let mut g = throttle.lock().unwrap_or_else(|e| e.into_inner());
                let now = Instant::now();
                if done || (downloaded > g.1 && now.duration_since(g.0) >= PROGRESS_INTERVAL) {
                    g.0 = now;
                    g.1 = downloaded;
                    true
                } else {
                    false
                }
            };
            if should_send {
                progress_sink.send(AppEvent::Update(UpdateStatus::Downloading {
                    version: progress_ver.clone(),
                    downloaded,
                    total: resolved_total,
                }));
            }
        })
        .map_err(|e| last_err.unwrap_or_else(|| e.to_string()))?;
    if status != 200 {
        return Err(format!("HTTP {status}"));
    }
    let final_size = bytes.len() as u64;
    if final_size == 0 {
        return Err("empty archive".to_string());
    }
    if final_size > MAX_ASSET_BYTES {
        return Err(format!("response too large ({final_size} bytes)"));
    }
    if expected_size.is_some_and(|exp| final_size != exp) {
        return Err(format!("incomplete archive ({final_size} bytes)"));
    }
    fs::write(part_path, &bytes).map_err(|e| format!("write zip: {e}"))?;
    Ok(final_size)
}

fn install_from_url(url: &str, version: &str, expected_size: Option<u64>, sink: &EventSink) -> Result<(), String> {
    let update_dir = crate::paths::cache_dir().join("update");
    let stage_dir = update_dir.join("stage");
    fs::create_dir_all(&update_dir).map_err(|e| format!("create dir: {e}"))?;

    let part_name = format!("NotchNeik-{version}.zip.part");
    cleanup_stale_parts(&update_dir, &part_name);
    let part_path = update_dir.join(&part_name);
    let zip_path = update_dir.join(format!("NotchNeik-{version}.zip"));

    let final_size = download_archive(url, version, expected_size, &part_path, sink)?;
    sink.send(AppEvent::Update(UpdateStatus::Downloading {
        version: version.to_string(),
        downloaded: final_size,
        total: Some(final_size),
    }));

    let _ = fs::remove_file(&zip_path);
    fs::rename(&part_path, &zip_path).map_err(|e| format!("move zip: {e}"))?;

    let _ = fs::remove_dir_all(&stage_dir);
    fs::create_dir_all(&stage_dir).map_err(|e| format!("create dir: {e}"))?;

    let ps_exe = system_powershell();
    let expand_cmd = format!(
        "Expand-Archive -LiteralPath '{}' -DestinationPath '{}' -Force",
        ps_quote(&zip_path.to_string_lossy()),
        ps_quote(&stage_dir.to_string_lossy())
    );
    let out = Command::new(&ps_exe)
        .args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", &expand_cmd])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("extract: {e}"))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        let msg = err.trim();
        if !msg.is_empty() {
            crate::pwarn!("update: extract failed ({msg})");
        }
        return Err("extract failed".to_string());
    }

    let new_exe = find_exe(&stage_dir).ok_or_else(|| "no executable in archive".to_string())?;
    let current_exe = std::env::current_exe().map_err(|e| format!("current_exe: {e}"))?;
    let script_path = update_dir.join("apply_update.ps1");
    let elevated_path = update_dir.join("apply_update_elevated.ps1");
    let log_path = crate::paths::cache_dir().join("update.log");
    let pid = std::process::id();

    let (main_script, elevated_script) = build_apply_scripts(pid, &new_exe, &current_exe, &update_dir, &log_path, &elevated_path, &ps_exe);
    write_ps1_utf8_bom(&script_path, &main_script).map_err(|e| format!("write script: {e}"))?;
    write_ps1_utf8_bom(&elevated_path, &elevated_script).map_err(|e| format!("write elevated script: {e}"))?;

    Command::new(&ps_exe)
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-WindowStyle",
            "Hidden",
            "-File",
        ])
        .arg(&script_path)
        .creation_flags(CREATE_NO_WINDOW | CREATE_NEW_PROCESS_GROUP)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("spawn updater: {e}"))?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("notchneik-updater-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn split_curl_status_parses_body_and_trailing_code() {
        assert_eq!(
            split_curl_status(b"{\"tag_name\":\"v2.0.1\"}\n200"),
            Some((200, "{\"tag_name\":\"v2.0.1\"}".to_string()))
        );
        assert_eq!(split_curl_status(b"not found\r\n404\r\n"), Some((404, "not found\r".to_string())));
        assert_eq!(split_curl_status(b"\n403"), Some((403, String::new())));
        assert_eq!(split_curl_status(b"200"), Some((200, String::new())));
        assert_eq!(split_curl_status(b"broken"), None);
        assert_eq!(split_curl_status(b"body\n20"), None);
    }

    #[test]
    fn find_exe_checks_root_then_immediate_subdir() {
        let root = temp_dir("find-exe");
        let sub = root.join("nested");
        fs::create_dir_all(&sub).unwrap();
        let nested_exe = sub.join("NotchNeik-2.2.3.exe");
        fs::write(&nested_exe, b"exe").unwrap();
        assert_eq!(find_exe(&root), Some(nested_exe));

        let root_exe = root.join("NotchNeik.exe");
        fs::write(&root_exe, b"exe").unwrap();
        assert_eq!(find_exe(&root), Some(root_exe));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn cleanup_old_exe_removes_only_matching_backups() {
        let dir = temp_dir("cleanup-old");
        let current = dir.join("NotchNeik.exe");
        let old1 = dir.join("NotchNeik.exe.old");
        let old2 = dir.join("notchneik.exe.old.1234");
        let keep = dir.join("OtherApp.exe.old");
        for p in [&current, &old1, &old2, &keep] {
            fs::write(p, b"x").unwrap();
        }
        cleanup_old_exe_in(&dir, "NotchNeik.exe");
        assert!(current.exists());
        assert!(!old1.exists());
        assert!(!old2.exists());
        assert!(keep.exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn write_ps1_utf8_bom_prepends_bom_and_preserves_unicode() {
        let dir = temp_dir("ps1-bom");
        let p = dir.join("test.ps1");
        let body = "$p = 'C:\\Người dùng\\NotchNeik.exe'";
        write_ps1_utf8_bom(&p, body).unwrap();
        let bytes = fs::read(&p).unwrap();
        assert!(bytes.starts_with(&[0xEF, 0xBB, 0xBF]));
        assert_eq!(std::str::from_utf8(&bytes[3..]).unwrap(), body);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn build_apply_scripts_handles_quotes_unicode_elevation_and_helper() {
        let src = Path::new(r"C:\Người dùng\O'Brien\stage\NotchNeik-2.2.3.exe");
        let dst = Path::new(r"C:\NotchNeik-2.2.2.exe");
        let dir = Path::new(r"C:\Users\Test\AppData\Local\NotchNeik\update");
        let log = Path::new(r"C:\Users\Test\AppData\Local\NotchNeik\update.log");
        let elev = Path::new(r"C:\Users\Test\AppData\Local\NotchNeik\update\apply_update_elevated.ps1");
        let ps = Path::new(r"C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe");

        let (main, elevated) = build_apply_scripts(4321, src, dst, dir, log, elev, ps);
        assert!(main.contains("O''Brien"));
        assert!(main.contains("Replace-File"));
        assert!(main.contains("-Verb RunAs"));
        assert!(main.contains("Start-Process -FilePath $dst"));
        assert!(main.contains("NotchNeik\\update.log"));

        assert!(elevated.contains("Replace-File"));
        assert!(elevated.contains("--capture-helper"));
        assert!(elevated.contains("schtasks.exe"));
        assert!(elevated.contains("NotchNeikCaptureHelper"));
        assert!(elevated.contains("if ($copied) { exit 0 } else { exit 1 }"));

        // Kiểm tra cú pháp bằng parser của Windows PowerShell 5.1.
        let parse_dir = temp_dir("ps-parse");
        let main_path = parse_dir.join("main.ps1");
        let elev_path = parse_dir.join("elev.ps1");
        write_ps1_utf8_bom(&main_path, &main).unwrap();
        write_ps1_utf8_bom(&elev_path, &elevated).unwrap();
        let check_cmd = format!(
            "$e=$null; foreach($f in @('{}','{}')){{ $t=$null; [System.Management.Automation.Language.Parser]::ParseFile($f,[ref]$t,[ref]$e) | Out-Null; if($e -and $e.Count -gt 0){{ Write-Error ($e | Out-String); exit 1 }} }}",
            ps_quote(&main_path.to_string_lossy()),
            ps_quote(&elev_path.to_string_lossy()),
        );
        let out = Command::new(system_powershell())
            .args(["-NoProfile", "-NonInteractive", "-Command", &check_cmd])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .unwrap();
        let _ = fs::remove_dir_all(&parse_dir);
        assert!(out.status.success(), "ps parse failed: {}", String::from_utf8_lossy(&out.stderr));
    }
}
