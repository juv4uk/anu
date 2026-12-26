mod compiler {
    include!(concat!(env!("OUT_DIR"), "/compiler.rs"));
}

fn main() {
    let status = compiler::cli::cli_main(
        compiler::cli::cli_system::command_name_length,
        compiler::cli::cli_system::command_name_byte,
        compiler::cli::cli_system::count_arguments,
        compiler::cli::cli_system::argument_length,
        compiler::cli::cli_system::compile_source,
        compiler::cli::cli_system::compiled_output_length,
        compiler::cli::cli_system::compiled_output_byte,
        compiler::cli::cli_system::write_compiled_output,
        compiler::cli::cli_system::build_output,
        compiler::cli::cli_system::run_output,
        compiler::cli::cli_system::write_stderr_byte,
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
        assert_eq!(action(b"--compile-stdin", 2), 4);
        assert_eq!(action(b"check", 2), 1);
        assert_eq!(action(b"build", 3), 2);
        assert_eq!(action(b"run", 2), 3);
        assert_eq!(action(b"program.anu", 1), 3);
        assert_eq!(action(b"check", 1), 4);
        assert_eq!(action(b"unknown", 2), 5);
        assert!(compiler::cli::cli_path_is_supported(4096));
        assert!(!compiler::cli::cli_path_is_supported(4097));
        assert!(compiler::cli::cli_source_is_supported(262144));
        assert!(!compiler::cli::cli_source_is_supported(262145));
    }

    #[test]
    fn anu_cli_enforces_compiled_output_size_limit() {
        assert!(compiler::cli::cli_output_is_supported(262144));
        assert!(!compiler::cli::cli_output_is_supported(262145));
    }

    #[test]
    fn rust_host_enforces_source_size_limit() {
        assert!(compiler::cli::cli_system::source_is_supported(262144));
        assert!(!compiler::cli::cli_system::source_is_supported(262145));
    }

    #[test]
    fn rust_host_reads_only_one_byte_past_source_limit() {
        let mut supported = std::io::Cursor::new(vec![b'x'; 262144]);
        let source = compiler::cli::cli_system::read_limited_source(&mut supported)
            .expect("read supported source");
        assert_eq!(source.len(), 262144);
        assert_eq!(supported.position(), 262144);

        let mut oversized = std::io::Cursor::new(vec![b'x'; 262144 * 4]);
        let source = compiler::cli::cli_system::read_limited_source(&mut oversized)
            .expect("read oversized source prefix");
        assert_eq!(source.len(), 262145);
        assert_eq!(oversized.position(), 262145);
    }

    #[test]
    fn anu_cli_validates_linux_elf_headers() {
        assert!(compiler::cli::cli_output_is_elf(4, 127, b'E', b'L', b'F'));
        assert!(!compiler::cli::cli_output_is_elf(3, 127, b'E', b'L', b'F'));
        assert!(!compiler::cli::cli_output_is_elf(4, 0, b'E', b'L', b'F'));
    }

    #[test]
    fn anu_cli_maps_missing_run_status_to_failure() {
        assert_eq!(compiler::cli::cli_run_status(-1), 1);
        assert_eq!(compiler::cli::cli_run_status(0), 0);
        assert_eq!(compiler::cli::cli_run_status(23), 23);
    }
}
