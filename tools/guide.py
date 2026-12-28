"""Compose the glovebox booklet with original cartridge screenshots.

Run from the repository root after build.ps1 and tools/bench.ps1.
Uses ReportLab and the fonts in art/fonts.
"""

import argparse
import subprocess
import sys
import tempfile
from pathlib import Path

from reportlab.lib.colors import HexColor
from reportlab.pdfbase import pdfmetrics
from reportlab.pdfbase.ttfonts import TTFont
from reportlab.pdfgen import canvas

from typefaces import BOLD, DISPLAY, MONO, TEXT

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--zeus", type=Path, default=Path("../zeus2/target/release"))
args = parser.parse_args()
for face, path in (("Heading", DISPLAY), ("Data", MONO), ("Text", TEXT), ("Bold", BOLD)):
    pdfmetrics.registerFont(TTFont(face, str(path)))


def screenshot(name, frames):
    path = Path(f"target/print-{name}.png")
    with tempfile.TemporaryDirectory(dir="target") as profile:
        subprocess.run(
            [
                args.zeus / "zeus2.exe",
                f"target/{name}.zcart",
                "--headless",
                "--frames",
                str(frames),
                "--fixed-step",
                "16.666667",
                "--data",
                profile,
                "--screenshot",
                str(path),
            ],
            check=True,
            stdout=subprocess.DEVNULL,
        )
    return str(path)


coast = screenshot("coast", 563)
grid = screenshot("grid", 215)
dash = screenshot("dash", 664)
night = screenshot("night", 532)

# Page coordinates start at the top left.
W, H = 432, 612
pdf = canvas.Canvas(
    "Supercar-guide.pdf", pagesize=(W, H), pageCompression=1, invariant=1, initialFontName="Text"
)
pdf.setTitle("Supercar   /   1995 Road Test Annual")
pdf.setAuthor("Fredric Echols")
pdf.setSubject("Supercar driver's guide | CC BY 4.0 | https://github.com/fechols/supercar")
ink, panel, mist = "#111A20", "#27373D", "#BCC8C6"
cream, gold, red, blue = "#FFF7E5", "#F6BD45", "#D43E28", "#96CCCF"


def rect(x, y, w, h, color):
    pdf.setFillColor(HexColor(color))
    pdf.rect(x, H - y - h, w, h, stroke=0, fill=1)


def text(x, y, s, size=10, color=cream, font="Text", right=False):
    pdf.setFont(font, size)
    pdf.setFillColor(HexColor(color))
    width = pdfmetrics.stringWidth(s, font, size)
    assert 0 <= (x - width if right else x) and (x if right else x + width) <= W, s
    (pdf.drawRightString if right else pdf.drawString)(x, H - y, s)


def lines(x, y, words, w, size=10, leading=14, color=cream):
    s = ""
    for word in words.split():
        if pdfmetrics.stringWidth((s + " " + word).strip(), "Text", size) > w:
            text(x, y, s, size, color)
            s, y = "", y + leading
        s = (s + " " + word).strip()
    text(x, y, s, size, color)
    return y


def image(file, x, y, width):
    h = width * 9 / 16
    pdf.drawImage(file, x, H - y - h, width, h, mask="auto")


def page(n, section, heading=""):
    pdf.bookmarkPage(str(n))
    pdf.addOutlineEntry(section, str(n))
    rect(0, 0, W, H, ink)
    rect(0, 0, W, 5, red)
    text(25, 28, "SC   /   95     +     ZEUS 2", 10, gold, "Data")
    text(407, 28, section.upper(), 10, cream, "Data", True)
    rect(25, 577, 382, 1, panel)
    text(25, 596, "SUPERCAR     /     ROAD TEST ANNUAL", 9, mist, "Data")
    text(407, 596, f"{n:02}  /  07", 9, gold, "Data", True)
    if n == 7:
        text(25, 571, "Fredric Echols  /  CC BY 4.0  /  github.com/fechols/supercar", 8, mist, "Data")
        pdf.linkURL("https://creativecommons.org/licenses/by/4.0/", (95, 37, 143, 50))
    if heading:
        text(24, 76, heading.upper(), 36, cream, "Heading")


page(1, "Driver's guide")
pdf.saveState()
pdf.translate(22, H - 117)
pdf.transform(1, 0, 0.23, 0.91, 0, 0)
size = 375 / pdfmetrics.stringWidth("SUPERCAR", "Heading", 1)
pdf.setFont("Heading", size)
pdf.setFillColor(HexColor(cream))
pdf.drawString(0, 0, "SUPERCAR")
pdf.restoreState()
rect(0, 133, W, 26, red)
text(25, 150, "AMERICAN WEST     /     1995 SPECIAL EDITION", 11, cream, "Data")
image(coast, 0, 159, W)
text(24, 444, "YOUR FIRST ROAD TEST", 26, gold, "Heading")
lines(
    25,
    468,
    "Press A or Enter on Drive to take the Vellaro V12 down Pacific Reach. Hold the right trigger or Up through the countdown. Ease off when the coast road starts to climb.",
    380,
    11,
    15,
)
rect(25, 516, 3, 42, red)
lines(
    37,
    529,
    "For two drivers, pick Head to Head or Single Race, set Players to Split screen and choose the second car. Player one takes the upper half.",
    361,
    10,
    14,
    blue,
)
pdf.showPage()

page(2, "Controls", "Behind the wheel")
text(
    25,
    101,
    "Options > Super Retro runs races at 360p with FXAA. Menus and HUD stay at 720p.",
    10,
    mist,
)
controls = [
    ("ACTION", "CONTROLLER", "KEYBOARD 1", "KEYBOARD 2"),
    ("Select / back", "A / B", "Enter / Backspace", "Num Enter / 0"),
    ("Steer", "Left stick", "Left / Right", "J / L"),
    ("Gas / brake", "RT / LT", "Up / Down", "I / K"),
    ("Shift down / up", "LB / RB", "Z / A", "N / M"),
    ("Handbrake", "X", "Space", "U"),
    ("Change view", "Y", "C", "O"),
    ("Look back", "Right stick down", "V", "T"),
    ("Horn", "Click right stick", "H", "Y"),
    ("Reset car", "Click left stick", "R", "G"),
    ("Pause", "Tap Start", "P", "P"),
]
for i, row in enumerate(controls):
    y = 119 + i * 23
    if i % 2 == 0:
        rect(24, y, 384, 23, gold if not i else panel)
    for x, col in zip((30, 125, 225, 331), row):
        text(
            x,
            y + 15,
            col,
            9 if i else 9.5,
            ink if not i else cream,
            "Data" if not i else "Text" if x != 30 else "Bold",
        )
image(dash, 25, 392, 183)
image(grid, 224, 392, 183)
text(25, 517, "COCKPIT", 11, gold, "Data")
text(224, 517, "SPLIT SCREEN", 11, gold, "Data")
lines(
    25,
    534,
    "Cycle chase, cockpit and high views. Watch the gear indicator and shift light. Solo drivers get a working mirror.",
    177,
    9,
    12,
)
lines(
    224,
    534,
    "Both drivers can pick their own view. In automatic, release the brake at rest and tap it again for reverse.",
    183,
    9,
    12,
)
pdf.showPage()

page(3, "Showroom", "Eight sets of keys")
lines(
    25,
    102,
    "Press X to hear the road tests. Use Left or Right to browse and Up or Down to compare cars. Rotate with the shoulder buttons. A picks a car and B keeps your original choice.",
    376,
    10,
    14,
    mist,
)
cars = [
    ("SPORT", "Kestrel RS", "1.8 L I4", "RWD", 171, 935, 139),
    ("SPORT", "Manta T4", "2.0 L turbo", "RWD", 235, 1260, 153),
    ("SPORT", "Sora GT", "2.3 L turbo", "AWD", 271, 1420, 156),
    ("GT", "Barron 440", "7.2 L V8", "RWD", 375, 1650, 171),
    ("GT", "Meridian Six", "3.6 L flat six", "RWD", 324, 1310, 177),
    ("GT", "Tempest TT", "3.0 L twin turbo", "RWD", 395, 1550, 181),
    ("EXOTIC", "Vellaro V12", "5.4 L V12", "RWD", 511, 1490, 204),
    ("EXOTIC", "Stratosfera X8", "4.0 L twin turbo", "AWD", 552, 1580, 211),
]
for i, row in enumerate(
    [("CLASS", "MODEL", "ENGINE", "DRIVE", "HP", "KG", "MPH")] + cars
):
    y = 151 + 24 * i
    if not i or i % 2 == 0:
        rect(24, y, 384, 24, gold if not i else panel)
    for j, (x, value) in enumerate(zip((30, 78, 168, 252, 317, 360, 400), row)):
        text(
            x,
            y + 16,
            str(value),
            9,
            ink if not i else blue if j == 0 else cream,
            "Data" if not i or j == 0 or j >= 3 else "Bold" if j == 1 else "Text",
            j >= 4,
        )
text(25, 397, "TIME TRIAL", 17, gold, "Heading")
lines(
    25,
    416,
    "Your best run leaves a ghost for the same course and lap count. Breakwater has a long straight for testing acceleration. Brake continuously through 60 mph to rest to log a stopping distance.",
    380,
)
text(25, 482, "THE REPLAY ROOM", 17, gold, "Heading")
lines(
    25,
    501,
    "Pick Replay during a pause or after finishing. A plays, pauses or restarts at the end. Seek with Left or Right. LB slows playback and RB restores full speed. Y changes cameras. Up or Down switches drivers in split recordings. X saves up to the last 30 seconds and asks before replacing a clip.",
    379,
)
text(25, 565, "HIGHLIGHTS KEEPS THE THREE MOST RECENT CLIPS.", 10, blue, "Data")
pdf.showPage()

page(4, "Championship", "Get on the cover")
lines(
    25,
    101,
    "Select Championship, pick a course and choose an eligible car. Complete all six assignments in any order to put your last winning car on the cover.",
    377,
    10,
    14,
    mist,
)
assignments = [
    ("Pacific Reach", "Sport", "Beat your rival through traffic on the coast road."),
    (
        "Breakwater Raceway",
        "Sport",
        "Cross the quarter mile, then brake through 60 mph to a stop. Finish the lap.",
    ),
    ("Copper Canyon", "Grand Touring", "Win the duel without receiving a ticket."),
    (
        "Furnace Creek",
        "Grand Touring",
        "Start eighth and make the podium in three laps.",
    ),
    (
        "Timberline Pass",
        "Exotic",
        "Finish two of the three sectors in under 115 seconds each.",
    ),
    ("Summit Park", "Exotic", "Win the three-lap mountain race."),
]
for i, (name, group, objective) in enumerate(assignments):
    y = 156 + 43 * i
    text(25, y, f"0{i + 1}", 18, gold, "Heading")
    text(58, y - 3, name, 12, cream, "Bold")
    text(406, y - 3, group.upper(), 10, blue, "Data", True)
    text(58, y + 11, objective, 9, mist)
    rect(58, y + 21, 348, 0.6, panel)
text(25, 428, "RADAR", 15, gold, "Heading")
lines(
    25,
    445,
    "In road duels, watch for the 85 mph radar alert. Brake below 67 mph in the first three seconds of a pursuit to get a warning. Two tickets end your run.",
    381,
    10,
    13,
)
image(night, 25, 479, 150)
text(191, 505, "MIDNIGHT OBSERVATORY", 16, gold, "Heading")
lines(
    191,
    524,
    "Check Annual for your progress. After all six wins, leave Championship and choose the new night road under Course.",
    215,
    9.5,
    13,
)
pdf.showPage()
# These are the same photographs used for course selection. Recreate
# missing plates on a regular checkout without touching the finished cart.
plates = [Path(f"target/press/plate{i}.png") for i in range(7)]
if not all(f.exists() for f in plates):
    subprocess.run([sys.executable, "tools/photos.py", "--zeus", str(args.zeus)], check=True)
names = Path("art/stretches.txt").read_text().splitlines()
routes = [
    (
        "Pacific Reach",
        "7.7 MI",
        "Morning haze",
        "Watch the cannery and pier go by. The bridge deck narrows the view into a long bend.",
    ),
    (
        "Breakwater Raceway",
        "2.3 MI",
        "Marine layer",
        "Use the tower as your sightline on the straight. Leave room to brake before the freight apron.",
    ),
    (
        "Copper Canyon",
        "8.2 MI",
        "Dry heat",
        "Stay on the pavement past the mine. A wheel in the dust costs grip as the road crests.",
    ),
    (
        "Furnace Creek",
        "2.0 MI",
        "Dusk",
        "Look through the gap between sandstone towers. Settle the car before the road bends out of view.",
    ),
    (
        "Timberline Pass",
        "6.5 MI",
        "High overcast",
        "Log stacks mark the first climb. Headlights come on as you approach each tunnel.",
    ),
    (
        "Summit Park",
        "2.3 MI",
        "Clear",
        "The chairlift towers trace the outside of the bend. Hold a clean line back to the stands.",
    ),
    (
        "Midnight Observatory",
        "7.0 MI",
        "Moonlight",
        "Look past the headlight beam. The line of amber lamps helps you read the switchbacks.",
    ),
]
for number, title, group in [
    (5, "The open roads", [0, 2, 4, 6]),
    (6, "The circuits", [1, 3, 5]),
]:
    page(number, title, title)
    text(
        25,
        100,
        "ROUTE INDEX    /    DISTANCES IN MILES"
        if number == 5
        else "ROUTE INDEX    /    DISTANCE PER LAP",
        10,
        mist,
        "Data",
    )
    for j, i in enumerate(group):
        y = 118 + j * 113
        name, distance, weather, note = routes[i]
        image(str(plates[i]), 25, y, 160)
        text(197, y + 12, name.upper(), 15, cream, "Heading")
        text(197, y + 29, distance + "   /   " + weather.upper(), 9.6, gold, "Data")
        lines(197, y + 46, note, 203, 9.2, 11.8, mist)
        text(
            25,
            y + 103,
            "   /   ".join(names[3 * i : 3 * i + 3]).upper(),
            9,
            blue,
            "Data",
        )
        rect(25, y + 109, 382, 0.8, panel)
    if number == 6:
        rect(25, 472, 4, 75, red)
        text(41, 485, "READ THE COURSE", 16, gold, "Heading")
        lines(
            41,
            503,
            "Highlight Course to see the route and its elevation profile. The names under the photograph follow the driving order. Look for each name beside the timer as you enter the next stretch.",
            354,
            10,
            13,
            cream,
        )
    pdf.showPage()
page(7, "Driver settings", "Make it yours")
text(25, 103, "OPTIONS   /   ACCESSIBILITY", 11, blue, "Data")
sections = [
    (
        "Visibility",
        "Pick Standard, Large or Extra large text. High contrast darkens the instrument panels. Cockpit HUD adds large speed, gear and shift indicators. Metric changes the readouts while the original gauges and US road signs keep their markings.",
    ),
    (
        "Motion and flashing lights",
        "Reduce motion steadies the chase camera and stops automatic showroom rotation. Choose Steady patrol lights to keep the police roof lights from flashing.",
    ),
    (
        "Sound and captions",
        "Read the full road tests with Showroom captions. In Audio mixer, adjust your engine, traffic and rivals, driving effects, sirens, music and commentary separately.",
    ),
    (
        "Driving controls",
        "Press X to switch drivers. Choose an action and use Left or Right to pick Controller or Keyboard. Press A, then the new button or key. Start or Backspace cancels. Set sensitivity and dead zone for each stick. Auto acceleration holds the gas until you brake or use the handbrake.",
    ),
    (
        "Getting back on the road",
        "Both drivers can use the shared menus. If a pad disconnects, reconnect it or choose Continue and confirm keyboard control. Watch the countdown before driving. Restart and Quit open with Cancel selected.",
    ),
    (
        "Your profile",
        "After a failed save, retry now or use Select in a menu later. If the game cannot read an existing profile, guest mode protects that file and lets you play without saving.",
    ),
]
y = 132
for title, description in sections:
    text(25, y, title.upper(), 15, gold, "Heading")
    y = lines(25, y + 17, description, 379, 10, 13, cream) + 27
assert y - 27 < 570, "Driver settings exceed the page"
pdf.showPage()
pdf.save()
