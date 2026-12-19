/* Host stand-in for wine/debug.h: the traces compile away. */
#define WINE_DEFAULT_DEBUG_CHANNEL(ch) struct __wine_unused_##ch
#define TRACE(...) do { } while (0)
#define FIXME(...) do { } while (0)
#define ERR(...) do { } while (0)
