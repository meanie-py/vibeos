//! Object references taken in a function and given back at several exits.
//!
//! `obref_codemod` converts a lookup with one release. This follows every way from the lookup to
//! the end of its block and converts only if each of them gives the reference back exactly once,
//! or passes it on in a form this file knows. Each release becomes `drop(x)` at the same place,
//! so nothing moves relative to locks, IRQL or other references: no exit is left to the guard.
//! Whatever can't be followed is listed with its reason and left alone.
use crate::obref_codemod::{has_handle_refs, release, status_and_slot};
use crate::ownership_codemod::*;
use std::{collections::BTreeSet, fs, path::Path};
use tree_sitter::Node;

/// Calls that take over the caller's reference, whatever they answer.
const CONSUMERS: [&str; 1] = ["ObInsertObject"];
/// Clean-up functions that give back every pointer they get. Where one is used, the request (IRP)
/// has the references by then, in ways this file doesn't follow.
const TAKERS: [&str; 1] = ["IopCleanupFailedIrp"];
/// Calls that don't come back, or leave frames behind without running drops.
const NO_RETURN: [&str; 9] = [
    "KeBugCheck",
    "KeBugCheckEx",
    "PsTerminateSystemThread",
    "ExitThread",
    "RtlExitUserThread",
    "ExRaiseStatus",
    "RtlRaiseStatus",
    "RtlRaiseException",
    "longjmp",
];
/// Macros whose arguments are only read and which don't leave the function.
const PLAIN_MACROS: [&str; 20] = [
    "DPRINT",
    "DPRINT1",
    "dbg_print",
    "DbgPrint",
    "UNIMPLEMENTED",
    "PAGED_CODE",
    "ASSERT",
    "NT_ASSERT",
    "ASSERTMSG",
    "assert",
    "debug_assert",
    "matches",
    "addr_of",
    "addr_of_mut",
    "offset_of",
    "concat",
    "w",
    "NT_SUCCESS",
    "containing_record",
    "CONTAINING_RECORD",
];

/// Not worth a line in the list: a guard has the reference.
const OWNED: &str = "already owned by a guard";

/// Why a site was left alone, at the line where it was noticed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Left {
    pub line: usize,
    pub why: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Way {
    Held,
    Gone,
    /// Control doesn't get here.
    Never,
}

struct Flow<'s, 't> {
    src: &'s str,
    var: &'s str,
    /// Stores and returns of the pointer that count as passing the reference on in this attempt.
    handed: &'s [Node<'t>],
    /// The pointer may be null, which then means that there's no reference.
    optional: bool,
    /// Inside `if !x.is_null()`.
    known: bool,
    /// How things stood at the start of each loop around this place.
    loops: Vec<Way>,
    edits: Vec<Edit>,
    releases: usize,
    exits: usize,
}

fn line(n: Node) -> usize {
    n.start_position().row + 1
}

fn left<T>(n: Node, why: impl Into<String>) -> Result<T, Left> {
    Err(Left {
        line: line(n),
        why: why.into(),
    })
}

/// The expression without casts and parentheses around it.
fn bare(mut n: Node) -> Node {
    loop {
        n = match n.kind() {
            "type_cast_expression" => n.child_by_field_name("value").unwrap(),
            "parenthesized_expression" if n.named_child_count() == 1 => n.named_child(0).unwrap(),
            _ => return n,
        };
    }
}

fn last_segment(name: &str) -> &str {
    name.rsplit("::").next().unwrap_or(name)
}

fn is_var(n: Node, src: &str, var: &str) -> bool {
    matches!(n.kind(), "identifier" | "shorthand_field_identifier")
        && text(n, src).trim_start_matches("r#") == var
}

fn mentions(n: Node, src: &str, var: &str) -> bool {
    let mut found = false;
    walk(n, &mut |n| found |= is_var(n, src, var));
    found
}

impl<'s, 't> Flow<'s, 't> {
    fn run(
        src: &'s str,
        var: &'s str,
        handed: &'s [Node<'t>],
        optional: bool,
        nodes: &[Node<'t>],
    ) -> Result<(Way, Self), Left> {
        let mut flow = Flow {
            src,
            var,
            handed,
            optional,
            known: false,
            loops: vec![],
            edits: vec![],
            releases: 0,
            exits: 0,
        };
        let end = flow.sequence(nodes.to_vec(), Way::Held)?;
        Ok((end, flow))
    }

    fn join(&self, at: Node, ways: impl IntoIterator<Item = Way>) -> Result<Way, Left> {
        let mut end = Way::Never;
        for way in ways {
            end = match (end, way) {
                (Way::Never, w) | (w, Way::Never) => w,
                (a, b) if a == b => a,
                _ => return left(at, "given back on some ways through here and not on others"),
            };
        }
        Ok(end)
    }

    fn leave(&mut self, at: Node, way: Way) -> Result<Way, Left> {
        if way == Way::Held {
            return left(at, "EXIT WITHOUT A RELEASE");
        }
        self.exits += usize::from(way == Way::Gone);
        Ok(Way::Never)
    }

    /// Every child in source order, which is the order Rust evaluates them in for all the kinds
    /// that get here.
    fn sequence(&mut self, nodes: Vec<Node<'t>>, mut way: Way) -> Result<Way, Left> {
        let mut attribute = None;
        for n in nodes {
            if n.kind() == "attribute_item" {
                attribute = Some(n);
                continue;
            }
            let before = way;
            way = self.node(n, way)?;
            // Code that only some builds have must leave things as they were.
            if let Some(attribute) = attribute.take() {
                if before != way {
                    return left(
                        attribute,
                        "released, or left, in code that only some builds have",
                    );
                }
            }
        }
        Ok(way)
    }

    fn a_loop(
        &mut self,
        n: Node<'t>,
        way: Way,
        head: Vec<Node<'t>>,
        ends: bool,
    ) -> Result<Way, Left> {
        let way = self.sequence(head, way)?;
        self.loops.push(way);
        let body = n.child_by_field_name("body").unwrap();
        let end = self.node(body, way)?;
        self.loops.pop();
        if end != Way::Never && end != way {
            return left(n, "given back inside a loop that goes on");
        }
        let mut breaks = false;
        walk(body, &mut |n| breaks |= n.kind() == "break_expression");
        Ok(if ends || breaks { way } else { Way::Never })
    }

    fn node(&mut self, n: Node<'t>, way: Way) -> Result<Way, Left> {
        if way == Way::Never && n.kind() != "function_item" {
            // Nothing runs here, but the text still has to compile.
            return if mentions(n, self.src, self.var) {
                left(n, "used in code that is never reached")
            } else {
                Ok(way)
            };
        }
        if release(n, self.src, self.var) {
            if way == Way::Gone {
                return left(n, "RELEASED TWICE");
            }
            if self.optional && !self.known {
                return left(n, "released without asking whether there is one");
            }
            self.releases += 1;
            self.edits
                .push((n.byte_range(), format!("drop({});", self.var)));
            return Ok(Way::Gone);
        }
        let field = |name| n.child_by_field_name(name);
        match n.kind() {
            "function_item" | "const_item" | "static_item" | "use_declaration"
            | "macro_definition" => {
                if mentions(n, self.src, self.var) {
                    return left(n, "the same name inside an inner item");
                }
                Ok(way)
            }
            "return_expression" => {
                let end = self.sequence(children(n), way)?;
                self.leave(n, end)
            }
            "try_expression" => {
                let end = self.sequence(children(n), way)?;
                self.leave(n, end)?;
                Ok(end)
            }
            "break_expression" | "continue_expression" => {
                if children(n).iter().any(|c| c.kind() == "label") {
                    return left(n, "a jump to a label");
                }
                let end = self.sequence(children(n), way)?;
                match self.loops.last() {
                    Some(start) if *start == end => Ok(Way::Never),
                    Some(_) => left(n, "given back before a jump in a loop"),
                    None if end == Way::Gone => Ok(Way::Never),
                    None => left(n, "EXIT WITHOUT A RELEASE (out of an outer loop)"),
                }
            }
            "if_expression" if self.optional && self.asks(n) && field("alternative").is_none() => {
                if way == Way::Gone {
                    return left(n, "USED AFTER THE RELEASE");
                }
                let before = std::mem::replace(&mut self.known, true);
                let yes = self.node(field("consequence").unwrap(), way)?;
                self.known = before;
                // Without a reference there's nothing to give back: that way counts as the other.
                Ok(if yes == Way::Never { way } else { yes })
            }
            "if_expression" => {
                let way = self.node(field("condition").unwrap(), way)?;
                let yes = self.node(field("consequence").unwrap(), way)?;
                let no = match field("alternative") {
                    Some(other) => self.sequence(children(other), way)?,
                    None => way,
                };
                self.join(n, [yes, no])
            }
            "match_expression" => {
                let way = self.node(field("value").unwrap(), way)?;
                let mut ends = vec![];
                for arm in children(field("body").unwrap()) {
                    if arm.kind() != "match_arm" {
                        return left(arm, "an arm that only some builds have");
                    }
                    let pattern = arm.child_by_field_name("pattern").unwrap();
                    if mentions(pattern, self.src, self.var) {
                        return left(pattern, "the name is used in a pattern");
                    }
                    ends.push(self.node(arm.child_by_field_name("value").unwrap(), way)?);
                }
                self.join(n, ends)
            }
            "let_declaration" => {
                if mentions(field("pattern").unwrap(), self.src, self.var) {
                    return left(n, "the name is bound again");
                }
                let mut way = way;
                if let Some(value) = field("value") {
                    way = self.node(value, way)?;
                }
                if let Some(other) = field("alternative") {
                    if self.node(other, way)? != Way::Never {
                        return left(other, "an else that goes on");
                    }
                }
                Ok(way)
            }
            "while_expression" => {
                let head = vec![field("condition").unwrap()];
                self.a_loop(n, way, head, true)
            }
            "for_expression" => {
                if mentions(field("pattern").unwrap(), self.src, self.var) {
                    return left(n, "the name is bound again");
                }
                let head = vec![field("value").unwrap()];
                self.a_loop(n, way, head, true)
            }
            "loop_expression" => self.a_loop(n, way, vec![], false),
            "label" => left(n, "a labelled block or loop"),
            "closure_expression" | "async_block" => {
                if mentions(n, self.src, self.var) {
                    return left(n, "used inside a closure");
                }
                Ok(way)
            }
            "macro_invocation" => self.a_macro(n, way),
            "call_expression" => self.a_call(n, way),
            "binary_expression"
                if field("operator")
                    .is_some_and(|op| matches!(text(op, self.src), "&&" | "||")) =>
            {
                let way = self.node(field("left").unwrap(), way)?;
                let right = self.node(field("right").unwrap(), way)?;
                self.join(n, [way, right])
            }
            "assignment_expression" => {
                let to = field("left").unwrap();
                let value = field("right").unwrap();
                if is_var(bare(to), self.src, self.var) {
                    return left(n, "the pointer itself is changed");
                }
                // The place is a use, and it's evaluated before the value gives anything away.
                let way = self.node(to, way)?;
                self.node(value, way)
            }
            "reference_expression" | "let_condition" | "struct_expression"
                if children(n)
                    .into_iter()
                    .any(|c| is_var(bare(c), self.src, self.var)) =>
            {
                left(
                    n,
                    "the address of the pointer is taken, or the name is bound again",
                )
            }
            "shorthand_field_identifier" if is_var(n, self.src, self.var) => {
                left(n, "the name stands for a field as well")
            }
            "identifier" if is_var(n, self.src, self.var) => self.a_use(n, way),
            // Paths, types and patterns hold nothing that runs.
            "scoped_identifier" | "generic_type" | "scoped_type_identifier" | "pointer_type" => {
                Ok(way)
            }
            _ => self.sequence(children(n), way),
        }
    }

    /// `if !x.is_null()`, and nothing else.
    fn asks(&self, n: Node) -> bool {
        let cond = text(n.child_by_field_name("condition").unwrap(), self.src);
        cond == format!("!{}.is_null()", self.var)
    }

    fn a_use(&mut self, n: Node<'t>, way: Way) -> Result<Way, Left> {
        if way == Way::Gone {
            return left(n, "USED AFTER THE RELEASE");
        }
        if self.handed.contains(&n) {
            self.edits
                .push((n.byte_range(), format!("{}.into_raw()", self.var)));
            return Ok(Way::Gone);
        }
        // The optional form has its own is_null().
        if !(self.optional && self.src[n.end_byte()..].starts_with(".is_null()")) {
            self.edits
                .push((n.byte_range(), format!("{}.as_ptr()", self.var)));
        }
        Ok(way)
    }

    fn a_call(&mut self, n: Node<'t>, way: Way) -> Result<Way, Left> {
        let function = n.child_by_field_name("function").unwrap();
        let name = last_segment(text(function, self.src));
        if NO_RETURN.contains(&name) {
            return left(n, format!("{name} doesn't come back"));
        }
        let args = children(n.child_by_field_name("arguments").unwrap());
        let first = args
            .first()
            .is_some_and(|a| is_var(bare(*a), self.src, self.var));
        let counted = name.starts_with("Ob") && name.contains("eferenceObject");
        if counted && args.iter().any(|a| mentions(*a, self.src, self.var)) {
            return left(
                n,
                format!("{name} changes the count in a form that isn't a plain release"),
            );
        }
        if first
            && (matches!(name, "forget" | "into_raw" | "adopt" | "acquire" | "drop")
                || text(function, self.src).ends_with("Guard::new"))
        {
            return left(n, OWNED);
        }
        if first && CONSUMERS.contains(&name) {
            // The pointer goes in first, so the other arguments may not use it any more.
            let end = self.sequence(vec![function], way)?;
            if end == Way::Gone {
                return left(n, "USED AFTER THE RELEASE");
            }
            self.edits.push((
                bare(args[0]).byte_range(),
                format!("{}.into_raw()", self.var),
            ));
            return self.sequence(args[1..].to_vec(), Way::Gone);
        }
        let way = self.node(function, way)?;
        self.sequence(args, way)
    }

    fn a_macro(&mut self, n: Node<'t>, way: Way) -> Result<Way, Left> {
        let name = last_segment(text(n.child_by_field_name("macro").unwrap(), self.src));
        let mut uses = vec![];
        let mut leaves = false;
        walk(n, &mut |c| {
            if is_var(c, self.src, self.var) {
                uses.push(c);
            }
        });
        let mut tokens = n.walk();
        let mut stack = vec![n];
        while let Some(t) = stack.pop() {
            leaves |= matches!(text(t, self.src), "return" | "?" | "break" | "continue");
            stack.extend(t.children(&mut tokens));
        }
        if leaves || (!uses.is_empty() && !PLAIN_MACROS.contains(&name)) {
            return left(n, format!("{name}! may do more than read the pointer"));
        }
        if name.starts_with("addr_of") {
            let inside = text(n, self.src).split_once('(').map_or("", |(_, t)| t);
            if inside.trim_end_matches(')').trim() == self.var {
                return left(n, "the address of the pointer is taken");
            }
        }
        for used in uses {
            // Tokens don't tell a field of the same name from the variable.
            if self.src[..used.start_byte()].trim_end().ends_with('.') {
                return left(used, "a field of the same name in a macro");
            }
            self.a_use(used, way)?;
        }
        Ok(way)
    }
}

/// Places where the pointer itself is stored or returned: it may be the reference that goes there.
fn stores<'t>(nodes: &[Node<'t>], result: Option<Node<'t>>, src: &str, var: &str) -> Vec<Node<'t>> {
    let mut found = vec![];
    let mut add = |n: Option<Node<'t>>| {
        if let Some(n) = n.map(bare).filter(|n| is_var(*n, src, var)) {
            found.push(n);
        }
    };
    for n in nodes {
        walk(*n, &mut |n| match n.kind() {
            "assignment_expression" => add(n.child_by_field_name("right")),
            "return_expression" => add(n.named_child(0)),
            _ => {}
        });
    }
    add(result);
    found
}

/// A block in which every way ends with a return.
fn fails(stmt: Node, src: &str, status: &str, var: &str) -> bool {
    let branch = if stmt.kind() == "expression_statement" {
        stmt.named_child(0).unwrap()
    } else {
        stmt
    };
    if branch.kind() != "if_expression" || branch.child_by_field_name("alternative").is_some() {
        return false;
    }
    let cond = text(branch.child_by_field_name("condition").unwrap(), src);
    let body = branch.child_by_field_name("consequence").unwrap();
    let last = children(body).pop();
    [
        format!("{status} < 0"),
        format!("!NT_SUCCESS({status})"),
        format!("!NT_SUCCESS!({status})"),
        format!("{status} != STATUS_SUCCESS"),
    ]
    .contains(&cond.to_owned())
        && !mentions(body, src, var)
        && last.is_some_and(|n| {
            n.kind() == "return_expression"
                || n.named_child(0)
                    .is_some_and(|n| n.kind() == "return_expression")
        })
}

/// What a failed call's branch gives back before it returns, without its messages. The guard's own
/// way out, for a call that succeeds and hands out nothing, has to do the same.
fn clean_up(test: Node, src: &str) -> Vec<String> {
    let branch = if test.kind() == "expression_statement" {
        test.named_child(0).unwrap()
    } else {
        test
    };
    let mut body = children(branch.child_by_field_name("consequence").unwrap());
    body.pop();
    let message = |n: &Node| text(*n, src).starts_with("DPRINT");
    body.iter()
        .filter(|n| !message(n))
        .map(|n| text(*n, src).to_owned())
        .collect()
}

/// The arm for a good status, when there's no other.
fn succeeds<'t>(stmt: Node<'t>, src: &str, status: &str) -> Option<Node<'t>> {
    let branch = if stmt.kind() == "expression_statement" {
        stmt.named_child(0)?
    } else {
        stmt
    };
    let cond = text(branch.child_by_field_name("condition")?, src);
    (branch.kind() == "if_expression"
        && branch.child_by_field_name("alternative").is_none()
        && [
            format!("{status} >= 0"),
            format!("NT_SUCCESS({status})"),
            format!("NT_SUCCESS!({status})"),
            format!("{status} == STATUS_SUCCESS"),
        ]
        .contains(&cond.to_owned()))
    .then(|| branch.child_by_field_name("consequence").unwrap())
}

/// `ObCreateObject` hands its object out through the last argument, a lookup through the fifth.
fn acquired<'s>(stmt: Node, src: &'s str) -> Option<(&'s str, &'s str)> {
    status_and_slot(stmt, src, "ObReferenceObjectByHandle", 6, 4)
        .or_else(|| status_and_slot(stmt, src, "ObCreateObject", 9, 8))
}

/// `let x = REFS.adopt(var)` in any of its forms, whatever the pair of calls is named.
fn takes_over(stmt: Node, src: &str, var: &str) -> bool {
    stmt.kind() == "let_declaration"
        && stmt.child_by_field_name("value").is_some_and(|value| {
            let mut found = false;
            walk(value, &mut |n| {
                found |= n.kind() == "call_expression"
                    && ["adopt", "Guard::new"].iter().any(|f| {
                        text(n.child_by_field_name("function").unwrap(), src).ends_with(f)
                    })
                    && mentions(n.child_by_field_name("arguments").unwrap(), src, var);
            });
            found
        })
}

/// Whether code behind the block, or an earlier turn of a loop around it, sees the same variable.
fn outlives(block: Node, fetch: Node, function: Node, src: &str, var: &str) -> bool {
    let mut around = block.parent();
    let mut turns = false;
    while let Some(n) = around.filter(|n| *n != function) {
        turns |= matches!(
            n.kind(),
            "loop_expression" | "while_expression" | "for_expression"
        );
        around = n.parent();
    }
    let mut found = false;
    walk(function.child_by_field_name("body").unwrap(), &mut |n| {
        let declared = n.parent().is_some_and(|p| {
            p.kind() == "let_declaration" && p.child_by_field_name("pattern") == Some(n)
        });
        found |= is_var(n, src, var)
            && !declared
            && (n.start_byte() >= block.end_byte()
                || (turns && n.start_byte() < fetch.start_byte()));
    });
    found
}

type Site = (usize, String, String);

/// Edits for one lookup, or why it has to stay as it is.
fn site<'t>(
    items: &[Node<'t>],
    at: usize,
    block: Node<'t>,
    function: Node<'t>,
    src: &str,
) -> Result<Followed, Left> {
    let (status, var) = acquired(items[at], src).unwrap();
    // The check may come after code of some builds only, as long as that leaves both alone.
    let mut check = at + 1;
    while items.get(check).is_some_and(|n| {
        n.kind() == "attribute_item"
            || (items[check - 1].kind() == "attribute_item"
                && !mentions(*n, src, var)
                && !mentions(*n, src, status))
    }) {
        check += 1;
    }
    let Some(test) = items.get(check).copied() else {
        return left(items[at], "nothing behind the call");
    };
    // Either the failure returns and the rest of the block has the reference, or an arm has it.
    let (block, rest, start, before) = if fails(test, src, status, var) {
        let rest = items[check + 1..].to_vec();
        (block, rest, test.end_byte(), clean_up(test, src))
    } else if let Some(arm) = succeeds(test, src, status) {
        (arm, children(arm), arm.start_byte() + 1, vec![])
    } else {
        return left(items[at], "no plain check of the status behind the call");
    };
    let returns = function
        .child_by_field_name("return_type")
        .map(|n| text(n, src));
    if returns != Some("NTSTATUS") {
        return left(items[at], "the function doesn't return a status");
    }
    if rest.iter().any(|n| takes_over(*n, src, var)) {
        return left(items[at], OWNED);
    }
    let whole = function.child_by_field_name("body") == Some(block);
    if outlives(block, items[at], function, src, var) {
        return optional(block, &rest, items[at], function, src, var);
    }
    let (mut edits, releases, exits) = follow(block, &rest, whole, src, var, false)?;
    if releases == 0 {
        return left(
            items[at],
            "handed over on every way, a guard would release nothing",
        );
    }
    edits.push((start..start, guard(&indent(&rest, test, src), var, &before)));
    Ok((edits, releases, exits))
}

fn indent(rest: &[Node], test: Node, src: &str) -> String {
    let first = rest.first().map_or(test, |n| *n);
    let line = src[..first.start_byte()].rfind('\n').map_or(0, |i| i + 1);
    src[line..].chars().take_while(|c| *c == ' ').collect()
}

type Followed = (Vec<Edit>, usize, usize);

/// Everything behind the place where the guard begins, to the end of its block.
fn follow<'t>(
    block: Node<'t>,
    rest: &[Node<'t>],
    whole: bool,
    src: &str,
    var: &str,
    optional: bool,
) -> Result<Followed, Left> {
    let result = rest
        .last()
        .copied()
        .filter(|n| whole && n.kind() != "expression_statement");
    let stores = stores(rest, result, src, var);
    // From the statement on that sets up the request, or cleans up without one, the request has it.
    let taken = rest.iter().position(|n| calls(*n, src, &TAKERS, Some(var)));
    if let Some(mut at) = taken {
        if at > 0 && calls(rest[at - 1], src, &["IoAllocateIrp"], None) {
            at -= 1;
        }
        let mut by_hand = None;
        for n in &rest[at..] {
            walk(*n, &mut |n| {
                if release(n, src, var) {
                    by_hand = Some(n)
                }
            });
        }
        if let Some(n) = by_hand {
            return left(n, "released by hand although the request has it");
        }
        let (end, mut flow) = Flow::run(src, var, &[], optional, &rest[..at])?;
        if end != Way::Held {
            return left(rest[at], "USED AFTER THE RELEASE");
        }
        let start = rest[at].start_byte();
        let indent = indent(&rest[at..], rest[at], src);
        let binding = if address_taken(&src[start..rest[rest.len() - 1].end_byte()], var) {
            "let mut"
        } else {
            "let"
        };
        flow.edits.push((
            start..start,
            format!("{binding} {var} = {var}.into_raw(); {HANDED}\n{indent}"),
        ));
        return Ok((flow.edits, flow.releases, flow.exits));
    }
    if stores.len() > 6 {
        return left(stores[0], "stored in more than six places");
    }
    // Which of the stores pass the reference on? Only an answer that fits every way counts.
    let mut answers = vec![];
    let mut first = None;
    for choice in 0..1usize << stores.len() {
        let handed: Vec<Node> = stores
            .iter()
            .enumerate()
            .filter(|(i, _)| choice >> i & 1 == 1)
            .map(|(_, n)| *n)
            .collect();
        match Flow::run(src, var, &handed, optional, rest)
            .and_then(|(end, mut flow)| flow.leave(block, end).map(|_| flow))
        {
            // One store keeps the reference and another only the address: which is which?
            Ok(_) if !handed.is_empty() && handed.len() < stores.len() => {
                return left(stores[0], "stored in several places, one of them the owner");
            }
            Ok(flow) => answers.push((flow.edits, flow.releases, flow.exits)),
            Err(why) => first = first.or(Some(why)),
        }
    }
    if answers.len() > 1 {
        return left(stores[0], "more than one reading of who owns it at the end");
    }
    answers.pop().ok_or_else(|| first.unwrap())
}

/// Whether the code needs `var` itself to be mutable, not only what it points to.
fn address_taken(code: &str, var: &str) -> bool {
    ["addr_of_mut!(", "&mut ", "&raw mut "].iter().any(|form| {
        code.match_indices(&format!("{form}{var}")).any(|(at, m)| {
            !code[at + m.len()..].starts_with(|c: char| c.is_alphanumeric() || "_.[".contains(c))
        })
    })
}

/// Ends the line on which a guard lets go.
const HANDED: &str = "// the request has it from here";

/// A call of one of these functions, with the variable among its arguments if one is given.
fn calls(n: Node, src: &str, names: &[&str], var: Option<&str>) -> bool {
    let mut found = false;
    walk(n, &mut |n| {
        found |= n.kind() == "call_expression"
            && names.contains(&last_segment(text(
                n.child_by_field_name("function").unwrap(),
                src,
            )))
            && var
                .is_none_or(|var| mentions(n.child_by_field_name("arguments").unwrap(), src, var));
    });
    found
}

/// `let mut x = null; if handle given { look it up }`, and x is used behind that. The guard begins
/// behind the `if` and may be empty. Inside it the reference must be untouched: no way out, no release.
fn optional<'t>(
    arm: Node<'t>,
    rest: &[Node<'t>],
    fetch: Node<'t>,
    function: Node<'t>,
    src: &str,
    var: &str,
) -> Result<Followed, Left> {
    const NOT: &str = "the pointer is used outside the block that fetched it";
    let Some(branch) = arm
        .parent()
        .filter(|n| n.kind() == "if_expression" && n.child_by_field_name("alternative").is_none())
    else {
        return left(fetch, NOT);
    };
    let Some(stmt) = branch
        .parent()
        .filter(|n| n.kind() == "expression_statement")
    else {
        return left(fetch, NOT);
    };
    let block = stmt.parent().unwrap();
    if outlives(block, fetch, function, src, var) || !starts_null(function, fetch, src, var) {
        return left(fetch, NOT);
    }
    if Flow::run(src, var, &[], false, rest)?.0 != Way::Held {
        return left(fetch, "released in the block that fetched it");
    }
    let items = children(block);
    let at = items.iter().position(|n| *n == stmt).unwrap() + 1;
    let behind = &items[at..];
    let whole = function.child_by_field_name("body") == Some(block);
    let (mut edits, releases, exits) = follow(block, behind, whole, src, var, true)?;
    let indent = indent(behind, stmt, src);
    edits.push((stmt.end_byte()..stmt.end_byte(), format!(
        "\n{indent}// SAFETY: a successful call transferred one reference; without one this is null.\
         \n{indent}let {var} = crate::HANDLE_REFS.adopt({var});"
    )));
    Ok((edits, releases, exits))
}

/// Declared as null, and not touched before the call.
fn starts_null(function: Node, fetch: Node, src: &str, var: &str) -> bool {
    let (mut null, mut other) = (0, false);
    walk(function.child_by_field_name("body").unwrap(), &mut |n| {
        if n.start_byte() >= fetch.start_byte() || !is_var(n, src, var) {
            return;
        }
        let declared = n.parent().is_some_and(|p| {
            p.kind() == "let_declaration"
                && p.child_by_field_name("pattern") == Some(n)
                && p.child_by_field_name("value")
                    .is_some_and(|v| text(v, src).ends_with("null_mut()"))
        });
        if declared {
            null += 1
        } else {
            other = true
        }
    });
    null == 1 && !other
}

fn guard(indent: &str, var: &str, before: &[String]) -> String {
    let before: String = before
        .iter()
        .map(|b| format!("\n{indent}    {b}"))
        .collect();
    format!(
        "\n{indent}// SAFETY: the successful call transferred one reference.\
         \n{indent}let Some({var}) = crate::HANDLE_REFS.adopt({var}) else {{{before}\
         \n{indent}    return ntkrnl_sys::constants::STATUS_UNSUCCESSFUL;\
         \n{indent}}};"
    )
}

/// The check that doesn't rely on the walk above: taking the guard out of the result again must
/// give the source back, release by release, at the same places.
fn undone(out: &str, vars: &BTreeSet<&str>) -> String {
    let mut out = out.to_owned();
    for var in vars {
        for binding in ["let", "let mut"] {
            out = out.replace(
                &format!("{binding} {var} = {var}.into_raw(); {HANDED}\n"),
                "\u{1}",
            );
        }
        while let Some(at) = out.find('\u{1}') {
            let spaces = out[at + 1..].chars().take_while(|c| *c == ' ').count();
            out.replace_range(at..at + 1 + spaces, "");
        }
        let optional = format!("let {var} = crate::HANDLE_REFS.adopt({var});");
        while let Some(at) = out.find(&optional) {
            let start = out[..at]
                .rfind('\n')
                .and_then(|i| out[..i].rfind('\n'))
                .unwrap();
            out.replace_range(start..at + optional.len(), "");
        }
        while let Some(at) = out.find(&format!(
            "let Some({var}) = crate::HANDLE_REFS.adopt({var}) else"
        )) {
            let start = out[..at]
                .rfind("\n")
                .and_then(|i| out[..i].rfind('\n'))
                .unwrap();
            let line = out[..at].rfind('\n').unwrap();
            let end = format!("{}}};", &out[line..at]);
            let end = at + out[at..].find(&end).unwrap() + end.len();
            out.replace_range(start..end, "");
        }
        out = out.replace(
            &format!("drop({var});"),
            &format!("ObDereferenceObject({var});"),
        );
        out = out
            .replace(&format!("{var}.as_ptr()"), var)
            .replace(&format!("{var}.into_raw()"), var);
    }
    plain(&out, vars)
}

/// Both spellings of the release, and its casts, mean the same.
fn plain(src: &str, vars: &BTreeSet<&str>) -> String {
    let mut out = src.replace("ObfDereferenceObject(", "ObDereferenceObject(");
    for var in vars {
        for cast in ["PVOID", "*mut core::ffi::c_void"] {
            out = out.replace(
                &format!("ObDereferenceObject({var} as {cast});"),
                &format!("ObDereferenceObject({var});"),
            );
        }
    }
    out
}

#[derive(Default)]
pub struct Found {
    pub(crate) edits: Vec<Edit>,
    /// Line, function, variable, releases, exits after one.
    pub done: Vec<(Site, usize, usize)>,
    pub left: Vec<(Site, Left)>,
    /// Places with a guard already.
    pub owned: usize,
}

pub fn find(src: &str, only: &BTreeSet<String>) -> Result<Found, String> {
    let tree = parse(src)?;
    let mut found = Found::default();
    let mut functions = vec![];
    walk(tree.root_node(), &mut |n| {
        if n.kind() == "function_item" && n.child_by_field_name("body").is_some() {
            functions.push(n);
        }
    });
    let mut vars = BTreeSet::new();
    for function in functions {
        let name = text(function.child_by_field_name("name").unwrap(), src);
        if !only.is_empty() && !only.contains(name) {
            continue;
        }
        let mut blocks = vec![];
        walk(function, &mut |n| {
            if n.kind() == "block" {
                blocks.push(n)
            }
        });
        for block in blocks {
            let items = children(block);
            for at in 0..items.len() {
                let Some((_, var)) = acquired(items[at], src) else {
                    continue;
                };
                let place = (line(items[at]), name.to_owned(), var.to_owned());
                match site(&items, at, block, function, src) {
                    Ok((edits, releases, exits)) => {
                        found.edits.extend(edits);
                        found.done.push((place, releases, exits));
                        vars.insert(var);
                    }
                    Err(why) if why.why == OWNED => found.owned += 1,
                    Err(why) => found.left.push((place, why)),
                }
            }
        }
    }
    let out = render(src, found.edits.clone())?;
    if undone(&out, &vars) != undone(src, &vars) {
        return Err("the result doesn't lead back to the source, no edits".into());
    }
    Ok(found)
}

/// An optional reference is an Option, whose `as_ptr` and `is_null` come from a trait.
fn lacks_trait(src: &str, out: &str) -> bool {
    let optional = |text: &str| {
        text.lines()
            .filter(|l| l.contains("= crate::HANDLE_REFS.adopt(") && !l.contains("let Some("))
            .count()
    };
    optional(out) > optional(src) && !src.contains("MaybeRef;")
}

pub fn cli(root: &Path, args: &[String]) -> Result<u8, String> {
    const USAGE: &str = "usage: tools/codegen obref-flow [--write] [--only Function]... sdk/lib/rust/CRATE/src/FILE.rs ...";
    let (mut write, mut only, mut files) = (false, BTreeSet::new(), BTreeSet::new());
    let mut args = args.iter();
    while let Some(a) = args.next() {
        match a.as_str() {
            "--write" => write = true,
            "--only" => {
                only.insert(args.next().ok_or(USAGE)?.clone());
            }
            _ if a.starts_with('-') => return Err(USAGE.into()),
            _ => {
                files.insert(a);
            }
        }
    }
    if files.is_empty() {
        return Err(USAGE.into());
    }
    let (mut sites, mut releases, mut skipped, mut owned) = (0, 0, 0, 0);
    let mut changes = vec![];
    for file in files {
        let path = root
            .join(file)
            .canonicalize()
            .map_err(|e| format!("{file}: {e}"))?;
        let src = fs::read_to_string(&path).map_err(|e| e.to_string())?;
        let found = find(&src, &only).map_err(|e| format!("{file}: {e}"))?;
        for ((line, name, var), given, exits) in &found.done {
            println!("{file}:{line} {name} {var}: {given} releases, {exits} exits behind one");
            releases += given;
        }
        for ((line, name, var), why) in &found.left {
            println!(
                "LEFT {file}:{line} {name} {var}: {} (line {})",
                why.why, why.line
            );
        }
        sites += found.done.len();
        skipped += found.left.len();
        owned += found.owned;
        if write && !found.edits.is_empty() {
            let krate = path
                .ancestors()
                .find(|p| p.join("src/lib.rs").exists())
                .ok_or(USAGE)?;
            let lib = fs::read_to_string(krate.join("src/lib.rs")).map_err(|e| e.to_string())?;
            if !has_handle_refs(&lib)? {
                return Err(format!(
                    "{file}: bind crate::HANDLE_REFS to the kernel ObjectReferences pair first"
                ));
            }
            let out = render(&src, found.edits)?;
            if lacks_trait(&src, &out) {
                return Err(format!("{file}: an optional reference needs `use kernel_safety::MaybeRef;` there first"));
            }
            changes.push((path, out));
        }
    }
    for (path, out) in changes {
        fs::write(&path, out).map_err(|e| e.to_string())?;
    }
    println!(
        "{} {sites} references with {releases} releases, left {skipped}, {owned} have a guard",
        if write { "converted" } else { "would convert" }
    );
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = r#"unsafe fn Check() -> NTSTATUS {
    let mut Token: PTOKEN = null_mut();
    Status = ObReferenceObjectByHandle(h, a, t, m, &mut Token as *mut PTOKEN as *mut PVOID, n);
    if Status < 0 {
        DPRINT1!("no token\n");
        return Status;
    }
    if (*Token).TokenType != 2 {
        ObDereferenceObject(Token as PVOID);
        return STATUS_NO;
    }
    DPRINT1!("level %d\n", (*Token).Level);
    Lock(Token);
    while more() {
        if odd(Token) { continue; }
        step((*Token).Next);
    }
    Unlock(Token);
    ObfDereferenceObject(Token as PVOID);
    finish()
}"#;

    fn all(src: &str) -> Found {
        find(src, &BTreeSet::new()).unwrap()
    }

    /// The reason for leaving the only site of this source alone.
    fn why(src: &str) -> String {
        let found = all(src);
        assert!(
            found.done.is_empty() && found.edits.is_empty(),
            "converted: {src}"
        );
        assert_eq!(found.left.len(), 1, "{src}");
        found.left[0].1.why.clone()
    }

    #[test]
    fn every_release_stays_where_it_was() {
        let found = all(INPUT);
        assert_eq!(
            found.done,
            vec![((3, "Check".into(), "Token".into()), 2, 2)]
        );
        let out = render(INPUT, found.edits).unwrap();
        for part in [
            "let Some(Token) = crate::HANDLE_REFS.adopt(Token) else {",
            "if (*Token.as_ptr()).TokenType != 2 {\n        drop(Token);\n        return STATUS_NO;",
            "(*Token.as_ptr()).Level);",
            "Unlock(Token.as_ptr());\n    drop(Token);\n    finish()",
        ] {
            assert!(out.contains(part), "{part}\n{out}");
        }
        assert!(!out.contains("DereferenceObject"));
        assert!(all(&out).done.is_empty(), "a second run finds nothing");
    }

    #[test]
    fn its_way_out_gives_back_what_the_failure_gives_back() {
        let src = INPUT.replace(
            "        return Status;",
            "        if !p.is_null() {\n            ExFreePool(p);\n        }\n        Leave();\n        return Status;",
        );
        let found = all(&src);
        assert_eq!(found.done.len(), 1);
        let out = render(&src, found.edits).unwrap();
        assert!(
            out.contains(
                "adopt(Token) else {\n        if !p.is_null() {\n            ExFreePool(p);\n        }\n        Leave();\n        return ntkrnl"
            ),
            "{out}"
        );
    }

    #[test]
    fn a_reference_that_is_only_stored_needs_no_guard() {
        let src = "unsafe fn Set() -> NTSTATUS {\n    let mut Port: PVOID = null_mut();\n    Status = ObReferenceObjectByHandle(h, a, t, m, &mut Port, n);\n    if Status < 0 {\n        return Status;\n    }\n    (*p).Port = Port;\n    0\n}";
        assert!(why(src).contains("release nothing"));
    }

    #[test]
    fn a_planted_fault_is_refused_and_named() {
        for (from, to, reason) in [
            (
                "        ObDereferenceObject(Token as PVOID);\n",
                "",
                "EXIT WITHOUT A RELEASE",
            ),
            (
                "    ObfDereferenceObject(Token as PVOID);\n",
                "",
                "EXIT WITHOUT A RELEASE",
            ),
            (
                "    Unlock(Token);",
                "    ObDereferenceObject(Token);",
                "RELEASED TWICE",
            ),
            (
                "    finish()",
                "    finish(Token)",
                "USED AFTER THE RELEASE",
            ),
            (
                "continue;",
                "ObDereferenceObject(Token); continue;",
                "given back before a jump in a loop",
            ),
            ("continue;", "return Early;", "EXIT WITHOUT A RELEASE"),
            (
                "    Lock(Token);",
                "    Lock(Token)?;",
                "EXIT WITHOUT A RELEASE",
            ),
            (
                "    Lock(Token);",
                "    if c { ObDereferenceObject(Token); }",
                "given back on some ways through here and not on others",
            ),
            (
                "    Lock(Token);",
                "    #[cfg(x)]\n    ObDereferenceObject(Token);",
                "released, or left, in code that only some builds have",
            ),
            (
                "    Lock(Token);",
                "    KeBugCheckEx(1);",
                "KeBugCheckEx doesn't come back",
            ),
            (
                "    Lock(Token);",
                "    nt::ExitThread(1);",
                "ExitThread doesn't come back",
            ),
            (
                "    Lock(Token);",
                "    bail!(Token);",
                "bail! may do more than read the pointer",
            ),
            (
                "    Lock(Token);",
                "    bail!(return);",
                "bail! may do more than read the pointer",
            ),
            (
                "    Lock(Token);",
                "    Lock(&mut Token);",
                "the address of the pointer is taken, or the name is bound again",
            ),
            (
                "    Lock(Token);",
                "    Lock(addr_of_mut!(Token));",
                "the address of the pointer is taken",
            ),
            (
                "    Lock(Token);",
                "    DPRINT1!(\"%p\", x.Token);",
                "a field of the same name in a macro",
            ),
            (
                "    Lock(Token);",
                "    Token = other;",
                "the pointer itself is changed",
            ),
            (
                "    Lock(Token);",
                "    let Token = other;",
                "the name is bound again",
            ),
            (
                "    Lock(Token);",
                "    later(|| f(Token));",
                "used inside a closure",
            ),
            (
                "    Lock(Token);",
                "    ObReferenceObject(Token);",
                "ObReferenceObject changes the count in a form that isn't a plain release",
            ),
            (
                "        return Status;\n",
                "        note(Status);\n",
                "no plain check of the status behind the call",
            ),
            (
                "-> NTSTATUS",
                "-> BOOLEAN",
                "the function doesn't return a status",
            ),
        ] {
            let src = INPUT.replacen(from, to, 1);
            assert_ne!(src, INPUT, "{from}");
            assert!(why(&src).starts_with(reason), "{to}: {}", why(&src));
        }
    }

    #[test]
    fn a_reference_passed_on_is_taken_out_of_the_guard() {
        let src = INPUT.replace(
            "    ObfDereferenceObject(Token as PVOID);\n    finish()",
            "    *out = Token as PVOID;\n    Status",
        );
        let out = render(&src, all(&src).edits).unwrap();
        assert!(out.contains("*out = Token.into_raw() as PVOID;"), "{out}");
        // Stored and released after all: then it was only a copy.
        let src = INPUT.replace("    Lock(Token);", "    (*list).Last = Token;");
        let out = render(&src, all(&src).edits).unwrap();
        assert!(out.contains("(*list).Last = Token.as_ptr();"), "{out}");
        // Stored twice, released never: either could be the owner.
        let src = INPUT.replace(
            "    ObfDereferenceObject(Token as PVOID);",
            "    *a = Token;\n    *b = Token;",
        );
        assert_eq!(why(&src), "stored in several places, one of them the owner");
        // Inserting takes the reference even if it fails.
        let src = INPUT.replace(
            "    ObfDereferenceObject(Token as PVOID);",
            "    Status = ObInsertObject(Token as PVOID, n);",
        );
        let out = render(&src, all(&src).edits).unwrap();
        assert!(
            out.contains("ObInsertObject(Token.into_raw() as PVOID, n);"),
            "{out}"
        );
    }

    #[test]
    fn a_pointer_that_outlives_its_block_stays_raw() {
        let inner = INPUT.replace("    Status = ObRef", "    if wanted {\n    Status = ObRef");
        let src = inner.replace("    finish()", "    }\n    finish()");
        assert_eq!(all(&src).done.len(), 1);
        let src = inner.replace("    finish()", "    }\n    finish(Token)");
        assert_eq!(why(&src), "released in the block that fetched it");
        let src = src
            .replace("finish(Token)", "finish()")
            .replace("if wanted {", "while again(Token) {");
        assert!(why(&src).starts_with("the pointer is used outside"));
    }

    #[test]
    fn the_arm_for_a_good_status_has_the_reference() {
        let src = INPUT.replace(
            "    if Status < 0 {\n        DPRINT1!(\"no token\\n\");\n        return Status;\n    }\n",
            "    if Status >= 0 {\n",
        ).replace("    finish()", "    }\n    finish()");
        let found = all(&src);
        assert_eq!(found.done.len(), 1, "{:?}", found.left);
        let out = render(&src, found.edits).unwrap();
        assert!(out.contains("if Status >= 0 {\n    // SAFETY"), "{out}");
        assert!(why(&src.replace("    finish()", "    finish(Token)"))
            .starts_with("released in the block"));
        assert!(
            why(&src.replace("    ObfDereferenceObject(Token as PVOID);\n", ""))
                .starts_with("EXIT WITHOUT")
        );
        let other = src.replace("    }\n    finish()", "    } else { log(); }\n    finish()");
        assert!(why(&other).starts_with("no plain check"));
    }

    const OPTIONAL: &str = r#"unsafe fn Wait() -> NTSTATUS {
    let mut Event: PKEVENT = core::ptr::null_mut();
    if !Handle.is_null() {
        Status = ObReferenceObjectByHandle(Handle, a, t, m, &mut Event as *mut _ as *mut PVOID, n);
        if Status < 0 {
            return Status;
        }
        KeClearEvent(Event);
    }
    if bad() {
        if !Event.is_null() {
            ObDereferenceObject(Event as PVOID);
        }
        return STATUS_BAD;
    }
    start(Event);
    if !Event.is_null() {
        KeSetEvent(Event);
        ObDereferenceObject(Event as PVOID);
    }
    finish()
}"#;

    #[test]
    fn an_optional_reference_gets_a_guard_that_may_be_empty() {
        let found = all(OPTIONAL);
        assert_eq!(found.done.len(), 1, "{:?}", found.left);
        let out = render(OPTIONAL, found.edits).unwrap();
        for part in [
            "        KeClearEvent(Event);\n    }\n    // SAFETY",
            "    let Event = crate::HANDLE_REFS.adopt(Event);\n    if bad() {\n        if !Event.is_null() {\n            drop(Event);",
            "start(Event.as_ptr());",
            "KeSetEvent(Event.as_ptr());\n        drop(Event);",
        ] {
            assert!(out.contains(part), "{part}\n{out}");
        }
        assert!(all(&out).done.is_empty());
        assert!(lacks_trait(OPTIONAL, &out) && !lacks_trait(&out, &out));
        assert!(!lacks_trait(
            &format!("use kernel_safety::MaybeRef;\n{OPTIONAL}"),
            &out
        ));
        for (from, to, reason) in [
            ("        if !Event.is_null() {\n            ObDereferenceObject(Event as PVOID);\n        }\n", "", "EXIT WITHOUT"),
            ("    start(Event);", "    ObDereferenceObject(Event);", "released without asking"),
            ("        KeClearEvent(Event);", "        ObDereferenceObject(Event);", "released in the block"),
            ("        KeClearEvent(Event);", "        if odd() { return X; }", "EXIT WITHOUT"),
            ("    finish()", "    finish(Event)", "USED AFTER"),
            ("core::ptr::null_mut()", "default_event()", "the pointer is used outside"),
            ("    if !Handle.is_null() {", "    Event = other;\n    if !Handle.is_null() {", "the pointer is used outside"),
            ("    if bad()", "    while again() { Event = other; }\n    if bad()", "the pointer itself is changed"),
        ] {
            let src = OPTIONAL.replacen(from, to, 1);
            assert_ne!(src, OPTIONAL, "{from}");
            assert!(why(&src).starts_with(reason), "{to}: {}", why(&src));
        }
    }

    #[test]
    fn the_request_takes_over_where_it_is_set_up() {
        let src = INPUT.replace(
            "    while more() {",
            "    Irp = IoAllocateIrp(n);\n    if Irp.is_null() {\n        return IopCleanupFailedIrp(Token, x);\n    }\n    while more() {",
        );
        // A release by hand behind that place would be one too many, or the reading is wrong.
        assert!(why(&src).starts_with("released by hand"));
        let src = src.replace("    ObfDereferenceObject(Token as PVOID);\n", "");
        let out = render(&src, all(&src).edits).unwrap();
        assert!(out.contains(
            "    let Token = Token.into_raw(); // the request has it from here\n    Irp = IoAllocateIrp(n);"
        ), "{out}");
        assert!(out.contains("IopCleanupFailedIrp(Token, x)") && out.contains("odd(Token)"));
        let mutable = src.replace("if odd(Token)", "if odd(addr_of_mut!(Token))");
        let out_mutable = render(&mutable, all(&mutable).edits).unwrap();
        assert!(
            out_mutable.contains("    let mut Token = Token.into_raw(); // the"),
            "{out_mutable}"
        );
        assert!(!address_taken(
            "f(&mut Tokens, addr_of_mut!(Token.Next))",
            "Token"
        ));
        assert!(out.contains("Lock(Token.as_ptr());"));
    }

    #[test]
    fn a_reference_with_a_guard_is_no_news() {
        for guard in [
            "let _g = ObjRefGuard::new(Token as PVOID);",
            "let Some(Token) = crate::HANDLE_REFS.adopt(Token) else { return X; };",
        ] {
            let found = all(&INPUT.replace("    Lock(Token);", &format!("    {guard}")));
            assert!(found.done.is_empty() && found.left.is_empty(), "{guard}");
        }
    }

    #[test]
    fn the_way_back_notices_a_moved_release() {
        let vars = BTreeSet::from(["Token"]);
        let out = render(INPUT, all(INPUT).edits).unwrap();
        assert_eq!(undone(&out, &vars), undone(INPUT, &vars));
        let moved = out.replace(
            "    Unlock(Token.as_ptr());\n    drop(Token);",
            "    drop(Token);\n    Unlock(Token.as_ptr());",
        );
        assert_ne!(moved, out);
        assert_ne!(undone(&moved, &vars), undone(INPUT, &vars));
    }

    /// Builds the converted code against the shipping guard and runs it: each way releases once,
    /// at the old place. The input has no release function, so a skipped edit doesn't compile.
    #[test]
    fn the_converted_code_releases_once_and_in_order() {
        let src = include_str!("owner_flow_fixture.rs.in");
        let found = all(src);
        assert_eq!(found.done.len(), 2, "{:?}", found.left);
        run_fixture(&render(src, found.edits).unwrap());
    }
}
