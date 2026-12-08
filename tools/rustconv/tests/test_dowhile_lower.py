"""`dowhile_lower`: a do-while's own `continue` lowered to exact C before the model sees it."""

import shutil
import subprocess
from pathlib import Path

import pytest

from rustconv.dowhile_lower import DoWhileLowerError, lower

CASES = r"""
int f1(int n) { int i = 0, acc = 0; do { i++; if (i % 3 == 0) continue; /* continue; */
  acc += i; if (acc > 50) break; for (int j = 0; j < 3; j++) { if (j == 1) continue; acc += j; }
  switch (i) { case 2: acc += 100; break; default: break; } } while (i < n);
  return acc * 1000 + i; }
int f2(int n) { int i = 0, acc = 0; const char *s = "continue;"; do { i++;
  while (acc < i) { acc++; if (acc == 4) break; } if (i & 1) continue; acc += 7; } while (i < n);
  return acc + (s[0] == 'c'); }
int f3(int n) { int i = 0, k = 0, acc = 0; do { i++; k = 0; do { k++; if (k == 2) continue;
  acc += k; } while (k < 4); if (i == 3) continue; if (i == 7) break; acc += 1000; } while (i < n);
  return acc; }
int f4(int n) { int i = 0, acc = 0; do { i++; for (int j = 0; j < 4; j++) if (j == 2) continue;
  else acc++; if (i == 2) continue; acc += 10; } while (i < n); return acc; }
"""


def test_every_continue_carrying_loop_is_lowered_and_nothing_else() -> None:
    out, n = lower(CASES)
    assert n == 5  # f1, f2, f3's outer AND inner, f4
    assert lower("do { x++; } while (x < 3);") == ("do { x++; } while (x < 3);", 0)
    assert "continue; */" in out and '"continue;"' in out  # comments and strings untouched


@pytest.mark.skipif(shutil.which("cc") is None, reason="no C compiler")
def test_lowered_c_computes_what_the_original_does(tmp_path: Path) -> None:
    lowered, _ = lower(CASES)
    (tmp_path / "a.c").write_text(CASES)
    (tmp_path / "b.c").write_text(lowered.replace("int f", "int g"))
    calls = "".join(f"if (f{k}(n) != g{k}(n)) bad++;" for k in range(1, 5))
    decls = "".join(f"int f{k}(int); int g{k}(int);" for k in range(1, 5))
    (tmp_path / "m.c").write_text(
        f"{decls}\nint main(void) {{ int bad = 0; for (int n = 0; n < 15; n++) {{ {calls} }} "
        "return bad; }\n"
    )
    exe = tmp_path / "t"
    subprocess.run(["cc", "-o", exe, *(tmp_path / f for f in ("a.c", "b.c", "m.c"))], check=True)
    assert subprocess.run([exe]).returncode == 0


def test_an_own_break_sets_a_flag_the_condition_test_honours() -> None:
    out, n = lower("do { if (a) continue; if (b) break; } while (c);")
    assert n == 1
    assert "{ rustconv_dw_brk_0 = 1; break; }" in out
    assert "if (rustconv_dw_brk_0 || !(c)) break;" in out


def test_a_dead_preprocessor_arm_does_not_steal_the_body() -> None:
    # tftpd: two loop headers, one per arm, above ONE body. The #else arm is dead.
    body = (
        "do {\n#ifdef __REACTOS__\n  for (int j = 0; j < n; j++)\n#else\n"
        "  for (int j = 0; j <= 32; j++)\n#endif\n  { if (j) break; }\n"
        "  if (x) continue;\n} while (more());"
    )
    out, n = lower(body)
    assert n == 1
    assert "rustconv_dw_brk" not in out  # that `break` is the for's, not the do-while's
    assert "#else" in out  # the C keeps both arms; only the scan ignores the dead one


def test_refuses_what_it_cannot_lower_exactly() -> None:
    with pytest.raises(DoWhileLowerError, match="inside a `switch`"):
        lower("do { switch (x) { case 1: continue; } } while (y);")
    with pytest.raises(DoWhileLowerError, match="cannot settle"):
        lower("do {\n#ifdef SOME_FLAG\n  if (a) continue;\n#endif\n} while (y);")


def test_an_unsettled_arm_elsewhere_in_the_body_is_not_its_business() -> None:
    body = "#ifdef SOME_FLAG\nfor (;;) { break; }\n#endif\ndo { x++; } while (x < 3);"
    assert lower(body) == (body, 0)
    body2 = "#ifdef SOME_FLAG\nfor (;;) { break; }\n#endif\ndo { if (a) continue; } while (y);"
    assert lower(body2)[1] == 1
