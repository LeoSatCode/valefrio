import math
import shutil
import subprocess
import sys
from pathlib import Path

import numpy as np

SAMPLE_RATE = 44100
PEAK_LEVEL = 0.7

GREAT_SWORD_SWING = {
    "file_name": "great_sword_swing",
    "kind": "swing",
    "seed": 17,
    "duration": 0.62,
    "peak_time": 0.3,
    "attack_curve": 2.2,
    "release_curve": 1.6,
    "low_hz": 170.0,
    "high_hz": 520.0,
    "resonance": 2.4,
    "body_hz": 70.0,
    "body_mix": 0.35,
    "air_mix": 0.18,
}

SHIELD_BLOCK = {
    "file_name": "shield_block",
    "kind": "impact",
    "seed": 23,
    "duration": 0.55,
    "wood_modes": [(118.0, 0.09, 1.0), (196.0, 0.06, 0.7), (305.0, 0.04, 0.45)],
    "rim_modes": [(930.0, 0.16, 0.22), (1480.0, 0.12, 0.16), (2270.0, 0.08, 0.1)],
    "knock_hz": 900.0,
    "knock_seconds": 0.025,
    "knock_mix": 0.8,
    "crack_mix": 0.0,
}

SHIELD_GUARD_BREAK = {
    "file_name": "shield_guard_break",
    "kind": "impact",
    "seed": 29,
    "duration": 0.9,
    "wood_modes": [(86.0, 0.14, 1.0), (151.0, 0.1, 0.8), (240.0, 0.06, 0.5)],
    "rim_modes": [(810.0, 0.3, 0.3), (1290.0, 0.22, 0.2), (1990.0, 0.14, 0.12)],
    "knock_hz": 700.0,
    "knock_seconds": 0.04,
    "knock_mix": 1.0,
    "crack_mix": 0.55,
}

SOUNDS = [GREAT_SWORD_SWING, SHIELD_BLOCK, SHIELD_GUARD_BREAK]


def envelope(times, spec):
    peak = spec["peak_time"]
    duration = spec["duration"]
    rising = np.clip(times / peak, 0.0, 1.0) ** spec["attack_curve"]
    falling = np.clip((duration - times) / (duration - peak), 0.0, 1.0) ** spec["release_curve"]
    return np.where(times < peak, rising, falling)


def sweep(times, spec):
    peak = spec["peak_time"]
    duration = spec["duration"]
    position = np.where(times < peak, times / peak, 1.0 - (times - peak) / (duration - peak))
    smooth = 0.5 - 0.5 * np.cos(np.clip(position, 0.0, 1.0) * math.pi)
    return spec["low_hz"] + (spec["high_hz"] - spec["low_hz"]) * smooth


def band_pass(signal, centers, resonance):
    filtered = np.zeros_like(signal)
    x1 = x2 = y1 = y2 = 0.0
    for index, (sample, center) in enumerate(zip(signal, centers)):
        omega = 2.0 * math.pi * center / SAMPLE_RATE
        alpha = math.sin(omega) / (2.0 * resonance)
        norm = 1.0 + alpha
        b0 = alpha / norm
        b2 = -alpha / norm
        a1 = -2.0 * math.cos(omega) / norm
        a2 = (1.0 - alpha) / norm
        output = b0 * sample + b2 * x2 - a1 * y1 - a2 * y2
        x2, x1 = x1, sample
        y2, y1 = y1, output
        filtered[index] = output
    return filtered


def low_pass(signal, cutoff_hz):
    coefficient = math.exp(-2.0 * math.pi * cutoff_hz / SAMPLE_RATE)
    filtered = np.zeros_like(signal)
    previous = 0.0
    for index, sample in enumerate(signal):
        previous = (1.0 - coefficient) * sample + coefficient * previous
        filtered[index] = previous
    return filtered


def normalized(signal):
    return signal / np.max(np.abs(signal)) * PEAK_LEVEL


def synthesize_swing(spec):
    rng = np.random.default_rng(spec["seed"])
    count = int(spec["duration"] * SAMPLE_RATE)
    times = np.arange(count) / SAMPLE_RATE
    noise = rng.standard_normal(count)
    whoosh = normalized(band_pass(noise, sweep(times, spec), spec["resonance"]))
    body = normalized(low_pass(low_pass(rng.standard_normal(count), spec["body_hz"]), spec["body_hz"]))
    air = normalized(band_pass(rng.standard_normal(count), sweep(times, spec) * 6.0, 0.8))
    mix = whoosh + spec["body_mix"] * body + spec["air_mix"] * air
    return normalized(mix * envelope(times, spec))


def damped_modes(times, modes):
    signal = np.zeros_like(times)
    for frequency, decay_seconds, gain in modes:
        signal += gain * np.sin(2.0 * math.pi * frequency * times) * np.exp(-times / decay_seconds)
    return signal


def synthesize_impact(spec):
    rng = np.random.default_rng(spec["seed"])
    count = int(spec["duration"] * SAMPLE_RATE)
    times = np.arange(count) / SAMPLE_RATE
    wood = damped_modes(times, spec["wood_modes"])
    rim = damped_modes(times, spec["rim_modes"])
    knock = low_pass(rng.standard_normal(count), spec["knock_hz"]) * np.exp(-times / spec["knock_seconds"])
    crackle = rng.standard_normal(count) * (rng.random(count) < 0.004)
    crack = band_pass(crackle, np.full(count, 2600.0), 1.2) * np.exp(-times / 0.18)
    mix = (
        normalized(wood)
        + normalized(rim) * 0.35
        + normalized(knock) * spec["knock_mix"]
        + (normalized(crack) * spec["crack_mix"] if spec["crack_mix"] > 0.0 else 0.0)
    )
    fade_out = np.clip((spec["duration"] - times) / 0.05, 0.0, 1.0)
    return normalized(mix * fade_out)


SYNTHESIZERS = {"swing": synthesize_swing, "impact": synthesize_impact}


def encode_ogg(ffmpeg, signal, path):
    samples = (signal * 32767.0).astype(np.int16)
    command = [ffmpeg, "-v", "error", "-y", "-f", "s16le", "-ar", str(SAMPLE_RATE), "-ac", "1", "-i", "-",
               "-c:a", "libvorbis", "-q:a", "6", str(path)]
    subprocess.run(command, input=samples.tobytes(), check=True)


def main():
    args = sys.argv[1:]
    output_dir = Path(args[0]).resolve()
    output_dir.mkdir(parents=True, exist_ok=True)
    ffmpeg = shutil.which("ffmpeg")
    if ffmpeg is None:
        sys.exit("ffmpeg not found on the PATH")
    wanted = set(args[1:])
    for spec in SOUNDS:
        if wanted and spec["file_name"] not in wanted:
            continue
        ogg_path = output_dir / f"{spec['file_name']}.ogg"
        encode_ogg(ffmpeg, SYNTHESIZERS[spec["kind"]](spec), ogg_path)
        print(f"EXPORTED {ogg_path}")


if __name__ == "__main__":
    main()
