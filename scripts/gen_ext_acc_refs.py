"""Generate C# references for the non-full-combo (lazer) performance parity tests.

The committed SS gates (tests/data/ext_refs_*.rs) cover full-combo / 0-miss
plays, where the accuracy-dependent pp paths are 0 / max. This generator adds
one non-full-combo case per (map, mod combo): an explicit hit-result count set
with some of each hit result and (where the mode allows) combo < max combo, so
accuracy < 1.0 and every accuracy/miss/combo-dependent path runs and is
compared bit-exactly.

Both sides pin the same counts, so the derived accuracy matches. The *primary*
count is left as C#'s remainder (osu: great, mania: perfect, taiko: great,
catch: fruits) and is recomputed here exactly as C# computes it, then pinned
explicitly on the Rust side too.

Per-mode pinned counts, derived from totals probed from a single full-combo
C# call (osu keeps its probed obj/sl/lt, which C# does not expose):

    osu   (obj, sl, lt, mc)          from MAPS below
        o      = max(1, obj // 25)          m      = max(1, obj // 50)
        miss   = max(1, obj // 50)          g      = obj - o - m - miss
        se     = sl - max(1, sl // 25)      lt_hit = lt - min(lt, max(1, lt // 25))
        combo  = (mc - miss) // 2

    taiko (T = max_combo)
        ok     = max(1, T // 25)          miss   = max(1, T // 50)
        great  = T - ok - miss            combo  = (T - miss) // 2

    mania (H = full-combo perfect = hit objects + holds; combo is not pinnable)
        great  = max(1, H // 50)  good  = max(1, H // 50)  ok  = max(1, H // 25)
        meh    = max(1, H // 50)  miss  = max(1, H // 50)
        perfect= H - (great + good + ok + meh + miss)

    catch (F = fruits, D = droplets, TD = tiny droplets, mc = max combo)
        miss   = max(1, F // 50)
        droplets = max(0, D - miss)       tiny_droplets = TD - max(1, TD // 25)
        fruits = F - miss + (D - droplets)          tiny_misses = TD - tiny_droplets
        combo  = (mc - miss) // 2

C# CLI flags (per mode) and the returned `statistics` keys are sanity-checked
against the output.

Usage:
    python gen_ext_acc_refs.py <mode> <manifest_<mode>.txt> <out.rs>
where <mode> in {osu, mania, catch, taiko}.
"""
import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CLI_DIR = ROOT.parent / "osu-tools" / "PerformanceCalculator"

# (rust mod label (diagnostics only), rust mod flag bits, CLI -m args)
COMBOS = [
    ("NM", 0, ""),
    ("HR", 16, "hr"),
    ("DT", 64, "dt"),
    ("HD", 8, "hd"),
    ("FL", 1024, "fl"),
    ("HD_EZ", 8 | 2, "hd ez"),
    ("HD_FL", 8 | 1024, "hd fl"),
]

# osu: (filename, obj, sl, lt, max_combo) - from the Rust tick probe + C# `score.combo`.
# (C# does not expose obj/sl/lt, so these stay probed; the other modes self-probe.)
MAPS = {
    "100.osu": (120, 34, 68, 222),
    "104.osu": (418, 43, 15, 476),
    "1016.osu": (240, 41, 320, 601),
    "10816.osu": (153, 67, 80, 300),
    "100133.osu": (552, 79, 82, 713),
    "111439.osu": (733, 212, 38, 983),
    "1000168.osu": (977, 332, 35, 1344),
    "1000747.osu": (1896, 798, 57, 2751),
    "1001410.osu": (182, 137, 159, 478),
    "1005957.osu": (1620, 951, 663, 3234),
    "1041682.osu": (719, 282, 468, 1469),
    "1044694.osu": (1238, 380, 159, 1777),
    "1068383.osu": (183, 39, 3, 225),
    "1138626.osu": (171, 157, 449, 777),
    "1231400.osu": (765, 379, 10, 1154),
    "1314568.osu": (620, 72, 62, 754),
    "2779605.osu": (424, 75, 34, 533),
    "2785319.osu": (601, 293, 15, 909),
}


def run_cli(beatmap: Path, mode: str, mods: str, flags):
    cmd = ["dotnet", "run", "--no-build", "--", "simulate", mode, str(beatmap.resolve())]
    for mod in mods.split():
        cmd += ["-m", mod]
    cmd += [str(x) for x in flags] + ["-j"]
    r = subprocess.run(cmd, cwd=CLI_DIR, capture_output=True, text=True)
    if r.returncode != 0:
        raise RuntimeError(f"CLI failed for {beatmap} {mode} mods={mods!r}: {r.stderr.strip()[:500]}")
    # A ref generator fails loudly on bad CLI output: do NOT swallow parse errors.
    return json.loads(r.stdout)


def _f(v) -> str:
    return repr(float(v))


def fmt_perf(fields: dict) -> str:
    parts = []
    for k in sorted(fields):
        v = fields[k]
        if v is None:
            parts.append(f'("{k}", None)')
        else:
            parts.append(f'("{k}", Some({json.dumps(_f(v))}))')
    return "[" + ", ".join(parts) + "]"


def counts_osu(obj, sl, lt, mc):
    o = max(1, obj // 25)
    m = max(1, obj // 50)
    miss = max(1, obj // 50)
    g = obj - o - m - miss
    se = sl - max(1, sl // 25)
    lt_hit = lt - min(lt, max(1, lt // 25))
    combo = (mc - miss) // 2
    assert g >= 0 and 0 <= se <= sl and 0 <= lt_hit <= lt and 0 <= combo <= mc - miss
    return dict(g=g, o=o, m=m, miss=miss, se=se, lt_hit=lt_hit, combo=combo)


def counts_taiko(T):
    ok = max(1, T // 25)
    miss = max(1, T // 50)
    great = T - ok - miss
    combo = (T - miss) // 2
    assert great >= 0 and 0 <= combo <= T - miss
    return dict(great=great, ok=ok, miss=miss, combo=combo)


def counts_mania(H):
    great = max(1, H // 50)
    good = max(1, H // 50)
    ok = max(1, H // 25)
    meh = max(1, H // 50)
    miss = max(1, H // 50)
    perfect = H - (great + good + ok + meh + miss)
    assert perfect >= 0
    return dict(great=great, good=good, ok=ok, meh=meh, miss=miss, perfect=perfect)


def counts_catch(F, D, TD, mc):
    miss = max(1, F // 50)
    droplets = max(0, D - miss)
    tiny_misses = min(TD, max(1, TD // 25))
    tiny_droplets = TD - tiny_misses
    fruits = F - miss + (D - droplets)
    combo = (mc - miss) // 2
    assert 0 <= droplets <= D and 0 <= tiny_droplets <= TD
    assert 0 < fruits <= F and 0 <= tiny_misses <= TD and 0 <= combo <= mc - miss
    return dict(fruits=fruits, droplets=droplets, tiny_droplets=tiny_droplets,
                tiny_misses=tiny_misses, miss=miss, combo=combo)


def _header(mode, struct, const, test, flags_doc):
    return [
        "// GENERATED by scripts/gen_ext_acc_refs.py - do not edit by hand.",
        f"// C# refs for non-full-combo lazer {mode} plays (some of each hit result,",
        "// combo < max combo where pinnable, accuracy < 100%) via",
        f"// `dotnet run --no-build -- simulate {mode} <map> -m <mods> {flags_doc} -j`.",
        f"// Consumed by tests/performance.rs::ext_acc_{mode}.",
        "",
        f"pub struct {struct} {{",
        "    pub mods: u32,",
        "    pub path: &'static str,",
    ]


def _emit(out, lines, map_paths):
    with open(out, "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(lines) + "\n")
    print(f"wrote {out} for {len(map_paths)} map(s) x {len(COMBOS)} mod(s)")


def _read_maps(manifest: Path):
    paths = []
    for line in manifest.read_text(encoding="utf-8").splitlines():
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        paths.append(Path(line.split()[0]))
    return paths


def driver_osu(map_paths, out):
    lines = _header(
        "osu", "ExtAccRef", "EXT_ACC_REFS", "osu",
        "--goods --mehs -X --large-tick-misses --slider-tail-misses --combo",
    )
    lines += [
        "    pub n300: u32,",
        "    pub n100: u32,",
        "    pub n50: u32,",
        "    pub misses: u32,",
        "    pub large_tick_hits: u32,",
        "    pub slider_end_hits: u32,",
        "    pub combo: u32,",
        "    pub performance: &'static [(&'static str, Option<&'static str>)],",
        "}",
        "",
        "pub const EXT_ACC_REFS: &[ExtAccRef] = &[",
    ]
    for beatmap in map_paths:
        rel = beatmap.resolve().relative_to(ROOT.resolve()).as_posix()
        obj, sl, lt, mc = MAPS[beatmap.name]
        c = counts_osu(obj, sl, lt, mc)
        for cname, flag, mods in COMBOS:
            flags = ["--goods", c["o"], "--mehs", c["m"], "-X", c["miss"],
                     "--large-tick-misses", lt - c["lt_hit"],
                     "--slider-tail-misses", sl - c["se"], "--combo", c["combo"]]
            d = run_cli(beatmap, "osu", mods, flags)
            st, score, diff, perf = d["score"]["statistics"], d["score"], d["difficulty_attributes"], d["performance_attributes"]
            assert st["great"] == c["g"] and st["ok"] == c["o"] and st["meh"] == c["m"], f"{beatmap.name} {cname}: {st}"
            assert st["miss"] == c["miss"], f"{beatmap.name} {cname}: {st}"
            assert st["large_tick_miss"] == lt - c["lt_hit"], f"{beatmap.name} {cname}: {st}"
            assert st["slider_tail_hit"] == c["se"], f"{beatmap.name} {cname}: {st}"
            assert score["combo"] == c["combo"], f"{beatmap.name} {cname}: {score['combo']}"
            assert int(diff["max_combo"]) == mc, f"{beatmap.name} {cname}: {diff['max_combo']}"
            lines.append(f"    // {beatmap.name} {cname}")
            lines.append(
                f"    ExtAccRef {{ mods: {flag}, path: {json.dumps(rel)}, "
                f"n300: {c['g']}, n100: {c['o']}, n50: {c['m']}, misses: {c['miss']}, "
                f"large_tick_hits: {c['lt_hit']}, slider_end_hits: {c['se']}, combo: {c['combo']}, "
                f"performance: &{fmt_perf(perf)} }},")
    lines.append("];")
    _emit(out, lines, map_paths)


def driver_taiko(map_paths, out):
    lines = _header("taiko", "TaikoExtAccRef", "TAIKO_EXT_ACC_REFS", "taiko", "--goods -X --combo")
    lines += [
        "    pub n300: u32,",
        "    pub n100: u32,",
        "    pub misses: u32,",
        "    pub combo: u32,",
        "    pub performance: &'static [(&'static str, Option<&'static str>)],",
        "}",
        "",
        "pub const TAIKO_EXT_ACC_REFS: &[TaikoExtAccRef] = &[",
    ]
    for beatmap in map_paths:
        rel = beatmap.resolve().relative_to(ROOT.resolve()).as_posix()
        T = int(run_cli(beatmap, "taiko", "", [])["difficulty_attributes"]["max_combo"])
        c = counts_taiko(T)
        for cname, flag, mods in COMBOS:
            flags = ["--goods", c["ok"], "-X", c["miss"], "--combo", c["combo"]]
            d = run_cli(beatmap, "taiko", mods, flags)
            st, score, diff, perf = d["score"]["statistics"], d["score"], d["difficulty_attributes"], d["performance_attributes"]
            assert st["great"] == c["great"] and st["ok"] == c["ok"] and st["miss"] == c["miss"], \
                f"{beatmap.name} {cname}: {st}"
            assert score["combo"] == c["combo"], f"{beatmap.name} {cname}: {score['combo']}"
            assert int(diff["max_combo"]) == T, f"{beatmap.name} {cname}: {diff['max_combo']}"
            lines.append(f"    // {beatmap.name} {cname}")
            lines.append(
                f"    TaikoExtAccRef {{ mods: {flag}, path: {json.dumps(rel)}, "
                f"n300: {c['great']}, n100: {c['ok']}, misses: {c['miss']}, combo: {c['combo']}, "
                f"performance: &{fmt_perf(perf)} }},")
    lines.append("];")
    _emit(out, lines, map_paths)


def driver_mania(map_paths, out):
    lines = _header("mania", "ManiaExtAccRef", "MANIA_EXT_ACC_REFS", "mania",
                    "--greats --goods --oks --mehs -X")
    lines += [
        "    pub n320: u32,",
        "    pub n300: u32,",
        "    pub n200: u32,",
        "    pub n100: u32,",
        "    pub n50: u32,",
        "    pub misses: u32,",
        "    pub performance: &'static [(&'static str, Option<&'static str>)],",
        "}",
        "",
        "pub const MANIA_EXT_ACC_REFS: &[ManiaExtAccRef] = &[",
    ]
    for beatmap in map_paths:
        rel = beatmap.resolve().relative_to(ROOT.resolve()).as_posix()
        H = int(run_cli(beatmap, "mania", "", [])["score"]["statistics"]["perfect"])
        c = counts_mania(H)
        for cname, flag, mods in COMBOS:
            flags = ["--greats", c["great"], "--goods", c["good"], "--oks", c["ok"],
                     "--mehs", c["meh"], "-X", c["miss"]]
            d = run_cli(beatmap, "mania", mods, flags)
            st, perf = d["score"]["statistics"], d["performance_attributes"]
            assert st["perfect"] == c["perfect"] and st["great"] == c["great"] \
                and st["good"] == c["good"] and st["ok"] == c["ok"] and st["meh"] == c["meh"] \
                and st["miss"] == c["miss"], f"{beatmap.name} {cname}: {st}"
            lines.append(f"    // {beatmap.name} {cname}")
            lines.append(
                f"    ManiaExtAccRef {{ mods: {flag}, path: {json.dumps(rel)}, "
                f"n320: {c['perfect']}, n300: {c['great']}, n200: {c['good']}, "
                f"n100: {c['ok']}, n50: {c['meh']}, misses: {c['miss']}, "
                f"performance: &{fmt_perf(perf)} }},")
    lines.append("];")
    _emit(out, lines, map_paths)


def driver_catch(map_paths, out):
    lines = _header("catch", "CatchExtAccRef", "CATCH_EXT_ACC_REFS", "catch",
                    "--droplets --tiny-droplets -X --combo")
    lines += [
        "    pub fruits: u32,",
        "    pub droplets: u32,",
        "    pub tiny_droplets: u32,",
        "    pub tiny_droplet_misses: u32,",
        "    pub misses: u32,",
        "    pub combo: u32,",
        "    pub performance: &'static [(&'static str, Option<&'static str>)],",
        "}",
        "",
        "pub const CATCH_EXT_ACC_REFS: &[CatchExtAccRef] = &[",
    ]
    for beatmap in map_paths:
        rel = beatmap.resolve().relative_to(ROOT.resolve()).as_posix()
        fc = run_cli(beatmap, "catch", "", [])
        F = int(fc["score"]["statistics"]["great"])
        D = int(fc["score"]["statistics"]["large_tick_hit"])
        TD = int(fc["score"]["statistics"]["small_tick_hit"])
        mc = int(fc["difficulty_attributes"]["max_combo"])
        c = counts_catch(F, D, TD, mc)
        for cname, flag, mods in COMBOS:
            flags = ["--droplets", c["droplets"], "--tiny-droplets", c["tiny_droplets"],
                     "-X", c["miss"], "--combo", c["combo"]]
            d = run_cli(beatmap, "catch", mods, flags)
            st, score, diff, perf = d["score"]["statistics"], d["score"], d["difficulty_attributes"], d["performance_attributes"]
            assert st["great"] == c["fruits"] and st["large_tick_hit"] == c["droplets"] \
                and st["small_tick_hit"] == c["tiny_droplets"] and st["small_tick_miss"] == c["tiny_misses"] \
                and st["miss"] == c["miss"], f"{beatmap.name} {cname}: {st}"
            assert score["combo"] == c["combo"], f"{beatmap.name} {cname}: {score['combo']}"
            assert int(diff["max_combo"]) == mc, f"{beatmap.name} {cname}: {diff['max_combo']}"
            lines.append(f"    // {beatmap.name} {cname}")
            lines.append(
                f"    CatchExtAccRef {{ mods: {flag}, path: {json.dumps(rel)}, "
                f"fruits: {c['fruits']}, droplets: {c['droplets']}, "
                f"tiny_droplets: {c['tiny_droplets']}, tiny_droplet_misses: {c['tiny_misses']}, "
                f"misses: {c['miss']}, combo: {c['combo']}, "
                f"performance: &{fmt_perf(perf)} }},")
    lines.append("];")
    _emit(out, lines, map_paths)


def main() -> None:
    if len(sys.argv) != 4:
        raise SystemExit("usage: gen_ext_acc_refs.py <mode> <manifest> <out.rs>")
    mode, manifest, out = sys.argv[1], Path(sys.argv[2]), Path(sys.argv[3])
    out.parent.mkdir(parents=True, exist_ok=True)
    map_paths = _read_maps(manifest)
    drivers = {"osu": driver_osu, "mania": driver_mania, "catch": driver_catch, "taiko": driver_taiko}
    drivers[mode](map_paths, out)


if __name__ == "__main__":
    main()
