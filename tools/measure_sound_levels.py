import math
import shutil
import subprocess
import sys
from pathlib import Path

import numpy as np

SAMPLE_RATE = 48000
WINDOW_SECONDS = 0.3
LOOP_MARKER = "_loop"


def decode(ffmpeg, path):
    command = [ffmpeg, "-v", "error", "-i", str(path), "-ac", "1", "-ar", str(SAMPLE_RATE),
               "-af", "highpass=f=100", "-f", "f32le", "-"]
    return np.frombuffer(subprocess.run(command, capture_output=True, check=True).stdout, dtype=np.float32)


def loudest_window_db(signal):
    window = int(WINDOW_SECONDS * SAMPLE_RATE)
    hop = window // 4
    powers = [np.mean(signal[start:start + window].astype(np.float64) ** 2)
              for start in range(0, max(1, len(signal) - window), hop)]
    return 10.0 * math.log10(max(powers) + 1e-12)


def average_db(signal):
    return 10.0 * math.log10(np.mean(signal.astype(np.float64) ** 2) + 1e-12)


def main():
    args = sys.argv[1:]
    audio_dir = Path(args[0])
    ffmpeg = args[1] if len(args) > 1 else shutil.which("ffmpeg")
    if ffmpeg is None:
        sys.exit("ffmpeg not found: pass its path as the second argument")
    groups = {}
    for path in sorted(audio_dir.rglob("*.ogg")):
        group = path.relative_to(audio_dir).as_posix().rsplit("_", 1)[0] if path.stem[-1].isdigit() else path.relative_to(audio_dir).as_posix()
        signal = decode(ffmpeg, path)
        level = average_db(signal) if LOOP_MARKER in path.stem else loudest_window_db(signal)
        groups.setdefault(group, []).append(level)
    for group, levels in groups.items():
        print(f"{group:45s} {np.mean(levels):6.1f} dB  ({len(levels)} files)")


main()
