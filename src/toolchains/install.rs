use super::*;

pub(crate) fn probe(tool: &Tool) -> Option<Status> {

    let path = if let Some(found) = find_direct_exe(tool.exe) {
        found.to_string_lossy().into_owned()
    } else {
        let where_line = format!("where {}", tool.exe);
        let (ok, found) =
            run_capture("cmd", &["/C", &where_line], Duration::from_millis(1200))?;
        if !ok {
            return None;
        }
        found
            .lines()
            .map(str::trim)
            .find(|line| !line.is_empty())?
            .to_owned()
    };

    let version = run_capture(&path, tool.probe, Duration::from_millis(2200))
        .map(|(_, text)| first_line(&text))
        .filter(|line| !line.is_empty())
        .unwrap_or_else(|| "installed".to_owned());

    Some(Status {
        version: Some(clip(&version, 46)),
        path: Some(path),
    })
}

pub(crate) fn find_direct_exe(exe: &str) -> Option<std::path::PathBuf> {
    use std::path::{Path, PathBuf};

    fn walk(dir: &Path, target: &str, depth: usize) -> Option<PathBuf> {
        if depth > 3 {
            return None;
        }
        for entry in std::fs::read_dir(dir).ok()?.flatten() {
            let path = entry.path();
            if path.is_file() {
                if path.file_name().and_then(|n| n.to_str()) == Some(target) {
                    return Some(path);
                }
            } else if path.is_dir() {
                if let Some(found) = walk(&path, target, depth + 1) {
                    return Some(found);
                }
            }
        }
        None
    }

    let local = std::env::var_os("LOCALAPPDATA")?;
    let root = PathBuf::from(local).join("ARther").join("Tools");
    let target = if exe.ends_with(".exe") {
        exe.to_owned()
    } else {
        format!("{exe}.exe")
    };
    walk(&root, &target, 0)
}

pub(crate) fn run_capture(program: &str, args: &[&str], timeout: Duration) -> Option<(bool, String)> {
    let mut command = Command::new(program);
    command
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    command.creation_flags(CREATE_NO_WINDOW);

    let mut child = command.spawn().ok()?;
    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) => {
                if started.elapsed() >= timeout {
                    let _ = child.kill();
                    let _ = child.wait();
                    return None;
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(_) => return None,
        }
    }
    let output = child.wait_with_output().ok()?;
    let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&output.stderr);
    if !stderr.trim().is_empty() {
        if !text.trim().is_empty() {
            text.push('\n');
        }
        text.push_str(&stderr);
    }
    Some((output.status.success(), text))
}

#[allow(dead_code)]
pub(crate) const PS_PREFIX: &str = r#"$ErrorActionPreference='Stop';[Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12;$ProgressPreference='SilentlyContinue';$h=@{'User-Agent'='arther'};$d="$env:LOCALAPPDATA\ARther\Tools";New-Item -ItemType Directory -Force -Path $d|Out-Null;function AP($p){$c=[Environment]::GetEnvironmentVariable('Path','User');if($c -notlike "*$p*"){[Environment]::SetEnvironmentVariable('Path',"$c;$p",'User')}};function UZ($z,$o){if(Get-Command Expand-Archive -ErrorAction SilentlyContinue){Expand-Archive -Force $z $o}else{tar -xf $z -C $o}};"#;

#[allow(dead_code)]
pub(crate) fn reader_thread<R: Read + Send + 'static>(reader: R, tx: Sender<JobMsg>) -> std::thread::JoinHandle<()> {
    std::thread::spawn(move || {
        let mut reader = BufReader::new(reader);
        let mut line = String::new();
        loop {
            line.clear();
            match reader.read_line(&mut line) {
                Ok(0) | Err(_) => break,
                Ok(_) => {
                    let clean = sanitize(&line);
                    if !clean.is_empty() {
                        let _ = tx.send(JobMsg::Line(clean));
                    }
                }
            }
        }
    })
}

#[allow(dead_code)]
pub(crate) fn sanitize(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut chars = line.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\x1b' {

            if chars.peek() == Some(&'[') {
                chars.next();
                for next in chars.by_ref() {
                    if ('\x40'..='\x7e').contains(&next) {
                        break;
                    }
                }
            }
            continue;
        }
        if ch == '\r' || ch == '\n' || ch == '\t' {
            if ch == '\t' {
                out.push(' ');
            }
            continue;
        }
        if ch.is_control() {
            continue;
        }
        out.push(ch);
    }
    let trimmed = out.trim();
    if trimmed.chars().count() > 200 {
        let mut clipped: String = trimmed.chars().take(200).collect();
        clipped.push('…');
        clipped
    } else {
        trimmed.to_owned()
    }
}

pub(crate) fn first_line(text: &str) -> String {
    text.lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or("")
        .to_owned()
}

pub(crate) fn clip(text: &str, max_chars: usize) -> String {
    let mut clipped: String = text.chars().take(max_chars).collect();
    if text.chars().count() > max_chars {
        clipped.push('…');
    }
    clipped
}

pub(crate) fn open_url(url: &str) {
    let _ = Command::new("cmd")
        .args(["/C", "start", "", url])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

pub(crate) fn tool_color(tool: &Tool) -> Color32 {
    let hex = match tool.exe {
        "cargo" => 0xDEA584,
        "gcc" => 0x36B3E0,
        "clang" => 0x5B9BD5,
        "python" => 0xFFD343,
        "node" => 0x7CCB6C,
        "tsc" => 0x4F9BE8,
        "deno" => 0x6FE0B0,
        "bun" => 0xFFD166,
        "go" => 0x29B6D8,
        "javac" => 0xF08A2E,
        "kotlinc" => 0xA97BFF,
        "scala" => 0xE8523F,
        "dotnet" => 0xB06AC6,
        "zig" => 0xF7A41D,
        "dart" => 0x45C4F5,
        "flutter" => 0x61C8F0,
        "ruby" => 0xE1554D,
        "php" => 0x9295C8,
        "lua" => 0x6C7DE8,
        "perl" => 0x3FAECB,
        "Rscript" => 0x4C8FD0,
        "julia" => 0xA878C4,
        "swift" => 0xF4674D,
        "erl" => 0xC256AE,
        "cmake" => 0xE35B5B,
        "make" => 0xF5B041,
        "git" => 0xF2594A,
        _ => 0x8FB8FF,
    };
    theme::c(hex)
}

pub(crate) fn tool_category(tool: &Tool) -> &'static str {
    match tool.exe {
        "cargo" | "python" | "node" | "deno" | "bun" | "go" | "javac" | "kotlinc"
        | "scala" | "dart" | "ruby" | "php" | "lua" | "perl" | "Rscript" | "julia"
        | "swift" | "erl" => "LANGUAGE",
        "gcc" | "clang" | "tsc" | "zig" | "flutter" => "COMPILER",
        "dotnet" => "SDK",
        "cmake" | "make" => "BUILD",
        "git" => "VCS",
        _ => "TOOL",
    }
}
