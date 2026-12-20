"""Compare ordered editor cut faces with Overdone's original math dependency.

Only this differential test builds the C oracle from an Overdone checkout.
Run with OVERDONE_SOURCE set if the checkout is not next to Lichenthrope.
"""
import itertools
import os
from pathlib import Path
import random
import subprocess
import tempfile

from geometry import HERE, SOURCE

REFERENCE = r"""
#include <cstdio>
#include <cstdlib>
#include <vector>
#include "Math/triangle.h"
int main() {
    int n;
    while (std::scanf("%d",&n)==1) {
        std::vector<double> xy(2*n), index(n);
        for (int i=0; i<n; ++i) {
            float x, y;
            if (std::scanf("%f%f",&x,&y)!=2) return 2;
            xy[2*i]=x;
            xy[2*i+1]=y;
            index[i]=i;
        }
        triangulateio input={}, result={};
        input.numberofpoints=n;
        input.pointlist=xy.data();
        input.numberofpointattributes=1;
        input.pointattributelist=index.data();
        triangulate("zQ",&input,&result,nullptr);
        for (int i=0; i<result.numberoftriangles*3; ++i)
            std::printf("%d ",int(result.pointattributelist[result.trianglelist[i]]));
        std::puts("");
        std::free(result.pointattributelist);
        std::free(result.pointmarkerlist);
        std::free(result.pointlist);
        std::free(result.trianglelist);
    }
}
"""

RUNNER = r"""
#[path = "triangulation.rs"]
mod triangulation;
fn main() {
    for row in std::io::stdin().lines() {
        let row = row.unwrap();
        let mut words = row.split_whitespace();
        let n = words.next().unwrap().parse::<usize>().unwrap();
        let p: Vec<[f32;2]> = (0..n).map(|_|
            std::array::from_fn(|_| words.next().unwrap().parse().unwrap())).collect();
        for [a,b,c] in triangulation::faces(&p) {
            print!("{a} {b} {c} ");
        }
        println!();
    }
}
"""


def cases():
    rng = random.Random(491)
    yield from itertools.permutations([(0., -0.), (1., 0.), (1., 1.), (0., 1.)])
    ring = [(x, y) for x in range(-65, 66) for y in range(-65, 66) if x*x + y*y == 65**2]
    for _ in range(24):
        yield rng.sample(ring, len(ring))
    for n in range(3, 51):
        for _ in range(40):
            yield [(rng.randrange(-10000, 10000), rng.randrange(-10000, 10000)) for _ in range(n)]
            yield [(rng.randrange(6), rng.randrange(6)) for _ in range(n)]
            yield [(rng.randrange(-100, 100), 0) for _ in range(n)]
            yield [(rng.random(), rng.random()) for _ in range(n)]
            yield [tuple((rng.random()-.5)*2**rng.randrange(-125, 125) for _ in range(2)) for _ in range(n)]
            yield [(i, i*(1 + rng.randrange(-2, 3) * 2**-23)) for i in range(n)]
    for side in (8, 16, 32, 64):
        grid = list(itertools.product(range(side), repeat=2))
        rng.shuffle(grid)
        yield grid


def main(work):
    (work / "reference.cpp").write_text(REFERENCE)
    (work / "runner.rs").write_text(RUNNER)
    (work / "triangulation.rs").symlink_to(HERE.parent / "src/graphics/csg/triangulation.rs")
    for cmd in (
        [os.getenv("CC", "cc"), "-O3", "-DNDEBUG", "-ffp-contract=off", "-c",
         SOURCE / "Math/triangle.c", "-o", "reference.o"],
        [os.getenv("CXX", "c++"), "-O2", "-I", SOURCE, "reference.cpp", "reference.o", "-o", "ref"],
        ["rustc", "--edition", "2024", "-O", "-Cdebug-assertions=yes", "runner.rs", "-o", "rust"],
    ):
        subprocess.run(cmd, cwd=work, check=True)
    rows = [" ".join([str(len(p)), *(str(x) for v in p for x in v)]) for p in cases() if len(set(p)) >= 3]
    data = ("\n".join(rows) + "\n").encode()
    a, b = (subprocess.check_output([work / name], input=data, timeout=100).splitlines()
            for name in ("ref", "rust"))
    for i, (row, expected, actual) in enumerate(zip(rows, a, b, strict=True)):
        if expected != actual:
            raise AssertionError(f"case {i}: {row}\nreference {expected}\nRust {actual}")
    print(f"{len(rows):,} editor cuts, {sum(len(row.split()) for row in a)//3:,} ordered faces match")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as folder:
        main(Path(folder))
