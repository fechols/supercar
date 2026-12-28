"""Optional source artwork regeneration. Normal game builds only use cooked assets."""

import json
import shutil
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from landmarks import scenery

out = Path("art/sources")
out.mkdir(parents=True, exist_ok=True)
models = [
    "canary yellow small lightweight convertible two-seater roadster with open top black cockpit and oval headlamps",
    "bright blue two door turbo sports coupe, retractable headlights, rear wing, white five spoke wheels",
    "pearl white angular rally-inspired all wheel drive fastback, hood vent and wide arches, gold rims",
    "deep purple broad American muscular V8 sports car coupe twin silver racing stripes long hood black air scoops",
    "silver compact rear engined curvaceous sportscar, low rounded roof, big round lights, black duck tail spoiler",
    "teal green Japanese grand touring coupe with glazed bubble canopy, exposed lights, tall wing",
    "bright scarlet red exotic ultra low mid engine V12 wedge supercar with black side intake vents, retractable headlights and deep dish silver rims, wide black louvered engine cover, four circular red taillights",
    "orange mid-engine exotic racing supercar wide black wing very wide stance, side scoops and low aerodynamic shape, black rims",
    "ordinary beige four door 1980s family sedan",
    "red 1980s pickup truck with open empty flat bed",
    "black and white American highway patrol sedan, red and blue lightbar on roof, star badge door",
    "cream 1980s camper van with brown stripes",
    "tall red and white striped lighthouse on small base with black lantern gallery",
    "large palm tree with curved textured brown trunk, canopy of bright green fronds",
    "tall evergreen pine tree, irregular layered dense dark green conical branches",
    "red sandstone desert mesa rock spire, multiple stratified orange layers",
    "small roadside gas station store with broad turquoise canopy, two red fuel pumps, 1950s American style",
    "tall industrial port container crane in safety orange paint",
    "white domed astronomical observatory on concrete base",
    "wood cabin lodge, steep red pitched roof, stone chimney, dark timber siding",
] + [name for _, name in scenery]


def generate(i):
    name = f"m{i:02}"
    car = i < 12
    prompt = (
        (
            "One original fictional 1994 "
            + models[i]
            + ", full vehicle, low three-quarter front view showing both the long side and nose, perfectly round black tires, dark tinted glass, no brand or logos, "
            if car
            else "Single " + models[i] + ", three quarter view, "
        )
        + "isolated centered object on plain white background. Crisp professional low polygon 3D game model, realistic proportions, hand painted detailed texture, saturated colors, mid 1990s. No floor, no cast shadow, no text or labels, no extra objects."
    )

    if i >= 20:
        prompt = prompt.replace(
            "saturated colors",
            "muted natural palette, lightly weathered and grimy, grounded American driving simulator",
        )

    def run(args):
        # Reuse the request ID on interrupted downloads, but give a known
        # server-side failure a new ID so Ludo can actually retry the job.
        path = out / (name + ".log")
        if path.exists():
            kind = "createImage" if args[0] == "image" else "create3DModel"
            for line in path.read_text(encoding="utf8", errors="ignore").splitlines():
                try:
                    event = json.loads(line)
                except ValueError:
                    continue
                if event.get("task_type") == kind and event.get("status") == "failed":
                    args[-1] = (
                        args[-1].split("-retry-")[0] + "-retry-" + event["job_id"][:8]
                    )
        with path.open("a", encoding="utf8") as log:
            subprocess.run(
                [
                    shutil.which("ludo.cmd") or "ludo",
                    *args,
                    "--timeout",
                    "5400",
                    "--name",
                    name,
                    "--out",
                    str(out),
                    "--quiet",
                    "--json",
                    "--yes",
                ],
                stdout=log,
                stderr=log,
                check=True,
            )

    if any(out.glob(name + "*.glb")):
        return
    print("start", name, flush=True)
    if not (out / (name + ".png")).exists():
        run(
            [
                "image",
                "create",
                "--image-type",
                "3d",
                "--prompt",
                prompt,
                "--image-format",
                "png",
                "--request-id",
                "supercar-v1-ref-" + name,
            ]
        )
    ref = out / (name + ".png")
    print("model", ref, flush=True)
    run(
        [
            "model",
            "create",
            "--image",
            str(ref),
            "--model",
            "low-poly",
            "--texture-type",
            "simple",
            "--target-num-faces",
            "2900" if i < 8 else "1400" if car else "1100",
            "--texture-size",
            "1024",
            "--request-id",
            "supercar-v1-model-" + name,
        ]
    )
    print("done", name, flush=True)


def job(i):
    try:
        generate(i)
    except (OSError, subprocess.SubprocessError) as err:
        print("check", i, str(err)[:100], flush=True)
        return i


with ThreadPoolExecutor(max_workers=6) as pool:
    results = list(
        pool.map(
            job,
            map(int, sys.argv[1:]) if len(sys.argv) > 1 else range(len(models)),
        )
    )

missing = [i for i in results if i is not None]
if missing:
    sys.exit(
        f"Missing models {missing}. Inspect art/sources/mNN.log and rerun those indices."
    )
