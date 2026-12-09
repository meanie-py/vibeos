// rustconv-assembly: whole-tu
use crate::prelude::*;
use crate::winmm::lolvldrv::MMDRV_Install;
use core::ffi::c_void;
#[no_mangle]
pub unsafe extern "C" fn LoadRegistryMMEDrivers(key: *mut ::core::ffi::c_char) -> BOOL {
    let mut driver_count: INT = 0 as INT;
    let mut driver_index: INT = 0 as INT;
    let mut drivers_key: HKEY = ::core::ptr::null_mut::<HKEY__>();

    let mut value_name_length: DWORD = 256 as DWORD;
    let mut value_name: [::core::ffi::c_char; 256] = [0; 256];

    let mut value_data_length: DWORD = 256 as DWORD;
    let mut value_data: [::core::ffi::c_char; 256] = [0; 256];

    let mut wavemapper: [::core::ffi::c_char; 256] = [0; 256];
    let mut midimapper: [::core::ffi::c_char; 256] = [0; 256];

    let mut value_type: DWORD = 0;

    if RegOpenKeyA(HKEY_LOCAL_MACHINE as HKEY, key as LPCSTR, &mut drivers_key) != ERROR_SUCCESS as LSTATUS
    {
        WINE_TRACE!("ERROR: Could not open: HKEY_LOCAL_MACHINE\\%s\n", key);
        return 0 as BOOL;
    }

    while RegEnumValue(
        drivers_key,
        driver_index as DWORD,
        value_name.as_mut_ptr(),
        &mut value_name_length,
        ::core::ptr::null_mut::<DWORD>(),
        &mut value_type,
        value_data.as_mut_ptr() as LPBYTE,
        &mut value_data_length,
    ) == ERROR_SUCCESS as LSTATUS
    {
        let mut valid_driver: BOOL = FALSE as BOOL;
        let mut is_mapper: BOOL = FALSE as BOOL;

        if value_type == REG_SZ as DWORD {
            if _stricmp(
                b"wavemapper\0".as_ptr() as *const ::core::ffi::c_char,
                value_name.as_mut_ptr(),
            ) == 0
            {
                WINE_TRACE!("Found a Wave-mapper: %s\n", value_data.as_mut_ptr());
                strcpy(wavemapper.as_mut_ptr(), value_data.as_mut_ptr());
                is_mapper = TRUE as BOOL;
                driver_count += 1;
            } else if _stricmp(
                b"midimapper\0".as_ptr() as *const ::core::ffi::c_char,
                value_name.as_mut_ptr(),
            ) == 0
            {
                WINE_TRACE!("Found a MIDI-mapper: %s\n", value_data.as_mut_ptr());
                strcpy(midimapper.as_mut_ptr(), value_data.as_mut_ptr());
                is_mapper = TRUE as BOOL;
                driver_count += 1;
            } else if _strnicmp(
                b"wave\0".as_ptr() as *const ::core::ffi::c_char,
                value_name.as_mut_ptr(),
                4 as size_t,
            ) == 0
            {
                WINE_TRACE!("Found a Wave driver: %s\n", value_data.as_mut_ptr());
                valid_driver = TRUE as BOOL;
                driver_count += 1;
            } else if _strnicmp(
                b"midi\0".as_ptr() as *const ::core::ffi::c_char,
                value_name.as_mut_ptr(),
                4 as size_t,
            ) == 0
            {
                WINE_TRACE!("Found a MIDI driver: %s\n", value_data.as_mut_ptr());
                valid_driver = TRUE as BOOL;
                driver_count += 1;
            } else if _strnicmp(
                b"mixer\0".as_ptr() as *const ::core::ffi::c_char,
                value_name.as_mut_ptr(),
                5 as size_t,
            ) == 0
            {
                WINE_TRACE!("Found a mixer driver: %s\n", value_data.as_mut_ptr());
                valid_driver = TRUE as BOOL;
                driver_count += 1;
            } else if _strnicmp(
                b"aux\0".as_ptr() as *const ::core::ffi::c_char,
                value_name.as_mut_ptr(),
                4 as size_t,
            ) == 0
            {
                WINE_TRACE!("Found an aux driver: %s\n", value_data.as_mut_ptr());
                valid_driver = TRUE as BOOL;
                driver_count += 1;
            } else { WINE_TRACE!("Not supported: %s\n", value_data.as_mut_ptr()); }

            if valid_driver != 0 {
                if MMDRV_Install(
                    value_name.as_mut_ptr() as LPCSTR,
                    value_data.as_mut_ptr() as LPCSTR,
                    is_mapper,
                ) == 0
                {
                    WINE_TRACE!("FAILED when initializing %s\n", value_data.as_mut_ptr());
                }
            }
        } else { WINE_TRACE!("Invalid data format\n"); }

        value_name_length = 256 as DWORD;
        value_data_length = 256 as DWORD;
        memset(
            value_name.as_mut_ptr() as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            value_name_length as size_t,
        );
        memset(
            value_data.as_mut_ptr() as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            value_data_length as size_t,
        );

        driver_index += 1;
    }

    if *wavemapper.as_ptr() != 0 {
        if MMDRV_Install(
            b"wavemapper\0".as_ptr() as LPCSTR,
            wavemapper.as_mut_ptr() as LPCSTR,
            TRUE as BOOL,
        ) == 0
        {
            WINE_TRACE!("FAILED when initializing %s\n", wavemapper.as_mut_ptr());
        }
    }

    if *midimapper.as_ptr() != 0 {
        if MMDRV_Install(
            b"midimapper\0".as_ptr() as LPCSTR,
            midimapper.as_mut_ptr() as LPCSTR,
            TRUE as BOOL,
        ) == 0
        {
            WINE_TRACE!("FAILED when initializing %s\n", midimapper.as_mut_ptr());
        }
    }

    WINE_TRACE!("Found a total of %d drivers\n", driver_count);

    return driver_count as BOOL;
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//     MME User-Mode Driver Support
//     (c) Andrew Greenwood, 2007.
//
//     This is intended for use with WINE's winmm.dll to allow it to find
//     and load appropriate drivers from the correct (Windows) registry keys.
//
//     By default, WINE's winmm.dll will look in:
//     HKEY_CURRENT_USER\Software\Wine\Drivers
//
//     Here it determines the driver to load based on a value called "Audio".
//
//     Windows NT stores a list of drivers in:
//     HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Drivers32
//
//     TODO: Handle system.ini
// */
//
// #include "winemm.h"
//
// WINE_DEFAULT_DEBUG_CHANNEL(winmm);
//
// BOOL LoadRegistryMMEDrivers(char* key)
// {
//     INT driver_count = 0;
//     INT driver_index = 0;
//     HKEY drivers_key;
//
//     DWORD value_name_length = 256;
//     char value_name[256];
//
//     DWORD value_data_length = 256;
//     char value_data[256];
//
//     char wavemapper[256] = { 0 };
//     char midimapper[256] = { 0 };
//
//     DWORD value_type;
//
//     if ( RegOpenKeyA(HKEY_LOCAL_MACHINE, key, &drivers_key) != ERROR_SUCCESS )
//     {
//         TRACE("ERROR: Could not open: HKEY_LOCAL_MACHINE\\%s\n", key);
//         return 0;
//     }
//
//     while ( RegEnumValue(drivers_key,
//                          driver_index,
//                          value_name,
//                          &value_name_length,
//                          NULL,
//                          &value_type,
//                          (LPBYTE)value_data,
//                          &value_data_length) == ERROR_SUCCESS )
//     {
//         BOOL valid_driver = FALSE;
//         BOOL is_mapper = FALSE;
//
//         if ( value_type == REG_SZ )
//         {
//             /* We look for mappers first so they don't match
//                something else later on! */
//
//             if ( ! _stricmp("wavemapper", value_name) )
//             {
//                 TRACE("Found a Wave-mapper: %s\n", value_data);
//                 /* Delay loading Wave mapper driver */
//                 strcpy(wavemapper, value_data);
//                 is_mapper = TRUE;
//                 driver_count ++;
//             }
//             else if ( ! _stricmp("midimapper", value_name) )
//             {
//                 TRACE("Found a MIDI-mapper: %s\n", value_data);
//                 /* Delay loading MIDI mapper driver */
//                 strcpy(midimapper, value_data);
//                 is_mapper = TRUE;
//                 driver_count ++;
//             }
//             else if ( ! _strnicmp("wave", value_name, 4) )
//             {
//                 TRACE("Found a Wave driver: %s\n", value_data);
//                 valid_driver = TRUE;
//                 driver_count ++;
//             }
//             else if ( ! _strnicmp("midi", value_name, 4) )
//             {
//                 TRACE("Found a MIDI driver: %s\n", value_data);
//                 valid_driver = TRUE;
//                 driver_count ++;
//             }
//             else if ( ! _strnicmp("mixer", value_name, 5) )
//             {
//                 TRACE("Found a mixer driver: %s\n", value_data);
//                 valid_driver = TRUE;
//                 driver_count ++;
//             }
//             else if ( ! _strnicmp("aux", value_name, 4) )
//             {
//                 TRACE("Found an aux driver: %s\n", value_data);
//                 valid_driver = TRUE;
//                 driver_count ++;
//             }
//             else
//             {
//                 TRACE("Not supported: %s\n", value_data);
//             }
//
//             /* If we have a valid driver now, we get it "installed" in
//                winmm itself so it can be used */
//
//             if ( valid_driver )
//             {
//                 if ( ! MMDRV_Install(value_name, value_data, is_mapper) )
//                 {
//                     TRACE("FAILED when initializing %s\n", value_data);
//                 }
//             }
//         }
//         else
//         {
//             TRACE("Invalid data format\n");
//         }
//
//         /* Reinitialize */
//         value_name_length = 256;
//         value_data_length = 256;
//         memset(value_name, 0, value_name_length);
//         memset(value_data, 0, value_data_length);
//
//         driver_index ++;
//     }
//
//     /* Finally load mapper drivers, since they expect device drivers already loaded */
//     if (*wavemapper)
//     {
//         if (!MMDRV_Install("wavemapper", wavemapper, TRUE))
//         {
//             TRACE("FAILED when initializing %s\n", wavemapper);
//         }
//     }
//
//     if (*midimapper)
//     {
//         if (!MMDRV_Install("midimapper", midimapper, TRUE))
//         {
//             TRACE("FAILED when initializing %s\n", midimapper);
//         }
//     }
//
//     TRACE("Found a total of %d drivers\n", driver_count);
//
//     return driver_count;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
