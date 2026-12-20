/* rust_varargs_shim.c — libwine's four C-variadic entry points, the one thing stable Rust
 * cannot define (`va_start` is legal only inside a variadic function; rust-lang/rust#44930).
 * Each is va_start + one call into its va_list twin in sdk/lib/rust/wine-rust/src/debug.rs;
 * the logic (channel flags, temp buffers, formats) is all Rust. A va_list is a char * on
 * i386, amd64 and arm64 Windows, so it crosses as one.
 */
#include <stdarg.h>
#include <stddef.h>

struct __wine_debug_channel;

extern int libwine_dbg_vprintf(const char *format, va_list args);
extern const char *libwine_dbg_vsprintf(const char *format, va_list args);
extern int libwine_dbg_vlog(int cls, struct __wine_debug_channel *channel, const char *file,
                            const char *func, int line, const char *format, va_list args);

int wine_dbg_printf(const char *format, ...)
{
    int ret;
    va_list args;
    va_start(args, format);
    ret = libwine_dbg_vprintf(format, args);
    va_end(args);
    return ret;
}

const char *wine_dbg_sprintf(const char *format, ...)
{
    const char *ret;
    va_list args;
    va_start(args, format);
    ret = libwine_dbg_vsprintf(format, args);
    va_end(args);
    return ret;
}

int wine_dbg_log(int cls, struct __wine_debug_channel *channel, const char *func,
                 const char *format, ...)
{
    int ret;
    va_list args;
    va_start(args, format);
    ret = libwine_dbg_vlog(cls, channel, NULL, func, 0, format, args);
    va_end(args);
    return ret;
}

int ros_dbg_log(int cls, struct __wine_debug_channel *channel, const char *file,
                const char *func, const int line, const char *format, ...)
{
    int ret;
    va_list args;
    va_start(args, format);
    ret = libwine_dbg_vlog(cls, channel, file, func, line, format, args);
    va_end(args);
    return ret;
}
