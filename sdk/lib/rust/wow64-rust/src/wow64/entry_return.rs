//! What a 32-bit program's entry point returns to. The value it returns ends the thread, and the
//! process with it when that was the last one, as on Windows.

pub(crate) const SIZE: usize = 19;

/// i386 code: `exit_thread(eax)`, and `exit_process(eax)` if that comes back, which ntdll's
/// RtlExitUserThread does in the last thread. Both are stdcall functions of the 32-bit ntdll.
pub(crate) fn code(exit_thread: u32, exit_process: u32) -> [u8; SIZE] {
    let [a, b, c, d] = exit_thread.to_le_bytes();
    let [e, f, g, h] = exit_process.to_le_bytes();
    [
        0x89, 0xC6, // mov esi, eax
        0x56, // push esi
        0xB8, a, b, c, d, // mov eax, exit_thread
        0xFF, 0xD0, // call eax
        0x56, // push esi
        0xB8, e, f, g, h, // mov eax, exit_process
        0xFF, 0xD0, // call eax
        0xF4, // hlt
    ]
}

#[cfg(test)]
mod tests {
    #[test]
    fn both_addresses_are_in_place() {
        let code = super::code(0x7E00_1234, 0x7E00_5678);
        assert_eq!(code[4..8], [0x34, 0x12, 0x00, 0x7E]);
        assert_eq!(code[12..16], [0x78, 0x56, 0x00, 0x7E]);
        // Each load is followed by a call through eax.
        assert_eq!((code[3], &code[8..10]), (0xB8, &[0xFF, 0xD0][..]));
        assert_eq!((code[11], &code[16..18]), (0xB8, &[0xFF, 0xD0][..]));
    }
}
