use anu::gpu_sm61::{
    CudaSm61Backend, ExecutionPath, GpuKernel, PTX_SM_61_XOR, detect_cuda_sm61, scalar_xor_u32,
    xor_u32, xor_u32_with_backend,
};

struct NoCudaRuntime;

impl GpuKernel for NoCudaRuntime {
    fn xor_u32(&self, _: &[u32], _: u32) -> Result<Vec<u32>, String> {
        Err("CUDA runtime deliberately unavailable in fallback regression".to_owned())
    }
}

#[test]
fn generated_ptx_declares_sm61_and_bounds_checks_each_lane() {
    assert!(PTX_SM_61_XOR.contains(".target sm_61"));
    assert!(PTX_SM_61_XOR.contains(".address_size 64"));
    assert!(PTX_SM_61_XOR.contains("setp.ge.u32"));
    assert!(PTX_SM_61_XOR.contains("xor.b32"));
}

#[test]
fn unavailable_cuda_fails_closed_to_exact_cpu_result() {
    let input = [0, 1, u32::MAX, 0x1234_5678, 0x8000_0000];
    let report = xor_u32_with_backend(&input, 0xa5a5_5a5a, &NoCudaRuntime);
    assert_eq!(report.path, ExecutionPath::CpuFallback);
    assert_eq!(report.values, scalar_xor_u32(&input, 0xa5a5_5a5a));
    assert_eq!(
        report.fallback_reason.as_deref(),
        Some("CUDA runtime deliberately unavailable in fallback regression")
    );
}

#[test]
fn cuda_sm61_result_matches_cpu_or_reports_safe_fallback() {
    let input = (0..4099u32)
        .map(|index| index.wrapping_mul(2_654_435_761))
        .collect::<Vec<_>>();
    let mask = 0xa5a5_5a5a;
    let device = detect_cuda_sm61();
    let report = xor_u32(&input, mask);
    assert_eq!(report.values, scalar_xor_u32(&input, mask));
    if let Ok(device) = device {
        assert!(
            device.compute_major > 6 || (device.compute_major == 6 && device.compute_minor >= 1)
        );
        assert_eq!(
            report.path,
            ExecutionPath::CudaSm61,
            "detected CUDA device {device:?}, but execution fell back: {:?}",
            report.fallback_reason
        );
        assert_eq!(report.fallback_reason, None);
        eprintln!(
            "CUDA parity: device {} compute {}.{}; {} elements",
            device.ordinal,
            device.compute_major,
            device.compute_minor,
            input.len()
        );
    } else {
        assert_eq!(report.path, ExecutionPath::CpuFallback);
        assert!(report.fallback_reason.is_some());
        eprintln!(
            "CUDA unavailable; verified CPU fallback: {:?}",
            report.fallback_reason
        );
    }
}

#[test]
fn empty_input_does_not_initialize_or_require_cuda() {
    let report = xor_u32(&[], 17);
    assert_eq!(report.path, ExecutionPath::CpuFallback);
    assert!(report.values.is_empty());
    assert!(report.fallback_reason.is_some());
}

#[test]
fn wrong_gpu_output_length_uses_cpu_fallback() {
    struct WrongLength;
    impl GpuKernel for WrongLength {
        fn xor_u32(&self, _: &[u32], _: u32) -> Result<Vec<u32>, String> {
            Ok(Vec::new())
        }
    }

    let input = [7, 9, 11];
    let report = xor_u32_with_backend(&input, 3, &WrongLength);
    assert_eq!(report.path, ExecutionPath::CpuFallback);
    assert_eq!(report.values, scalar_xor_u32(&input, 3));
    assert!(
        report
            .fallback_reason
            .as_deref()
            .unwrap()
            .contains("returned 0 values")
    );
}

#[test]
fn cuda_backend_is_the_production_dispatcher() {
    let backend = CudaSm61Backend;
    let input = [1, 2, 3, 4];
    let report = xor_u32_with_backend(&input, 0xff, &backend);
    assert_eq!(report.values, scalar_xor_u32(&input, 0xff));
}
