"""Make go/README.md and docs/perl.md function sections (run from the repository root).

Words come from docs/pages/functions.md; example outputs come from running the Go package.
"""

import json
import os
import re
import subprocess
import sys

sys.path.insert(0, os.path.dirname(__file__))
import pages  # noqa: E402

R = os.getcwd()
S = pages.sections()
GOSIG = pages.go_signatures(R)

DATA = {
    "mu": [1, 0.001, 0.0005],
    "pos": [[0, 0, 0], [1, 0, 0], [0, 2, 0.1]],
    "vel": [[0, 0, 0], [0, 1, 0.05], [-0.7, 0, 0]],
    "acc": "zeros",
    "out_pos": "zeros", "out_vel": "zeros", "jpos": "zeros", "jvel": "zeros",
    "pos_c": "zeros", "vel_c": "zeros",
    "softening": 0.01, "dt": 0.01, "h": 0.5, "steps": 10,
}
COMP = ["mu", "pos", "vel", "acc", "softening", "dt", "steps"]
SYS = ["mu", "pos", "vel"]
SHOW_PV = ["pos", "vel"]
# name: (args, return kind, shown arrays, data overrides, perl args)
SPEC = {
    "kick": (["vel", "acc", "h"], "inplace", ["vel"], {"acc": [[0, -1, 0], [-1, 0, 0], [0.5, 0.5, 0]]}, None),
    "drift": (["pos", "vel", "h"], "inplace", ["pos"], {}, None),
    "add": (["a", "b"], "vec", [], {"a": [1, 2, 3], "b": [4, 5, 6]}, None),
    "sub": (["a", "b"], "vec", [], {"a": [1, 2, 3], "b": [4, 5, 6]}, None),
    "scale": (["s", "a"], "vec", [], {"s": 2, "a": [1, 2, 3]}, None),
    "dot": (["a", "b"], "scalar", [], {"a": [1, 2, 3], "b": [4, 5, 6]}, None),
    "cross": (["a", "b"], "vec", [], {"a": [1, 0, 0], "b": [0, 1, 0]}, None),
    "norm": (["a"], "scalar", [], {"a": [3, 4, 0]}, None),
    "accelerations": (["mu", "pos", "softening", "acc"], "inplace", ["acc"], {}, None),
    "energy": (["mu", "pos", "vel", "softening"], "scalar", [], {}, None),
    "momentum": (["mu", "vel"], "vec", [], {}, None),
    "angular_momentum": (SYS, "vec", [], {}, None),
    "center_of_mass": (SYS, "pv", [], {}, None),
    "to_center_of_mass_frame": (SYS, "inplace", SHOW_PV, {}, None),
    "moment_of_inertia": (["mu", "pos"], "scalar", [], {}, None),
    "moment_of_inertia_rate": (SYS, "scalar", [], {}, None),
    "inertia_tensor": (["mu", "pos"], "rows3", [], {}, None),
    "yoshida4": (COMP, "inplace", SHOW_PV, {}, None),
    "triple_jump6": (COMP, "inplace", SHOW_PV, {}, None),
    "triple_jump8": (COMP, "inplace", SHOW_PV, {}, None),
    "suzuki4": (COMP, "inplace", SHOW_PV, {}, None),
    "suzuki6": (COMP, "inplace", SHOW_PV, {}, None),
    "closest_pair": (["pos"], "pair", [], {}, None),
    "linear_closest_approach": (["r1", "v1", "r2", "v2", "dt"], "approach", [],
                                {"r1": [0, 0, 0], "v1": [1, 0, 0], "r2": [10, 0.5, 0], "v2": [-1, 0, 0], "dt": 10}, None),
    "linear_collision_time": (["r1", "v1", "r2", "v2", "radius_sum", "dt"], "coll", [],
                              {"r1": [0, 0, 0], "v1": [1, 0, 0], "r2": [10, 0.5, 0], "v2": [-1, 0, 0], "radius_sum": 1, "dt": 10}, None),
    "merge_pair": (["mu1", "r1", "v1", "mu2", "r2", "v2"], "merge", [],
                   {"mu1": 1, "r1": [0, 0, 0], "v1": [1, 0, 0], "mu2": 0.5, "r2": [1, 0, 0], "v2": [0, 1, 0]}, None),
    "changeover_weight": (["r", "r_crit"], "scalar", [], {"r": 0.5, "r_crit": 1}, None),
    "changeover_weight_derivative": (["r", "r_crit"], "scalar", [], {"r": 0.5, "r_crit": 1}, None),
    "mutual_hill_radius": (["a1", "a2", "mu1", "mu2", "mu_central"], "scalar", [],
                           {"a1": 1, "a2": 1.5, "mu1": 0.001, "mu2": 0.0005, "mu_central": 1}, None),
    "to_jacobi": (["mu", "pos", "vel", "out_pos", "out_vel"], "inplace", ["out_pos", "out_vel"], {}, None),
    "from_jacobi": (["mu", "pos", "vel", "out_pos", "out_vel"], "inplace", ["out_pos", "out_vel"], {}, None),
    "kepler_drift": (["gm", "pos", "vel", "dt"], "pv", [], {"gm": 1, "pos": [1, 0, 0], "vel": [0, 1, 0], "dt": 0.5}, None),
    "wisdom_holman": (["mu", "pos", "vel", "acc", "jpos", "jvel", "dt", "steps"], "inplace", SHOW_PV, {}, None),
    "leapfrog_kdk": (COMP, "inplace", SHOW_PV, {}, None),
    "leapfrog_dkd": (COMP, "inplace", SHOW_PV, {}, None),
    "leapfrog_kdk_compensated": (["mu", "pos", "vel", "acc", "pos_c", "vel_c", "softening", "dt", "steps"], "inplace", SHOW_PV, {},
                                 ["mu", "pos", "vel", "acc", "corr", "softening", "dt", "steps"]),
    "min_free_fall_time": (["mu", "pos"], "scalar", [], {}, None),
    "min_crossing_time": (["pos", "vel"], "scalar", [], {}, None),
    "hill_radius": (["a", "e", "mu_body", "mu_central"], "scalar", [], {"a": 1, "e": 0.1, "mu_body": 0.001, "mu_central": 1}, None),
    "virial_ratio": (["mu", "pos", "vel", "softening"], "scalar", [], {}, None),
    "pair_semi_major_axis": (["mu_pair", "dr", "dv"], "scalar", [], {"mu_pair": 1.001, "dr": [1, 0, 0], "dv": [0, 1.1, 0.05]}, None),
    "pair_eccentricity": (["mu_pair", "dr", "dv"], "scalar", [], {"mu_pair": 1.001, "dr": [1, 0, 0], "dv": [0, 1.1, 0.05]}, None),
    "min_pair_period": (SYS, "scalar", [], {}, None),
}
assert set(SPEC) == set(pages.ORDER), set(SPEC) ^ set(pages.ORDER)


def num(v):
    return repr(v)


def gonum(v):
    return repr(float(v))


def go_lit(name, v):
    if v == "zeros":
        return "make([][3]float64, 3)"
    if name == "steps":
        return "uint32(10)"
    if isinstance(v, list):
        if isinstance(v[0], list):
            return "[][3]float64{" + ", ".join("{" + ", ".join(map(gonum, r)) + "}" for r in v) + "}"
        if name == "mu":
            return "[]float64{" + ", ".join(map(gonum, v)) + "}"
        return "[3]float64{" + ", ".join(map(gonum, v)) + "}"
    return gonum(v)


def perl_lit(name, v):
    if v == "zeros":
        return "[ map { [ 0, 0, 0 ] } 1 .. 3 ]"
    if isinstance(v, list):
        if isinstance(v[0], list):
            return "[ " + ", ".join("[ " + ", ".join(map(num, r)) + " ]" for r in v) + " ]"
        return "[ " + ", ".join(map(num, v)) + " ]"
    return num(v)


def data_for(fn):
    d = dict(DATA)
    d.update(SPEC[fn][3])
    return d


def go_fragment(fn):
    args, kind, show, _, _ = SPEC[fn]
    d = data_for(fn)
    lines = [f"{pages.camel(a)} := {go_lit(a, d[a])}" for a in args]
    call = f"nbody.{pages.pascal(fn)}({', '.join(pages.camel(a) for a in args)})"
    err = ["if err != nil {", "\tfmt.Println(err)", "\treturn", "}"]
    p3 = 'fmt.Printf("%.6g %.6g %.6g\\n", {0}[0], {0}[1], {0}[2])'
    has_err = fn not in ("kick", "drift", "add", "sub", "scale", "dot", "cross", "norm")
    if kind == "inplace":
        if has_err:
            lines += [f"err := {call}"] + err
        else:
            lines.append(call)
        for s in show:
            c = pages.camel(s)
            lines += [f"for i, row := range {c} {{", f'\tfmt.Printf("{s}[%d] = %.6g %.6g %.6g\\n", i, row[0], row[1], row[2])', "}"]
    elif kind in ("scalar", "vec"):
        lines.append(f"r, err := {call}" if has_err else f"r := {call}")
        if has_err:
            lines += err
        lines.append('fmt.Printf("%.6g\\n", r)' if kind == "scalar" else p3.format("r"))
    elif kind == "pv":
        lines += [f"r, err := {call}"] + err + [p3.format("r[0]"), p3.format("r[1]")]
    elif kind == "rows3":
        lines += [f"r, err := {call}"] + err + ["for _, row := range r {", "\t" + p3.format("row"), "}"]
    elif kind == "pair":
        lines += [f"i, j, d, err := {call}"] + err + ['fmt.Printf("%d %d %.6g\\n", i, j, d)']
    elif kind == "approach":
        lines += [f"r, err := {call}"] + err + ['fmt.Printf("%.6g %.6g\\n", r[0], r[1])']
    elif kind == "coll":
        lines += [f"t, hit, err := {call}"] + err + ['fmt.Printf("%.6g %t\\n", t, hit)']
    elif kind == "merge":
        lines += [f"m, p, v, err := {call}"] + err + ['fmt.Printf("%.6g\\n", m)', p3.format("p"), p3.format("v")]
    return "\n".join(lines)


def perl_fragment(fn):
    args, kind, show, _, pargs = SPEC[fn]
    d = data_for(fn)
    lines = [f"use Math::RiceMath::Nbody qw({fn});", ""]
    for a in args:
        lines.append(f"my ${a} = {perl_lit(a, d[a])};")
    if pargs:
        lines.append("my $corr = [ $pos_c, $vel_c ];")
    call = f"{fn}( {', '.join('$' + a for a in (pargs or args))} )"
    p3 = 'printf "%.6g %.6g %.6g\\n", @{{ {0} }};'
    if kind == "inplace":
        lines.append(call + ";")
        for s in show:
            lines.append(f'printf "{s}[%d] = %.6g %.6g %.6g\\n", $_, @{{ ${s}->[$_] }} for 0 .. $#{{${s}}};')
    elif kind == "scalar":
        lines.append(f'printf "%.6g\\n", {call};')
    elif kind == "vec":
        lines.append(p3.format(call))
    elif kind == "pv":
        lines += [f"my $r = {call};", p3.format("$r->{pos}"), p3.format("$r->{vel}")]
    elif kind == "rows3":
        lines += [f"my $r = {call};", p3.replace("printf", "printf").format("$_") .replace("@{ $_ }", "@{$_}") + "" if False else 'printf "%.6g %.6g %.6g\\n", @{$_} for @{$r};']
    elif kind == "pair":
        lines += [f"my $r = {call};", 'printf "%d %d %.6g\\n", @{$r}{qw(i j distance)};']
    elif kind == "approach":
        lines += [f"my $r = {call};", 'printf "%.6g %.6g\\n", @{$r}{qw(time distance)};']
    elif kind == "coll":
        lines += [f"my $t = {call};", "printf \"%.6g %s\\n\", $t, defined $t ? 'true' : 'false';"]
    elif kind == "merge":
        lines += [f"my $r = {call};", 'printf "%.6g\\n", $r->{mu};', p3.format("$r->{pos}"), p3.format("$r->{vel}")]
    return "\n".join(lines)


GO_ERR_PROG = """package main

import (
	"errors"
	"fmt"

	nbody "ricemath.com/nbody"
)

func main() {
	err := nbody.Accelerations([]float64{}, [][3]float64{}, 0, [][3]float64{})
	var bad *nbody.InvalidInputError
	fmt.Println(errors.Is(err, nbody.ErrInvalidInput), errors.Is(err, nbody.ErrNoValue))
	if errors.As(err, &bad) {
		fmt.Printf("name %q: %s\\n", bad.Name, err)
	}
}
"""


def run_go(fragments, extra_programs):
    """Run all fragments in one program as the Go test does. Return list of outputs."""
    d = os.path.join(R, "go", "zz_docrun_gen")
    os.makedirs(d, exist_ok=True)
    src = 'package main\n\nimport (\n\t"fmt"\n\n\tnbody "ricemath.com/nbody"\n)\n\nvar _ = nbody.Version\n\n'
    for i, f in enumerate(fragments):
        src += f"func ex{i}() {{\n" + "\n".join("\t" + l if l else l for l in f.split("\n")) + "\n}\n\n"
    src += "func main() {\n" + "\n\tfmt.Println(\"---\")\n".join(f"\tex{i}()" for i in range(len(fragments))) + "\n}\n"
    open(os.path.join(d, "main.go"), "w").write(src)
    out = subprocess.run(["go", "run", "./zz_docrun_gen"], cwd=R + "/go", capture_output=True, text=True)
    if out.returncode:
        print(out.stderr)
        raise SystemExit("go run failed")
    res = out.stdout.split("---\n")
    open(os.path.join(d, "main.go"), "w").write(extra_programs[0])
    o2 = subprocess.run(["go", "run", "./zz_docrun_gen"], cwd=R + "/go", capture_output=True, text=True)
    if o2.returncode:
        raise SystemExit(o2.stderr)
    os.remove(os.path.join(d, "main.go"))
    os.rmdir(d)
    return res, o2.stdout


def main():
    frags = [go_fragment(fn) for fn in pages.ORDER]
    outs, err_out = run_go(frags, [GO_ERR_PROG])
    assert len(outs) == len(frags)
    pf = {fn: perl_fragment(fn) for fn in pages.ORDER}
    json.dump({"go": dict(zip(pages.ORDER, frags)), "out": dict(zip(pages.ORDER, outs)), "perl": pf, "goerr": GO_ERR_PROG, "goerr_out": err_out},
              open(os.path.join(os.path.dirname(__file__), "examples.json"), "w"), indent=1)
    print("examples ok", len(outs))


if __name__ == "__main__":
    main()
