"""Helpers for gen.py: read functions.md and the Go signatures."""

import glob
import os
import re

R = os.getcwd()
FUN = open(f"{R}/docs/pages/functions.md").read()


def camel(s):
    p = s.split("_")
    return p[0] + "".join(x.capitalize() for x in p[1:])


def pascal(s):
    return "".join(x.capitalize() for x in s.split("_"))


def pw_sections():
    out = {}
    for part in re.split(r"^### ", FUN, flags=re.M)[1:]:
        name = part.splitlines()[0].strip().strip("`")
        d = {}
        m = re.search(r"\*\*In plain words:\*\*.*?(?=\n\s*\n|\Z)", part, re.S)
        d["words"] = m.group(0).strip()
        m = re.search(r"\*\*Inputs:\*\*\n((?:- .*\n?)+)", part)
        d["inputs"] = []
        if m:
            for line in m.group(1).strip().splitlines():
                mm = re.match(r"- ((?:`\w+`(?:, )?)+): (.*)", line)
                for n in re.findall(r"\w+", mm.group(1)):
                    d["inputs"].append((n, mm.group(2)))
        for key, lab in (("result", "Result"), ("fails", "It fails when"), ("method", "Method")):
            m = re.search(rf"\*\*{lab}:\*\*\s*(.*?)(?=\n\s*\n|\Z)", part, re.S)
            d[key] = m.group(1).strip() if m else ""
        out[name] = d
    return out


def _x(words, inputs, result, method):
    return dict(words="**In plain words:** " + words, inputs=inputs, result=result, fails="", method=method)


V = "vector `[x, y, z]`"
EXTRA = {
    "kick": _x("Changes each velocity by the pull on the body times a time step. It is the first and last part of one leapfrog step.",
               [("vel", "The velocity of each body, one `[x, y, z]` triple for each body, in length per time unit. The function changes it. Each part is finite."),
                ("acc", "The pull on each body, one `[x, y, z]` triple for each body, in length per time². The list is as long as `vel`."),
                ("h", "The time step to apply, in time units. It may be negative.")],
               "No value. The function writes the new velocities into `vel`.", "Adds `h` times the pull to each velocity."),
    "drift": _x("Moves each body along its present velocity for a time step. It is the middle part of one leapfrog step.",
                [("pos", "The position of each body, one `[x, y, z]` triple for each body, in length units. The function changes it."),
                 ("vel", "The velocity of each body, one `[x, y, z]` triple for each body, in length per time unit. The list is as long as `pos`."),
                 ("h", "The time step to apply, in time units. It may be negative.")],
                "No value. The function writes the new positions into `pos`.", "Adds `h` times the velocity to each position."),
    "add": _x("Adds two vectors part by part.", [("a", f"The first {V}."), ("b", f"The second {V}.")],
              f"The sum, one {V}.", "Adds each part of `a` to the same part of `b`."),
    "sub": _x("Subtracts one vector from another part by part.", [("a", f"The first {V}."), ("b", f"The {V} to subtract.")],
              f"The difference `a - b`, one {V}.", "Subtracts each part of `b` from the same part of `a`."),
    "scale": _x("Multiplies a vector by one number.", [("s", "The number to multiply by."), ("a", f"The {V}.")],
                f"The scaled vector, one {V}.", "Multiplies each part of `a` by `s`."),
    "dot": _x("Gives the dot product of two vectors: one number that is large when the vectors point the same way.",
              [("a", f"The first {V}."), ("b", f"The second {V}.")], "One number.", "Adds the products of the matching parts."),
    "cross": _x("Gives the cross product of two vectors: a vector at right angles to both.",
                [("a", f"The first {V}."), ("b", f"The second {V}.")], f"The cross product, one {V}.",
                "Uses the standard right-handed cross product formula."),
    "norm": _x("Gives the length of a vector.", [("a", f"The {V}.")], "One number: the length of `a`. It is at least 0.",
               "Takes the square root of the dot product of `a` with itself."),
}
ORDER = ("kick drift add sub scale dot cross norm accelerations energy momentum angular_momentum center_of_mass "
         "to_center_of_mass_frame moment_of_inertia moment_of_inertia_rate inertia_tensor yoshida4 triple_jump6 "
         "triple_jump8 suzuki4 suzuki6 closest_pair linear_closest_approach linear_collision_time merge_pair "
         "changeover_weight changeover_weight_derivative mutual_hill_radius to_jacobi from_jacobi kepler_drift "
         "wisdom_holman leapfrog_kdk leapfrog_dkd leapfrog_kdk_compensated min_free_fall_time min_crossing_time "
         "hill_radius virial_ratio pair_semi_major_axis pair_eccentricity min_pair_period").split()


def sections():
    pw = pw_sections()
    return {n: (pw.get(n) or EXTRA[n]) for n in ORDER}


UNIT = {"softening": "length", "dt": "time", "h": "time", "steps": "count", "gm": "length³ per time²",
        "r_crit": "length", "r": "length", "a": "length", "radius_sum": "length"}


def split_input(name, text):
    """Return (meaning, unit, limits) from one bullet of functions.md."""
    sents = re.split(r"(?<=\.)\s+", text)
    first = sents[0]
    unit = None
    m = re.search(r",? in ([^.]*?)\.$", first)
    if m and re.search(r"length|time|mass", m.group(1)):
        unit = m.group(1)
        first = first[:m.start()]
    first = first.rstrip(".") + "."
    limits = " ".join(sents[1:]) or "none"
    if unit is None:
        for s in sents[1:]:
            m = re.search(r"in ([^.]*(?:length|time)[^.]*)\.", s)
            if m:
                unit = m.group(1)
    return first, unit or UNIT.get(name, "none"), limits


def go_signatures(root):
    """Map snake name -> (full signature line, {param: type}, result text)."""
    out = {}
    for f in glob.glob(f"{root}/go/*.go"):
        if f.endswith("_test.go"):
            continue
        for line in open(f):
            m = re.match(r"func ([A-Z]\w*)\[T Float\]\((.*?)\)\s*(.*?)\s*(\{.*)?$", line.rstrip())
            if not m:
                continue
            name, params, res = m.group(1), m.group(2), m.group(3)
            types = {}
            pending = []
            for part in [p.strip() for p in params.split(",")]:
                bits = part.split(" ", 1)
                if len(bits) == 1:
                    pending.append(bits[0])
                else:
                    for n in pending + [bits[0]]:
                        types[n] = bits[1]
                    pending = []
            snake = re.sub(r"(?<!^)(?=[A-Z])", "_", name).lower().replace("4", "4").replace("jump_6", "jump6").replace("jump_8", "jump8").replace("suzuki_4", "suzuki4").replace("suzuki_6", "suzuki6").replace("yoshida_4", "yoshida4")
            full = f"func {name}[T Float]({params})" + (f" {res.rstrip(' {')}" if res else "")
            out[snake] = (full, types, res.rstrip(" {"))
    return out
