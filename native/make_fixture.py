"""Optional test fixture. Requires Pillow and a local MediaPipe right_hands.jpg."""
from pathlib import Path
import sys

from PIL import Image

hand = Image.open(sys.argv[1]).convert("RGB")
assert hand.size == (720, 382)
hand = hand.crop((360, 0, 720, 382)).resize((210, 224))
with Path("target/hands.rgb").open("wb") as stream:
    for x in [*range(70, 351, 20), *range(350, 69, -20)]:
        frame = Image.new("RGB", (640, 480), "white")
        frame.paste(hand, (x, 120))
        stream.write(frame.tobytes())
