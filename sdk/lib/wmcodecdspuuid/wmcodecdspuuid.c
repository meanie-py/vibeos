/* wmcodecdspuuid: storage for every GUID wmcodecdsp.idl declares (CLSIDs of the
 * Windows Media codec DMOs/MFTs), as Wine's static library of the same name. */
#include <stdarg.h>
#include "windef.h"
#include "winbase.h"
#include "objbase.h"
/* wmcodecdsp.idl imports these two; include them BEFORE initguid.h so their IIDs stay
 * declarations. Otherwise this library defines IID_IReferenceClock, IID_IMediaSeeking, ...
 * a second time beside strmiids/dmoguids, and the link guard refuses mf_winetest. */
#include "mediaobj.h"
#include "strmif.h"
#include "initguid.h"
#include "wmcodecdsp.h"
