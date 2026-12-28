"""Font files shared by the booklet, texture cooker and dashboard artwork."""

from pathlib import Path

FONTS = Path(__file__).resolve().parents[1] / "art" / "fonts"
TEXT = FONTS / "Arimo-Regular.ttf"
BOLD = FONTS / "Arimo-Bold.ttf"
DISPLAY = FONTS / "Anton-Regular.ttf"
MONO = FONTS / "Inconsolata-Bold.ttf"

# The order and number of cells match the renderer in src/player/ink.rs.
ATLAS_FONTS = ((BOLD, 45), (DISPLAY, 46), (MONO, 49))
