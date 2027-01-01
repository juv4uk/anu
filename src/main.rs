#[cfg_attr(anu_native_selfhosted, allow(dead_code))]
#[allow(clippy::all)]
mod compiler {
    include!(concat!(env!("OUT_DIR"), "/compiler.rs"));
}

#[cfg(anu_native_selfhosted)]
const SELF_HOSTED_COMPILER: &[u8] = include_bytes!(env!("ANU_SELF_HOSTED_COMPILER"));

fn main() {
    let status = compiler::cli::cli_main(
        compiler::cli::cli_system::command_name_length,
        compiler::cli::cli_system::command_name_byte,
        compiler::cli::cli_system::count_arguments,
        compiler::cli::cli_system::argument_length,
        compiler::cli::cli_system::compile_source,
        compiler::cli::cli_system::compiled_output_status,
        compiler::cli::cli_system::compiled_output_length,
        compiler::cli::cli_system::compiled_output_byte,
        compiler::cli::cli_system::write_compiled_output,
        compiler::cli::cli_system::build_output,
        compiler::cli::cli_system::run_output,
        compiler::cli::cli_system::write_stderr_byte,
        compiler::cli::cli_system::compile_stdin,
        compiler::cli::cli_system::run_tests,
    );
    std::process::exit(status);
}

#[cfg(test)]
mod tests {
    use super::compiler;

    fn failed_compile_command_length() -> usize {
        5
    }

    fn failed_compile_command_byte(index: usize) -> u8 {
        b"check".get(index).copied().unwrap_or(0)
    }

    fn failed_compile_argument_count() -> usize {
        2
    }

    fn failed_compile_argument_length(_: usize) -> usize {
        1
    }

    fn failed_compile_source(_: usize) -> bool {
        true
    }

    fn failed_compile_status() -> i32 {
        1
    }

    fn valid_elf_length() -> usize {
        4
    }

    fn valid_elf_byte(index: usize) -> u8 {
        match index {
            0 => 127,
            1 => b'E',
            2 => b'L',
            3 => b'F',
            _ => 0,
        }
    }

    fn unused_cli_callback() -> i32 {
        0
    }

    fn unused_cli_output(_: usize) -> bool {
        true
    }

    fn unused_cli_stderr(_: u8) -> i32 {
        0
    }

    fn unused_cli_input() -> i32 {
        0
    }

    #[test]
    fn rust_host_reads_only_one_byte_past_source_limit() {
        let mut supported = std::io::Cursor::new(vec![b'x'; 393216]);
        let source = compiler::cli::cli_system::read_limited_source(&mut supported)
            .expect("read supported source");
        assert_eq!(source.len(), 393216);
        assert_eq!(supported.position(), 393216);

        let mut oversized = std::io::Cursor::new(vec![b'x'; 393216 * 4]);
        let source = compiler::cli::cli_system::read_limited_source(&mut oversized)
            .expect("read oversized source prefix");
        assert_eq!(source.len(), 393217);
        assert_eq!(oversized.position(), 393217);
    }

    #[test]
    fn run_timeout_requires_a_positive_integer_millisecond_value() {
        use std::time::Duration;

        assert_eq!(compiler::cli::cli_system::parse_run_timeout(None), Ok(None));
        assert_eq!(
            compiler::cli::cli_system::parse_run_timeout(Some("25")),
            Ok(Some(Duration::from_millis(25)))
        );
        assert!(compiler::cli::cli_system::parse_run_timeout(Some("0")).is_err());
        assert!(compiler::cli::cli_system::parse_run_timeout(Some("1.5")).is_err());
        assert!(
            compiler::cli::cli_system::parse_run_timeout(Some("999999999999999999999999")).is_err()
        );
    }

    #[test]
    fn compile_timeout_requires_a_positive_integer_millisecond_value() {
        use std::time::Duration;

        assert_eq!(
            compiler::cli::cli_system::parse_compile_timeout(None),
            Ok(None)
        );
        assert_eq!(
            compiler::cli::cli_system::parse_compile_timeout(Some("25")),
            Ok(Some(Duration::from_millis(25)))
        );
        assert!(compiler::cli::cli_system::parse_compile_timeout(Some("0")).is_err());
        assert!(compiler::cli::cli_system::parse_compile_timeout(Some("1.5")).is_err());
        assert!(
            compiler::cli::cli_system::parse_compile_timeout(Some("999999999999999999999999"))
                .is_err()
        );
    }

    #[test]
    fn memory_limit_requires_a_positive_integer_byte_value() {
        assert_eq!(
            compiler::cli::cli_system::parse_memory_limit(None),
            Ok(None)
        );
        assert_eq!(
            compiler::cli::cli_system::parse_memory_limit(Some("4096")),
            Ok(Some(4096))
        );
        assert!(compiler::cli::cli_system::parse_memory_limit(Some("0")).is_err());
        assert!(compiler::cli::cli_system::parse_memory_limit(Some("1.5")).is_err());
        assert!(
            compiler::cli::cli_system::parse_memory_limit(Some("18446744073709551616")).is_err()
        );
    }

    #[test]
    fn run_stack_limit_requires_a_positive_integer_byte_value() {
        assert_eq!(
            compiler::cli::cli_system::parse_run_stack_limit(None),
            Ok(None)
        );
        assert_eq!(
            compiler::cli::cli_system::parse_run_stack_limit(Some("4096")),
            Ok(Some(4096))
        );
        assert!(compiler::cli::cli_system::parse_run_stack_limit(Some("0")).is_err());
        assert!(compiler::cli::cli_system::parse_run_stack_limit(Some("1.5")).is_err());
        assert!(
            compiler::cli::cli_system::parse_run_stack_limit(Some("18446744073709551616")).is_err()
        );
    }

    #[test]
    fn anu_cli_rejects_nonzero_compiler_status_even_with_valid_elf_output() {
        let status = compiler::cli::cli_main(
            failed_compile_command_length,
            failed_compile_command_byte,
            failed_compile_argument_count,
            failed_compile_argument_length,
            failed_compile_source,
            failed_compile_status,
            valid_elf_length,
            valid_elf_byte,
            unused_cli_callback,
            unused_cli_output,
            unused_cli_callback,
            unused_cli_stderr,
            unused_cli_input,
            unused_cli_callback,
        );
        assert_eq!(status, 1);
    }
}
