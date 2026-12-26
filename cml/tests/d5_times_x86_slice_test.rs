//! Generic x86 `imulq` substrate: перевіряє кодування та машинний словник без SENS dispatch.

use cml::machine_inst::{MachineInst, MachineItem, Provenance, X86Reg};
use cml::machine_substrate::{inst_to_sexp, parse_machine_program};

fn imul(dst: X86Reg, src: X86Reg) -> MachineInst {
    MachineInst::ImulRegReg {
        dst,
        src,
        provenance: Provenance::new(None, "test"),
    }
}

#[test]
fn imul_uses_native_encoding_and_gnu_syntax() {
    let inst = imul(X86Reg::Rcx, X86Reg::Rdx);
    // imulq %rdx, %rcx = REX.W 0F AF /r, modrm 11 001 010
    assert_eq!(inst.encode_bytes(), vec![0x48, 0x0F, 0xAF, 0xCA]);
    assert_eq!(inst.print_gnu_asm(), "imulq %rdx, %rcx");
}

#[test]
fn imul_encodes_extended_registers_with_rex_r_and_b() {
    let inst = imul(X86Reg::R9, X86Reg::R10);
    // REX.W+R+B, 0F AF, modrm 11 001 010
    assert_eq!(inst.encode_bytes(), vec![0x4D, 0x0F, 0xAF, 0xCA]);
    assert_eq!(inst.print_gnu_asm(), "imulq %r10, %r9");
}

#[test]
fn imul_survives_substrate_roundtrip() {
    let parsed = parse_machine_program("(x86 imul-reg-reg rcx rdx)").expect("розбір");
    assert_eq!(parsed.len(), 1);
    match &parsed[0] {
        MachineItem::Inst(inst) => {
            assert_eq!(inst_to_sexp(inst), "(x86 imul-reg-reg rcx rdx)");
            assert_eq!(inst.encode_bytes(), vec![0x48, 0x0F, 0xAF, 0xCA]);
        }
        other => panic!("expected one instruction, got {other:?}"),
    }
}

#[test]
fn imul_substrate_rejects_wrong_arity() {
    assert!(parse_machine_program("(x86 imul-reg-reg rcx)").is_err());
}
