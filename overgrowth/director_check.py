"""Compare Rust planning with Overdone's stock decisions on identical inputs."""
import os
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

HERE = Path(__file__).resolve().parent
ROOT = Path(os.environ.get("OVERDONE_SOURCE", HERE.parents[1] / "overgrowth-online")).resolve()


if __name__ == "__main__":
    with TemporaryDirectory() as tmp:
        driver, trace = Path(tmp, "original"), Path(tmp, "decisions")
        subprocess.run([os.environ.get("CXX", "c++"), "-std=c++17", "-O3", "-ffp-contract=off",
                        "-I", ROOT / "Source", HERE / "tests/director_trace.cpp",
                        "-o", driver], check=True)
        with trace.open("wb") as out:
            subprocess.run([driver], stdout=out, check=True)
        case = "director::comparison::overdone_trace"
        result = subprocess.run(["cargo", "test", "--offline", "--locked", "-p", "lichenthrope-game",
                                 "--lib", case, "--", "--exact", "--ignored"], cwd=HERE,
                                env=dict(os.environ, LICH_DIRECTOR_TRACE=str(trace)),
                                text=True, stdout=subprocess.PIPE)
        print(result.stdout)
        result.check_returncode()
        assert "1 passed" in result.stdout, "director comparison did not run"
        print("32,768 enemy plans and 4,096 full Survival formations match")
