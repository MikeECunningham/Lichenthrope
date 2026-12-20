"""Compare the Rust escort solver with Overdone, including tie and churn rules.

Builds the old header only in a temporary test process. No game or data files
are needed. Run from the workspace with python3 overgrowth/escort_check.py.
"""
import argparse
import os
from pathlib import Path
from random import Random
import subprocess
from tempfile import TemporaryDirectory

HERE = Path(__file__).resolve().parent
CPP = r'''
#include "Online/bot_follow_assignments.h"
#include <iostream>
#include <string>

int main() {
    using namespace BotFollowAssignments;
    unsigned count;
    while (std::cin >> count) {
        std::vector<Follower> followers(count);
        for (auto& f : followers) {
            unsigned n;
            std::cin >> f.bot >> f.previous >> n;
            for (unsigned j = 0; j < n; ++j) {
                ID id;
                std::string distance;
                std::cin >> id >> distance;
                f.candidates.push_back({id, std::stod(distance)});
            }
        }
        for (auto pair : Assign(std::move(followers)))
            std::cout << pair.first << "/" << pair.second << " ";
        std::cout << "\n";
    }
}'''
RS = r'''
use std::io::{self, BufRead};
use escorts::{Follower, assign};
fn main() {
    for line in io::stdin().lock().lines() {
        let text = line.unwrap();
        let mut tokens = text.split_ascii_whitespace();
        let mut next = || tokens.next().unwrap();
        let n: u32 = next().parse().unwrap();
        let mut followers = Vec::new();
        for _ in 0..n {
            let bot = next().parse().unwrap();
            let previous = next().parse().unwrap();
            let count: usize = next().parse().unwrap();
            let candidates = (0..count).map(|_| {
                (next().parse().unwrap(), next().parse().unwrap())
            }).collect();
            followers.push(Follower { bot, previous, candidates });
        }
        assert!(tokens.next().is_none());
        for (bot, leader) in assign(followers) {
            print!("{bot}/{leader} ");
        }
        println!();
    }
}'''


def teams(random):
    none = 2**32 - 1
    bots = random.sample(range(16, 64), random.randrange(17))
    leaders = random.sample(range(16), random.randrange(1, 10)) + [none]
    case = [len(bots)]
    for bot in bots:
        candidates = random.choices(leaders, k=random.randrange(2 * len(leaders)))
        case.extend([bot, random.choice(leaders + [none, 80]), len(candidates)])
        for leader in candidates:
            d = random.choice(['NaN', '-0.0', '-inf', 'inf', -10, 0, 1, 1, 2, random.random(), 3.4e37])
            case.extend([leader, d])
    return ' '.join(map(str, case))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--root', type=Path, default=os.getenv('OVERDONE_ROOT', HERE.parents[1] / 'overgrowth-online'))
    parser.add_argument('--cases', type=int, default=20_000)
    args = parser.parse_args()
    if args.cases < 1:
        parser.error('expected a positive case count')
    random = Random(61)
    with TemporaryDirectory() as temp:
        work = Path(temp)
        (work / 'old.cpp').write_text(CPP)
        (work / 'new.rs').write_text('#[path="escorts.rs"] mod escorts;\n' + RS)
        (work / 'escorts.rs').write_bytes((HERE / 'game/src/online/escorts.rs').read_bytes())
        subprocess.run([os.getenv('CXX', 'c++'), '-O2', '-std=c++14', '-I', args.root.resolve() / 'Source',
                        'old.cpp', '-o', 'old'], cwd=work, check=True)
        subprocess.run(['rustc', '-Adead_code', '--edition=2024', '-O', 'new.rs'], cwd=work, check=True)
        for start in range(0, args.cases, 1000):
            cases = [teams(random) for _ in range(min(args.cases - start, 1000))]
            data = ('\n'.join(cases) + '\n').encode('ascii')
            old, new = [subprocess.check_output([work / exe], input=data).splitlines() for exe in ('old', 'new')]
            for i, (reference, actual, case) in enumerate(zip(old, new, cases, strict=True), start):
                if actual != reference:
                    raise SystemExit(f'escort mismatch in team {i}\n{case}\nOverdone {reference}\nRust {actual}')
    print(f'All {args.cases} escort assignments matched Overdone.')


if __name__ == '__main__':
    main()
