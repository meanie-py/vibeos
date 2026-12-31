/*
 * hello32.exe — the i386 guest for WoW64 Phase C (docs/engineering/wow64-plan.md).
 * Built with the llvm-mingw i686 target, no CRT, no imports: a minimal valid
 * i386 PE the WoW64 bootstrap chain can launch on an arm64 host.
 */

/* The value that an entry point returns becomes the exit code of the process. */
int start(void) /* cdecl: i386 symbol is _start, matching -Wl,-e,_start */
{
    return 0x600D;
}
