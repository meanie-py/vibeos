/*
 * A new object's security descriptor: an ACL is taken only when it is at least as long as its header.
 * Prints the same lines on Windows 11 (`vibeos-cli winref run`).
 */
#include <windows.h>
#include <winternl.h>
#include <stdio.h>
#include <string.h>

NTSTATUS NTAPI NtCreateEvent(PHANDLE, ACCESS_MASK, POBJECT_ATTRIBUTES, int, BOOLEAN);

static void try(const char *what, int relative, WORD size)
{
    static union { BYTE bytes[256]; ULONG align; } room;
    ACL acl = { ACL_REVISION, 0, size, 0, 0 };
    SECURITY_DESCRIPTOR absolute;
    SECURITY_DESCRIPTOR_RELATIVE *flat = (void *)room.bytes;
    OBJECT_ATTRIBUTES attributes;
    HANDLE event = NULL;
    NTSTATUS status;

    InitializeObjectAttributes(&attributes, NULL, 0, NULL, NULL);
    if (relative) {
        memset(&room, 0, sizeof(room));
        flat->Revision = SECURITY_DESCRIPTOR_REVISION;
        flat->Control = SE_SELF_RELATIVE | SE_DACL_PRESENT;
        flat->Dacl = sizeof(*flat);
        memcpy(room.bytes + flat->Dacl, &acl, sizeof(acl));
        attributes.SecurityDescriptor = flat;
    } else {
        InitializeSecurityDescriptor(&absolute, SECURITY_DESCRIPTOR_REVISION);
        absolute.Control |= SE_DACL_PRESENT;
        absolute.Dacl = &acl;
        attributes.SecurityDescriptor = &absolute;
    }
    status = NtCreateEvent(&event, EVENT_ALL_ACCESS, &attributes, 1, FALSE);
    printf("%s, %u: status=0x%lx\n", what, size, (unsigned long)status);
    if (status >= 0)
        CloseHandle(event);
}

int main(void)
{
    static const WORD sizes[] = { 0, 1, 4, 7, 8, 12 };
    unsigned i;
    setvbuf(stdout, NULL, _IONBF, 0);
    for (i = 0; i < sizeof(sizes) / sizeof(*sizes); i++) {
        try("absolute", 0, sizes[i]);
        try("self-relative", 1, sizes[i]);
    }
    puts("probe done");
    return 0;
}
