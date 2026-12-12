/* rust_setjmp_shim.c -- hand-kept C trampolines for windowscodecs' libpng/libjpeg error paths.
 *
 * libpng and libjpeg report fatal errors by longjmp'ing back to a setjmp in the caller. A
 * jmp_buf cannot live in a Rust frame: setjmp "returns twice", which Rust has no way to
 * express, so the optimizer may keep values in registers that the second return clobbers.
 * Each guard below therefore owns the setjmp frame. It runs the Rust body (the C function's
 * code that FOLLOWS its setjmp) as a callback and reports which way control came back.
 *
 * longjmp crosses only Rust frames that hold nothing to drop (the bodies are C translations
 * with raw pointers and POD locals), and the libraries' own frames, as it did in the C.
 * Not a translation reverted to C: the guarded code stays Rust; this file holds only the
 * setjmp frame. Prototypes use primitive C types so no module header is pulled in.
 */

#include <setjmp.h>
#include <png.h>

/* `if (setjmp(png_jmpbuf(png))) { <error path> }` followed by the guarded code.
 * Returns 0 if body ran to completion (its HRESULT in *hr), or 1 if libpng longjmp'd out of
 * it, in which case the caller runs the C's error path. *hr is untouched then. */
int __cdecl wincodecs_png_guard(png_structp png, long (__cdecl *body)(void *ctx), void *ctx,
                                long *hr)
{
    if (setjmp(png_jmpbuf(png)))
        return 1;
    *hr = body(ctx);
    return 0;
}

/* libjpeg's variant: the C keeps a local `jmp_buf jmpbuf`, stores it in cinfo.client_data,
 * and error_exit_fn longjmps through it. Here the jmp_buf is this frame's. body receives
 * its address and stores it in client_data where the C did, before the first libjpeg call.
 * Same return convention as wincodecs_png_guard. */
int __cdecl wincodecs_jmp_guard(long (__cdecl *body)(void *ctx, void *jmpbuf), void *ctx,
                                long *hr)
{
    jmp_buf jmpbuf;

    if (setjmp(jmpbuf))
        return 1;
    *hr = body(ctx, (void *)jmpbuf);
    return 0;
}

/* error_exit_fn's `longjmp(*(jmp_buf*)cinfo->client_data, 1)`. It never returns. */
__declspec(noreturn) void __cdecl wincodecs_longjmp(void *jmpbuf)
{
    longjmp(*(jmp_buf *)jmpbuf, 1);
}
