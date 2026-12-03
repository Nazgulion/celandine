#!/usr/bin/env python3
"""Measure operation heap peaks and fresh-process maximum RSS on Linux."""

import argparse
import csv
import hashlib
import io
import json
from pathlib import Path
import platform
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
MIB = 1024 ** 2
FIELDS = ["operation", "shape", "input_bytes", "ngram_length", "support",
          "peak_heap_bytes", "allocation_calls", "input_checksum"]


def cases(smoke):
    if smoke:
        for operation in ["input", "entropy", "extract", "counts", "probabilities", "reuse", "total_variation", "jensen_shannon"]:
            yield operation, "mixed", 4096, 4
        yield "lz76", "mixed", 4096, 1
        yield "subword", "mixed", 4096, 4
        yield "subword_profile", "mixed", 64, 65
        return
    for shape in ["constant", "uniform", "skewed", "mixed"]:
        for size in [10 * MIB, 100 * MIB]:
            for operation in ["input", "entropy", "extract"]:
                yield operation, shape, size, 4
    for shape in ["constant", "uniform"]:
        for size in [10 * MIB, 100 * MIB]:
            for operation in ["counts", "probabilities", "reuse"]:
                yield operation, shape, size, 2
    for size in [65536, MIB, 4 * MIB]:
        yield "input", "mixed", size, 8
        for operation in ["counts", "probabilities", "reuse"]:
            yield operation, "mixed", size, 8


def subword_cases():
    for shape in ["constant", "uniform", "skewed", "mixed"]:
        for size in [10 * MIB, 100 * MIB]:
            yield "input", shape, size, 1
            yield "subword", shape, size, 1
            if shape in ["constant", "uniform"]:
                yield "subword", shape, size, 2
    for size in [65536, MIB]:
        yield "input", "mixed", size, 8
        yield "subword", "mixed", size, 8
    for shape in ["constant", "mixed"]:
        for size in [64, 1024]:
            yield "input", shape, size, 1
            yield "subword_profile", shape, size, size + 1
    yield "subword_profile", "mixed", 65536, 9
    yield "subword_profile", "mixed", 100 * MIB, 2


def lz76_cases():
    for shape in ["constant", "uniform", "skewed"]:
        for size in [10 * MIB, 100 * MIB]:
            for operation in ["input", "lz76"]:
                yield operation, shape, size, 1
    for size in [4096, 16384, 65536]:
        for operation in ["input", "lz76"]:
            yield operation, "mixed", size, 1


def block_entropy_cases():
    for shape in ["constant", "uniform", "skewed", "mixed"]:
        for size in [10*MIB, 100*MIB]:
            for operation in ["input", "block_entropy"]:
                yield operation, shape, size, 1
    for shape in ["constant", "uniform"]:
        for size in [10*MIB, 100*MIB]:
            for operation in ["input", "block_entropy"]:
                yield operation, shape, size, 2
    for size in [65536, MIB]:
        for operation in ["input", "block_entropy", "block_entropy_reuse"]:
            yield operation, "mixed", size, 8
    for size, n in [(0, 1), (16, 16), (16, 2**64-1)]:
        for operation in ["input", "block_entropy"]:
            yield operation, "mixed", size, n

def conditional_order_cases():
    for shape in ["constant", "uniform", "skewed", "mixed"]:
        for size in [10*MIB, 100*MIB]:
            for operation in ["input", "conditional_order"]:
                yield operation, shape, size, 1
    for shape in ["constant", "uniform"]:
        for size in [10*MIB, 100*MIB]:
            for operation in ["input", "conditional_order"]:
                yield operation, shape, size, 2
    for size in [65536, MIB]:
        for n in [2, 8]:
            for operation in ["input", "conditional_order", "conditional_order_reuse"]:
                yield operation, "mixed", size, n
    for size, n in [(0, 1), (16, 16), (16, 2**64-1)]:
        for operation in ["input", "conditional_order"]:
            yield operation, "mixed", size, n


def block_profile_cases():
    for shape in ["constant", "uniform", "skewed", "mixed"]:
        for size in [10*MIB, 100*MIB]:
            for operation in ["input", "block_profile"]:
                yield operation, shape, size, 1
    for shape in ["constant", "uniform"]:
        for size in [10*MIB, 100*MIB]:
            for operation in ["input", "block_profile"]:
                yield operation, shape, size, 2
    for size in [65536, MIB]:
        for operation in ["input", "block_profile"]:
            yield operation, "mixed", size, 4
    for shape in ["constant", "uniform", "skewed", "mixed"]:
        for size in [16, 64]:
            for operation in ["input", "block_profile"]:
                yield operation, shape, size, size
    for operation in ["input", "block_profile_metadata", "block_profile_select"]:
        yield operation, "uniform", 100*MIB, 2**64-1
    for size, maximum in [(0, 1), (16, 0), (16, 2**64-1)]:
        for operation in ["input", "block_profile"]:
            yield operation, "mixed", size, maximum


def joint_cases():
    for shape in ["constant","uniform","skewed","mixed"]:
        for size in [16,65536,10*MIB,100*MIB]:
            for operation in ["joint_input","joint_counts","joint_entropy","joint_reuse","joint_marginals"]:
                yield operation,shape,size,1
    for operation in ["joint_input","joint_counts","joint_entropy","joint_reuse","joint_marginals"]:
        yield operation,"mixed",0,1


def mutual_cases():
    for shape in ["constant","uniform","skewed","mixed"]:
        for size in [16,65536,10*MIB,100*MIB]:
            for operation in ["mutual_input","mutual","mutual_reuse"]:
                yield operation,shape,size,1
    for operation in ["mutual_input","mutual","mutual_reuse"]:
        yield operation,"mixed",0,1


def conditional_pair_cases():
    for shape in ["constant","uniform","skewed","mixed"]:
        for size in [16,65536,10*MIB,100*MIB]:
            for operation in ["conditional_pair_input","conditional_pair","conditional_pair_reuse"]:
                yield operation,shape,size,1
    for operation in ["conditional_pair_input","conditional_pair","conditional_pair_reuse"]:
        yield operation,"mixed",0,1


def surprisal_cases():
    for shape in ["constant","uniform","skewed","mixed"]:
        for size in [16,65536,10*MIB,100*MIB]:
            for operation in ["input","surprisal","surprisal_reuse"]:
                yield operation,shape,size,1
    for operation in ["input","surprisal","surprisal_reuse"]:
        yield operation,"mixed",0,1


def kl_cases():
    for shape in ["constant","uniform","skewed","mixed"]:
        for size in [16,65536,10*MIB,100*MIB]:
            for operation in ["input","kl","kl_reuse"]:
                yield operation,shape,size,1
    for operation in ["input","kl","kl_reuse"]:
        yield operation,"mixed",0,1


def hellinger_cases():
    for shape in ["constant","uniform","skewed","mixed"]:
        for size in [16,65536,10*MIB,100*MIB]:
            for operation in ["input","hellinger","hellinger_reuse"]:
                yield operation,shape,size,1
    for operation in ["input","hellinger","hellinger_reuse"]:
        yield operation,"mixed",0,1


def pointwise_cases():
    for shape in ["constant","uniform","skewed","mixed"]:
        for size in [16,65536,10*MIB,100*MIB]:
            for operation in ["pointwise_input","pointwise","pointwise_reuse"]:
                yield operation,shape,size,1
    for operation in ["pointwise_input","pointwise","pointwise_reuse"]:
        yield operation,"mixed",0,1


def lz76_normalized_cases():
    for shape in ["constant", "uniform", "skewed", "mixed"]:
        for size in [0, 16, 65536, 10*MIB, 100*MIB]:
            if shape == "mixed" and size > 65536: continue
            for operation in ["input", "lz76_density", "lz76_asymptotic", "lz76_summary", "lz76_normalized_reuse"]:
                yield operation, shape, size, 1


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--smoke", action="store_true", help="small instrument/workflow check")
    parser.add_argument("--total-variation", action="store_true",
                        help="measure only TV and input controls at 10/100 MiB")
    parser.add_argument("--jensen-shannon", action="store_true",
                        help="measure only JS and input controls at 10/100 MiB")
    parser.add_argument("--kl", action="store_true", help="KL divergence in both directions, byte and reuse forms")
    parser.add_argument("--hellinger", action="store_true", help="Hellinger distance in both argument orders, byte and reuse forms")
    parser.add_argument("--pointwise", action="store_true", help="pointwise mutual information of the first aligned pair and joint-law reuse")
    parser.add_argument("--surprisal", action="store_true", help="self-information and empirical surprisal of all 256 bytes")
    parser.add_argument("--conditional-pair", action="store_true", help="aligned conditional entropy and joint-law reuse")
    parser.add_argument("--mutual", action="store_true", help="mutual information and joint-law reuse")
    parser.add_argument("--joint", action="store_true", help="paired joint counts, entropy and marginals")
    parser.add_argument("--block-profile", action="store_true", help="bounded block-entropy profiles and lazy access")
    parser.add_argument("--conditional-order", action="store_true", help="conditional entropy by order and reuse")
    parser.add_argument("--block-entropy", action="store_true", help="overlapping block entropy and reuse")
    parser.add_argument("--statistical-complexity", action="store_true", help="normalized JS complexity with K=256")
    parser.add_argument("--blocks", action="store_true", help="fixed blocks at four byte widths")
    parser.add_argument("--windows", action="store_true", help="window extraction at four byte strides")
    parser.add_argument("--ncd", action="store_true", help="NCD paired input and concatenation memory")
    parser.add_argument("--compression", action="store_true", help="zlib heap/RSS at small and 10/100 MiB sizes")
    parser.add_argument("--lz76-normalized", action="store_true", help="explicit LZ76 scales, summaries and reuse")
    parser.add_argument("--lz76", action="store_true", help="LZ76 scalar memory with bounded diverse inputs")
    parser.add_argument("--subword", action="store_true", help="subword scalar and bounded profile memory")
    parser.add_argument("--repetitions", type=int, default=3)
    args = parser.parse_args()
    if args.repetitions < 1:
        parser.error("repetitions must be positive")
    if sum([args.smoke, args.total_variation, args.jensen_shannon, args.subword, args.lz76, args.compression, args.ncd, args.windows, args.blocks, args.statistical_complexity, args.block_entropy, args.conditional_order, args.block_profile, args.joint, args.mutual, args.lz76_normalized, args.conditional_pair, args.surprisal, args.kl, args.hellinger, args.pointwise]) > 1:
        parser.error("choose one of --smoke, --total-variation, --jensen-shannon, --subword, --lz76, --compression, --ncd, --windows, --blocks, --statistical-complexity, --block-entropy, --conditional-order, --block-profile, --joint, --mutual, --lz76-normalized, --conditional-pair, --surprisal, --kl, --hellinger, or --pointwise")
    if platform.system() != "Linux":
        parser.error("process RSS units and evidence currently target Linux")
    build_command = ["cargo", "bench", "--locked", "--bench", "peak_memory",
                     "--no-run", "--message-format=json"]
    if args.compression or args.ncd:
        build_command += ["--features", "compression-deflate"]
    build = subprocess.check_output(build_command, cwd=ROOT, text=True)
    messages = [json.loads(line) for line in build.splitlines()]
    binary, = [message["executable"] for message in messages
               if message.get("reason") == "compiler-artifact" and message.get("executable")]
    subprocess.run([binary, "--self-check"], check=True)
    parent = ROOT / "target" / "measurements"
    parent.mkdir(parents=True, exist_ok=True)
    output = Path(tempfile.mkdtemp(prefix="peak-memory-", dir=parent))
    metadata = {
        "host": platform.platform(), "repetitions": args.repetitions, "smoke": args.smoke,
        "pointwise": args.pointwise, "hellinger": args.hellinger, "kl": args.kl, "surprisal": args.surprisal, "conditional_pair": args.conditional_pair, "mutual": args.mutual, "joint": args.joint, "block_profile": args.block_profile, "conditional_order": args.conditional_order, "block_entropy": args.block_entropy, "statistical_complexity": args.statistical_complexity, "blocks": args.blocks, "windows": args.windows, "ncd": args.ncd, "compression": args.compression, "build_command": build_command,
        "lz76_normalized": args.lz76_normalized, "lz76": args.lz76, "subword": args.subword, "total_variation": args.total_variation, "jensen_shannon": args.jensen_shannon,
        "rustc": subprocess.check_output(["rustc", "-Vv"], text=True),
        "time": subprocess.check_output(["/usr/bin/time", "--version"], text=True),
        "cpu": subprocess.check_output(["lscpu"], text=True),
        "page_bytes": int(subprocess.check_output(["getconf", "PAGESIZE"], text=True)),
        "commit": subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip(),
        "source_sha256": {str(path.relative_to(ROOT)): hashlib.sha256(path.read_bytes()).hexdigest()
                          for path in sorted((ROOT / "src").rglob("*.rs"))
                          + [ROOT / "benches/peak_memory.rs", ROOT / "benches/support/joint_input.rs", ROOT / "benches/support/peak_allocator.rs",
                             ROOT / "Cargo.toml", ROOT / "Cargo.lock", Path(__file__).resolve()]},
        "commands": [],
    }
    print(f"Results: {output}", flush=True)
    with (output / "memory.csv").open("w", newline="") as stream:
        writer = csv.DictWriter(stream, fieldnames=FIELDS + ["repetition", "max_rss_kib"])
        writer.writeheader()
        comparison = "jensen_shannon" if args.jensen_shannon else "total_variation"
        workloads = ((operation, shape, size, 1)
                     for shape in ["constant", "uniform", "skewed", "mixed"]
                     for size in [10 * MIB, 100 * MIB]
                     for operation in ["input", comparison]) if (args.total_variation or args.jensen_shannon) else cases(args.smoke)
        if args.compression:
            workloads = ((operation, shape, size, 1)
                         for shape in ["constant", "uniform", "skewed", "mixed"]
                         for size in [16, 65536, 10*MIB, 100*MIB]
                         for operation in ["input", "compression"])
        if args.statistical_complexity:
            workloads = ((operation, shape, size, 1)
                         for shape in ["constant", "uniform", "skewed", "mixed"]
                         for size in [16, 65536, 10*MIB, 100*MIB]
                         for operation in ["input", "statistical_complexity"])
        if args.lz76_normalized:
            workloads = lz76_normalized_cases()
        if args.kl:
            workloads = kl_cases()
        if args.hellinger:
            workloads = hellinger_cases()
        if args.pointwise:
            workloads = pointwise_cases()
        if args.surprisal:
            workloads = surprisal_cases()
        if args.conditional_pair:
            workloads = conditional_pair_cases()
        if args.mutual:
            workloads = mutual_cases()
        if args.joint:
            workloads = joint_cases()
        if args.block_profile:
            workloads = block_profile_cases()
        if args.conditional_order:
            workloads = conditional_order_cases()
        if args.block_entropy:
            workloads = block_entropy_cases()
        if args.blocks:
            workloads = ((operation, "uniform", size, width)
                         for size in [16, 65536, 10*MIB, 100*MIB]
                         for width in [1, 3, 8, 64]
                         for operation in ["input", "blocks"])
        if args.windows:
            workloads = ((operation, "uniform", size, step)
                         for size in [16, 65536, 10*MIB, 100*MIB]
                         for step in [1, 4, 8, 16]
                         for operation in ["input", "windows"])
        if args.ncd:
            workloads = ((operation, shape, size, 1)
                         for shape in ["constant", "uniform", "skewed", "mixed"]
                         for size in [16, 65536, 10*MIB, 100*MIB]
                         for operation in ["ncd_input", "ncd"])
        if args.lz76:
            workloads = lz76_cases()
        if args.subword:
            workloads = subword_cases()
        for operation, shape, size, n in workloads:
            print(f"Measuring {operation} {shape} {size} B n={n}", flush=True)
            for repetition in range(1, args.repetitions + 1):
                rss = output / "rss.txt"
                command = ["/usr/bin/time", "-f", "%M", "-o", str(rss), binary,
                           operation, shape, str(size), str(n)]
                metadata["commands"].append(command)
                result = subprocess.run(command, text=True, capture_output=True, check=True)
                values, = list(csv.reader(io.StringIO(result.stdout)))
                assert len(values) == len(FIELDS)
                row = dict(zip(FIELDS, values))
                no_heap = (operation in ["pointwise_input", "pointwise_reuse", "hellinger", "hellinger_reuse", "kl", "kl_reuse", "surprisal", "surprisal_reuse", "conditional_pair_input", "conditional_pair_reuse", "lz76_density", "lz76_asymptotic", "lz76_summary", "lz76_normalized_reuse", "mutual_input", "mutual_reuse", "joint_input", "joint_reuse", "joint_marginals", "block_profile_metadata", "conditional_order_reuse", "block_entropy_reuse", "statistical_complexity", "blocks", "windows", "ncd_input", "input", "entropy", "extract", "reuse", "total_variation", "jensen_shannon", "lz76"]
                           or (operation in ["block_entropy", "conditional_order"] and (n == 1 or n >= size))
                           or (operation in ["joint_counts", "joint_entropy", "mutual", "conditional_pair", "pointwise"] and size == 0)
                           or (operation == "block_profile_select" and (n <= 1 or n >= size or size <= 2))
                           or (operation == "block_profile" and (n <= 1 or size <= 2))
                           or (operation == "subword" and (n <= 1 or n >= size))
                           or (operation == "subword_profile" and (n <= 2 or size <= 2)))
                if no_heap:
                    assert int(row["peak_heap_bytes"]) == int(row["allocation_calls"]) == 0
                else:
                    assert (operation in ["block_entropy", "conditional_order", "joint_entropy", "mutual", "conditional_pair", "pointwise"] or int(row["support"]) > 0) and int(row["peak_heap_bytes"]) > 0
                row.update(repetition=repetition, max_rss_kib=int(rss.read_text().strip()))
                writer.writerow(row)
                stream.flush()
    (output / "manifest.json").write_text(json.dumps(metadata, indent=2) + "\n")
    print(f"Retained memory measurements in {output / 'memory.csv'}", flush=True)


if __name__ == "__main__":
    main()
