"""C's integer promotion and usual arithmetic conversions, applied to lowered `macro_rules!`.

WHY THIS EXISTS
---------------
C computes `a OP b` in `int` when an operand is narrower (BYTE, WORD, CHAR, SHORT), and
brings mixed operands to one common type first (`int` vs `unsigned` is unsigned: `-1 < 1u` is
false). Rust does neither, and a `macro_rules!` parameter is an untyped `$x:expr`, so a ported
macro body cannot spell the promotion with `as`: the operand's type is the CALLER's. The
result was either a macro that compiles nowhere (mcicda's `FRAME_OF_ADDR(a)
((a)[1]*CDFRAMES_PERMIN + ...)` over a UCHAR[4]: 140 errors) or, worse, one that compiles with
u8/u16 arithmetic that wraps where C computes in int (`b << 8` on a byte loses the byte;
`(u16)a - (u16)b < 0` is never true).

WHAT IT DOES
------------
Parses each arm of a `macro_rules!` (Rust token level, the shape the model and
sdk_macros.py write) and rewrites every operator whose operand type the macro cannot know
into a call of win32macros-rust's `c_arith` (`c_mul(a, b)` is C's `a * b` for whatever types
reach it; every port crate depends on win32macros-rust). An operand "the macro cannot know"
is one derived from a parameter (`$a`, `$a[1]`, `(*$p).f`, a `let` bound to one), a cast to
a narrower-than-int type, or an operand this pass already rewrote (its type is now C's common
type, so the operator above it must convert too). Typed operands (`x as DWORD`, literals,
constants, calls) are left alone, so a macro with nothing to promote is unchanged.

A rewritten value that lands where Rust wants a specific type -- an assignment, a typed
`let`, a call argument, a struct field, an index -- gets `as _` / `as usize`, C's implicit
conversion there. The calls cannot run in `const` context (trait methods are not const on
stable); see c_arith.rs.

Applied at RENDER time (local_macros.render_items, sdk_macros.render_macro), so banked
model replies pick it up on replay for $0, and `rustconv port macros-rerender` re-applies it
to blocks already in the tree. An arm this parser cannot read is reported by name, never
silently passed through: `PromotionError`.
"""

from __future__ import annotations

import re
from dataclasses import dataclass, field

PFX = "::win32macros_rust::c_arith::"


class PromotionError(ValueError):
    """A macro arm the parser cannot read, so its arithmetic could not be checked."""


# --------------------------------------------------------------------------------------
# tokens
# --------------------------------------------------------------------------------------

_INT_SUFFIX = r"(?:[iu](?:8|16|32|64|128|size))"
_TOKEN = re.compile(
    r"""
    (?P<ws>\s+|//[^\n]*|/\*.*?\*/)
  | (?P<str>b?r(?P<hash>\#*)".*?"(?P=hash)|[bc]?"(?:\\.|[^"\\])*")
  | (?P<chr>b?'(?:\\.|[^'\\])')
  | (?P<life>'[A-Za-z_]\w*)
  | (?P<num>0[xX][0-9a-fA-F_]+"""
    + _INT_SUFFIX
    + r"""?|0[bB][01_]+"""
    + _INT_SUFFIX
    + r"""?|0[oO][0-7_]+"""
    + _INT_SUFFIX
    + r"""?|\d[\d_]*(?:\.(?![.A-Za-z_])\d*)?(?:[eE][+-]?\d+)?(?:"""
    + _INT_SUFFIX
    + r"""|f32|f64)?)
  | (?P<meta>\$[A-Za-z_]\w*)
  | (?P<id>r\#[A-Za-z_]\w*|[A-Za-z_]\w*)
  | (?P<punct><<=|>>=|\.\.\.|\.\.=|::|->|=>|==|!=|<=|>=|&&|\|\||\+=|-=|\*=|/=|%=|\^=
      |&=|\|=|<<|>>|\.\.|[-+*/%^!&|=<>@.,;:\#$?~])
  | (?P<open>[(\[{])
  | (?P<close>[)\]}])
    """,
    re.S | re.X,
)


@dataclass
class Tok:
    kind: str
    text: str
    start: int
    end: int


def tokenize(text: str) -> list[Tok]:
    out: list[Tok] = []
    pos = 0
    while pos < len(text):
        m = _TOKEN.match(text, pos)
        if not m:
            raise PromotionError(f"cannot tokenize at {text[pos : pos + 20]!r}")
        kind = m.lastgroup or ""
        if kind == "hash":
            kind = "str"
        if kind != "ws":
            out.append(Tok(kind, m.group(0), m.start(), m.end()))
        pos = m.end()
    return out


# --------------------------------------------------------------------------------------
# tree
# --------------------------------------------------------------------------------------


@dataclass
class Node:
    kind: str  # see _Parser
    start: int
    end: int
    kids: list[Node] = field(default_factory=list)
    op: str = ""
    text: str = ""  # leaf text / cast type / callee
    # filled by the rewrite
    cls: str = "other"
    repl: str | None = None
    wrap: str = ""  # " as _" / " as usize" appended to the rendered node
    pin: bool = False  # an `if` whose type is fixed by its arms, not by the caller (_if_arms)
    lit_args: bool = False  # a c_arith call already in the text: its literal args get C's type


# Operator precedence, Rust's (higher binds tighter). `as` is handled as postfix-ish binary.
_PREC = {
    "||": 1,
    "&&": 2,
    "==": 3,
    "!=": 3,
    "<": 3,
    ">": 3,
    "<=": 3,
    ">=": 3,
    "|": 4,
    "^": 5,
    "&": 6,
    "<<": 7,
    ">>": 7,
    "+": 8,
    "-": 8,
    "*": 9,
    "/": 9,
    "%": 9,
}
_AS_PREC = 10
_ASSIGN = {"=", "+=", "-=", "*=", "/=", "%=", "^=", "&=", "|=", "<<=", ">>="}
_RANGE = {"..", "..="}
_BLOCKLIKE = {"if", "match", "loop", "while", "for", "unsafe"}
_ITEM_WORDS = {
    "const",
    "static",
    "fn",
    "struct",
    "enum",
    "union",
    "impl",
    "use",
    "extern",
    "type",
    "mod",
    "trait",
    "pub",
}


class _Parser:
    def __init__(self, toks: list[Tok]):
        self.t = toks
        self.match: dict[int, int] = {}
        stack: list[int] = []
        pairs = {")": "(", "]": "[", "}": "{"}
        for i, tok in enumerate(toks):
            if tok.kind == "open":
                stack.append(i)
            elif tok.kind == "close":
                if not stack or toks[stack[-1]].text != pairs[tok.text]:
                    raise PromotionError("unbalanced delimiters")
                self.match[stack.pop()] = i
        if stack:
            raise PromotionError("unbalanced delimiters")
        self.i = 0
        self.end = len(toks)

    # -- cursor -------------------------------------------------------------------------

    def peek(self, k: int = 0) -> Tok | None:
        j = self.i + k
        return self.t[j] if j < self.end else None

    def text_at(self, k: int = 0) -> str | None:
        tok = self.peek(k)
        return None if tok is None else tok.text

    def kind_at(self, k: int = 0) -> str | None:
        tok = self.peek(k)
        return None if tok is None else tok.kind

    def at(self, text: str, k: int = 0) -> bool:
        tok = self.peek(k)
        return tok is not None and tok.text == text and tok.kind != "str"

    def take(self, text: str | None = None) -> Tok:
        tok = self.peek()
        if tok is None or (text is not None and tok.text != text):
            raise PromotionError(f"expected {text!r}, found {tok.text if tok else 'end'!r}")
        self.i += 1
        return tok

    def sub(self, open_idx: int) -> _Parser:
        """A parser over the inside of the group opened at token `open_idx`."""
        p = _Parser.__new__(_Parser)
        p.t, p.match = self.t, self.match
        p.i, p.end = open_idx + 1, self.match[open_idx]
        return p

    def skip_group(self) -> Tok:
        """Consume a whole delimited group; return its closing token."""
        tok = self.peek()
        if tok is None or tok.kind != "open":
            raise PromotionError("expected a group")
        close = self.match[self.i]
        self.i = close + 1
        return self.t[close]

    def opaque_until(self, stops: set[str]) -> Node | None:
        """Raw tokens up to (not including) a top-level stop token."""
        first = self.peek()
        last = None
        while (tok := self.peek()) is not None and tok.text not in stops:
            last = self.skip_group() if tok.kind == "open" else self.take()
        if first is None or last is None:
            return None
        return Node("opaque", first.start, last.end)

    def repetition(self) -> Node | None:
        """`$( ... ) sep? kleene` -- a macro_rules repetition, kept as written."""
        if not (self.at("$") and self.text_at(1) == "("):
            return None
        start = self.take().start
        close = self.skip_group()
        end = close.end
        nxt = self.peek()
        if nxt is not None and nxt.text not in ("*", "+", "?") and nxt.kind != "open":
            after = self.peek(1)
            if after is not None and after.text in ("*", "+", "?"):
                self.take()
                nxt = self.peek()
        if nxt is not None and nxt.text in ("*", "+", "?"):
            end = self.take().end
        return Node("opaque", start, end)

    # -- statements -----------------------------------------------------------------------

    def stmts(self) -> list[Node]:
        out: list[Node] = []
        while self.peek() is not None:
            if self.at(";"):
                self.take()
                continue
            rep = self.repetition()
            if rep is not None:
                out.append(rep)
                continue
            tok = self.peek()
            assert tok is not None
            if tok.text == "#":
                # an attribute: `#[...]`
                self.take()
                if self.at("!"):
                    self.take()
                self.skip_group()
                continue
            if tok.text == "let":
                out.append(self.let())
                continue
            if (
                tok.kind == "id"
                and tok.text in _ITEM_WORDS
                and not (tok.text == "unsafe" or (tok.text == "const" and self.at("{", 1)))
            ):
                out.append(self.item())
                continue
            if tok.text == "macro_rules":
                start = tok.start
                self.take()
                self.take("!")
                self.take()
                end = self.skip_group().end
                out.append(Node("opaque", start, end))
                continue
            if (tok.kind == "id" and tok.text in _BLOCKLIKE) or tok.text == "{":
                # Rust's rule: `if .. {} else {}` / `{ .. }` at the START of a statement is
                # the whole statement, so dplayx's DPQ_REMOVE `if .. {..} else {..} *p = q;`
                # is two statements, never `(if ..) * p`.
                e = self.primary(False)
            else:
                e = self.expr(0)
            out.append(e)
            if self.at(";"):
                self.take()
            elif self.peek() is not None and e.kind not in ("block", "if", "loop", "match"):
                raise PromotionError(f"expected ';' after expression, found {self.text_at()!r}")
        return out

    def let(self) -> Node:
        start = self.take("let").start
        pat = self.opaque_until({"=", ";", ":"})
        ty = None
        if self.at(":"):
            self.take()
            ty = self.opaque_until({"=", ";"})
        node = Node("let", start, start, text="")
        name = None
        if pat is not None:
            ptxt = [t.text for t in self.t if pat.start <= t.start < pat.end]
            if len(ptxt) == 1 and re.fullmatch(r"[A-Za-z_]\w*", ptxt[0]):
                name = ptxt[0]
            elif len(ptxt) == 2 and ptxt[0] == "mut":
                name = ptxt[1]
        node.text = name or ""
        node.op = "typed" if ty is not None else ""
        end = (ty or pat or node).end
        if self.at("="):
            self.take()
            init = self.expr(0)
            node.kids = [init]
            end = init.end
            if self.at("else"):
                self.take()
                end = self.skip_group().end
        node.end = end
        if self.at(";"):
            self.take()
        return node

    def item(self) -> Node:
        """An item in a block (`const X: T = e;`, `static S: ..`, `fn f() {..}`): kept as
        written. A `const`/`static` initializer IS const context, where c_arith cannot go."""
        first = self.peek()
        assert first is not None
        last = first
        while (tok := self.peek()) is not None and tok.text != ";":
            if tok.kind == "open":
                last = self.skip_group()
                if tok.text == "{":
                    return Node("opaque", first.start, last.end)
            else:
                last = self.take()
        if self.at(";"):
            last = self.take()
        return Node("opaque", first.start, last.end)

    # -- expressions ----------------------------------------------------------------------

    def expr(self, min_prec: int, no_struct: bool = False) -> Node:
        tok = self.peek()
        if tok is not None and tok.text in ("return", "break", "continue"):
            self.take()
            start = tok.start
            if self.kind_at() == "life":
                self.take()
            if self.text_at() in (None, ";", ",", "}"):
                return Node("opaque", start, tok.end)
            val = self.expr(0, no_struct)
            return Node("jump", start, val.end, [val])
        if tok is not None and tok.text in _RANGE:
            self.take()
            if self.text_at() in (None, ")", "]", ",", ";"):
                return Node("opaque", tok.start, tok.end)
            val = self.expr(1, no_struct)
            return Node("range", tok.start, val.end, [val])
        lhs = self.unary(no_struct)
        while True:
            tok = self.peek()
            if tok is None or tok.kind in ("str", "chr", "num"):
                return lhs
            t = tok.text
            if t == "as" and tok.kind == "id":
                if min_prec > _AS_PREC:
                    return lhs
                self.take()
                ty = self.type_()
                lhs = Node("cast", lhs.start, ty.end, [lhs], text=self._text(ty))
                continue
            if t in _ASSIGN and min_prec == 0:
                self.take()
                rhs = self.expr(0, no_struct)
                lhs = Node("assign", lhs.start, rhs.end, [lhs, rhs], op=t)
                return lhs
            if t in _RANGE and min_prec <= 1:
                self.take()
                if self.text_at() in (None, ")", "]", ",", ";", "{"):
                    return Node("range", lhs.start, tok.end, [lhs])
                rhs = self.expr(2, no_struct)
                lhs = Node("range", lhs.start, rhs.end, [lhs, rhs])
                continue
            prec = _PREC.get(t)
            if prec is None or prec < min_prec or tok.kind != "punct":
                return lhs
            self.take()
            # comparisons are non-associative; everything else left-associative
            rhs = self.expr(prec + 1, no_struct)
            lhs = Node("bin", lhs.start, rhs.end, [lhs, rhs], op=t)

    def _text(self, node: Node) -> str:
        return " ".join(t.text for t in self.t if node.start <= t.start < node.end)

    def type_(self) -> Node:
        """A type after `as`: pointers, references, paths with generics, groups, `_`."""
        first = self.peek()
        if first is None:
            raise PromotionError("missing type after `as`")
        start = first.start
        end = first.end
        while self.text_at() in ("*", "&", "&&"):
            end = self.take().end
            if self.at("const") or self.at("mut"):
                end = self.take().end
        tok = self.peek()
        if tok is None:
            raise PromotionError("missing type after `as`")
        if tok.kind == "open":
            end = self.skip_group().end
            return Node("type", start, end)
        if tok.text == "_":
            end = self.take().end
            return Node("type", start, end)
        if tok.text in ("dyn", "impl", "fn", "unsafe", "extern"):
            raise PromotionError(f"type `{tok.text} ..` after `as`")
        if tok.text == "::":
            end = self.take().end
        nxt = self.peek()
        if nxt is not None and nxt.kind in ("meta", "id"):  # `$crate` is a meta token
            end = self.take().end
        while self.at("::") or self.at("<"):
            if self.at("::"):
                end = self.take().end
                if self.at("<"):
                    continue
                end = self.take().end
            else:
                end = self.generics()
        return Node("type", start, end)

    def generics(self) -> int:
        """`<...>` with nested angles; returns the end offset."""
        depth = 0
        end = 0
        while (tok := self.peek()) is not None:
            if tok.kind == "open":
                end = self.skip_group().end
                continue
            self.take()
            end = tok.end
            if tok.text == "<":
                depth += 1
            elif tok.text == "<<":
                depth += 2
            elif tok.text == ">":
                depth -= 1
            elif tok.text == ">>":
                depth -= 2
            elif tok.text in ("->",):
                pass
            if depth <= 0:
                return end
        raise PromotionError("unbalanced generics")

    def unary(self, no_struct: bool) -> Node:
        tok = self.peek()
        if tok is None:
            raise PromotionError("expression expected, found end")
        if tok.kind == "punct" and tok.text in ("-", "!", "*", "&", "&&"):
            self.take()
            op = tok.text
            if op in ("&", "&&") and self.at("raw") and (self.at("const", 1) or self.at("mut", 1)):
                self.take()
                op += "raw " + self.take().text
            elif op in ("&", "&&") and self.at("mut"):
                self.take()
                op += "mut"
            inner = self.unary(no_struct)
            return Node("unary", tok.start, inner.end, [inner], op=op)
        if tok.kind == "punct" and tok.text in ("|", "||"):
            return self.closure()
        if tok.text == "move" and self.text_at(1) in ("|", "||"):
            self.take()
            return self.closure()
        return self.postfix(self.primary(no_struct))

    def closure(self) -> Node:
        first = self.take()
        if first.text == "|":
            while not self.at("|"):
                if self.peek() is None:
                    raise PromotionError("unterminated closure parameters")
                if self.kind_at() == "open":
                    self.skip_group()
                else:
                    self.take()
            self.take("|")
        if self.at("->"):
            self.take()
            self.type_()
        body = self.expr(0)
        return Node("closure", first.start, body.end, [body])

    def args(self, open_idx: int) -> list[Node]:
        """Comma-separated expressions inside the group at `open_idx`."""
        p = self.sub(open_idx)
        out: list[Node] = []
        while p.peek() is not None:
            rep = p.repetition()
            if rep is not None:
                out.append(rep)
                continue
            out.append(p.expr(0))
            if p.at(","):
                p.take()
                continue
            if p.peek() is not None and not p.at("$"):
                raise PromotionError(f"expected ',' found {p.text_at()!r}")
        return out

    def block_at(self, open_idx: int) -> Node:
        p = self.sub(open_idx)
        kids = p.stmts()
        close = self.match[open_idx]
        # "semi": the block ends in a statement, so it has no tail value.
        semi = "semi" if close - 1 > open_idx and self.t[close - 1].text == ";" else ""
        return Node("block", self.t[open_idx].start, self.t[close].end, kids, op=semi)

    def brace_block(self) -> Node:
        if not self.at("{"):
            raise PromotionError(f"expected a block, found {self.text_at() or 'end'!r}")
        idx = self.i
        node = self.block_at(idx)
        self.skip_group()
        return node

    def primary(self, no_struct: bool) -> Node:
        tok = self.peek()
        assert tok is not None
        if tok.kind == "life" and self.at(":", 1):
            # a labelled loop/block: `'a: loop { .. }`
            self.take()
            self.take(":")
            inner = self.primary(no_struct)
            inner.start = tok.start
            return inner
        if tok.kind in ("num", "str", "chr"):
            self.take()
            return Node("lit", tok.start, tok.end, text=tok.text, op=tok.kind)
        if tok.kind == "open":
            idx = self.i
            close = self.t[self.match[idx]]
            if tok.text == "{":
                node = self.block_at(idx)
                self.skip_group()
                return node
            kids = self.args(idx)
            self.skip_group()
            if tok.text == "(":
                inner_txt = [t.text for t in self.t[idx + 1 : self.match[idx]]]
                tuple_ = len(kids) != 1 or (inner_txt and inner_txt[-1] == ",")
                return Node("tuple" if tuple_ else "paren", tok.start, close.end, kids)
            if tok.text == "[":
                return Node("array", tok.start, close.end, kids)
        if tok.kind == "id" and tok.text in _BLOCKLIKE:
            return self.blocklike()
        if tok.kind == "meta" and tok.text != "$crate":
            self.take()
            return Node("meta", tok.start, tok.end, text=tok.text)
        if tok.kind == "id" or tok.text in ("::", "$crate", "<") or tok.kind == "meta":
            return self.path_expr(no_struct)
        raise PromotionError(f"unexpected token {tok.text!r}")

    def blocklike(self) -> Node:
        tok = self.take()
        if tok.text == "unsafe" or tok.text == "loop":
            b = self.brace_block()
            return Node("block" if tok.text == "unsafe" else "loop", tok.start, b.end, [b])
        if tok.text == "if":
            if self.at("let"):
                self.take()
                self.opaque_until({"="})
                self.take("=")
            cond = self.expr(0, no_struct=True)
            then = self.brace_block()
            kids = [cond, then]
            end = then.end
            if self.at("else"):
                self.take()
                other = self.blocklike() if self.at("if") else self.brace_block()
                kids.append(other)
                end = other.end
            return Node("if", tok.start, end, kids)
        if tok.text == "while":
            if self.at("let"):
                self.take()
                self.opaque_until({"="})
                self.take("=")
            cond = self.expr(0, no_struct=True)
            body = self.brace_block()
            return Node("loop", tok.start, body.end, [cond, body])
        if tok.text == "for":
            self.opaque_until({"in"})
            self.take("in")
            it = self.expr(0, no_struct=True)
            body = self.brace_block()
            return Node("loop", tok.start, body.end, [it, body])
        if tok.text == "match":
            scrut = self.expr(0, no_struct=True)
            if not self.at("{"):
                raise PromotionError("match without arms")
            idx = self.i
            p = self.sub(idx)
            kids = [scrut]
            while p.peek() is not None:
                p.opaque_until({"=>"})
                p.take("=>")
                arm = p.expr(0)
                kids.append(arm)
                if p.at(","):
                    p.take()
            end = self.skip_group().end
            return Node("match", tok.start, end, kids)
        raise PromotionError(f"unexpected `{tok.text}`")

    def path_expr(self, no_struct: bool) -> Node:
        first = self.peek()
        assert first is not None
        start = first.start
        end = first.end
        segs: list[str] = []
        if self.at("<"):
            end = self.generics()  # `<T as Trait>::f`
            segs.append("<qualified>")
        elif self.at("::"):
            end = self.take().end
        tok = self.take()
        end = tok.end
        segs.append(tok.text)
        while self.at("::"):
            end = self.take().end
            if self.at("<"):
                end = self.generics()
                continue
            nxt = self.take()
            end = nxt.end
            segs.append(nxt.text)
        name = "::".join(segs)
        if self.at("!") and self.kind_at(1) == "open":
            self.take("!")
            idx = self.i
            close = self.t[self.match[idx]]
            try:
                kids = self.args(idx)
            except PromotionError:
                kids = [Node("opaque", self.t[idx].start + 1, close.start)]
            self.skip_group()
            return Node("mcall", start, close.end, kids, text=segs[-1])
        if self.at("{") and not no_struct and self._looks_like_struct(self.i):
            idx = self.i
            p = self.sub(idx)
            kids: list[Node] = []
            while p.peek() is not None:
                if p.at(".."):
                    p.take()
                    kids.append(p.expr(0))
                    continue
                p.take()  # field name
                if p.at(":"):
                    p.take()
                    v = p.expr(0)
                    v.op = v.op or ""
                    kids.append(Node("field_init", v.start, v.end, [v]))
                if p.at(","):
                    p.take()
            end = self.skip_group().end
            return Node("struct", start, end, kids, text=name)
        return Node("path", start, end, text=name)

    def _looks_like_struct(self, idx: int) -> bool:
        inner = self.t[idx + 1 : self.match[idx]]
        if not inner:
            return True
        return inner[0].kind == "id" and len(inner) > 1 and inner[1].text in (":", ",")

    def postfix(self, node: Node) -> Node:
        while True:
            tok = self.peek()
            if tok is None:
                return node
            if tok.text == "?" and tok.kind == "punct":
                self.take()
                node = Node("try", node.start, tok.end, [node])
            elif tok.text == "." and tok.kind == "punct":
                self.take()
                name = self.take()
                end = name.end
                if self.at("::"):
                    self.take()
                    end = self.generics()
                if self.at("("):
                    idx = self.i
                    args = self.args(idx)
                    end = self.skip_group().end
                    node = Node("mcall_method", node.start, end, [node, *args], text=name.text)
                else:
                    node = Node("field", node.start, end, [node], text=name.text)
            elif tok.text == "(" and tok.kind == "open":
                idx = self.i
                args = self.args(idx)
                end = self.skip_group().end
                node = Node("call", node.start, end, [node, *args])
            elif tok.text == "[" and tok.kind == "open":
                idx = self.i
                p = self.sub(idx)
                inner = p.expr(0)
                if p.peek() is not None:
                    raise PromotionError("unexpected tokens in an index")
                end = self.skip_group().end
                node = Node("index", node.start, end, [node, inner])
            else:
                return node


# --------------------------------------------------------------------------------------
# the rewrite
# --------------------------------------------------------------------------------------

#: Types narrower than C's int, as the islands and the model spell them.
NARROW = {
    "u8",
    "i8",
    "u16",
    "i16",
    "bool",
    "BYTE",
    "UCHAR",
    "CHAR",
    "CCHAR",
    "c_char",
    "c_uchar",
    "c_schar",
    "WORD",
    "USHORT",
    "SHORT",
    "CSHORT",
    "WCHAR",
    "TCHAR",
    "c_short",
    "c_ushort",
    "BOOLEAN",
    "UINT8",
    "INT8",
    "UINT16",
    "INT16",
    "ATOM",
    "LANGID",
    "wchar_t",
    "OLECHAR",
}
_ARITH = {"+", "-", "*", "/", "%"}
_BITS = {"&", "|", "^"}
_SHIFT = {"<<", ">>"}
_CMP = {"==", "!=", "<", ">", "<=", ">="}
_FN = {
    "+": "c_add",
    "-": "c_sub",
    "*": "c_mul",
    "/": "c_div",
    "%": "c_rem",
    "&": "c_and",
    "|": "c_or",
    "^": "c_xor",
    "<<": "c_shl",
    ">>": "c_shr",
    "==": "c_eq",
    "!=": "c_ne",
    "<": "c_lt",
    ">": "c_gt",
    "<=": "c_le",
    ">=": "c_ge",
}
#: Macros whose result is a narrow integer whatever their argument (windef/wingdi).
_NARROW_MACROS = {"LOBYTE", "HIBYTE", "LOWORD", "HIWORD", "GetRValue", "GetGValue", "GetBValue"}
#: Macros whose result never depends on an argument's numeric type.
_OPAQUE_MACROS = {
    "concat",
    "stringify",
    "file",
    "line",
    "column",
    "module_path",
    "format_args",
    "wide_bytes",
    "CONTAINING_RECORD",
    "addr_of",
    "addr_of_mut",
    "offset_of",
    "size_of",
    "matches",
    "assert",
    "debug_assert",
    "cfg",
    "env",
    "include_bytes",
    "ASSERT",
}
#: Operand classes that need C's conversions: derived from a parameter, cast to a narrow type,
#: or already rewritten (its type is C's, possibly int where the other side is not).
_TRIGGER = {"untyped", "narrow", "c"}


def _c_literal(text: str) -> str:
    """An unsuffixed literal operand spelled with the type C gives it (LLP64): `int` when it
    fits, `0xFFFF0000` `unsigned int`, `1.5` `double`. Explicit, not inferred: inside a
    c_arith call an unsuffixed literal leaves the result type open until integer fallback,
    and fallback then also picks i32 for the CALLER's literals -- crypt32's
    `GET_CERT_ENCODING_TYPE!(t) == 0` became `u32 == i32` (E0277)."""
    if re.fullmatch(r"\d[\d_]*\.\d*(?:[eE][+-]?\d+)?|\d[\d_]*[eE][+-]?\d+", text):
        return f"{text}f64" if not text.endswith(".") else f"{text}0f64"
    if not re.fullmatch(r"(?:0[xX][0-9a-fA-F_]+|0[oObB][0-7_]+|\d[\d_]*)", text):
        return text
    v = int(text.replace("_", ""), 0)
    hexish = text[:2].lower() in ("0x", "0o", "0b")
    if v <= 0x7FFFFFFF:
        return f"{text}i32"
    if hexish and v <= 0xFFFFFFFF:
        return f"{text}u32"
    if v <= 0x7FFFFFFFFFFFFFFF:
        return f"{text}i64"
    return f"{text}u64"


def _lit_class(text: str) -> str:
    if text.startswith("b'"):
        return "narrow"
    if text.startswith(("'", '"', 'b"', "r", 'c"', "br")):
        return "other"
    m = re.search(r"(?:[iu](?:8|16|32|64|128|size)|f32|f64)$", text)
    if m:
        return "narrow" if m.group(0) in ("u8", "i8", "u16", "i16") else "wide"
    return "lit"


def _type_class(ty: str) -> str:
    ty = ty.replace(" ", "")
    if ty.startswith(("*", "&", "(", "[")) or ty == "_":
        return "other"
    last = ty.rsplit("::", 1)[-1]
    if "<" in last:
        return "other"
    return "narrow" if last in NARROW else "wide"


@dataclass
class _Ctx:
    params: set[str]
    bitnot: bool
    locals: dict[str, str] = field(default_factory=dict)
    changed: bool = False


def _wrap_target(node: Node, how: str) -> None:
    if node.cls == "c":
        node.wrap = how


def _visit(node: Node, cx: _Ctx) -> str:
    """Rewrite `node`'s subtree in place; return and record its operand class."""
    cls = _visit_inner(node, cx)
    node.cls = cls
    return cls


def _visit_kids(node: Node, cx: _Ctx) -> None:
    for k in node.kids:
        _visit(k, cx)


def _visit_inner(node: Node, cx: _Ctx) -> str:
    k = node.kind
    if k == "lit":
        return _lit_class(node.text) if node.op in ("num", "chr") else "other"
    if k == "meta":
        return "untyped" if node.text[1:] in cx.params else "other"
    if k == "path":
        if node.text in ("true", "false"):
            return "bool"
        return cx.locals.get(node.text, "other")
    if k == "paren":
        return _visit(node.kids[0], cx)
    if k in ("field", "index"):
        base = _visit(node.kids[0], cx)
        if k == "index":
            _visit(node.kids[1], cx)
            _wrap_target(node.kids[1], " as usize")
        return "untyped" if base == "untyped" else "other"
    if k == "cast":
        _visit(node.kids[0], cx)
        return _type_class(node.text)
    if k == "unary":
        inner = _visit(node.kids[0], cx)
        if node.op == "*":
            return "untyped" if inner == "untyped" else "other"
        if node.op == "-":
            if inner in _TRIGGER:
                node.repl = f"{PFX}c_neg({{0}})"
                cx.changed = True
                return "c"
            return inner if inner in ("lit", "wide") else "other"
        if node.op == "!":
            if cx.bitnot and inner in _TRIGGER:
                node.repl = f"{PFX}c_not({{0}})"
                cx.changed = True
                return "c"
            if inner == "lit":
                return "lit"
            return "bool" if inner == "bool" else "other"
        return "other"
    if k == "bin":
        a, b = _visit(node.kids[0], cx), _visit(node.kids[1], cx)
        op = node.op
        if op in ("&&", "||"):
            return "bool"
        if op in _CMP:
            if "c" in (a, b):
                _rewrite_bin(node, cx)
            return "bool"
        if op in _SHIFT:
            if a in _TRIGGER:
                _rewrite_bin(node, cx)
                return "c"
            return a if a in ("lit", "wide") else "other"
        if op in _BITS and "bool" in (a, b):
            return "bool"
        if a in _TRIGGER or b in _TRIGGER:
            _rewrite_bin(node, cx)
            return "c"
        if a == b == "lit":
            return "lit"
        return "wide" if "wide" in (a, b) else "other"
    if k == "assign":
        lhs, rhs = node.kids
        _visit(lhs, cx)
        r = _visit(rhs, cx)
        if r == "c":
            if node.op == "=":
                rhs.wrap = " as _"
            else:
                _rewrite_compound(node, cx)
        return "other"
    if k == "let":
        if node.kids:
            init = node.kids[0]
            c = _visit(init, cx)
            if node.op == "typed":
                _wrap_target(init, " as _")
            if node.text:
                if c in ("untyped", "c") and node.op != "typed":
                    cx.locals[node.text] = c
                else:
                    cx.locals.pop(node.text, None)
        return "other"
    if k in ("call", "mcall_method"):
        _visit_kids(node, cx)
        if k == "call" and node.kids and node.kids[0].text.startswith(PFX.lstrip(":")):
            # A body rendered before a literal-typing fix (macros-rerender input) already has
            # its c_arith calls; their literal operands get the same typing a fresh render
            # gives, so re-rendering converges instead of keeping the stale spelling.
            node.lit_args = True
            cx.changed = True
        for arg in node.kids[1:]:
            _wrap_target(arg, " as _")
        return "other"
    if k == "struct":
        _visit_kids(node, cx)
        for f in node.kids:
            if f.kind == "field_init":
                _wrap_target(f.kids[0], " as _")
        return "other"
    if k == "field_init":
        return _visit(node.kids[0], cx)
    if k == "mcall":
        classes = [_visit(x, cx) for x in node.kids]
        if node.text in _NARROW_MACROS:
            return "narrow"
        if node.text in _OPAQUE_MACROS:
            return "other"
        return "untyped" if "untyped" in classes or "c" in classes else "other"
    if k == "block":
        saved = dict(cx.locals)
        _visit_kids(node, cx)
        cx.locals = saved
        return "other"
    if k == "if":
        _visit_kids(node, cx)
        return _if_arms(node)
    _visit_kids(node, cx)
    return "other"


def _tail(branch: Node) -> Node | None:
    if branch.kind == "if":
        return branch
    if branch.kind == "block" and branch.kids and branch.op != "semi":
        return branch.kids[-1]
    return None


def _if_arms(node: Node) -> str:
    """C's `c ? a : b` converts both arms to one type. In a port's `if c { 1 } else { x + 1 }`
    whose second arm this pass converted, rustc checks the literal arm against the CALLER's
    expected type first (crypt32's GET_LEN_BYTES into a BYTE: arms u8 vs i32, E0308 inside
    the macro, where no call-site cast can reach it). Passed through `c_promote` (identity on
    a promoted type, and no expected type of its own), the literal arm takes the converted
    arm's type -- C's common type, `1u32` beside a DWORD argument --
    and a caller wanting a narrower type sees one mismatch at the call, which crate-repair's
    truncating_numeric_cast fixes with the conversion C does silently."""
    if len(node.kids) < 3:
        return "other"
    found = [_tail(b) for b in node.kids[1:]]
    tails = [t for t in found if t is not None]
    if len(tails) != len(found) or not any(t.cls == "c" for t in tails):
        return "other"
    if not all(t.cls in ("c", "lit") for t in tails):
        return "other"
    node.pin = True
    return "c"


def _rewrite_bin(node: Node, cx: _Ctx) -> None:
    node.repl = f"{PFX}{_FN[node.op]}({{0}}, {{1}})"
    cx.changed = True


def _rewrite_compound(node: Node, cx: _Ctx) -> None:
    """`lhs op= rhs` with a C-typed rhs: `lhs = c_op(lhs, rhs) as _`, C's compound
    assignment (compute in the common type, convert back on the store)."""
    op = node.op[:-1]
    node.repl = f"{{0}} = {PFX}{_FN[op]}({{0}}, {{1}}) as _"
    cx.changed = True


def _one_c_type(node: Node, src: str) -> bool:
    """A constant sub-expression (`7 << 13`) whose literals all have one C type, so each can
    be spelled with it. rsaenh's GET_ALG_CLASS `c_and($p0, (7 << 13))` left the operand
    untyped, the result open until fallback, and the caller's `!= 0` became `u32 == i32`.
    Mixed types (`0x80000000 | 1`: unsigned | int) are left alone: suffixed, they would not
    compile, and C's conversion between them is not ours to spell here."""
    suffixes: set[str] = set()

    def walk(n: Node) -> None:
        if n.kind == "lit" and n.op == "num":
            text = src[n.start : n.end]
            suffixes.add(_c_literal(text)[len(text) :])
        for k in n.kids:
            walk(k)

    walk(node)
    return len(suffixes) == 1 and "" not in suffixes


def _render(node: Node, src: str, literal: bool = False) -> str:
    """`literal`: this node is an operand of a rewritten operator, so a literal in it (also
    under `-`/`!`/parentheses: `!31`, `(-1)`) is spelled with C's type."""
    if literal and node.kind == "lit" and node.op == "num":
        out = _c_literal(src[node.start : node.end])
    elif node.repl is not None:
        operand = node.kind in ("bin", "unary")
        out = node.repl.format(*(_render(k, src, operand) for k in node.kids))
    else:
        through = (
            literal
            and node.cls == "lit"
            and (node.kind in ("paren", "unary") or (node.kind == "bin" and _one_c_type(node, src)))
        )
        out, pos = [], node.start
        args = node.kids[1:] if node.lit_args else []
        for kid in sorted(node.kids, key=lambda n: n.start):
            out.append(src[pos : kid.start])
            out.append(_render(kid, src, through or any(kid is a for a in args)))
            pos = kid.end
        out.append(src[pos : node.end])
        out = "".join(out)
    if node.pin:
        out = f"{PFX}c_promote({out})"
    if node.wrap:
        out = f"({out}){node.wrap}"
    return out


# --------------------------------------------------------------------------------------
# macro_rules! items
# --------------------------------------------------------------------------------------

_FRAG = re.compile(r"\$([A-Za-z_]\w*)\s*:\s*([a-z]+)")


def promote_body(
    body: str, params: set[str], bitnot: bool = False, result_cast: str | None = None
) -> str:
    """One macro arm's expansion (the text INSIDE its delimiters) with C's conversions.

    `result_cast`: the C body is `(T)(...)` whole. A port whose result this pass converted
    gets the `as T` back: jscript's GET_ARG `((WORD)(((pc)[0] << 8) | (pc)[1]))` was ported
    without the cast (u16 already), and promoted it became the int a WORD slot rejects."""
    toks = tokenize(body)
    if not toks:
        return body
    p = _Parser(toks)
    stmts = p.stmts()
    root = Node("block", 0, len(body), stmts)
    cx = _Ctx(params, bitnot)
    _visit(root, cx)
    if not cx.changed:
        return body
    tail = stmts[-1] if stmts else None
    if result_cast and tail is not None and tail.cls == "c" and not tail.wrap:
        tail.wrap = f" as {result_cast}"
    return _render(root, body)


def promote_macro_rules(text: str, bitnot: bool = False, result_cast: str | None = None) -> str:
    """Every arm of every `macro_rules!` in `text`, rewritten (see the module docs).

    `bitnot`: a Rust `!` in the body is C's `~` (the C body has `~` and no `!`, or the
    expansion came from sdk_macros, which spells C's `!` as a comparison)."""
    out, pos = [], 0
    for m in re.finditer(r"macro_rules!\s*[A-Za-z_]\w*\s*\{", text):
        if m.start() < pos:
            continue
        open_ = m.end() - 1
        close = _match_brace(text, open_)
        out.append(text[pos : open_ + 1])
        out.append(_promote_arms(text[open_ + 1 : close], bitnot, result_cast))
        pos = close
    out.append(text[pos:])
    return "".join(out)


def _match_brace(text: str, open_: int) -> int:
    toks = tokenize(text[open_:])
    depth = 0
    for t in toks:
        if t.kind == "open":
            depth += 1
        elif t.kind == "close":
            depth -= 1
            if depth == 0:
                return open_ + t.start
    raise PromotionError("unbalanced macro_rules!")


def _promote_arms(arms: str, bitnot: bool, result_cast: str | None) -> str:
    toks = tokenize(arms)
    p = _Parser(toks)
    out, pos = [], 0
    while p.peek() is not None:
        if p.at(";"):
            p.take()
            continue
        pat_open = p.i
        if p.kind_at() != "open":
            raise PromotionError(f"macro arm pattern expected, found {p.text_at()!r}")
        p.skip_group()
        pattern = arms[toks[pat_open].start : toks[p.match[pat_open]].end]
        p.take("=>")
        body_open = p.i
        close = p.skip_group()
        params = {
            name
            for name, frag in _FRAG.findall(pattern)
            if frag in ("expr", "ident", "tt", "literal")
        }
        inner_start, inner_end = toks[body_open].end, close.start
        body = arms[inner_start:inner_end]
        try:
            new = promote_body(body, params, bitnot, result_cast)
        except PromotionError as e:
            raise PromotionError(f"arm {pattern}: {e}") from e
        out.append(arms[pos:inner_start])
        out.append(new)
        pos = inner_end
    out.append(arms[pos:])
    return "".join(out)


def c_body_bitnot(c_body: str) -> bool:
    """Whether a Rust `!` in a port of this C body can only be C's `~`."""
    code = re.sub(r'"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\])*\'', " ", c_body)
    return "~" in code and not re.search(r"!(?!=)", code)


#: C integer type names a macro body may cast its whole result to; they resolve at the call
#: site as the C's own name does (the island's alias).
_C_INT_TYPES = {
    "BYTE",
    "UCHAR",
    "CHAR",
    "WORD",
    "USHORT",
    "SHORT",
    "WCHAR",
    "BOOLEAN",
    "INT8",
    "UINT8",
    "INT16",
    "UINT16",
    "DWORD",
    "ULONG",
    "LONG",
    "INT",
    "UINT",
    "BOOL",
    "INT32",
    "UINT32",
    "LONG32",
    "ULONG32",
    "DWORD32",
    "LONGLONG",
    "ULONGLONG",
    "DWORD64",
    "INT64",
    "UINT64",
    "ULONG64",
    "LONG64",
    "HRESULT",
    "NTSTATUS",
    "ULONG_PTR",
    "LONG_PTR",
    "UINT_PTR",
    "INT_PTR",
    "DWORD_PTR",
    "SIZE_T",
    "SSIZE_T",
    "WPARAM",
    "LPARAM",
    "LRESULT",
    "COLORREF",
    "LANGID",
    "LCID",
    "ATOM",
}


def c_result_cast(c_body: str) -> str | None:
    """`T` when the C body is `(T)(...)` (or `((T)(...))`) whole, T a C integer type name."""
    b = c_body.strip()
    while b.startswith("(") and _closing(b, 0) == len(b) - 1:
        b = b[1:-1].strip()
    m = re.match(r"\(\s*([A-Za-z_]\w*)\s*\)\s*", b)
    if not m or m.group(1) not in _C_INT_TYPES:
        return None
    rest = b[m.end() :]
    if rest.startswith("(") and _closing(rest, 0) == len(rest) - 1:
        return m.group(1)
    return m.group(1) if re.fullmatch(r"[A-Za-z_]\w*", rest) else None


def _closing(s: str, i: int) -> int:
    depth = 0
    for j in range(i, len(s)):
        depth += (s[j] == "(") - (s[j] == ")")
        if depth == 0:
            return j
    return -1
