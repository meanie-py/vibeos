/*
 * PROJECT:     ReactOS Kernel
 * LICENSE:     LGPL-2.1-or-later (https://spdx.org/licenses/LGPL-2.1-or-later)
 * PURPOSE:     Test for NtQuerySystemInformation
 * COPYRIGHT:   Copyright 2019 Thomas Faber (thomas.faber@reactos.org)
 */

#include "precomp.h"

/* RTL_DYNAMIC_TIME_ZONE_INFORMATION, which the NDK does not declare */
typedef struct _TEST_DYNAMIC_TIME_ZONE
{
    RTL_TIME_ZONE_INFORMATION Zone;
    WCHAR TimeZoneKeyName[128];
    BOOLEAN DynamicDaylightTimeDisabled;
} TEST_DYNAMIC_TIME_ZONE;

static void Test_DynamicTimeZone(void)
{
    TEST_DYNAMIC_TIME_ZONE Dynamic;
    RTL_TIME_ZONE_INFORMATION Zone;
    NTSTATUS Status;
    ULONG Length, i;

    Length = 0;
    Status = NtQuerySystemInformation(SystemDynamicTimeZoneInformation, &Dynamic, sizeof(Dynamic) - 4, &Length);
    ok_hex(Status, STATUS_INFO_LENGTH_MISMATCH);
    ok_int(Length, sizeof(Dynamic));

    RtlZeroMemory(&Zone, sizeof(Zone));
    Status = NtQuerySystemInformation(SystemCurrentTimeZoneInformation, &Zone, sizeof(Zone), NULL);
    ok_hex(Status, STATUS_SUCCESS);

    /* Every field is written, not only the zone */
    RtlFillMemory(&Dynamic, sizeof(Dynamic), 0xCC);
    Length = 0;
    Status = NtQuerySystemInformation(SystemDynamicTimeZoneInformation, &Dynamic, sizeof(Dynamic), &Length);
    ok_hex(Status, STATUS_SUCCESS);
    ok_int(Length, sizeof(Dynamic));
    ok(RtlEqualMemory(&Dynamic.Zone, &Zone, sizeof(Zone)), "Classes 44 and 102 report different zones\n");
    for (i = 0; i < RTL_NUMBER_OF(Dynamic.TimeZoneKeyName) && Dynamic.TimeZoneKeyName[i]; i++)
        ;
    ok(i < RTL_NUMBER_OF(Dynamic.TimeZoneKeyName), "The key name is not terminated\n");
    ok(Dynamic.DynamicDaylightTimeDisabled == FALSE || Dynamic.DynamicDaylightTimeDisabled == TRUE,
       "DynamicDaylightTimeDisabled is 0x%x\n", Dynamic.DynamicDaylightTimeDisabled);

    Status = NtSetSystemInformation(SystemDynamicTimeZoneInformation, &Dynamic, sizeof(Dynamic) - 4);
    ok_hex(Status, STATUS_INFO_LENGTH_MISMATCH);
}

START_TEST(NtQuerySystemInformation)
{
    NTSTATUS Status;

    Status = NtQuerySystemInformation(0, NULL, 0, NULL);
    ok_hex(Status, STATUS_INFO_LENGTH_MISMATCH);

    Status = NtQuerySystemInformation(0x80000000, NULL, 0, NULL);
    ok_hex(Status, STATUS_INVALID_INFO_CLASS);

    Test_DynamicTimeZone();
}
