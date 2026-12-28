use crate::runtime::{Runtime, ExecResult};
use crate::value::*;
use std::env;
use std::rc::Rc;
use super::super::helpers::{NativeEntry, set_functions, exact, arity, want_int, want_str, nf, collect_iterable};
use std::io::{Write, IsTerminal, Read};
use std::path::{Path, PathBuf};
use std::fs;
use std::process::Command;

pub(super) fn build(rt: &Runtime) -> Rc<Module> {
    let m = Module::new("os");
    m.set("name", Value::str(env::consts::OS));
    m.set("arch", Value::str(env::consts::ARCH));
    m.set("argv", Value::array(rt.script_args.iter().map(Value::str).collect()));
    m.set("sep", Value::str(std::path::MAIN_SEPARATOR.to_string()));
    m.set("linesep", Value::str(if cfg!(windows) { "\r\n" } else { "\n" }));
    m.set("interpreter", Value::Module(interpreter_module()));
    m.set("stdout", Value::Module(stdout_module()));
    m.set("stderr", Value::Module(stderr_module()));
    m.set("stdin", Value::Module(stdin_module()));
    let funcs: &[NativeEntry] = &[
        ("getcwd", os_getcwd),
        ("exit", os_exit),
        ("exists", os_exists),
        ("chdir", os_chdir),
        ("listdir", os_listdir),
        ("mkdir", os_mkdir),
        ("rmdir", os_rmdir),
        ("remove", os_remove),
        ("isdir", os_isdir),
        ("rename", os_rename),
        ("isfile", os_isfile),
        ("getenv", os_getenv),
        ("setenv", os_setenv),
        ("read", os_read),
        ("write", os_write),
        ("append", os_append),
        ("join", os_join),
        ("basename", os_basename),
        ("dirname", os_dirname),
        ("abspath", os_abspath),
        ("cpuCount", os_cpu_count),
        ("temp", os_temp),
        ("startFile", os_start_file),
        ("isDebuggerPresent", os_is_debugger_present),
        ("virtualMemory", os_virtual_memory),
    ];
    set_functions(&m, funcs);
    m
}

fn interpreter_module() -> Rc<Module> {
    let m = Module::new("os.interpreter");
    m.set("version", Value::str(env!("CARGO_PKG_VERSION")));
    m.set("name", Value::str("areyouidiot"));
    m.set(
        "executable",
        match env::current_exe() { // maybe this could be problematic [TODO]
            Ok(p) => Value::str(p.to_string_lossy().into_owned()),
            Err(_) => Value::Null,
        },
    );
    m
}

fn stdout_module() -> Rc<Module> {
    let m = Module::new("os.stdout");
    m.set("flush", nf("os.stdout.flush", stdout_flush));
    m.set("isAtty", nf("os.stdout.isAtty", stdout_isatty));
    m.set("write", nf("os.stdout.write", stdout_write));
    m.set("writelines", nf("os.stdout.writelines", stdout_writelines));
    m.set("terminalSize", nf("os.stdout.terminalSize", stdout_terminal_size));
    m
}

fn stderr_module() -> Rc<Module> {
    let m = Module::new("os.stderr");
    m.set("flush", nf("os.stderr.flush", stderr_flush));
    m.set("isAtty", nf("os.stderr.isAtty", stderr_isatty));
    m.set("write", nf("os.stderr.write", stderr_write));
    m.set("writelines", nf("os.stderr.writelines", stderr_writelines));
    m
}

fn stdin_module() -> Rc<Module> {
    let m = Module::new("os.stdin");
    m.set("isAtty", nf("os.stdin.isAtty", stdin_isatty));
    m.set("read", nf("os.stdin.read", stdin_read));
    m.set("readlines", nf("os.stdin.readlines", stdin_read_lines));
    m
}

fn os_getcwd(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "os.getcwd", &args, 0)?;
    let p = env::current_dir().map_err(|e| rt.fail(format!("os.getcwd: {}", e)))?;
    Ok(Value::str(p.to_string_lossy().into_owned()))
}

fn os_exit(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    arity(rt, "os.exit", &args, 0, 1)?;
    let code = match args.first() {
        None => 0,
        Some(Value::Null) => 0,
        Some(v) => want_int(rt, v, "exit code")?,
    };
    let _ = std::io::stdout().flush();
    std::process::exit(code as i32);
}

fn os_exists(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "os.exists", &args, 1)?;
    let p = want_str(rt, &args[0], "path")?;
    Ok(Value::Bool(Path::new(&*p).exists()))
}

fn os_chdir(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "os.chdir", &args, 1)?;
    let p = want_str(rt, &args[0], "path")?;
    env::set_current_dir(&*p).map_err(|e| rt.fail(format!("os.chdir('{}'): {}", p, e)))?;
    Ok(Value::Null)
}

fn os_listdir(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    arity(rt, "os.listdir", &args, 0, 1)?;
    let dir = match args.first() {
        Some(v) => PathBuf::from(&*want_str(rt, v, "path")?),
        None => PathBuf::from("."),
    };
    let rd = fs::read_dir(&dir).map_err(|e| rt.fail(format!("os.listdir('{}'): {}", dir.display(), e)))?;
    let mut names: Vec<String> = Vec::new();
    for entry in rd {
        let entry = entry.map_err(|e| rt.fail(format!("os.listdir: {}", e)))?;
        names.push(entry.file_name().to_string_lossy().into_owned());
    }
    names.sort();
    Ok(Value::array(names.into_iter().map(Value::str).collect()))
}

fn os_mkdir(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "os.mkdir", &args, 1)?;
    let p = want_str(rt, &args[0], "path")?;
    fs::create_dir(&*p).map_err(|e| rt.fail(format!("os.mkdir('{}'): {}", p, e)))?;
    Ok(Value::Null)
}

fn os_rmdir(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "os.rmdir", &args, 1)?;
    let p = want_str(rt, &args[0], "path")?;
    fs::remove_dir(&*p).map_err(|e| rt.fail(format!("os.rmdir('{}'): {}", p, e)))?;
    Ok(Value::Null)
}

fn os_remove(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "os.remove", &args, 1)?;
    let p = want_str(rt, &args[0], "path")?;
    fs::remove_file(&*p).map_err(|e| rt.fail(format!("os.remove('{}'): {}", p, e)))?;
    Ok(Value::Null)
}

fn os_isdir(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "os.isdir", &args, 1)?;
    let p = want_str(rt, &args[0], "path")?;
    Ok(Value::Bool(Path::new(&*p).is_dir()))
}

fn os_isfile(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "os.isfile", &args, 1)?;
    let p = want_str(rt, &args[0], "path")?;
    Ok(Value::Bool(Path::new(&*p).is_file()))
}

fn os_rename(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "os.rename", &args, 2)?;
    let a = want_str(rt, &args[0], "old path")?;
    let b = want_str(rt, &args[1], "new path")?;
    fs::rename(&*a, &*b).map_err(|e| rt.fail(format!("os.rename('{}', '{}'): {}", a, b, e)))?;
    Ok(Value::Null)
}

fn os_getenv(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    arity(rt, "os.getenv", &args, 1, 2)?;
    let k = want_str(rt, &args[0], "environment variable name")?;
    match env::var(&*k) {
        Ok(v) => Ok(Value::str(v)),
        Err(_) => Ok(args.get(1).cloned().unwrap_or(Value::Null)),
    }
}

fn os_setenv(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "os.setenv", &args, 2)?;
    let k = want_str(rt, &args[0], "environment variable name")?;
    let v = want_str(rt, &args[1], "environment variable value")?;
    env::set_var(&*k, &*v);
    Ok(Value::Null)
}

fn os_read(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "os.read", &args, 1)?;
    let p = want_str(rt, &args[0], "path")?;
    let bytes = fs::read(&*p).map_err(|e| rt.fail(format!("os.read('{}'): {}", p, e)))?;
    Ok(Value::str(String::from_utf8_lossy(&bytes).into_owned()))
}

fn os_write(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "os.write", &args, 2)?;
    let p = want_str(rt, &args[0], "path")?;
    let data = args[1].display();
    fs::write(&*p, data.as_bytes()).map_err(|e| rt.fail(format!("os.write('{}'): {}", p, e)))?;
    Ok(Value::Null)
}

fn os_append(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "os.append", &args, 2)?;
    let p = want_str(rt, &args[0], "path")?;
    let data = args[1].display();
    let mut f = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&*p)
        .map_err(|e| rt.fail(format!("os.append('{}'): {}", p, e)))?;
    f.write_all(data.as_bytes()).map_err(|e| rt.fail(format!("os.append('{}'): {}", p, e)))?;
    Ok(Value::Null)
}

fn os_join(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    arity(rt, "os.join", &args, 1, usize::MAX)?;
    let mut p = PathBuf::new();
    for a in &args {
        p.push(&*want_str(rt, a, "path component")?);
    }
    Ok(Value::str(p.to_string_lossy().into_owned()))
}

fn os_basename(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "os.basename", &args, 1)?;
    let p = want_str(rt, &args[0], "path")?;
    let base = Path::new(&*p).file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    Ok(Value::str(base))
}

fn os_dirname(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "os.dirname", &args, 1)?;
    let p = want_str(rt, &args[0], "path")?;
    let dir = Path::new(&*p).parent().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    Ok(Value::str(dir))
}

fn os_abspath(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "os.abspath", &args, 1)?;
    let p = want_str(rt, &args[0], "path")?;
    let abs = if Path::new(&*p).is_absolute() {
        PathBuf::from(&*p)
    } else {
        env::current_dir().map_err(|e| rt.fail(format!("os.abspath: {}", e)))?.join(&*p)
    };
    let cleaned = fs::canonicalize(&abs).unwrap_or(abs);
    Ok(Value::str(cleaned.to_string_lossy().into_owned()))
}

fn os_cpu_count(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "os.cpuCount", &args, 0)?;
    let n = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
    Ok(Value::Int(n as i64))
}

fn os_temp(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "os.temp", &args, 0)?;
    Ok(Value::str(env::temp_dir().to_string_lossy().into_owned()))
}

fn stdout_flush(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "os.stdout.flush", &args, 0)?;
    std::io::stdout()
        .flush()
        .map_err(|e| rt.fail(format!("os.stdout.flush: {}", e)))?;
    Ok(Value::Null)
}

fn stdout_isatty(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "os.stdout.isAtty", &args, 0)?;
    Ok(Value::Bool(std::io::stdout().is_terminal()))
}

fn stdout_write(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "os.stdout.write", &args, 1)?;
    let s = want_str(rt, &args[0], "text")?;
    let mut out = std::io::stdout().lock();
    out.write_all(s.as_bytes())
        .and_then(|_| out.flush())
        .map_err(|e| rt.fail(format!("os.stdout.write: {}", e)))?;
    Ok(Value::Int(s.chars().count() as i64))
}

fn stdout_writelines(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "os.stdout.writelines", &args, 1)?;
    let items = collect_iterable(rt, &args[0])?;
    let mut buffer = String::new();
    for item in &items {
        buffer.push_str(&want_str(rt, item, "os.stdout.writelines item")?);
    }
    let mut out = std::io::stdout().lock();
    out.write_all(buffer.as_bytes())
        .and_then(|_| out.flush())
        .map_err(|e| rt.fail(format!("os.stdout.writelines: {}", e)))?;
    Ok(Value::Null)
}

fn os_start_file(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "os.startFile", &args, 1)?;
    let p = want_str(rt, &args[0], "path")?;
    if !Path::new(&*p).exists() {
        return Err(rt.fail(format!("os.startFile('{}'): path does not exist", p)));
    }
    #[cfg(windows)]
    let result = Command::new("cmd").args(["/C", "start", "", &*p]).spawn();
    #[cfg(target_os = "macos")]
    let result = Command::new("open").arg(&*p).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let result = Command::new("xdg-open").arg(&*p).spawn();
    result.map_err(|e| rt.fail(format!("os.startFile('{}'): {}", p, e)))?;
    Ok(Value::Null)
}

fn os_is_debugger_present(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "os.isDebuggerPresent", &args, 0)?;
    Ok(Value::Bool(debugger_present()))
}

#[cfg(target_os = "linux")]
fn debugger_present() -> bool {
    // linux exposes the tracing process id in /proc/self/status
    if let Ok(status) = fs::read_to_string("/proc/self/status") {
        for line in status.lines() {
            if let Some(rest) = line.strip_prefix("TracerPid:") {
                return rest.trim().parse::<i32>().map(|pid| pid != 0).unwrap_or(false);
            }
        }
    }
    false
}

#[cfg(windows)]
fn debugger_present() -> bool {
    extern "system" {
        fn IsDebuggerPresent() -> i32;
    }
    unsafe { IsDebuggerPresent() != 0 }
}

#[cfg(not(any(target_os = "linux", windows)))]
fn debugger_present() -> bool {
    false
}

fn stderr_flush(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "os.stderr.flush", &args, 0)?;
    std::io::stderr()
        .flush()
        .map_err(|e| rt.fail(format!("os.stderr.flush: {}", e)))?;
    Ok(Value::Null)
}

fn stderr_isatty(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "os.stderr.isAtty", &args, 0)?;
    Ok(Value::Bool(std::io::stderr().is_terminal()))
}

fn stderr_write(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "os.stderr.write", &args, 1)?;
    let s = want_str(rt, &args[0], "text")?;
    let mut out = std::io::stderr().lock();
    out.write_all(s.as_bytes())
        .and_then(|_| out.flush())
        .map_err(|e| rt.fail(format!("os.stderr.write: {}", e)))?;
    Ok(Value::Int(s.chars().count() as i64))
}

fn stderr_writelines(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "os.stderr.writelines", &args, 1)?;
    let items = collect_iterable(rt, &args[0])?;
    let mut buffer = String::new();
    for item in &items {
        buffer.push_str(&want_str(rt, item, "os.stderr.writelines item")?);
    }
    let mut out = std::io::stderr().lock();
    out.write_all(buffer.as_bytes())
        .and_then(|_| out.flush())
        .map_err(|e| rt.fail(format!("os.stderr.writelines: {}", e)))?;
    Ok(Value::Null)
}

fn stdin_isatty(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "os.stdin.isAtty", &args, 0)?;
    Ok(Value::Bool(std::io::stdin().is_terminal()))
}

fn stdin_read(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "os.stdin.read", &args, 0)?;
    let mut data = String::new();
    std::io::stdin()
        .read_to_string(&mut data)
        .map_err(|e| rt.fail(format!("os.stdin.read: {}", e)))?;
    Ok(Value::str(data))
}

fn stdin_read_lines(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "os.stdin.readlines", &args, 0)?;
    let mut line = String::new();
    let n = std::io::stdin()
        .read_line(&mut line)
        .map_err(|e| rt.fail(format!("os.stdin.readlines: {}", e)))?;
    if n == 0 {
        return Ok(Value::Null);
    }
    while line.ends_with('\n') || line.ends_with('\r') {
        line.pop();
    }
    Ok(Value::str(line))
}

fn terminal_size_from_env() -> (u16, u16) {
    let w = env::var("COLUMNS").ok().and_then(|s| s.trim().parse::<u16>().ok()).filter(|&n| n > 0).unwrap_or(80);
    let h = env::var("LINES").ok().and_then(|s| s.trim().parse::<u16>().ok()).filter(|&n| n > 0).unwrap_or(24);
    (w, h)
}

#[cfg(unix)]
fn terminal_size(fd: i32) -> Option<(u16, u16)> {
    use std::os::raw::{c_int, c_ulong};

    #[repr(C)]
    struct Winsize {
        ws_row: u16,
        ws_col: u16,
        ws_xpixel: u16,
        ws_ypixel: u16,
    }

    extern "C" {
        fn ioctl(fd: c_int, request: c_ulong, ...) -> c_int;
    }

    #[cfg(target_os = "linux")]
    const TIOCGWINSZ: c_ulong = 0x5413;
    #[cfg(not(target_os = "linux"))]
    const TIOCGWINSZ: c_ulong = 0x4008_7468;

    let mut ws = Winsize { ws_row: 0, ws_col: 0, ws_xpixel: 0, ws_ypixel: 0 };
    let rc = unsafe { ioctl(fd, TIOCGWINSZ, &mut ws as *mut Winsize) };
    if rc == 0 && ws.ws_col > 0 && ws.ws_row > 0 {
        Some((ws.ws_col, ws.ws_row))
    } else {
        None
    }
}

#[cfg(windows)]
fn terminal_size(fd: i32) -> Option<(u16, u16)> {
    use std::ffi::c_void;

    #[repr(C)]
    struct Coord {
        x: i16,
        y: i16,
    }
    #[repr(C)]
    struct SmallRect {
        left: i16,
        top: i16,
        right: i16,
        bottom: i16,
    }
    #[repr(C)]
    struct ConsoleScreenBufferInfo {
        size: Coord,
        cursor: Coord,
        attrs: u16,
        window: SmallRect,
        max_window: Coord,
    }

    extern "system" {
        fn GetStdHandle(id: u32) -> *mut c_void;
        fn GetConsoleScreenBufferInfo(handle: *mut c_void, info: *mut ConsoleScreenBufferInfo) -> i32;
    }

    let handle_id = match fd {
        0 => 0xFFFF_FFF6u32, // STD_INPUT_HANDLE
        2 => 0xFFFF_FFF4u32, // STD_ERROR_HANDLE
        _ => 0xFFFF_FFF5u32, // STD_OUTPUT_HANDLE
    };
    let handle = unsafe { GetStdHandle(handle_id) };
    let mut info: ConsoleScreenBufferInfo = unsafe { std::mem::zeroed() };
    let ok = unsafe { GetConsoleScreenBufferInfo(handle, &mut info) };
    if ok != 0 {
        let w = (info.window.right - info.window.left + 1).max(0) as u16;
        let h = (info.window.bottom - info.window.top + 1).max(0) as u16;
        if w > 0 && h > 0 {
            return Some((w, h));
        }
    }
    None
}

#[cfg(not(any(unix, windows)))]
fn terminal_size(_fd: i32) -> Option<(u16, u16)> {
    None
}

fn stdout_terminal_size(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "os.stdout.terminalSize", &args, 0)?;
    let (w, h) = terminal_size(1).unwrap_or_else(terminal_size_from_env);
    Ok(Value::array(vec![Value::Int(w as i64), Value::Int(h as i64)]))
}

#[derive(Default)]
struct MemInfo {
    total: u64,
    available: u64,
    free: u64,
    buffers: u64,
    cached: u64,
    swap_total: u64,
    swap_free: u64,
}

#[cfg(target_os = "linux")]
fn platform_memory_info() -> Option<MemInfo> {
    let text = fs::read_to_string("/proc/meminfo").ok()?;
    let mut info = MemInfo::default();
    for line in text.lines() {
        let mut parts = line.split_whitespace();
        let Some(key) = parts.next() else { continue };
        let value: u64 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
        let bytes = value.saturating_mul(1024);
        match key {
            "MemTotal:" => info.total = bytes,
            "MemAvailable:" => info.available = bytes,
            "MemFree:" => info.free = bytes,
            "Buffers:" => info.buffers = bytes,
            "Cached:" => info.cached = bytes,
            "SwapTotal:" => info.swap_total = bytes,
            "SwapFree:" => info.swap_free = bytes,
            _ => {}
        }
    }
    if info.total == 0 {
        return None;
    }
    if info.available == 0 {
        info.available = info.free.saturating_add(info.buffers).saturating_add(info.cached);
    }
    Some(info)
}

#[cfg(windows)]
fn platform_memory_info() -> Option<MemInfo> {
    #[repr(C)]
    struct MemoryStatusEx {
        length: u32,
        memory_load: u32,
        total_phys: u64,
        avail_phys: u64,
        total_page_file: u64,
        avail_page_file: u64,
        total_virtual: u64,
        avail_virtual: u64,
        avail_extended_virtual: u64,
    }

    extern "system" {
        fn GlobalMemoryStatusEx(buffer: *mut MemoryStatusEx) -> i32;
    }

    let mut status: MemoryStatusEx = unsafe { std::mem::zeroed() };
    status.length = std::mem::size_of::<MemoryStatusEx>() as u32;
    let ok = unsafe { GlobalMemoryStatusEx(&mut status) };
    if ok == 0 {
        return None;
    }
    let swap_total = status.total_page_file.saturating_sub(status.total_phys);
    let swap_avail = status.avail_page_file.saturating_sub(status.avail_phys);
    Some(MemInfo {
        total: status.total_phys,
        available: status.avail_phys,
        free: status.avail_phys,
        buffers: 0,
        cached: 0,
        swap_total,
        swap_free: swap_avail,
    })
}

#[cfg(target_os = "macos")] // dont tested but should work (i dont have a Mac luckily) [TODO]
fn platform_memory_info() -> Option<MemInfo> {
    use std::ffi::c_void;

    extern "C" {
        fn sysctlbyname(
            name: *const i8,
            oldp: *mut c_void,
            oldlenp: *mut usize,
            newp: *const c_void,
            newlen: usize,
        ) -> i32;
    }

    let name = b"hw.memsize\0";
    let mut total: u64 = 0;
    let mut len = std::mem::size_of::<u64>();
    let rc = unsafe {
        sysctlbyname(
            name.as_ptr() as *const i8,
            &mut total as *mut u64 as *mut c_void,
            &mut len,
            std::ptr::null(),
            0,
        )
    };
    if rc != 0 || total == 0 {
        return None;
    }
    Some(MemInfo { total, available: total, free: total, ..Default::default() })
}

#[cfg(not(any(target_os = "linux", windows, target_os = "macos")))]
fn platform_memory_info() -> Option<MemInfo> {
    None
}

fn os_virtual_memory(rt: &mut Runtime, args: Vec<Value>) -> ExecResult<Value> {
    exact(rt, "os.virtualMemory", &args, 0)?;
    let info = platform_memory_info().unwrap_or_default();
    let used = info.total.saturating_sub(info.available);
    let percent = if info.total > 0 {
        (used as f64 / info.total as f64) * 100.0
    } else {
        0.0
    };
    let mut d = Dict::new();
    d.insert(Key::Str(Rc::from("total")), Value::Int(info.total as i64));
    d.insert(Key::Str(Rc::from("free")), Value::Int(info.free as i64));
    d.insert(Key::Str(Rc::from("available")), Value::Int(info.available as i64));
    d.insert(Key::Str(Rc::from("used")), Value::Int(used as i64));
    d.insert(Key::Str(Rc::from("percent")), Value::Float(percent));
    d.insert(Key::Str(Rc::from("buffers")), Value::Int(info.buffers as i64));
    d.insert(Key::Str(Rc::from("cached")), Value::Int(info.cached as i64));
    d.insert(Key::Str(Rc::from("swapTotal")), Value::Int(info.swap_total as i64));
    d.insert(Key::Str(Rc::from("swapFree")), Value::Int(info.swap_free as i64));
    d.insert(
        Key::Str(Rc::from("swapUsed")),
        Value::Int(info.swap_total.saturating_sub(info.swap_free) as i64),
    );
    Ok(Value::dict(d))
}