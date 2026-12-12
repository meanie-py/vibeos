/* DO NOT USE THE PRECOMPILED HEADER FOR THIS FILE! */

/*
 * ReactOS only. Wine 11.x moved d3dx9's WIC pixel-format and container GUID
 * table into d3dx_helpers.c and relies on Wine's libuuid to define them; our
 * uuid library only carries wincodec.idl's interface IIDs. Same file as
 * d3dx10_43's guid.c.
 */

#include <stdarg.h>

#define WIN32_NO_STATUS
#define _INC_WINDOWS
#define COM_NO_WINDOWS_H

#include <windef.h>
#include <winbase.h>
#include <wingdi.h>
#include <objbase.h>
#include <initguid.h>
#include <wincodecsdk.h>

/* NO CODE HERE, THIS IS JUST REQUIRED FOR THE GUID DEFINITIONS */
