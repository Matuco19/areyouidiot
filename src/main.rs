mod ast;
mod bigint;
mod builtin;
mod fast_hash;
mod fastvm;
mod format;
mod json;
mod lexer;
mod parser;
mod regex;
mod runtime;
mod sym;
mod value;

use std::env;
use std::fs;
use std::io::{self, IsTerminal, Read, Write};
use std::path::{Path, PathBuf};
use std::process;

use parser::{parse_program_all, ParseError};
use runtime::{Runtime, Signal};

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn help_text() -> String {
    format!(
        "areyouidiot {VERSION} - just a simple toy language\n\
        \n\
        USAGE:\n\
        areyouidiot [options] [file.ayi] [script args...]\n\
        areyouidiot          start the interactive REPL\n\
        \n\
        OPTIONS:\n\
        -h, --help           show this help\n\
        -v, --version        show the version\n\
        \n\
        REPL COMMANDS:\n\
        :help                show REPL help\n\
        :load <file.ayi>     run a file in the current session\n\
        :vars                list global variables\n\
        :reset               clear all variables and functions\n\
        :quit                exit the REPL\n\
        \n\
        "
    )
}

fn report_runtime_error(rt: &Runtime, err: Signal) -> i32 {
    match err {
        Signal::Error(v) => {
            eprintln!("error: {}", v.display());
            if let Some(loc) = rt.last_error() {
                if loc.line > 0 {
                    let num = loc.line.to_string();
                    let pad = " ".repeat(num.len());
                    eprintln!("  --> {}:{}:{}", loc.file, loc.line, loc.col);
                    eprintln!("{} |", pad);
                    eprintln!("{} | {}", num, loc.source_line);
                    eprintln!("{} | {}^", pad, " ".repeat(loc.col.saturating_sub(1)));
                }
            }
        }
        Signal::Return(_) => eprintln!("error: 'return' outside function"),
        Signal::Break => eprintln!("error: 'break' outside loop"),
        Signal::Continue => eprintln!("error: 'continue' outside loop"),
    }
    let _ = io::stdout().flush();
    1
}

fn source_line_text<'a>(src: &'a str, line: usize) -> Option<&'a str> {
    if line == 0 {
        return None;
    }
    src.split('\n')
        .map(|l| l.strip_suffix('\r').unwrap_or(l))
        .nth(line - 1)
}

fn format_syntax_errors(src_name: &str, src: &str, errors: &[ParseError]) -> String {
    let mut out = String::new();
    for e in errors {
        out.push_str(&format!(
            "{}:{}:{}: syntax error: {}\n",
            src_name, e.line, e.col, e.msg
        ));
        if let Some(text) = source_line_text(src, e.line) {
            let num = e.line.to_string();
            let pad = " ".repeat(num.len());
            out.push_str(&format!("{} |\n", pad));
            out.push_str(&format!("{} | {}\n", num, text));
            out.push_str(&format!(
                "{} | {}^\n",
                pad,
                " ".repeat(e.col.saturating_sub(1))
            ));
        }
    }
    let n = errors.len();
    if n == 1 {
        out.push_str("error: 1 syntax error found\n");
    } else {
        out.push_str(&format!("error: {} syntax errors found\n", n));
    }
    out
}

fn run_source(rt: &mut Runtime, src: &str, src_name: &str) -> Result<(), i32> {
    let stmts = match parse_program_all(src, 1) {
        Ok(s) => s,
        Err(errors) => {
            eprint!("{}", format_syntax_errors(src_name, src, &errors));
            return Err(1);
        }
    };
    rt.set_source(src_name, src);
    match rt.exec_program(&stmts) {
        Ok(()) => Ok(()),
        Err(sig) => Err(report_runtime_error(rt, sig)),
    }
}

fn load_into_repl(rt: &mut Runtime, path: &str) {
    let p = PathBuf::from(path);
    let src = match fs::read_to_string(&p) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error: cannot read '{}': {}", path, e);
            return;
        }
    };
    let stmts = match parse_program_all(&src, 1) {
        Ok(s) => s,
        Err(errors) => {
            eprint!("{}", format_syntax_errors(path, &src, &errors));
            return;
        }
    };
    rt.set_source(path, &src);
    let base = if p.is_absolute() {
        p.parent().map(|x| x.to_path_buf())
    } else {
        env::current_dir().ok().map(|cwd| {
            cwd.join(&p)
                .parent()
                .map(|x| x.to_path_buf())
                .unwrap_or(cwd)
        })
    };
    let saved_len = rt.dir_stack.len();
    if let Some(base) = base {
        rt.dir_stack.push(base);
    }
    let result = rt.exec_program(&stmts);
    rt.dir_stack.truncate(saved_len);
    if let Err(sig) = result {
        report_runtime_error(rt, sig);
    }
}

fn repl_command(rt: &mut Runtime, line: &str) -> bool {
    let mut parts = line.splitn(2, char::is_whitespace);
    let cmd = parts.next().unwrap_or("");
    let rest = parts.next().unwrap_or("").trim();
    match cmd {
        ":quit" | ":exit" | ":q" => return true,
        ":help" | ":h" => {
            println!(
                "REPL commands:\n  :help             show this help\n  :load <file.ayi>  run a file in this session\n  :vars             list global variables\n  :reset            clear all variables and functions\n  :quit             exit"
            );
        }
        ":reset" => {
            *rt = Runtime::new(Vec::new(), None);
            println!("session reset");
        }
        ":vars" => {
            let mut vars = rt.globals.snapshot();
            vars.sort_by(|a, b| a.0.cmp(&b.0));
            if vars.is_empty() {
                println!("(no variables)");
            }
            for (k, v) in vars {
                println!("{} = {}", k, v.repr());
            }
        }
        ":load" => {
            if rest.is_empty() {
                eprintln!("usage: :load <file.ayi>");
            } else {
                load_into_repl(rt, rest);
            }
        }
        _ => eprintln!("unknown REPL command '{}'; type :help", cmd),
    }
    false
}

fn run_repl(rt: &mut Runtime) -> i32 {
    let interactive = io::stdin().is_terminal();
    if interactive {
        println!(
            "areyouidiot {} - type :help for commands, :quit to exit",
            VERSION
        );
    }
    let mut buffer = String::new();
    let stdin = io::stdin();
    loop {
        if interactive {
            let prompt = if buffer.is_empty() { ">>> " } else { "... " };
            print!("{}", prompt);
            let _ = io::stdout().flush();
        }
        let mut line = String::new();
        match stdin.read_line(&mut line) {
            Ok(0) => {
                if !buffer.trim().is_empty() {
                    match parse_program_all(&buffer, 1) {
                        Ok(stmts) => {
                            rt.set_source("<repl>", &buffer);
                            if let Err(sig) = rt.exec_repl(&stmts) {
                                report_runtime_error(rt, sig);
                            }
                        }
                        Err(errors) => {
                            eprint!("{}", format_syntax_errors("<repl>", &buffer, &errors));
                        }
                    }
                }
                break;
            }
            Ok(_) => {}
            Err(e) => {
                eprintln!("error reading input: {}", e);
                return 1;
            }
        }
        if buffer.is_empty() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            if trimmed.starts_with(':') {
                if repl_command(rt, trimmed) {
                    break;
                }
                continue;
            }
        }
        buffer.push_str(&line);
        match parse_program_all(&buffer, 1) {
            Ok(stmts) => {
                let src = std::mem::take(&mut buffer);
                rt.set_source("<repl>", &src);
                if let Err(sig) = rt.exec_repl(&stmts) {
                    report_runtime_error(rt, sig);
                }
            }
            Err(errors) if errors[0].incomplete => {}
            Err(errors) => {
                eprint!("{}", format_syntax_errors("<repl>", &buffer, &errors));
                buffer.clear();
            }
        }
    }
    let _ = io::stdout().flush();
    0
}

fn real_main() -> i32 {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut i = 0usize;
    let mut file: Option<String> = None;
    let mut script_args: Vec<String> = Vec::new();

    while i < args.len() {
        let a = &args[i];
        match a.as_str() {
            "-h" | "--help" => {
                print!("{}", help_text());
                return 0;
            }
            "-v" | "--version" => {
                println!("areyouidiot {}", VERSION);
                return 0;
            }
            "--" => {
                i += 1;
                if i < args.len() {
                    file = Some(args[i].clone());
                    script_args = args[i..].to_vec();
                }
                break;
            }
            "-" => {
                file = Some("-".to_string());
                script_args = args[i..].to_vec();
                break;
            }
            other if other.starts_with('-') && other.len() > 1 => {
                eprintln!("error: unknown option '{}' (try --help)", other);
                return 2;
            }
            _ => {
                file = Some(a.clone());
                script_args = args[i..].to_vec();
                break;
            }
        }
    }

    match file {
        None => {
            let stdin_is_tty = io::stdin().is_terminal();
            if stdin_is_tty {
                let mut rt = Runtime::new(Vec::new(), None);
                run_repl(&mut rt)
            } else {
                let mut src = String::new();
                if let Err(e) = io::stdin().read_to_string(&mut src) {
                    eprintln!("error: cannot read stdin: {}", e);
                    return 1;
                }
                let mut rt = Runtime::new(Vec::new(), None);
                match run_source(&mut rt, &src, "<stdin>") {
                    Ok(()) => 0,
                    Err(code) => code,
                }
            }
        }
        Some(f) if f == "-" => {
            let mut src = String::new();
            if let Err(e) = io::stdin().read_to_string(&mut src) {
                eprintln!("error: cannot read stdin: {}", e);
                return 1;
            }
            let mut rt = Runtime::new(script_args, None);
            match run_source(&mut rt, &src, "<stdin>") {
                Ok(()) => 0,
                Err(code) => code,
            }
        }
        Some(path) => {
            let p = Path::new(&path);
            let src = match fs::read_to_string(p) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("error: cannot read '{}': {}", path, e);
                    return 1;
                }
            };
            let mut rt = Runtime::new(script_args, Some(p));
            match run_source(&mut rt, &src, &path) {
                Ok(()) => 0,
                Err(code) => code,
            }
        }
    }
}

fn main() {
    let code = real_main();
    let _ = io::stdout().flush();
    let _ = io::stderr().flush();
    process::exit(code);
}
