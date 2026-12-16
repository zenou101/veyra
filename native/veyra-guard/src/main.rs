#![cfg_attr(windows, windows_subsystem = "windows")]

use veyra_guard::{args, guard};

fn real_main() -> i32 {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let Some(options) = args::parse(&argv) else {
        #[cfg(windows)]
        veyra_guard::win::log_line("Guard started without the required arguments; nothing to do.");
        return guard::EXIT_BAD_ARGS;
    };

    #[cfg(windows)]
    {
        let mut host = veyra_guard::win::WinHost::new();
        guard::run(&mut host, &options)
    }
    #[cfg(not(windows))]
    {
        let _ = options;
        guard::EXIT_UNEXPECTED
    }
}

fn main() {
    let code = match std::panic::catch_unwind(real_main) {
        Ok(code) => code,
        Err(_) => {
            #[cfg(windows)]
            veyra_guard::win::log_line("Guard failed unexpectedly: a panic occurred.");
            guard::EXIT_UNEXPECTED
        }
    };
    std::process::exit(code);
}
