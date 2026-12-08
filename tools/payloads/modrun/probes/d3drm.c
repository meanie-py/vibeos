/* modrun probe: d3drm (dll/directx/wine/d3drm -> d3drm-rust) against its pre-flip C.
 *
 * Grades everything d3drm does without a rendering device: the exported vector, quaternion,
 * matrix and colour math; Direct3DRMCreate and the interface ladder; the frame hierarchy and
 * its transforms (combine modes, orientation, world <-> frame vectors); the mesh builder's
 * .x loader (vertices, normals, faces, the material list and texture coordinates -- the
 * mesh_material / coords_2d tables the island only knows as opaque); materials, lights,
 * animations (key ordering and interpolation onto a frame) and IDirect3DRM3::Load's object
 * walk. Values only -- HRESULTs, counts, floats, colours -- never a pointer, so the C and Rust
 * outputs diff byte for byte. `invalid` (argv[1]) adds the NULL-argument calls. */
#include "dx_probe.h"
#include <d3drm.h>

typedef HRESULT(WINAPI *GETCLASS)(REFCLSID, REFIID, void **);
typedef HRESULT(WINAPI *CANUNLOAD)(void);
typedef HRESULT(WINAPI *RMCREATE)(IDirect3DRM **);
typedef D3DVALUE(WINAPI *COLORGET)(D3DCOLOR);
typedef D3DCOLOR(WINAPI *COLORRGB)(D3DVALUE, D3DVALUE, D3DVALUE);
typedef D3DCOLOR(WINAPI *COLORRGBA)(D3DVALUE, D3DVALUE, D3DVALUE, D3DVALUE);
typedef void(WINAPI *MATFROMQ)(D3DRMMATRIX4D, D3DRMQUATERNION *);
typedef D3DRMQUATERNION *(WINAPI *QFROMROT)(D3DRMQUATERNION *, D3DVECTOR *, D3DVALUE);
typedef D3DRMQUATERNION *(WINAPI *QMUL)(D3DRMQUATERNION *, D3DRMQUATERNION *,
                                        D3DRMQUATERNION *);
typedef D3DRMQUATERNION *(WINAPI *QSLERP)(D3DRMQUATERNION *, D3DRMQUATERNION *,
                                          D3DRMQUATERNION *, D3DVALUE);
typedef D3DVECTOR *(WINAPI *V3)(D3DVECTOR *, D3DVECTOR *, D3DVECTOR *);
typedef D3DVALUE(WINAPI *VDOT)(D3DVECTOR *, D3DVECTOR *);
typedef D3DVALUE(WINAPI *VMOD)(D3DVECTOR *);
typedef D3DVECTOR *(WINAPI *V1)(D3DVECTOR *);
typedef D3DVECTOR *(WINAPI *VROT)(D3DVECTOR *, D3DVECTOR *, D3DVECTOR *, D3DVALUE);
typedef D3DVECTOR *(WINAPI *VSCALE)(D3DVECTOR *, D3DVECTOR *, D3DVALUE);

static int invalid;

#define P(name) ((void *)dx_proc(name))

static void val(const char *tag, D3DVALUE v)
{
    printf("%s %.6g\n", tag, (double)v);
}

static void vec(const char *tag, const D3DVECTOR *v)
{
    printf("%s (%.6g %.6g %.6g)\n", tag, (double)v->x, (double)v->y, (double)v->z);
}

static void quat(const char *tag, const D3DRMQUATERNION *q)
{
    printf("%s s=%.6g v=(%.6g %.6g %.6g)\n", tag, (double)q->s, (double)q->v.x,
           (double)q->v.y, (double)q->v.z);
}

static void mat(const char *tag, D3DRMMATRIX4D m)
{
    int i;
    printf("%s", tag);
    for (i = 0; i < 4; i++)
        printf(" [%.6g %.6g %.6g %.6g]", (double)m[i][0], (double)m[i][1], (double)m[i][2],
               (double)m[i][3]);
    printf("\n");
}

static void setv(D3DVECTOR *v, float x, float y, float z)
{
    v->x = x;
    v->y = y;
    v->z = z;
}

/* ---- the exported math ---------------------------------------------------------------- */

static void math(void)
{
    D3DVECTOR a, b, r, axis;
    D3DRMQUATERNION q1, q2, q;
    D3DRMMATRIX4D m;
    D3DCOLOR c;

    c = ((COLORRGB)P("D3DRMCreateColorRGB"))(0.25f, 0.5f, 1.5f);
    printf("rgb %08lx\n", (unsigned long)c);
    c = ((COLORRGBA)P("D3DRMCreateColorRGBA"))(0.1f, -0.2f, 0.75f, 0.5f);
    printf("rgba %08lx\n", (unsigned long)c);
    val("red", ((COLORGET)P("D3DRMColorGetRed"))(0x80402010));
    val("green", ((COLORGET)P("D3DRMColorGetGreen"))(0x80402010));
    val("blue", ((COLORGET)P("D3DRMColorGetBlue"))(0x80402010));
    val("alpha", ((COLORGET)P("D3DRMColorGetAlpha"))(0x80402010));

    setv(&a, 1.0f, 2.0f, 3.0f);
    setv(&b, -4.0f, 0.5f, 2.0f);
    vec("add", ((V3)P("D3DRMVectorAdd"))(&r, &a, &b));
    vec("sub", ((V3)P("D3DRMVectorSubtract"))(&r, &a, &b));
    vec("cross", ((V3)P("D3DRMVectorCrossProduct"))(&r, &a, &b));
    val("dot", ((VDOT)P("D3DRMVectorDotProduct"))(&a, &b));
    val("modulus", ((VMOD)P("D3DRMVectorModulus"))(&a));
    vec("scale", ((VSCALE)P("D3DRMVectorScale"))(&r, &a, -0.5f));
    r = a;
    vec("normalize", ((V1)P("D3DRMVectorNormalize"))(&r));
    setv(&r, 0.0f, 0.0f, 0.0f);
    vec("normalize zero", ((V1)P("D3DRMVectorNormalize"))(&r));
    setv(&axis, 0.0f, 1.0f, 0.0f);
    vec("reflect", ((V3)P("D3DRMVectorReflect"))(&r, &a, &axis));
    vec("rotate", ((VROT)P("D3DRMVectorRotate"))(&r, &a, &axis, 1.5707964f));
    setv(&axis, 0.0f, 0.0f, 0.0f);
    vec("rotate zero axis", ((VROT)P("D3DRMVectorRotate"))(&r, &a, &axis, 1.0f));
    srand(7);
    ((V1)P("D3DRMVectorRandom"))(&r);
    val("random modulus", ((VMOD)P("D3DRMVectorModulus"))(&r));

    setv(&axis, 0.0f, 0.0f, 1.0f);
    quat("q from rot", ((QFROMROT)P("D3DRMQuaternionFromRotation"))(&q1, &axis, 1.0f));
    setv(&axis, 1.0f, 0.0f, 0.0f);
    ((QFROMROT)P("D3DRMQuaternionFromRotation"))(&q2, &axis, 0.5f);
    quat("q mul", ((QMUL)P("D3DRMQuaternionMultiply"))(&q, &q1, &q2));
    quat("q slerp 0", ((QSLERP)P("D3DRMQuaternionSlerp"))(&q, &q1, &q2, 0.0f));
    quat("q slerp .3", ((QSLERP)P("D3DRMQuaternionSlerp"))(&q, &q1, &q2, 0.3f));
    quat("q slerp 1", ((QSLERP)P("D3DRMQuaternionSlerp"))(&q, &q1, &q2, 1.0f));
    quat("q slerp self", ((QSLERP)P("D3DRMQuaternionSlerp"))(&q, &q1, &q1, 0.5f));
    ((MATFROMQ)P("D3DRMMatrixFromQuaternion"))(m, &q);
    mat("q matrix", m);
}

/* ---- frames ----------------------------------------------------------------------------- */

static void frames(IDirect3DRM3 *rm)
{
    IDirect3DRMFrame3 *root = NULL, *child = NULL, *grand = NULL;
    IDirect3DRMFrameArray *kids = NULL;
    D3DRMMATRIX4D m;
    D3DVECTOR v, dir, up, w;
    DWORD size;
    char name[32];

    HR("frame root", IDirect3DRM3_CreateFrame(rm, NULL, &root));
    HR("frame child", IDirect3DRM3_CreateFrame(rm, root, &child));
    HR("frame grand", IDirect3DRM3_CreateFrame(rm, child, &grand));
    if (!root || !child || !grand)
        return;
    HR("children", IDirect3DRMFrame3_GetChildren(root, &kids));
    if (kids) {
        printf("child count=%lu\n", (unsigned long)IDirect3DRMFrameArray_GetSize(kids));
        IDirect3DRMFrameArray_Release(kids);
    }

    HR("translate", IDirect3DRMFrame3_AddTranslation(child, D3DRMCOMBINE_REPLACE, 1.0f, 2.0f,
                                                     3.0f));
    HR("rotate", IDirect3DRMFrame3_AddRotation(child, D3DRMCOMBINE_AFTER, 0.0f, 1.0f, 0.0f,
                                               0.7f));
    HR("scale", IDirect3DRMFrame3_AddScale(child, D3DRMCOMBINE_BEFORE, 2.0f, 2.0f, 0.5f));
    HR("transform child", IDirect3DRMFrame3_GetTransform(child, NULL, m));
    mat("child matrix", m);
    HR("grand translate", IDirect3DRMFrame3_AddTranslation(grand, D3DRMCOMBINE_REPLACE, 0.0f,
                                                           0.0f, 5.0f));
    HR("transform grand world", IDirect3DRMFrame3_GetTransform(grand, NULL, m));
    mat("grand world", m);
    HR("transform grand rel", IDirect3DRMFrame3_GetTransform(grand, root, m));
    mat("grand rel root", m);
    HR("position", IDirect3DRMFrame3_GetPosition(grand, root, &v));
    vec("grand position", &v);
    HR("position self", IDirect3DRMFrame3_GetPosition(grand, child, &v));
    vec("grand position in child", &v);

    setv(&v, 1.0f, 1.0f, 1.0f);
    HR("to world", IDirect3DRMFrame3_Transform(grand, &w, &v));
    vec("world", &w);
    HR("from world", IDirect3DRMFrame3_InverseTransform(grand, &v, &w));
    vec("back", &v);

    HR("orient", IDirect3DRMFrame3_SetOrientation(grand, root, 1.0f, 0.0f, 0.0f, 0.0f, 0.0f,
                                                  1.0f));
    HR("get orient", IDirect3DRMFrame3_GetOrientation(grand, root, &dir, &up));
    vec("dir", &dir);
    vec("up", &up);
    HR("orient degenerate", IDirect3DRMFrame3_SetOrientation(grand, root, 1.0f, 0.0f, 0.0f,
                                                             2.0f, 0.0f, 0.0f));

    HR("color", IDirect3DRMFrame3_SetColorRGB(grand, 0.5f, 0.25f, 1.0f));
    printf("frame color %08lx\n", (unsigned long)IDirect3DRMFrame3_GetColor(grand));
    HR("background", IDirect3DRMFrame3_SetSceneBackgroundRGB(root, 0.1f, 0.2f, 0.3f));
    printf("background %08lx\n", (unsigned long)IDirect3DRMFrame3_GetSceneBackground(root));
    HR("set name", IDirect3DRMFrame3_SetName(grand, "grandchild"));
    size = sizeof(name);
    HR("get name", IDirect3DRMFrame3_GetName(grand, &size, name));
    printf("name=%s size=%lu\n", name, (unsigned long)size);
    size = 3;
    HR("get name short", IDirect3DRMFrame3_GetName(grand, &size, name));
    size = sizeof(name);
    HR("class name", IDirect3DRMFrame3_GetClassName(grand, &size, name));
    printf("class=%s\n", name);

    HR("delete child", IDirect3DRMFrame3_DeleteChild(root, child));
    HR("delete again", IDirect3DRMFrame3_DeleteChild(root, child));
    HR("children after", IDirect3DRMFrame3_GetChildren(root, &kids));
    if (kids) {
        printf("child count=%lu\n", (unsigned long)IDirect3DRMFrameArray_GetSize(kids));
        IDirect3DRMFrameArray_Release(kids);
    }
    if (invalid) {
        HR("transform null", IDirect3DRMFrame3_Transform(grand, NULL, &v));
        HR("position null", IDirect3DRMFrame3_GetPosition(grand, root, NULL));
        HR("children null", IDirect3DRMFrame3_GetChildren(root, NULL));
    }
    IDirect3DRMFrame3_Release(grand);
    IDirect3DRMFrame3_Release(child);
    IDirect3DRMFrame3_Release(root);
}

/* ---- mesh builder: the .x loader -------------------------------------------------------- */

static char data_bad_version[] = "xof 0302txt 0064\n"
                                 "Header Object\n"
                                 "{\n"
                                 "1; 2; 3;\n"
                                 "}\n";

static char data_ok[] = "xof 0302txt 0064\n"
                        "Header Object\n"
                        "{\n"
                        "1; 0; 1;\n"
                        "}\n"
                        "Mesh Object\n"
                        "{\n"
                        "4;\n"
                        "1.0; 0.0; 0.0;,\n"
                        "0.0; 1.0; 0.0;,\n"
                        "0.0; 0.0; 1.0;,\n"
                        "1.0; 1.0; 1.0;;\n"
                        "3;\n"
                        "3; 0, 1, 2;,\n"
                        "3; 1, 2, 3;,\n"
                        "3; 3, 1, 2;;\n"
                        "}\n";

static char data_full[] = "xof 0302txt 0064\n"
                          "Header { 1; 0; 1; }\n"
                          "Mesh {\n"
                          " 3;\n"
                          " 0.1; 0.2; 0.3;,\n"
                          " 0.4; 0.5; 0.6;,\n"
                          " 0.7; 0.8; 0.9;;\n"
                          " 1;\n"
                          " 3; 0, 1, 2;;\n"
                          " MeshMaterialList {\n"
                          "  1; 1; 0;\n"
                          "  Material {\n"
                          "   0.0; 1.0; 0.0; 1.0;;\n"
                          "   30.0;\n"
                          "   1.0; 0.0; 0.0;;\n"
                          "   0.5; 0.5; 0.5;;\n"
                          "  }\n"
                          " }\n"
                          " MeshNormals {\n"
                          "  3;\n"
                          "  1.1; 1.2; 1.3;,\n"
                          "  1.4; 1.5; 1.6;,\n"
                          "  1.7; 1.8; 1.9;;\n"
                          "  1;"
                          "  3; 0, 1, 2;;\n"
                          " }\n"
                          " MeshTextureCoords {\n"
                          "  3;\n"
                          "  0.13; 0.17;,\n"
                          "  0.23; 0.27;,\n"
                          "  0.33; 0.37;;\n"
                          " }\n"
                          "}\n";

/* A closed square pyramid with consistent winding. Its normals are GENERATED (no MeshNormals),
 * so the geometry must be well-conditioned: the winetest's mesh (collinear vertices, each face
 * paired with its reverse) sums every vertex normal to ~0, and normalising that prints rounding
 * noise that differs by compiler and arch (the C alone gave different normals on i386 and
 * arm64). */
static char data_materials[] = "xof 0302txt 0064\n"
                               "Header { 1; 0; 1; }\n"
                               "Mesh mesh1 {\n"
                               " 5;\n"
                               " 0.0; 0.0; 0.0;,\n"
                               " 1.0; 0.0; 0.0;,\n"
                               " 1.0; 1.0; 0.0;,\n"
                               " 0.0; 1.0; 0.0;,\n"
                               " 0.5; 0.5; 1.0;;\n"
                               " 6;\n"
                               " 3; 0, 2, 1;,\n"
                               " 3; 0, 3, 2;,\n"
                               " 3; 0, 1, 4;,\n"
                               " 3; 1, 2, 4;,\n"
                               " 3; 2, 3, 4;,\n"
                               " 3; 3, 0, 4;;\n"
                               " MeshMaterialList {\n"
                               "  3; 6; 0, 1, 1, 2, 2, 2;\n"
                               "  Material mat1 {\n"
                               "   1.0; 0.0; 0.0; 0.1;;\n"
                               "   10.0;\n"
                               "   0.11; 0.12; 0.13;;\n"
                               "   0.14; 0.15; 0.16;;\n"
                               "  }\n"
                               "  Material mat2 {\n"
                               "   0.0; 1.0; 0.0; 0.2;;\n"
                               "   20.0;\n"
                               "   0.21; 0.22; 0.23;;\n"
                               "   0.24; 0.25; 0.26;;\n"
                               "  }\n"
                               "  Material mat3 {\n"
                               "   0.0; 0.0; 1.0; 0.3;;\n"
                               "   30.0;\n"
                               "   0.31; 0.32; 0.33;;\n"
                               "   0.34; 0.35; 0.36;;\n"
                               "  }\n"
                               " }\n"
                               "}\n";

static HRESULT load_mb(IDirect3DRMMeshBuilder3 *mb, char *data)
{
    D3DRMLOADMEMORY info;
    info.lpMemory = data;
    info.dSize = (DWORD)strlen(data);
    return IDirect3DRMMeshBuilder3_Load(mb, &info, NULL, D3DRMLOAD_FROMMEMORY, NULL, NULL);
}

static void dump_mesh(IDirect3DRMMeshBuilder3 *mb)
{
    IDirect3DRMMeshBuilder *mb1 = NULL;
    IDirect3DRMMesh *mesh = NULL;
    D3DVECTOR v[8], n[8];
    DWORD vc = 8, nc = 8, fs = 64, fd[64], i, groups;
    D3DRMBOX box;
    D3DVALUE u, w;

    printf("vertices=%lu faces=%lu\n", (unsigned long)IDirect3DRMMeshBuilder3_GetVertexCount(mb),
           (unsigned long)IDirect3DRMMeshBuilder3_GetFaceCount(mb));
    if (SUCCEEDED(IDirect3DRMMeshBuilder3_QueryInterface(mb, &IID_IDirect3DRMMeshBuilder,
                                                         (void **)&mb1))) {
        HR("get vertices", IDirect3DRMMeshBuilder_GetVertices(mb1, &vc, v, &nc, n, &fs, fd));
        printf("vc=%lu nc=%lu face data=%lu hash=%08lx\n", (unsigned long)vc, (unsigned long)nc,
               (unsigned long)fs, dx_hash(fd, fs * sizeof(DWORD)));
        for (i = 0; i < vc && i < 8; i++)
            vec("  v", &v[i]);
        for (i = 0; i < nc && i < 8; i++)
            vec("  n", &n[i]);
        IDirect3DRMMeshBuilder_Release(mb1);
    }
    for (i = 0; i < 3; i++) {
        u = w = -1.0f;
        printf("tex coords %lu hr=%08lx uv %.6g %.6g\n", (unsigned long)i,
               (unsigned long)IDirect3DRMMeshBuilder3_GetTextureCoordinates(mb, i, &u, &w),
               (double)u, (double)w);
    }
    memset(&box, 0, sizeof(box));
    HR("box", IDirect3DRMMeshBuilder3_GetBox(mb, &box));
    {
        vec("  min", &box.min);
        vec("  max", &box.max);
    }
    HR("create mesh", IDirect3DRMMeshBuilder3_CreateMesh(mb, &mesh));
    if (mesh) {
        groups = IDirect3DRMMesh_GetGroupCount(mesh);
        printf("groups=%lu\n", (unsigned long)groups);
        for (i = 0; i < groups && i < 4; i++) {
            unsigned gv = 0, gf = 0, gvpf = 0;
            DWORD dsize = 0;
            HR("  group", IDirect3DRMMesh_GetGroup(mesh, i, &gv, &gf, &gvpf, &dsize, NULL));
            printf("  group %lu: v=%u f=%u vpf=%u data=%lu color=%08lx\n", (unsigned long)i, gv,
                   gf, gvpf, (unsigned long)dsize,
                   (unsigned long)IDirect3DRMMesh_GetGroupColor(mesh, i));
        }
        HR("group out of range", IDirect3DRMMesh_GetGroup(mesh, 99, NULL, NULL, NULL, NULL, NULL));
        IDirect3DRMMesh_Release(mesh);
    }
}

static void meshbuilder(IDirect3DRM3 *rm)
{
    IDirect3DRMMeshBuilder3 *mb = NULL;
    D3DVECTOR v;
    DWORD size;
    char name[32];

    HR("meshbuilder", IDirect3DRM3_CreateMeshBuilder(rm, &mb));
    if (!mb)
        return;
    HR("load bad version", load_mb(mb, data_bad_version));
    HR("load ok", load_mb(mb, data_ok));
    dump_mesh(mb);
    HR("scale", IDirect3DRMMeshBuilder3_Scale(mb, 2.0f, 0.5f, -1.0f));
    /* mingw's IDirect3DRMMeshBuilder3_Translate macro drops two of its arguments. */
    HR("translate", mb->lpVtbl->Translate(mb, 1.0f, 1.0f, 1.0f));
    dump_mesh(mb);
    HR("load full", load_mb(mb, data_full));
    dump_mesh(mb);
    HR("load materials", load_mb(mb, data_materials));
    dump_mesh(mb);
    size = sizeof(name);
    name[0] = 0;
    HR("mb name", IDirect3DRMMeshBuilder3_GetName(mb, &size, name));
    printf("mb name=%s size=%lu\n", name, (unsigned long)size);
    setv(&v, 9.0f, 8.0f, 7.0f);
    printf("add vertex=%d\n", IDirect3DRMMeshBuilder3_AddVertex(mb, v.x, v.y, v.z));
    printf("add normal=%d\n", IDirect3DRMMeshBuilder3_AddNormal(mb, 0.0f, 0.0f, 1.0f));
    HR("set color", IDirect3DRMMeshBuilder3_SetColorRGB(mb, 1.0f, 0.5f, 0.0f));
    dump_mesh(mb);
    if (invalid) {
        HR("load null", IDirect3DRMMeshBuilder3_Load(mb, NULL, NULL, D3DRMLOAD_FROMMEMORY, NULL,
                                                     NULL));
        HR("box null", IDirect3DRMMeshBuilder3_GetBox(mb, NULL));
        HR("tex null", IDirect3DRMMeshBuilder3_GetTextureCoordinates(mb, 0, NULL, NULL));
    }
    IDirect3DRMMeshBuilder3_Release(mb);
}

/* ---- materials, lights ------------------------------------------------------------------ */

static void material_light(IDirect3DRM3 *rm)
{
    IDirect3DRMMaterial2 *m = NULL;
    IDirect3DRMLight *l = NULL;
    D3DVALUE r, g, b;

    HR("material", IDirect3DRM3_CreateMaterial(rm, 12.5f, &m));
    if (m) {
        val("power", IDirect3DRMMaterial2_GetPower(m));
        HR("set specular", IDirect3DRMMaterial2_SetSpecular(m, 0.1f, 0.2f, 1.7f));
        HR("get specular", IDirect3DRMMaterial2_GetSpecular(m, &r, &g, &b));
        printf("specular %.6g %.6g %.6g\n", (double)r, (double)g, (double)b);
        HR("set emissive", IDirect3DRMMaterial2_SetEmissive(m, -0.5f, 0.5f, 0.25f));
        HR("get emissive", IDirect3DRMMaterial2_GetEmissive(m, &r, &g, &b));
        printf("emissive %.6g %.6g %.6g\n", (double)r, (double)g, (double)b);
        HR("set ambient", IDirect3DRMMaterial2_SetAmbient(m, 0.3f, 0.3f, 0.3f));
        IDirect3DRMMaterial2_Release(m);
    }
    HR("light", IDirect3DRM3_CreateLightRGB(rm, D3DRMLIGHT_SPOT, 0.5f, 1.0f, 0.25f, &l));
    if (l) {
        printf("light type=%d color=%08lx\n", IDirect3DRMLight_GetType(l),
               (unsigned long)IDirect3DRMLight_GetColor(l));
        val("range", IDirect3DRMLight_GetRange(l));
        val("umbra", IDirect3DRMLight_GetUmbra(l));
        val("penumbra", IDirect3DRMLight_GetPenumbra(l));
        val("constant att", IDirect3DRMLight_GetConstantAttenuation(l));
        HR("set range", IDirect3DRMLight_SetRange(l, 42.0f));
        HR("set umbra", IDirect3DRMLight_SetUmbra(l, 0.25f));
        HR("set type", IDirect3DRMLight_SetType(l, D3DRMLIGHT_POINT));
        HR("set color", IDirect3DRMLight_SetColorRGB(l, 2.0f, -1.0f, 0.5f));
        printf("light type=%d color=%08lx\n", IDirect3DRMLight_GetType(l),
               (unsigned long)IDirect3DRMLight_GetColor(l));
        val("range", IDirect3DRMLight_GetRange(l));
        val("umbra", IDirect3DRMLight_GetUmbra(l));
        IDirect3DRMLight_Release(l);
    }
}

/* ---- animation -------------------------------------------------------------------------- */

static void animation(IDirect3DRM3 *rm)
{
    IDirect3DRMAnimation2 *anim = NULL;
    IDirect3DRMFrame3 *frame = NULL;
    D3DRMANIMATIONKEY keys[8];
    D3DRMQUATERNION q;
    D3DVECTOR v, axis;
    DWORD count, i;

    HR("animation", IDirect3DRM3_CreateAnimation(rm, &anim));
    HR("anim frame", IDirect3DRM3_CreateFrame(rm, NULL, &frame));
    if (!anim || !frame)
        goto done;
    printf("options=%08lx\n", (unsigned long)IDirect3DRMAnimation2_GetOptions(anim));
    HR("pos key 3", IDirect3DRMAnimation2_AddPositionKey(anim, 3.0f, 3.0f, 0.0f, 0.0f));
    HR("pos key 1", IDirect3DRMAnimation2_AddPositionKey(anim, 1.0f, 1.0f, 0.0f, 0.0f));
    HR("pos key 2", IDirect3DRMAnimation2_AddPositionKey(anim, 2.0f, 2.0f, 4.0f, 0.0f));
    HR("pos key dup", IDirect3DRMAnimation2_AddPositionKey(anim, 2.0f, 2.0f, 8.0f, 0.0f));
    HR("scale key", IDirect3DRMAnimation2_AddScaleKey(anim, 1.0f, 1.0f, 2.0f, 1.0f));
    setv(&axis, 0.0f, 0.0f, 1.0f);
    ((QFROMROT)P("D3DRMQuaternionFromRotation"))(&q, &axis, 0.5f);
    HR("rot key", IDirect3DRMAnimation2_AddRotateKey(anim, 2.0f, &q));
    count = 0;
    HR("key count", IDirect3DRMAnimation2_GetKeys(anim, 0.0f, 10.0f, &count, NULL));
    printf("keys=%lu\n", (unsigned long)count);
    if (count > 8)
        count = 8;
    memset(keys, 0, sizeof(keys));
    HR("keys", IDirect3DRMAnimation2_GetKeys(anim, 0.0f, 10.0f, &count, keys));
    for (i = 0; i < count; i++)
        printf("  key type=%lu time=%.6g id=%lu\n", (unsigned long)keys[i].dwKeyType,
               (double)keys[i].dvTime, (unsigned long)keys[i].dwID);
    count = 8;
    HR("keys window", IDirect3DRMAnimation2_GetKeys(anim, 1.5f, 2.5f, &count, keys));
    printf("window keys=%lu\n", (unsigned long)count);
    HR("delete key", IDirect3DRMAnimation2_DeleteKey(anim, 1.0f));

    HR("set frame", IDirect3DRMAnimation2_SetFrame(anim, frame));
    HR("options linear", IDirect3DRMAnimation2_SetOptions(anim, D3DRMANIMATION_LINEARPOSITION |
                                                          D3DRMANIMATION_OPEN |
                                                          D3DRMANIMATION_POSITION));
    for (i = 0; i < 5; i++) {
        HR("set time", IDirect3DRMAnimation2_SetTime(anim, 0.75f * i));
        IDirect3DRMFrame3_GetPosition(frame, NULL, &v);
        vec("  at", &v);
    }
    HR("options spline", IDirect3DRMAnimation2_SetOptions(anim, D3DRMANIMATION_SPLINEPOSITION |
                                                          D3DRMANIMATION_CLOSED |
                                                          D3DRMANIMATION_POSITION));
    HR("set time spline", IDirect3DRMAnimation2_SetTime(anim, 2.5f));
    IDirect3DRMFrame3_GetPosition(frame, NULL, &v);
    vec("  spline at", &v);
    HR("options bad", IDirect3DRMAnimation2_SetOptions(anim, D3DRMANIMATION_OPEN |
                                                       D3DRMANIMATION_CLOSED));
    if (invalid) {
        HR("add key null", IDirect3DRMAnimation2_AddKey(anim, NULL));
        HR("keys null count", IDirect3DRMAnimation2_GetKeys(anim, 0.0f, 1.0f, NULL, NULL));
    }
done:
    if (frame)
        IDirect3DRMFrame3_Release(frame);
    if (anim)
        IDirect3DRMAnimation2_Release(anim);
}

/* ---- IDirect3DRM3::Load ----------------------------------------------------------------- */

static char data_load[] = "xof 0302txt 0064\n"
                          "Header Object\n"
                          "{\n"
                          "1; 0; 1;\n"
                          "}\n"
                          "Mesh Object1\n"
                          "{\n"
                          " 1;\n"
                          " 0.1; 0.2; 0.3;,\n"
                          " 1;\n"
                          " 3; 0, 1, 2;;\n"
                          "}\n"
                          "Mesh Object2\n"
                          "{\n"
                          " 1;\n"
                          " 0.1; 0.2; 0.3;,\n"
                          " 1;\n"
                          " 3; 0, 1, 2;;\n"
                          "}\n"
                          "Frame Scene\n"
                          "{\n"
                          " {Object1}\n"
                          " {Object2}\n"
                          "}\n"
                          "Material\n"
                          "{\n"
                          " 0.1, 0.2, 0.3, 0.4;;\n"
                          " 0.5;\n"
                          " 0.6, 0.7, 0.8;;\n"
                          " 0.9, 1.0, 1.1;;\n"
                          "}\n";

static int loaded;

/* D3DRMLOADCALLBACK is __cdecl. */
static void load_cb(IDirect3DRMObject *obj, REFIID iid, void *ctx)
{
    char name[64];
    DWORD size = sizeof(name);
    name[0] = 0;
    IDirect3DRMObject_GetClassName(obj, &size, name);
    printf("  loaded #%d class=%s iid=%08lx\n", ++loaded, name, iid ? iid->Data1 : 0);
}

static void rm_load(IDirect3DRM3 *rm)
{
    static const IID *all[] = {&IID_IDirect3DRMMeshBuilder, &IID_IDirect3DRMFrame,
                               &IID_IDirect3DRMMaterial};
    static const IID *meshes[] = {&IID_IDirect3DRMMeshBuilder};
    D3DRMLOADMEMORY info;

    info.lpMemory = data_load;
    info.dSize = (DWORD)strlen(data_load);
    loaded = 0;
    HR("load all", IDirect3DRM3_Load(rm, &info, NULL, (IID **)all, 3, D3DRMLOAD_FROMMEMORY,
                                     load_cb, NULL, NULL, NULL, NULL));
    printf("loaded=%d\n", loaded);
    loaded = 0;
    HR("load meshes", IDirect3DRM3_Load(rm, &info, NULL, (IID **)meshes, 1,
                                        D3DRMLOAD_FROMMEMORY, load_cb, NULL, NULL, NULL, NULL));
    printf("loaded=%d\n", loaded);
    info.lpMemory = data_bad_version;
    info.dSize = (DWORD)strlen(data_bad_version);
    HR("load bad", IDirect3DRM3_Load(rm, &info, NULL, (IID **)all, 3, D3DRMLOAD_FROMMEMORY,
                                     load_cb, NULL, NULL, NULL, NULL));
}

/* ---- the object ------------------------------------------------------------------------ */

int main(int argc, char **argv)
{
    IDirect3DRM *rm = NULL;
    IDirect3DRM2 *rm2 = NULL;
    IDirect3DRM3 *rm3 = NULL;
    IClassFactory *cf = NULL;

    invalid = argc > 1 && !strcmp(argv[1], "invalid");
    dx_load(L"d3drm");
    math();
    HR("d3drm create", ((RMCREATE)P("Direct3DRMCreate"))(&rm));
    if (!rm)
        return DONE();
    HR("qi rm2", IDirect3DRM_QueryInterface(rm, &IID_IDirect3DRM2, (void **)&rm2));
    HR("qi rm3", IDirect3DRM_QueryInterface(rm, &IID_IDirect3DRM3, (void **)&rm3));
    HR("qi frame", IDirect3DRM_QueryInterface(rm, &IID_IDirect3DRMFrame, (void **)&cf));
    HR("class object", ((GETCLASS)P("DllGetClassObject"))(&CLSID_CDirect3DRM, &IID_IClassFactory,
                                                         (void **)&cf));
    if (cf)
        IClassFactory_Release(cf);
    if (rm3) {
        frames(rm3);
        meshbuilder(rm3);
        material_light(rm3);
        animation(rm3);
        rm_load(rm3);
        printf("rm3 release=%lu\n", (unsigned long)IDirect3DRM3_Release(rm3));
    }
    if (rm2)
        printf("rm2 release=%lu\n", (unsigned long)IDirect3DRM2_Release(rm2));
    printf("rm release=%lu\n", (unsigned long)IDirect3DRM_Release(rm));
    if (invalid)
        HR("create null", ((RMCREATE)P("Direct3DRMCreate"))(NULL));
    HR("DllCanUnloadNow", ((CANUNLOAD)P("DllCanUnloadNow"))());
    return DONE();
}
