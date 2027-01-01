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
}
