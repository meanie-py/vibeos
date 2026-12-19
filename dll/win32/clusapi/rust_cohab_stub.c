/* clusapi is Rust (sdk/lib/rust/clusapi-rust); a CMake target needs one TU. */
typedef int clusapi_rust_cohab_placeholder;
/* Every export the .spec requires, referenced from this OBJECT so the module's own
   archive defines it before an import library can (rustconv/cohab_stub.py). */
#if defined(__i386__)
extern char clusapi_export_anchor_0 __asm__("_CloseCluster@4");
extern char clusapi_export_anchor_1 __asm__("_ClusterCloseEnum@4");
extern char clusapi_export_anchor_2 __asm__("_ClusterEnum@20");
extern char clusapi_export_anchor_3 __asm__("_ClusterOpenEnum@8");
extern char clusapi_export_anchor_4 __asm__("_GetClusterInformation@16");
extern char clusapi_export_anchor_5 __asm__("_GetNodeClusterState@8");
extern char clusapi_export_anchor_6 __asm__("_OpenCluster@4");
__attribute__((used)) static const void *const clusapi_export_anchors[] = {
    &clusapi_export_anchor_0,
    &clusapi_export_anchor_1,
    &clusapi_export_anchor_2,
    &clusapi_export_anchor_3,
    &clusapi_export_anchor_4,
    &clusapi_export_anchor_5,
    &clusapi_export_anchor_6,
    0,
};
#elif defined(__x86_64__)
extern char clusapi_export_anchor_0 __asm__("CloseCluster");
extern char clusapi_export_anchor_1 __asm__("ClusterCloseEnum");
extern char clusapi_export_anchor_2 __asm__("ClusterEnum");
extern char clusapi_export_anchor_3 __asm__("ClusterOpenEnum");
extern char clusapi_export_anchor_4 __asm__("GetClusterInformation");
extern char clusapi_export_anchor_5 __asm__("GetNodeClusterState");
extern char clusapi_export_anchor_6 __asm__("OpenCluster");
__attribute__((used)) static const void *const clusapi_export_anchors[] = {
    &clusapi_export_anchor_0,
    &clusapi_export_anchor_1,
    &clusapi_export_anchor_2,
    &clusapi_export_anchor_3,
    &clusapi_export_anchor_4,
    &clusapi_export_anchor_5,
    &clusapi_export_anchor_6,
    0,
};
#elif defined(__aarch64__)
extern char clusapi_export_anchor_0 __asm__("CloseCluster");
extern char clusapi_export_anchor_1 __asm__("ClusterCloseEnum");
extern char clusapi_export_anchor_2 __asm__("ClusterEnum");
extern char clusapi_export_anchor_3 __asm__("ClusterOpenEnum");
extern char clusapi_export_anchor_4 __asm__("GetClusterInformation");
extern char clusapi_export_anchor_5 __asm__("GetNodeClusterState");
extern char clusapi_export_anchor_6 __asm__("OpenCluster");
__attribute__((used)) static const void *const clusapi_export_anchors[] = {
    &clusapi_export_anchor_0,
    &clusapi_export_anchor_1,
    &clusapi_export_anchor_2,
    &clusapi_export_anchor_3,
    &clusapi_export_anchor_4,
    &clusapi_export_anchor_5,
    &clusapi_export_anchor_6,
    0,
};
#endif
