//! Regression checks for oracle row assembly and lint process capture.

use std::process::Command;
#[path = "tool_present/mod.rs"]
mod tool_present;
use tool_present::tool_present;

fn python(script: &str) {
    let output = Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
}

#[test]
fn ruff_runner_preserves_text_capture_and_nonzero_exit() {
    // Given a failing child, when captured, then both streams retain text-mode semantics.
    if !tool_present("python3", "--version") {
        return;
    }
    python(
        r#"
import asyncio
from pathlib import Path
import runpy
import sys

runner = runpy.run_path('tools/lint/check_lints.py')['ruff_output']
command = [sys.executable, '-I', '-c',
           "import sys; print('out', end='\\r\\n'); print('err', file=sys.stderr); sys.exit(1)"]
assert asyncio.run(runner(command, Path.cwd())) == ('out\n', 'err\n')
try:
    asyncio.run(runner([str(Path.cwd() / 'missing-ruff-executable')], Path.cwd()))
except FileNotFoundError:
    pass
else:
    raise AssertionError('a missing executable must fail')
"#,
    );
}

#[test]
fn generator_rows_preserve_route_checks_and_tolerance_rounding() {
    // Given isolated row logic, when routes differ, then bounds, drops and errors stay observable.
    if !tool_present("python3", "--version") {
        return;
    }
    python(
        r"
import ast
from collections.abc import Callable
from contextlib import nullcontext
from dataclasses import dataclass
import math
from pathlib import Path
import sys
from types import SimpleNamespace

# Load only row assembly; never import oracle packages or invoke fixture generation.
source = ast.parse(Path('tools/oracle/gen_fixtures.py').read_text())
nodes = [node for node in source.body
         if isinstance(node, ast.ClassDef) and node.name in {'Case', 'Routes', 'Gen'}]
namespace = dict(dataclass=dataclass, Callable=Callable, mpf=float,
                 TYPES={'f64': (None, 2.0**-52), 'f32': (None, 2.0**-23)},
                 S_LIMIT=10.0**-30, np=SimpleNamespace(errstate=lambda **kw: nullcontext()),
                 math=math, sys=sys, text=lambda x: repr(float(x)))
exec(compile(ast.Module(body=nodes, type_ignores=[]), '<row assembly>', 'exec'), namespace)
Case, Routes, Gen = (namespace[name] for name in ('Case', 'Routes', 'Gen'))
g = Gen('f64')
case = Case('sample', 'case', '-', '-')
epsilon = 2.0**-52
g.values(case, Routes([1.0, 0.0], [1.0, 0.0],
                     lambda: [1.0 + 5 * epsilon, 0.0], lambda: [1.0, 0.0],
                     [1.0, None], 0.0))
assert g.s_count == 2 and g.s_worst == 0.0
assert g.mirror_worst['sample'] == 5.0
assert [row[8] for row in g.rows] == [repr(float(2**5))] * 2
assert [row[9] for row in g.rows] == [repr(1.0), '-']
g.values(case, Routes([1.0], [1.0], lambda: [1.0], None, [2.0], 0.0))
assert g.x_dropped == 1 and g.rows[-1][9] == '-'
for routes, message in [
    (Routes([0.0], [0.0], lambda: [1.0], None, None, 0.0), 'scale 0'),
    (Routes([1.0], [1.0], lambda: [1.0], lambda: [2.0], None, 0.0), 'route S differs'),
]:
    try:
        g.values(case, routes)
    except SystemExit as error:
        assert message in str(error)
    else:
        raise AssertionError(message)
g32 = Gen('f32')
g32.values(case, Routes([1.0], [1.0], lambda: [1.0],
                       lambda: (_ for _ in ()).throw(AssertionError('route S called')), None, 0.0))
assert g32.s_count == 0
",
    );
}
