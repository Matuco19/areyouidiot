mod fast_hash;
mod sym;
mod bigint;
mod ast;
mod lexer;
mod parser;
mod value;
mod fastvm;
mod runtime;
mod builtin;

use std::env;
use std::io::{self, Write};
use std::process;

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn help_text() -> String {
    format!(
        "areyouidiot {VERSION} - the .ayi toy programming language\n\
        \n\
        USAGE:\n\
        Nothing for now.\n\
        \n\
        OPTIONS:\n\
        -h, --help           show this help\n\
        -v, --version        show the version\n\
        \n\
        "
    )
}

fn real_main() -> i32 {
    let args: Vec<String> = env::args().skip(1).collect();
    let i = 0usize;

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
            other if other.starts_with('-') && other.len() > 1 => {
                eprintln!("error: unknown option '{}' (try --help)", other);
                return 2;
            }
            _ => {
                break;
            }
        }
    }
    // todo: implement eval code sys

    return 0;
}

fn main() {
    let code = real_main();
    let _ = io::stdout().flush();
    let _ = io::stderr().flush();
    process::exit(code);
}
