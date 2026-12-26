/* io.c - Virtual disk input/output

   Copyright (C) 1993 Werner Almesberger <werner.almesberger@lrc.di.epfl.ch>
   Copyright (C) 1998 Roman Hodek <Roman.Hodek@informatik.uni-erlangen.de>
   Copyright (C) 2008-2014 Daniel Baumann <mail@daniel-baumann.ch>
   Copyright (C) 2015 Andreas Bombe <aeb@debian.org>

   This program is free software: you can redistribute it and/or modify
   it under the terms of the GNU General Public License as published by
   the Free Software Foundation, either version 3 of the License, or
   (at your option) any later version.

   This program is distributed in the hope that it will be useful,
   but WITHOUT ANY WARRANTY; without even the implied warranty of
   MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
   GNU General Public License for more details.

   You should have received a copy of the GNU General Public License
   along with this program. If not, see <http://www.gnu.org/licenses/>.

   The complete text of the GNU General Public License
   can be found in /usr/share/common-licenses/GPL-3 file.
*/

/*
 * Thu Feb 26 01:15:36 CET 1998: Martin Schulze <joey@infodrom.north.de>
 *	Fixed nasty bug that caused every file with a name like
 *	xxxxxxxx.xxx to be treated as bad name that needed to be fixed.
 */

/* FAT32, VFAT, Atari format support, and various fixes additions May 1998
 * by Roman Hodek <Roman.Hodek@informatik.uni-erlangen.de> */

#include "vfatlib.h"

#define NDEBUG
#include <debug.h>


#define FSCTL_IS_VOLUME_DIRTY   CTL_CODE(FILE_DEVICE_FILE_SYSTEM, 30, METHOD_BUFFERED, FILE_ANY_ACCESS)

typedef struct _change {
    void *data;
    off_t pos;
    int size;
    struct _change *next;
} CHANGE;

static CHANGE *changes, *last;
#ifndef __REACTOS__
static int fd, did_change = 0;
#else
static int did_change = 0;
static HANDLE fd;
static LARGE_INTEGER CurrentOffset;


/**** Win32 / NT support ******************************************************/

static int WIN32close(HANDLE FileHandle)
{
    if (!NT_SUCCESS(NtClose(FileHandle)))
        return -1;
    return 0;
}
#define close	WIN32close

static int WIN32read(HANDLE FileHandle, void *buf, unsigned int len)
{
    NTSTATUS Status;
    IO_STATUS_BLOCK IoStatusBlock;

    Status = NtReadFile(FileHandle,
                        NULL,
                        NULL,
                        NULL,
                        &IoStatusBlock,
                        buf,
                        len,
                        &CurrentOffset,
                        NULL);
    if (!NT_SUCCESS(Status))
    {
        DPRINT1("NtReadFile() failed (Status %lx)\n", Status);
        return -1;
    }

    CurrentOffset.QuadPart += len;
    return (int)len;
}
#define read	WIN32read

static int WIN32write(HANDLE FileHandle, void *buf, unsigned int len)
{
    NTSTATUS Status;
    IO_STATUS_BLOCK IoStatusBlock;

    Status = NtWriteFile(FileHandle,
                         NULL,
                         NULL,
                         NULL,
                         &IoStatusBlock,
                         buf,
                         len,
                         &CurrentOffset,
                         NULL);
    if (!NT_SUCCESS(Status))
    {
        DPRINT1("NtWriteFile() failed (Status %lx)\n", Status);
        return -1;
    }

    CurrentOffset.QuadPart += len;
    return (int)len;
}
#define write	WIN32write

static off_t WIN32lseek(HANDLE fd, off_t offset, int whence)
{
    LARGE_INTEGER Offset;
    Offset.QuadPart = (LONGLONG)offset;

    switch (whence)
    {
        case SEEK_SET:
            break;

        case SEEK_CUR:
            Offset.QuadPart += CurrentOffset.QuadPart;
            break;

        // case SEEK_END:
            // Offset.QuadPart += FileSize.QuadPart;
            // break;

        default:
            // errno = EINVAL;
            return (off_t)-1;
    }

    if (Offset.QuadPart < 0LL)
    {
        // errno = EINVAL;
        return (off_t)-1;
    }
    // if (Offset.QuadPart > FileSize.QuadPart)
    // {
        // // errno = EINVAL;
        // return (off_t)-1;
    // }

    CurrentOffset = Offset;

    return CurrentOffset.QuadPart;
}
#define lseek	WIN32lseek

/******************************************************************************/
#endif


#ifndef __REACTOS__
void fs_open(char *path, int rw)
{
    if ((fd = open(path, rw ? O_RDWR : O_RDONLY)) < 0) {
	perror("open");
	exit(6);
    }
    changes = last = NULL;
    did_change = 0;
}
#else
static void cache_forget(void);

/* Every change counts as risky unless the code that queues it has called fs_safe(1). */
static int safe_now, risky_queued;

static unsigned char *final_boot;
static int marked;

void fs_safe(int on)
{
    safe_now = on;
}

int fs_risky(void)
{
    return risky_queued;
}

NTSTATUS fs_open(PUNICODE_STRING DriveRoot, int read_write)
{
    NTSTATUS Status;
    OBJECT_ATTRIBUTES ObjectAttributes;
    IO_STATUS_BLOCK Iosb;

    InitializeObjectAttributes(&ObjectAttributes,
                               DriveRoot,
                               0,
                               NULL,
                               NULL);

    Status = NtOpenFile(&fd,
                        FILE_GENERIC_READ | (read_write ? FILE_GENERIC_WRITE : 0),
                        &ObjectAttributes,
                        &Iosb,
                        read_write ? FILE_SHARE_READ : (FILE_SHARE_READ | FILE_SHARE_WRITE),
                        FILE_SYNCHRONOUS_IO_ALERT);
    if (!NT_SUCCESS(Status))
    {
        DPRINT1("NtOpenFile() failed with status 0x%.08x\n", Status);
        return Status;
    }

    // Query geometry and partition info, to have bytes per sector, etc

    CurrentOffset.QuadPart = 0LL;

    fs_forget();
    free(final_boot);
    final_boot = NULL;
    marked = 0;

    return Status;
}

BOOLEAN fs_isdirty(void)
{
    NTSTATUS Status;
    ULONG DirtyMask = 0;
    IO_STATUS_BLOCK IoSb;

    /* Check if volume is dirty */
    Status = NtFsControlFile(fd,
                             NULL, NULL, NULL, &IoSb,
                             FSCTL_IS_VOLUME_DIRTY,
                             NULL, 0, &DirtyMask, sizeof(DirtyMask));

    if (!NT_SUCCESS(Status))
    {
        DPRINT1("NtFsControlFile() failed with Status 0x%08x\n", Status);
        return FALSE;
    }

    /* Convert Dirty mask to a boolean value */
    return (DirtyMask & 1);
}

NTSTATUS fs_lock(BOOLEAN LockVolume)
{
    NTSTATUS Status;
    IO_STATUS_BLOCK IoSb;

    /* Check if volume is dirty */
    Status = NtFsControlFile(fd,
                             NULL, NULL, NULL, &IoSb,
                             LockVolume ? FSCTL_LOCK_VOLUME
                                        : FSCTL_UNLOCK_VOLUME,
                             NULL, 0, NULL, 0);

    if (!NT_SUCCESS(Status))
    {
        DPRINT1("NtFsControlFile() failed with Status 0x%08x\n", Status);
    }

    return Status;
}

NTSTATUS fs_stop_writes(BOOLEAN Stop)
{
    IO_STATUS_BLOCK IoSb;

    return NtFsControlFile(fd, NULL, NULL, NULL, &IoSb,
                           FSCTL_STOP_WRITES, &Stop, sizeof(Stop), NULL, 0);
}

void fs_dismount(void)
{
    NTSTATUS Status;
    IO_STATUS_BLOCK IoSb;

    /* Check if volume is dirty */
    Status = NtFsControlFile(fd,
                             NULL, NULL, NULL, &IoSb,
                             FSCTL_DISMOUNT_VOLUME,
                             NULL, 0, NULL, 0);

    if (!NT_SUCCESS(Status))
    {
        DPRINT1("NtFsControlFile() failed with Status 0x%08x\n", Status);
    }
}
#endif

#ifdef __REACTOS__
/* The checker reads directories one 32-byte entry at a time. Each such read used to go to the
   disk, which made 40 seconds of a check that needs less than one. 32K is a large cluster. */
#define CACHE_BLOCK 32768
static struct
{
    char data[CACHE_BLOCK];
    off_t pos;
    BOOLEAN valid;
} cache[16];

static void cache_forget(void)
{
    unsigned i;

    for (i = 0; i < sizeof(cache) / sizeof(cache[0]); i++)
	cache[i].valid = FALSE;
}

/* The block at pos, or NULL if it can't be read whole, as at the end of the volume. */
static const char *cache_block(off_t pos)
{
    const unsigned i = (unsigned)(pos / CACHE_BLOCK) % (sizeof(cache) / sizeof(cache[0]));
    IO_STATUS_BLOCK IoStatusBlock;
    LARGE_INTEGER Offset;

    if (!cache[i].valid || cache[i].pos != pos)
    {
	Offset.QuadPart = pos;
	cache[i].pos = pos;
	cache[i].valid = NT_SUCCESS(NtReadFile(fd, NULL, NULL, NULL, &IoStatusBlock,
	                                       cache[i].data, CACHE_BLOCK, &Offset, NULL));
    }
    return cache[i].valid ? cache[i].data : NULL;
}

static void read_now(off_t pos, int size, void *data)
{
    const off_t block = pos - (pos % CACHE_BLOCK);
    const off_t seekpos_aligned = pos - (pos % 512);
    const size_t seek_delta = (size_t)(pos - seekpos_aligned);
    const size_t readsize_aligned = (seek_delta + size + 511) / 512 * 512;
    const char *cached;
    char *tmpBuf;

    if (pos + size <= block + CACHE_BLOCK && (cached = cache_block(block)) != NULL)
    {
	memcpy(data, cached + (pos - block), size);
	return;
    }

    tmpBuf = alloc(readsize_aligned);
    if (lseek(fd, seekpos_aligned, 0) != seekpos_aligned) pdie("Seek to %lld",pos);
    if (read(fd, tmpBuf, readsize_aligned) < 0) pdie("Read %d bytes at %lld",size,pos);
    memcpy(data, tmpBuf + seek_delta, size);
    free(tmpBuf);
}
#endif

/**
 * Read data from the partition, accounting for any pending updates that are
 * queued for writing.
 *
 * @param[in]   pos     Byte offset, relative to the beginning of the partition,
 *                      at which to read
 * @param[in]   size    Number of bytes to read
 * @param[out]  data    Where to put the data read
 */
void fs_read(off_t pos, int size, void *data)
{
    CHANGE *walk;
#ifdef __REACTOS__
    read_now(pos, size, data);
#else
    int got;

    if (lseek(fd, pos, 0) != pos)
	pdie("Seek to %lld", (long long)pos);
    if ((got = read(fd, data, size)) < 0)
	pdie("Read %d bytes at %lld", size, (long long)pos);
    if (got != size)
	die("Got %d bytes instead of %d at %lld", got, size, (long long)pos);
#endif
    for (walk = changes; walk; walk = walk->next) {
	if (walk->pos < pos + size && walk->pos + walk->size > pos) {
	    if (walk->pos < pos)
		memcpy(data, (char *)walk->data + pos - walk->pos,
		       min(size, walk->size - pos + walk->pos));
	    else
		memcpy((char *)data + walk->pos - pos, walk->data,
		       min(walk->size, size + pos - walk->pos));
	}
    }
}

int fs_test(off_t pos, int size)
{
    void *scratch;
    int okay;

#ifdef __REACTOS__
	const size_t readsize_aligned = (size % 512) ? (size + (512 - (size % 512))) : size;        // TMN:
	const off_t seekpos_aligned = pos - (pos % 512);                   // TMN:
    scratch = alloc(readsize_aligned);
    if (lseek(fd, seekpos_aligned, 0) != seekpos_aligned) pdie("Seek to %lld",pos);
    okay = read(fd, scratch, readsize_aligned) == (int)readsize_aligned;
    free(scratch);
#else
    if (lseek(fd, pos, 0) != pos)
	pdie("Seek to %lld", (long long)pos);
    scratch = alloc(size);
    okay = read(fd, scratch, size) == size;
    free(scratch);
#endif
    return okay;
}

#ifdef __REACTOS__
/* Writes to the volume at once, through a buffer where the range isn't made of whole sectors. */
static NTSTATUS write_now(off_t pos, int size, void *data)
{
    const off_t seekpos_aligned = pos - (pos % 512);
    const size_t seek_delta = (size_t)(pos - seekpos_aligned);
    const size_t size_aligned = (seek_delta + size + 511) / 512 * 512;
    IO_STATUS_BLOCK IoStatusBlock;
    LARGE_INTEGER Offset;
    NTSTATUS Status = STATUS_SUCCESS;
    char *scratch = data;

    cache_forget();
    did_change = 1;
    Offset.QuadPart = seekpos_aligned;

    if (size_aligned != (size_t)size)
    {
        scratch = alloc(size_aligned);
        Status = NtReadFile(fd, NULL, NULL, NULL, &IoStatusBlock,
                            scratch, size_aligned, &Offset, NULL);
        memcpy(scratch + seek_delta, data, size);
    }

    if (NT_SUCCESS(Status))
        Status = NtWriteFile(fd, NULL, NULL, NULL, &IoStatusBlock,
                             scratch, size_aligned, &Offset, NULL);

    if (scratch != data)
        free(scratch);
    if (!NT_SUCCESS(Status))
        DPRINT1("Writing %d bytes at %I64d failed (Status %lx)\n", size, pos, Status);
    return Status;
}
#endif

void fs_write(off_t pos, int size, void *data)
{
    CHANGE *new;
#ifndef __REACTOS__
    int did;
#endif

#ifdef __REACTOS__
    if (FsCheckFlags & FSCHECK_IMMEDIATE_WRITE) {
        assert(interactive || rw);
        if (!NT_SUCCESS(write_now(pos, size, data)))
            pdie("Write %d bytes at %lld", size, pos);
        return;
    }
#else
    if (write_immed) {
	did_change = 1;
	if (lseek(fd, pos, 0) != pos)
	    pdie("Seek to %lld", (long long)pos);
	if ((did = write(fd, data, size)) == size)
	    return;
	if (did < 0)
	    pdie("Write %d bytes at %lld", size, (long long)pos);
	die("Wrote %d bytes instead of %d at %lld", did, size, (long long)pos);
    }
#endif
#ifdef __REACTOS__
    if (!safe_now)
	risky_queued = 1;
#endif
    new = alloc(sizeof(CHANGE));
    new->pos = pos;
    memcpy(new->data = alloc(new->size = size), data, size);
    new->next = NULL;
    if (last)
	last->next = new;
    else
	changes = new;
    last = new;
}

#ifdef __REACTOS__
/* Writes the boot sector through to the disk, and looks whether it stayed there: a worn-out disk
   may take every write and keep none. */
static NTSTATUS write_boot(void *data)
{
    unsigned char back[512];
    IO_STATUS_BLOCK IoStatusBlock;
    LARGE_INTEGER Offset;
    NTSTATUS Status = write_now(0, 512, data);

    if (NT_SUCCESS(Status))
	Status = NtFlushBuffersFile(fd, &IoStatusBlock);
    Offset.QuadPart = 0;
    if (NT_SUCCESS(Status))
	Status = NtReadFile(fd, NULL, NULL, NULL, &IoStatusBlock, back, 512, &Offset, NULL);
    if (NT_SUCCESS(Status) && memcmp(back, data, 512) != 0)
	Status = STATUS_IO_DEVICE_ERROR;
    return Status;
}

NTSTATUS fs_flush(int state_byte)
{
    unsigned char *boot, *mark;
    CHANGE *this;
    IO_STATUS_BLOCK IoStatusBlock;
    NTSTATUS Status = STATUS_SUCCESS;

    if (changes)
    {
	/* The boot sector goes first, still dirty and marked as tried, and last (fs_finish), clean
	   and with its own changes. Whatever interrupts the repair between the two, the volume is
	   still due for a check, and nobody repeats the repair unasked. */
	boot = alloc(512);
	mark = alloc(512);
	read_now(0, 512, boot);
	memcpy(mark, boot, 512);
	mark[state_byte] |= FS_STATE_DIRTY | FS_STATE_TRIED;
	for (this = changes; this; this = this->next)
	    if (this->pos < 512)
		memcpy(boot + this->pos, this->data, min(this->size, 512 - (int)this->pos));
	boot[state_byte] &= ~(FS_STATE_DIRTY | FS_STATE_TRIED);

	Status = write_boot(mark);
	marked = NT_SUCCESS(Status);
	for (this = changes; this && NT_SUCCESS(Status); this = this->next)
	    if (this->pos >= 512)
		Status = write_now(this->pos, this->size, this->data);
	if (NT_SUCCESS(Status))
	    Status = NtFlushBuffersFile(fd, &IoStatusBlock);
	free(mark);
	free(final_boot);
	final_boot = boot;
    }

    fs_forget();
    return Status;
}

NTSTATUS fs_finish(void)
{
    NTSTATUS Status = STATUS_SUCCESS;

    if (final_boot)
    {
	Status = write_boot(final_boot);
	free(final_boot);
	final_boot = NULL;
    }
    return Status;
}

int fs_marked(void)
{
    return marked;
}

void fs_forget(void)
{
    CHANGE *this;

    while (changes) {
	this = changes;
	changes = changes->next;
	free(this->data);
	free(this);
    }
    last = NULL;
    did_change = 0;
    safe_now = risky_queued = 0;
    cache_forget();
}
#else
static void fs_flush(void)
{
    CHANGE *this;
    int size;

    while (changes) {
	this = changes;
	changes = changes->next;
	if (lseek(fd, this->pos, 0) != this->pos)
	    fprintf(stderr,
		    "Seek to %lld failed: %s\n  Did not write %d bytes.\n",
		    (long long)this->pos, strerror(errno), this->size);
	else if ((size = write(fd, this->data, this->size)) < 0)
	    fprintf(stderr, "Writing %d bytes at %lld failed: %s\n", this->size,
		    (long long)this->pos, strerror(errno));
	else if (size != this->size)
	    fprintf(stderr, "Wrote %d bytes instead of %d bytes at %lld."
		    "\n", size, this->size, (long long)this->pos);
	free(this->data);
	free(this);
    }
}
#endif

#ifdef __REACTOS__
int fs_changed_from(off_t pos)
{
    CHANGE *walk;

    for (walk = changes; walk; walk = walk->next)
	if (walk->pos + walk->size > pos)
	    return 1;
    return 0;
}
#endif

int fs_close(int write)
{
    CHANGE *next;
    int changed;

    changed = ! !changes;
#ifndef __REACTOS__	/* there VfatChkdsk has flushed, or chosen not to */
    if (write)
	fs_flush();
    else
#endif
	while (changes) {
	    next = changes->next;
	    free(changes->data);
	    free(changes);
	    changes = next;
	}
    if (close(fd) < 0)
	pdie("closing filesystem");
    return changed || did_change;
}

int fs_changed(void)
{
    return ! !changes || did_change;
}
