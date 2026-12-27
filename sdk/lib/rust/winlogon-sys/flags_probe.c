/* Not code. base/system/winlogon/CMakeLists.txt's `winlogon_bindgen_flags` object library names
 * this file so build.ninja carries one compile with the module's C flags;
 * generate_bindings.sh takes DEFINES/INCLUDES/FLAGS from it to parse wrapper.h. It is
 * never built. */
#include "wrapper.h"
