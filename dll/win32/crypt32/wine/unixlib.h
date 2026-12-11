/*
 * PROJECT:     ReactOS win32 DLLs
 * LICENSE:     MIT (https://spdx.org/licenses/MIT)
 * PURPOSE:     ReactOS emulation layer for crypt32 unixlib calls
 * COPYRIGHT:   Copyright 2026 Timo Kreuzer <timo.kreuzer@reactos.org>
 */

#pragma once

#include "crypt32_private.h"
#include <winnls.h> // Workaround: Needed by encode.c

#define __wine_init_unix_call() 0

static inline int __reactos_call_unix_process_attach(void* Args)
{
    return 0;
}

static inline int __reactos_call_unix_process_detach(void* Args)
{
    return 0;
}

/* wine-11.x's PFXExportCertStoreEx exports through gnutls on the unix side. There is no
 * PKCS#12 encoder here yet (the "mbedtls or similar" TODO), so export fails as it did when
 * PFXExportCertStoreEx was a FALSE-returning stub, now with an error code set. */
static inline int __reactos_call_unix_export_cert_store(void* Args)
{
    return (int)0xC0000002L; /* STATUS_NOT_IMPLEMENTED */
}

// Implemented in reactos/unixlib.c
int __reactos_call_unix_open_cert_store(void* Args);
int __reactos_call_unix_close_cert_store(void* Args);
int __reactos_call_unix_import_store_key(void* Args);
int __reactos_call_unix_import_store_cert(void* Args);
int __reactos_call_unix_enum_root_certs(void* Args);

#define WINE_UNIX_CALL(code,args) __reactos_call_ ## code(args)
