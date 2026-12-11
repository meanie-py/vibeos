/*
 * The C oracle for explorer-rust's mediabtns.rs: upstream's CMultimediaBackend behind
 * three C entry points, for tools/payloads/modrun/probes/mediabtns.c built with
 * -DMEDIABTNS_ORACLE (the mediabtns_c target). Never shipped.
 */

#include "precomp.h"
#include "mediabtns.h"

HANDLE hProcessHeap;
static CMultimediaBackend *g_Mixer;

extern "C" void mb_create(void)
{
    hProcessHeap = GetProcessHeap();
    g_Mixer = new CMultimediaBackend();
    g_Mixer->Initialize();
}

extern "C" int mb_mute(void)
{
    return g_Mixer->Mute();
}

extern "C" int mb_adjust(unsigned cmd)
{
    return g_Mixer->AdjustVolume(cmd, hProcessHeap);
}
