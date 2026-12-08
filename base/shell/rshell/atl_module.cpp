/*
 * rshell.dll's C++ ATL module object. misc.cpp is Rust now (rshell-rust), and with it went
 * the `CComModule gModule` whose CONSTRUCTOR set ATL's `_pModule`/`_pAtlModule`. The shellbars
 * classes linked into this DLL (CISFBand, CBandSite, CBandSiteMenu) are still C++, and every
 * `CComObject<T>` they create calls `_pAtlModule->Lock()` in its constructor, so without a C++
 * module here the Quick Launch band's CISFBand dereferenced NULL on creation. This object only
 * has to exist: Init() has nothing to read (no object map, no typelib), and rshell's
 * DllCanUnloadNow answers S_FALSE whatever the count. Delete it when shellbars is Rust.
 */
#define WIN32_NO_STATUS
#define _INC_WINDOWS
#define COM_NO_WINDOWS_H
#define COBJMACROS

#include <windef.h>
#include <winbase.h>
#include <ole2.h>

#include <atlbase.h>
#include <atlcom.h>

static CComModule gShellbarsModule;
