"""Shipped contracts over code no hand-written *-difftest crate grades.

cryptlib's MD4/MD5/SHA1 (records from arbitrary sampled context states), rtl's CRC32
(a selected static table) and rtl's run-encode pair (a UNICODE_STRING whose Buffer is
a Length-sized byte pointee, plus a scripted NtQuerySystemTime fixture) and rtl's LZNT1
(encoder-produced example streams, with mutants reaching the lznt1.rs support module), and
the boot loaders' table-less NLS (boot/rtl/nlsboot.c vs blrtl-rust), and normaliz's
Wine-derived IDN conversions (WCHAR-counted buffers, a last-error and heap probe).
"""

from pathlib import Path

import pytest

from rustconv.difftest_contract import ContractError, grade, load_contract, selected_rust

DATA = Path(__file__).resolve().parents[1] / "data/difftest"


@pytest.mark.parametrize("name", ["md4", "md5", "sha1", "crc32", "encode", "compress", "nlsboot"])
def test_shipped_target_passes_with_every_mutant_detected(tmp_path, name):
    report = grade(DATA / f"{name}.json", tmp_path / name)
    assert report["status"] == "pass", report
    assert report["mismatches"] == 0
    assert all(m["detected"] for m in report["mutants"])


@pytest.mark.skipif(
    not (DATA.parents[3] / "build-amd64/sdk/include/psdk/winnt.h").is_file(),
    reason="reactos-amd64 host profile needs this worktree's generated headers: "
    "./vibeos-cli build --arch amd64",
)
def test_wine_version_dll_through_the_host_profile(tmp_path):
    """A whole Wine TU against the tree's real headers, a shared env, generated traps."""
    report = grade(DATA / "version.json", tmp_path / "version")
    assert report["status"] == "pass", report
    assert report["mismatches"] == 0
    assert "LZOpenFileW" in report["c_traps"]
    assert all(m["detected"] for m in report["mutants"])


@pytest.mark.skipif(
    not (DATA.parents[3] / "build-amd64/sdk/include/psdk/winnt.h").is_file(),
    reason="reactos-amd64 host profile needs this worktree's generated headers: "
    "./vibeos-cli build --arch amd64",
)
def test_getopt_through_a_shared_driver_that_calls_back_into_the_graded_code(tmp_path):
    """getopt_env.c's driver calls getopt/optind: the genuine TU's own names, never traps.

    Also the K&R definitions getopt.c is written in, waived for the genuine TU only."""
    report = grade(DATA / "getopt.json", tmp_path / "getopt")
    assert report["status"] == "pass", report
    assert report["mismatches"] == 0
    assert not {"getopt", "getopt_long", "optind", "optarg"} & set(report["c_traps"])
    assert all(m["detected"] for m in report["mutants"])


@pytest.mark.skipif(
    not (DATA.parents[3] / "build-amd64/sdk/include/psdk/winnt.h").is_file(),
    reason="reactos-amd64 host profile needs this worktree's generated headers: "
    "./vibeos-cli build --arch amd64",
)
@pytest.mark.parametrize("name", ["normaliz_ascii", "normaliz_unicode"])
def test_normaliz_idn_through_the_env_probe(tmp_path, name):
    """The probe grades what the return value cannot: an error code, a leaked block."""
    report = grade(DATA / f"{name}.json", tmp_path / name)
    assert report["status"] == "pass", report
    assert report["mismatches"] == 0
    assert report["c_traps"] == []
    assert all(m["detected"] for m in report["mutants"])
    if name == "normaliz_ascii":
        # Same return, same buffers: only the probe sees these two.
        detected = {m["name"] for m in report["mutants"] if m["detected"]}
        assert {"unassigned_code", "long_label_leak"} <= detected


def _resolved(name: str) -> dict:
    import json

    data = json.loads((DATA / f"{name}.json").read_text())
    base = DATA.resolve()
    for key in ("c_source", "c_prelude", "rust_source"):
        data[key] = str((base / data[key]).resolve())
    data["c_env"] = [str((base / p).resolve()) for p in data["c_env"]]
    data["rust_support"] = {k: str((base / v).resolve()) for k, v in data["rust_support"].items()}
    return data


def test_env_probe_requires_a_shared_env(tmp_path):
    import json

    data = _resolved("normaliz_ascii")
    data["c_env"] = []
    path = tmp_path / "bad.json"
    path.write_text(json.dumps(data))
    with pytest.raises(ContractError, match="c_env_probe requires c_env"):
        load_contract(path)


def test_wchar_examples_set_their_count_and_must_be_whole_elements(tmp_path):
    import json

    from rustconv.difftest_contract import generate_contract_cases

    data = _resolved("normaliz_unicode")
    path = tmp_path / "ok.json"
    path.write_text(json.dumps(data))
    cases = generate_contract_cases(load_contract(path))
    assert cases and all(
        len(bytes.fromhex(c["allocations"]["src"])) == 2 * c["args"]["src_cch"] for c in cases
    )
    data["functions"][0]["args"][1]["examples"].append("616")
    path.write_text(json.dumps(data))
    with pytest.raises(ContractError):
        load_contract(path)
    data["functions"][0]["args"][1]["examples"][-1] = "61"
    path.write_text(json.dumps(data))
    with pytest.raises(ContractError, match="whole number of elements"):
        load_contract(path)


def test_byte_pointee_fault_proves_the_allocation_ends_at_length(tmp_path):
    report = grade(DATA / "encode.json", tmp_path / "encode")
    overread = next(m for m in report["mutants"] if m["name"] == "encode_overread")
    assert overread["fault"]["phase"] == "calling"


def test_byte_pointee_length_must_name_a_root_scalar(tmp_path):
    import json

    data = json.loads((DATA / "encode.json").read_text())
    for fn in data["functions"]:
        for arg in fn["args"]:
            if "record" in arg:
                arg["record"]["pointees"][0]["bytes"]["length"] = "Buffer"
    base = DATA.resolve()
    for key in ("c_source", "c_prelude", "rust_source"):
        data[key] = str((base / data[key]).resolve())
    data["c_include_dirs"] = [str((base / p).resolve()) for p in data["c_include_dirs"]]
    data["rust_support"] = {k: str((base / v).resolve()) for k, v in data["rust_support"].items()}
    path = tmp_path / "bad.json"
    path.write_text(json.dumps(data))
    with pytest.raises(ContractError, match="bytes length must name a root"):
        load_contract(path)


def test_selection_copies_non_function_items_and_guarded_twins():
    source = (
        "#![cfg_attr(not(test), no_std)]\n"
        "static TABLE: [u32; 2] = [1, 2];\n"
        "macro_rules! twice { ($x:expr) => { $x * 2 } }\n"
        "#[cfg(not(test))]\nfn pick() -> u32 { 1 }\n"
        "#[cfg(test)]\nfn pick() -> u32 { 2 }\n"
        "fn body() -> u32 { twice!(TABLE[1]) + pick() }\n"
    )
    out = selected_rust(source, ["TABLE", "twice", "pick", "body"], preserve_cfg=True)
    assert "static TABLE" in out and "macro_rules! twice" in out
    assert out.count("fn pick") == 2
    assert "no_std" not in out
    with pytest.raises(ContractError, match="duplicate"):
        selected_rust("fn a() {}\nfn a() {}\n", ["a"], preserve_cfg=True)
