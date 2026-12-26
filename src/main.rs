mod compiler {
    include!(concat!(env!("OUT_DIR"), "/compiler.rs"));
}

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let mut name = [0u8; 16];
    let length = if let Some(first) = arguments.first() {
        for (slot, byte) in name.iter_mut().zip(first.as_bytes()) {
            *slot = *byte;
        }
        first.len()
    } else {
        0
    };
    let status = compiler::cli::cli_main(
        &name,
        length,
        arguments.len(),
        compiler::cli::cli_system::check_source,
        compiler::cli::cli_system::build_source,
        compiler::cli::cli_system::run_source,
        compiler::cli::cli_system::write_cli_error,
        compiler::cli::cli_system::compile_stdin,
    );
    std::process::exit(status);
}

#[cfg(test)]
mod tests {
    use super::compiler;

    fn action(name: &[u8], argument_count: usize) -> u32 {
        let mut bytes = [0u8; 16];
        let mut i = 0usize;
        while i < name.len() && i < bytes.len() {
            bytes[i] = name[i];
            i += 1;
        }
        compiler::cli::cli_action(&bytes, name.len(), argument_count)
    }

    #[test]
    fn anu_cli_router_classifies_commands_and_argument_errors() {
        assert_eq!(compiler::cli::cli_action(&[0u8; 16], 0, 0), 0);
        assert_eq!(action(b"help", 1), 0);
        assert_eq!(action(b"--help", 1), 0);
        assert_eq!(action(b"--compile-stdin", 1), 6);
        assert_eq!(action(b"check", 2), 1);
        assert_eq!(action(b"build", 3), 2);
        assert_eq!(action(b"run", 2), 3);
        assert_eq!(action(b"program.anu", 1), 3);
        assert_eq!(action(b"check", 1), 4);
        assert_eq!(action(b"unknown", 2), 5);
    }
}
