use std::process::ExitCode;

use calculatorcli::i18n::Lang;
use calculatorcli::{cli, gui};

fn main() -> ExitCode {
    #[cfg(windows)]
    prepare_windows_console();

    let args: Vec<String> = std::env::args().skip(1).collect();

    if args.iter().any(|a| a == "--help" || a == "-h") {
        print_help();
        return ExitCode::SUCCESS;
    }

    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("calculatorcli {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }

    // Persian is the default; --en (or --lang=en) switches the whole app to
    // English, --fa forces Persian back on.
    let mut lang = Lang::Fa;
    for argument in &args {
        if argument == "--en" || argument == "--english" {
            lang = Lang::En;
        } else if argument == "--fa" || argument == "--persian" {
            lang = Lang::Fa;
        } else if let Some(tag) = argument.strip_prefix("--lang=") {
            match Lang::from_tag(tag) {
                Some(parsed) => lang = parsed,
                None => {
                    eprintln!("Unsupported language tag: {tag} (use fa or en)");
                    return ExitCode::FAILURE;
                }
            }
        }
    }

    if args.iter().any(|a| a == "--cli") {
        return match cli::run(lang) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("CLI error: {error}");
                ExitCode::FAILURE
            }
        };
    }

    // On Windows a double-clicked Rust binary also opens a console window.
    // Detach it in GUI mode so users see just the app; `--cli` keeps it.
    #[cfg(windows)]
    detach_console();

    // Default: launch the native desktop GUI (Iced on Windows/macOS/Linux).
    match gui::run(lang) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("GUI error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn print_help() {
    println!(
        "Equation Solver \u{2014} native desktop app for Windows, macOS and Linux

Usage (installed binary):
  calculatorcli                   GUI in Persian (default)
  calculatorcli --en              GUI in English
  calculatorcli --cli             terminal calculator
  calculatorcli --cli --fa        terminal calculator in Persian
  calculatorcli --lang=fa|en      pick the language explicitly
  calculatorcli --version         print version
  calculatorcli --help            show this help

Running from source on any OS: cargo run -- [options]"
    );
}

/// Windows GUI mode: drop the console window that Windows creates for .exe
/// files, so double-clicking the app does not leave a black terminal behind.
#[cfg(windows)]
fn detach_console() {
    unsafe extern "system" {
        fn FreeConsole() -> i32;
    }
    unsafe {
        let _ = FreeConsole();
    }
}

/// Windows: make the console UTF-8 (Persian text) and enable virtual-terminal
/// processing so the CLI's ANSI colours work in cmd.exe and PowerShell too.
/// Modern Windows Terminal already does both; this is a no-op elsewhere.
#[cfg(windows)]
fn prepare_windows_console() {
    const STD_OUTPUT_HANDLE: u32 = u32::MAX - 10; // -11i32
    const ENABLE_VIRTUAL_TERMINAL_PROCESSING: u32 = 0x0004;
    const CP_UTF8: u32 = 65001;

    unsafe extern "system" {
        fn GetStdHandle(n_std_handle: u32) -> *mut std::ffi::c_void;
        fn GetConsoleMode(handle: *mut std::ffi::c_void, mode: *mut u32) -> i32;
        fn SetConsoleMode(handle: *mut std::ffi::c_void, mode: u32) -> i32;
        fn SetConsoleOutputCP(code_page: u32) -> i32;
    }

    unsafe {
        let _ = SetConsoleOutputCP(CP_UTF8);
        let handle = GetStdHandle(STD_OUTPUT_HANDLE);
        if handle.is_null() || handle == usize::MAX as *mut std::ffi::c_void {
            return; // redirected output / no console
        }
        let mut mode = 0u32;
        if GetConsoleMode(handle, &mut mode) != 0 {
            let _ = SetConsoleMode(handle, mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING);
        }
    }
}
