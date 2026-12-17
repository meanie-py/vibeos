/* Not code. win32ss/CMakeLists.txt's `win32k_bindgen_flags` object library names this
 * file so build.ninja carries one compile with win32k's C flags; generate_bindings.sh
 * lifts DEFINES/INCLUDES/FLAGS from it to parse wrapper.h. It is never built. */
#include "wrapper.h"
