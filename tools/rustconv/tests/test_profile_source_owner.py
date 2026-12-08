from rustconv import profile_derive as profile


def test_partial_flip_audits_the_requested_retained_source(tmp_path, monkeypatch):
    (tmp_path / "pin.c").write_text("void Pin(void) {}")
    (tmp_path / "main.c").write_text("void Main(void) {}")
    (tmp_path / "CMakeLists.txt").write_text(
        "list(APPEND SOURCE\n main.c\n # pin.c # Rust replacement\n)\nadd_library(audio MODULE ${SOURCE})\nset_module_type(audio kernelmodedriver)\n"
    )
    calls = []
    monkeypatch.setattr(profile, "derive", lambda *a, **kw: calls.append(kw))
    profile.derive_source(tmp_path / "pin.c", tmp_path, arch="amd64")
    assert calls[0]["target"] == "audio"
    assert calls[0]["flipped_sources"] is True


def test_static_source_owner_wins_over_nearby_dll(tmp_path, monkeypatch):
    (tmp_path / "math.c").write_text("int Fn(void) {return 0;}")
    (tmp_path / "CMakeLists.txt").write_text(
        "add_library(crt MODULE generated.c)\nset_module_type(crt win32dll)\nadd_library(crt_static STATIC math.c)\n"
    )
    calls = []
    monkeypatch.setattr(profile, "derive", lambda *a, **kw: calls.append(kw))
    profile.derive_source(
        tmp_path / "math.c", tmp_path, arch="amd64", preferred_target="crt", usermode=True
    )
    assert calls[0]["target"] == "crt_static"
    assert calls[0]["usermode"] is True


def test_cargo_cell_and_its_shims_are_one_owner(tmp_path, monkeypatch):
    # installfreeldr: the cell is credited with its shims' TUs, so the pair is not ambiguous.
    (tmp_path / "install.c").write_text("int main(void) {return 0;}")
    (tmp_path / "CMakeLists.txt").write_text(
        "add_library(ifl_shims OBJECT install.c)\n"
        "add_cargo_module(ifl ifl-cargo ifl.exe\n    KIND win32exe\n    EXTRA_DEPENDS ifl_shims)\n"
    )
    calls = []
    monkeypatch.setattr(profile, "derive", lambda *a, **kw: calls.append(kw))
    profile.derive_source(tmp_path / "install.c", tmp_path, arch="i386", usermode=True)
    assert calls[0]["target"] == "ifl"


def test_configured_targets_reads_the_ninja_graph_not_the_binary_dir(tmp_path):
    (tmp_path / "mod").mkdir()
    (tmp_path / "mod/CMakeLists.txt").write_text("add_executable(ifl a.c)\n")
    for arch, graph in (
        ("i386", "build ifl: phony mod/ifl\n"),
        ("arm64", "build other: phony x\n"),
    ):
        (tmp_path / f"build-{arch}/mod").mkdir(parents=True)  # a leftover dir on arm64 too
        (tmp_path / f"build-{arch}/build.ninja").write_text(graph)
    profile._ninja_targets.cache_clear()
    assert profile.configured_targets(tmp_path, "i386", tmp_path / "mod") == {"ifl"}
    assert profile.configured_targets(tmp_path, "arm64", tmp_path / "mod") == set()
